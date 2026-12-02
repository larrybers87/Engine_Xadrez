"""Gera posições com mate forçado em exatamente 3 lances, verificadas pelo python-chess.

O solver aqui é independente da engine: busca exaustiva simples (sem heurística). Assim o teste
da engine não fica restrito às posições que ela já sabe achar.

Uso:
    python tools/gera_mates_em_3.py --quantidade 12 --semente 1 --saida engine/tests/data/mates_em_3.txt

Formato da saída, uma posição por linha:  FEN;lance1 lance2 ...
onde os lances são TODOS os primeiros lances que forçam o mate em 3 (a lista tem 1 elemento
quando a solução é única).
"""

from __future__ import annotations

import argparse
import multiprocessing as mp
import random
import time

import chess


def wins(board: chess.Board, n: int) -> bool:
    """O lado a jogar força mate em até n lances próprios?"""
    if n == 0:
        return False
    for move in list(board.legal_moves):
        if mates_after(board, move, n):
            return True
    return False


def mates_after(board: chess.Board, move: chess.Move, n: int) -> bool:
    """Depois de `move`, o mate vem em até n lances próprios (contando `move`) contra qualquer defesa?"""
    board.push(move)
    try:
        if board.is_checkmate():
            return True
        if board.is_game_over() or n == 1:
            return False
        for reply in list(board.legal_moves):
            board.push(reply)
            ok = wins(board, n - 1)
            board.pop()
            if not ok:
                return False
        return True
    finally:
        board.pop()


def winning_first_moves(board: chess.Board, n: int) -> list[str]:
    return [m.uci() for m in list(board.legal_moves) if mates_after(board, m, n)]


def random_position(rng: random.Random) -> chess.Board | None:
    pieces = rng.choice(
        [
            ["Q"],
            ["R", "R"],
            ["R", "B"],
            ["Q", "P"],
            ["R", "P"],
            ["Q", "N"],
            ["R", "N"],
            ["B", "B", "N"],
        ]
    )
    squares = rng.sample(range(64), 3 + len(pieces))
    board = chess.Board(None)
    board.set_piece_at(squares[0], chess.Piece(chess.KING, True))
    board.set_piece_at(squares[1], chess.Piece(chess.KING, False))
    for sq, symbol in zip(squares[2:], pieces):
        if symbol == "P" and chess.square_rank(sq) in (0, 7):
            return None
        board.set_piece_at(sq, chess.Piece.from_symbol(symbol))
    board.turn = chess.WHITE
    if not board.is_valid() or board.is_game_over():
        return None
    return board


def worker(args: tuple[int, int]) -> list[str]:
    seed, deadline_s = args
    rng = random.Random(seed)
    found: list[str] = []
    start = time.time()
    while time.time() - start < deadline_s:
        board = random_position(rng)
        if board is None or board.is_check():
            continue
        # Barato primeiro: se não há mate em 3, quase sempre há poucas chances de mate em 2.
        if not wins(board, 3) or wins(board, 2):
            continue
        firsts = winning_first_moves(board, 3)
        found.append(f"{board.fen()};{' '.join(firsts)}")
    return found


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--quantidade", type=int, default=12)
    parser.add_argument("--semente", type=int, default=1)
    parser.add_argument("--segundos", type=int, default=240)
    parser.add_argument("--processos", type=int, default=10)
    parser.add_argument("--saida", required=True)
    args = parser.parse_args()

    with mp.Pool(args.processos) as pool:
        parts = pool.map(
            worker, [(args.semente * 1000 + i, args.segundos) for i in range(args.processos)]
        )
    todas = sorted({line for part in parts for line in part})
    # Soluções únicas primeiro: são os testes mais exigentes.
    todas.sort(key=lambda line: len(line.split(";")[1].split()))
    escolhidas = todas[: max(args.quantidade, 0)]
    with open(args.saida, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(escolhidas) + "\n")
    unicas = sum(1 for line in escolhidas if len(line.split(";")[1].split()) == 1)
    print(f"{len(todas)} candidatas, {len(escolhidas)} gravadas, {unicas} com solução única")


if __name__ == "__main__":
    main()
