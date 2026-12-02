"""Classificação de lances por pontos esperados perdidos.

Idéia: comparar a avaliação do melhor lance com a do lance jogado, ambas
convertidas em pontos esperados (0 a 1) do ponto de vista de quem jogou.
Os limiares seguem a tabela publicada pelo Chess.com; as classes Great,
Brilliant e Miss dependem de regras qualitativas e entram numa fase posterior.

Aviso: o Chess.com usa um modelo de pontos esperados próprio e dependente do
rating. Aqui usamos a curva logística do Lichess como aproximação, então os
limiares são uma referência e devem ser recalibrados com dados reais.
"""

from __future__ import annotations

from enum import Enum

from engine_xadrez.analysis.winprob import cp_to_expected_points


class MoveClass(str, Enum):
    BEST = "best"
    EXCELLENT = "excellent"
    GOOD = "good"
    INACCURACY = "inaccuracy"
    MISTAKE = "mistake"
    BLUNDER = "blunder"


#: Limite superior (inclusive) de pontos esperados perdidos para cada classe.
THRESHOLDS: tuple[tuple[float, MoveClass], ...] = (
    (0.00, MoveClass.BEST),
    (0.02, MoveClass.EXCELLENT),
    (0.05, MoveClass.GOOD),
    (0.10, MoveClass.INACCURACY),
    (0.20, MoveClass.MISTAKE),
)


def expected_points_lost(best_cp: float, played_cp: float) -> float:
    """Pontos esperados perdidos pelo lance jogado.

    ``best_cp`` e ``played_cp`` são avaliações do ponto de vista de quem jogou,
    ambas medidas pelo mesmo oráculo (mesma profundidade ou mesmos nós).
    Nunca é negativo: se o lance jogado parece melhor que o "melhor" (ruído do
    oráculo), a perda é zero.
    """
    loss = cp_to_expected_points(best_cp) - cp_to_expected_points(played_cp)
    return max(0.0, loss)


def classify(best_cp: float, played_cp: float) -> MoveClass:
    """Classifica um lance em best/excellent/good/inaccuracy/mistake/blunder."""
    loss = expected_points_lost(best_cp, played_cp)
    for limit, move_class in THRESHOLDS:
        if loss <= limit:
            return move_class
    return MoveClass.BLUNDER
