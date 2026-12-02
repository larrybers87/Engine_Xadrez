"""Confere os valores de perft de referência usando python-chess como oráculo.

Se estes testes passam, os números documentados em docs/ estão corretos e podemos
usá-los para validar o gerador de lances da nossa própria engine (fase 1).
Fonte dos valores: https://www.chessprogramming.org/Perft_Results
"""

import chess
import pytest

POSITIONS = {
    "inicial": (chess.STARTING_FEN, [20, 400, 8_902, 197_281]),
    "kiwipete": (
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        [48, 2_039, 97_862],
    ),
    "posicao3": ("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1", [14, 191, 2_812, 43_238]),
    "posicao4": (
        "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
        [6, 264, 9_467],
    ),
    "posicao5": ("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8", [44, 1_486, 62_379]),
    "posicao6": (
        "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10",
        [46, 2_079, 89_890],
    ),
}


def perft(board: chess.Board, depth: int) -> int:
    if depth == 0:
        return 1
    if depth == 1:
        return board.legal_moves.count()
    total = 0
    for move in board.legal_moves:
        board.push(move)
        total += perft(board, depth - 1)
        board.pop()
    return total


@pytest.mark.parametrize("name", POSITIONS)
def test_perft_reference_values(name):
    fen, expected = POSITIONS[name]
    board = chess.Board(fen)
    for depth, nodes in enumerate(expected, start=1):
        assert perft(board, depth) == nodes, f"{name} depth {depth}"
