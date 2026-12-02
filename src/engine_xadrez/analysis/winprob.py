"""Conversões entre avaliação (centipawns), probabilidade de vitória e Elo.

Tudo aqui é matemática pura, sem dependência de tabuleiro, e é usada pelo
classificador de lances, pela UI (barra de avaliação) e pelo treino da rede.

Fórmulas (ver docs/03_MATEMATICA.md):
    Win%(cp)      = 50 + 50 * (2 / (1 + exp(-K * cp)) - 1),  K = 0.00368208  (Lichess)
    Accuracy%(d)  = 103.1668 * exp(-0.04354 * d) - 3.1669,   d = queda de Win% do lance
    Elo(score)    = 400 * log10(score / (1 - score))
"""

from __future__ import annotations

import math

#: Constante da curva logística usada pelo Lichess para converter centipawns em Win%.
LICHESS_K = 0.00368208


def cp_to_win_pct(cp: float, k: float = LICHESS_K) -> float:
    """Converte centipawns (ponto de vista de quem joga) em chance de vitória, 0-100."""
    return 50.0 + 50.0 * (2.0 / (1.0 + math.exp(-k * cp)) - 1.0)


def cp_to_expected_points(cp: float, k: float = LICHESS_K) -> float:
    """Pontos esperados em [0, 1]: vitória = 1, empate = 0,5, derrota = 0."""
    return cp_to_win_pct(cp, k) / 100.0


def win_pct_to_cp(win_pct: float, k: float = LICHESS_K) -> float:
    """Inversa de :func:`cp_to_win_pct`. ``win_pct`` deve estar em (0, 100)."""
    if not 0.0 < win_pct < 100.0:
        raise ValueError("win_pct deve estar estritamente entre 0 e 100")
    x = (win_pct - 50.0) / 50.0  # em (-1, 1)
    return -math.log(2.0 / (x + 1.0) - 1.0) / k


def accuracy_pct(win_pct_before: float, win_pct_after: float) -> float:
    """Precisão de um lance (0-100), fórmula do Lichess.

    Os dois argumentos são Win% do ponto de vista de quem jogou, antes e depois
    do lance. Melhorar a posição conta como queda zero.
    """
    drop = max(0.0, win_pct_before - win_pct_after)
    return 103.1668 * math.exp(-0.04354 * drop) - 3.1669


def elo_from_score(score: float) -> float:
    """Diferença de Elo a partir do score médio por partida (0 < score < 1)."""
    if not 0.0 < score < 1.0:
        raise ValueError("score deve estar estritamente entre 0 e 1")
    return 400.0 * math.log10(score / (1.0 - score))


def score_from_elo(elo_diff: float) -> float:
    """Score esperado dado uma diferença de Elo."""
    return 1.0 / (1.0 + 10.0 ** (-elo_diff / 400.0))
