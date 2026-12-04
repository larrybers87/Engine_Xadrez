"""Nós e profundidade média de um ou mais binários UCI em 30 posições aleatórias (seed 5).

Posições: partidas aleatórias a partir da posição inicial (python-chess, `random.Random(5)`), de 8 a
40 plies, descartando as que terminam. Para cada binário: soma dos nós de `go depth 7` e
profundidade média alcançada com `go nodes 300000` (última linha `info` de cada busca), com
`ucinewgame` entre posições. Determinístico (nós fixos, sem tempo).

Uso: python tools/medir_nos.py nome=caminho.exe [nome=caminho.exe ...]
"""

from __future__ import annotations

import random
import re
import subprocess
import sys

import chess


def posicoes(n: int = 30, seed: int = 5) -> list[str]:
    rng = random.Random(seed)
    out: list[str] = []
    while len(out) < n:
        b = chess.Board()
        for _ in range(rng.randint(8, 40)):
            lances = list(b.legal_moves)
            if not lances:
                break
            b.push(rng.choice(lances))
        if not b.is_game_over():
            out.append(b.fen())
    return out


def busca(exe: str, fens: list[str], go: str) -> list[tuple[int, int]]:
    p = subprocess.Popen([exe], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)
    assert p.stdin and p.stdout

    def envia(s: str) -> None:
        p.stdin.write(s + "\n")  # type: ignore[union-attr]
        p.stdin.flush()  # type: ignore[union-attr]

    envia("uci")
    for linha in p.stdout:
        if linha.startswith("uciok"):
            break
    res = []
    for fen in fens:
        envia("ucinewgame")
        envia(f"position fen {fen}")
        envia(f"go {go}")
        nos = prof = 0
        for linha in p.stdout:
            if linha.startswith("info") and (m := re.search(r"depth (\d+).*?nodes (\d+)", linha)):
                prof, nos = int(m.group(1)), int(m.group(2))
            if linha.startswith("bestmove"):
                break
        res.append((nos, prof))
    envia("quit")
    p.wait(timeout=10)
    return res


def main() -> None:
    fens = posicoes()
    for arg in sys.argv[1:]:
        nome, exe = arg.split("=", 1)
        d7 = busca(exe, fens, "depth 7")
        n3 = busca(exe, fens, "nodes 300000")
        profs = [d for _, d in n3]
        print(
            f"{nome}: nós em depth 7 = {sum(n for n, _ in d7):,} | "
            f"prof. média com 300k nós = {sum(profs) / len(profs):.2f} "
            f"(min {min(profs)}, máx {max(profs)})"
        )


if __name__ == "__main__":
    main()
