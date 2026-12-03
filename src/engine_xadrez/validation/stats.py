"""Estatística de partidas entre engines: Elo, intervalo de confiança, LOS e SPRT.

Implementa o modelo trinomial (vitória/empate/derrota) e o pentanomial (pares de
jogos com cores trocadas). Para testes reais com
aberturas espelhadas, prefira o modelo pentanomial que o fastchess já calcula;
este módulo serve para entender a conta e conferir resultados.

Fórmulas (ver docs/03_MATEMATICA.md, seção 5):
    s        = (W + D/2) / N
    Elo      = 400 * log10(s / (1 - s))
    var      = (w + d/4) - s^2          com w = W/N, d = D/N
    LLR      = N * (s1 - s0) * (2s - s0 - s1) / (2 var)
    A, B     = ln(beta / (1 - alpha)),  ln((1 - beta) / alpha)
"""

from __future__ import annotations

import math
from dataclasses import dataclass

from engine_xadrez.analysis.winprob import elo_from_score, score_from_elo


@dataclass(frozen=True)
class MatchResult:
    wins: int
    draws: int
    losses: int

    @property
    def games(self) -> int:
        return self.wins + self.draws + self.losses

    @property
    def score(self) -> float:
        return (self.wins + self.draws / 2) / self.games

    @property
    def score_variance(self) -> float:
        """Variância do resultado de uma partida: E[x^2] - s^2."""
        w = self.wins / self.games
        d = self.draws / self.games
        return (w + d / 4) - self.score**2


def elo_with_ci(result: MatchResult, z: float = 1.96) -> tuple[float, float, float]:
    """Retorna (elo, limite_inferior, limite_superior) com IC aproximado de 95%."""
    s = result.score
    se = math.sqrt(result.score_variance / result.games)
    low = elo_from_score(max(1e-9, s - z * se))
    high = elo_from_score(min(1 - 1e-9, s + z * se))
    return elo_from_score(s), low, high


def likelihood_of_superiority(result: MatchResult) -> float:
    """Probabilidade de a engine A ser realmente mais forte que B (empates ignorados)."""
    decisive = result.wins + result.losses
    if decisive == 0:
        return 0.5
    z = (result.wins - result.losses) / math.sqrt(decisive)
    return 0.5 * (1.0 + math.erf(z / math.sqrt(2.0)))


def sprt_bounds(alpha: float = 0.05, beta: float = 0.05) -> tuple[float, float]:
    """Limites (A, B) do SPRT. LLR < A aceita H0; LLR > B aceita H1."""
    return math.log(beta / (1.0 - alpha)), math.log((1.0 - beta) / alpha)


def sprt_llr(result: MatchResult, elo0: float, elo1: float) -> float:
    """LLR aproximado (modelo trinomial) entre H0: Elo = elo0 e H1: Elo = elo1."""
    if result.wins == 0 or result.draws == 0 or result.losses == 0:
        return 0.0
    s0, s1 = score_from_elo(elo0), score_from_elo(elo1)
    var = result.score_variance
    return result.games * (s1 - s0) * (2 * result.score - s0 - s1) / (2 * var)


def sprt_decision(
    result: MatchResult, elo0: float, elo1: float, alpha: float = 0.05, beta: float = 0.05
) -> str:
    """Retorna "H1" (ganho confirmado), "H0" (sem ganho) ou "continue"."""
    lower, upper = sprt_bounds(alpha, beta)
    llr = sprt_llr(result, elo0, elo1)
    if llr > upper:
        return "H1"
    if llr < lower:
        return "H0"
    return "continue"


# --- Modelo pentanomial -------------------------------------------------------------
# Cada abertura é jogada duas vezes, com as cores trocadas. O par é a unidade
# estatística: os dois jogos compartilham a abertura e não são independentes, então
# tratar cada jogo como amostra (trinomial) erra a variância. O par tem 5 resultados,
# pela soma dos pontos dos dois jogos (do ponto de vista da engine A):
#   0 = LL (0 pt)   1 = LD (0,5)   2 = DD ou WL (1)   3 = WD (1,5)   4 = WW (2)
# DD e WL valem o mesmo e ficam juntos, como no fastchess.


def pair_category(score_game1: float, score_game2: float) -> int:
    """Índice 0..4 do par, dados os pontos (0, 0,5 ou 1) de A em cada jogo."""
    return round((score_game1 + score_game2) * 2)


