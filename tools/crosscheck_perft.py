"""Compara o perft do núcleo em Rust com o do python-chess em posições aleatórias.

Gera posições por passeios aleatórios a partir da posição inicial e das posições
canônicas de teste (que exercitam roque, en passant e promoção), e confere a
contagem de nós de cada uma. Qualquer diferença imprime a FEN culpada; depois,
use `xadrez divide N "<FEN>"` e compare com o Stockfish para achar o lance.

Uso:
    cargo build --release
    python tools/crosscheck_perft.py --binary target/release/xadrez --positions 3000 --depth 2
"""

from __future__ import annotations

import argparse
import random
import subprocess
import sys
from pathlib import Path

import chess

SEEDS = [
    chess.STARTING_FEN,
    "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
    "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
    "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
    "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
    "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10",
    "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1",
    "8/P6k/8/8/8/8/6p1/K7 w - - 0 1",
]


def perft(board: chess.Board, depth: int) -> int:
    if depth == 1:
        return board.legal_moves.count()
    total = 0
    for move in board.legal_moves:
        board.push(move)
        total += perft(board, depth - 1)
        board.pop()
    return total


def random_positions(count: int, rng: random.Random) -> list[str]:
    fens: list[str] = []
    while len(fens) < count:
        board = chess.Board(rng.choice(SEEDS))
        for _ in range(rng.randint(0, 70)):
            moves = list(board.legal_moves)
            if not moves:
                break
            board.push(rng.choice(moves))
        if not board.is_game_over():
            # python-chess só imprime en passant quando há captura legal; o núcleo aceita ambos.
            fens.append(board.fen())
    return fens


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--binary", required=True)
    parser.add_argument("--positions", type=int, default=3000)
    parser.add_argument("--depth", type=int, default=2)
    parser.add_argument("--seed", type=int, default=1)
    args = parser.parse_args()

    fens = random_positions(args.positions, random.Random(args.seed))
    result = subprocess.run(
        # resolve() evita falha no Windows, onde caminho relativo com "/" não acha o .exe
        [str(Path(args.binary).resolve()), "perft-batch", str(args.depth)],
        input="\n".join(fens) + "\n",
        capture_output=True,
        text=True,
        check=True,
    )
    ours = result.stdout.split("\n")[: len(fens)]

    bad = 0
    for fen, got in zip(fens, ours):
        expected = perft(chess.Board(fen), args.depth)
        if str(expected) != got:
            bad += 1
            print(f"DIFERENÇA  esperado={expected} obtido={got}  {fen}")
    print(
        f"{len(fens)} posições, profundidade {args.depth}: {len(fens) - bad} iguais, {bad} diferentes"
    )
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
