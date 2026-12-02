"""Estatística de partidas entre engines: Elo, intervalo de confiança, LOS e SPRT.

Implementa o modelo trinomial (vitória/empate/derrota). Para testes reais com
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