@dataclass(frozen=True)
class PentaResult:
    ll: int
    ld: int
    dd_wl: int
    wd: int
    ww: int

    @property
    def counts(self) -> tuple[int, int, int, int, int]:
        return (self.ll, self.ld, self.dd_wl, self.wd, self.ww)

    @property
    def pairs(self) -> int:
        return sum(self.counts)

    @property
    def games(self) -> int:
        return 2 * self.pairs

    @property
    def score(self) -> float:
        """Score médio por jogo (0 a 1): média da pontuação normalizada dos pares."""
        return sum(c * i / 4 for i, c in enumerate(self.counts)) / self.pairs

    @property
    def score_variance(self) -> float:
        """Variância da pontuação normalizada (0, .25, .5, .75, 1) de UM PAR."""
        ex2 = sum(c * (i / 4) ** 2 for i, c in enumerate(self.counts)) / self.pairs
        return ex2 - self.score**2


def elo_with_ci_penta(result: PentaResult, z: float = 1.96) -> tuple[float, float, float]:
    """(elo, inferior, superior), IC ~95%. O erro padrão usa os pares como amostras."""
    s = result.score
    se = math.sqrt(result.score_variance / result.pairs)
    low = elo_from_score(max(1e-9, s - z * se))
    high = elo_from_score(min(1 - 1e-9, s + z * se))
    return elo_from_score(s), low, high


_PENTA_SCORES = (0.0, 0.25, 0.5, 0.75, 1.0)


def _mle_com_media(freq: list[float], scores: tuple[float, ...], s: float) -> list[float]:
    """Distribuição mais verossímil (máxima verossimilhança) com média `s`.

    Dada a distribuição observada `freq` sobre `scores`, acha a `p` mais próxima dela (em
    entropia relativa) com E[score] = s. A solução tem a forma p_i = f_i / (1 + θ (a_i - s)),
    com θ a raiz de sum f_i (a_i - s) / (1 + θ (a_i - s)) = 0 (Van den Bergh, "Comparing the
    approximations for the generalized log likelihood ratio of a multinomial distribution").
    A função em θ é decrescente no intervalo permitido, então bissecção resolve.
    """
    lo = -1.0 / (scores[-1] - s)
    hi = -1.0 / (scores[0] - s)
    margem = 1e-12 * (hi - lo)
    lo, hi = lo + margem, hi - margem
    for _ in range(200):
        mid = (lo + hi) / 2
        g = sum(f * (a - s) / (1 + mid * (a - s)) for f, a in zip(freq, scores, strict=True))
        if g > 0:
            lo = mid
        else:
            hi = mid
    theta = (lo + hi) / 2
    return [f / (1 + theta * (a - s)) for f, a in zip(freq, scores, strict=True)]


def sprt_llr_penta(result: PentaResult, elo0: float, elo1: float) -> float:
    """LLR do SPRT pentanomial pela máxima verossimilhança (a mesma conta do fastchess).

    LLR = N * sum f_i * ln(p1_i / p0_i), onde p_k é a distribuição mais próxima da observada
    com média igual ao score de `elo_k` (modelo logístico). Contagem zero vira 1e-3, como no
    fastchess, para não haver log(0). É exata; a aproximação normal anterior
    (`sprt_llr_penta_normal`) cresce sem limite com o tamanho do efeito (ver
    docs/03_MATEMATICA.md, seção 5.6).
    """
    if result.pairs == 0:
        return 0.0
    contagens = [c if c > 0 else 1e-3 for c in result.counts]
    n = sum(contagens)
    freq = [c / n for c in contagens]
    p0 = _mle_com_media(freq, _PENTA_SCORES, score_from_elo(elo0))
    p1 = _mle_com_media(freq, _PENTA_SCORES, score_from_elo(elo1))
    return n * sum(f * (math.log(b) - math.log(a)) for f, a, b in zip(freq, p0, p1, strict=True))


def sprt_llr_penta_normal(result: PentaResult, elo0: float, elo1: float) -> float:
    """LLR por aproximação normal com a variância por par (referência histórica, não decide).

    Só vale quando o score observado está perto de s0 e s1: com efeito grande, superestima
    muito (ver `sprt_llr_penta`).
    """
    var = result.score_variance
    if var <= 0:
        return 0.0
    s0, s1 = score_from_elo(elo0), score_from_elo(elo1)
    return result.pairs * (s1 - s0) * (2 * result.score - s0 - s1) / (2 * var)


def sprt_decision_penta(
    result: PentaResult, elo0: float, elo1: float, alpha: float = 0.05, beta: float = 0.05
) -> str:
    """Retorna "H1", "H0" ou "continue", como `sprt_decision`, mas pentanomial."""
    lower, upper = sprt_bounds(alpha, beta)
    llr = sprt_llr_penta(result, elo0, elo1)
    if llr > upper:
        return "H1"
    if llr < lower:
        return "H0"
    return "continue"
