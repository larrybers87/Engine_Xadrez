"""Confere os arquivos do autojogo (`xadrez selfplay`) com o python-chess e o esquema de eventos.

O python-chess é o oráculo independente: relê o PGN e regera a SAN de cada lance a partir dos
lances em UCI dos eventos; qualquer divergência na nossa SAN, nos eventos ou no PGN aparece aqui.
"""

from __future__ import annotations

import json
import re
import shutil
import subprocess
from pathlib import Path

import chess
import chess.pgn
import pytest

RAIZ = Path(__file__).resolve().parents[1]
BINARIO = RAIZ / "target" / "release" / "xadrez.exe"


@pytest.fixture(scope="module")
def corrida(tmp_path_factory: pytest.TempPathFactory) -> Path:
    if shutil.which("cargo") is None:
        pytest.skip("cargo não encontrado")
    subprocess.run(["cargo", "build", "--release", "-q"], cwd=RAIZ, check=True)
    exe = BINARIO if BINARIO.exists() else BINARIO.with_suffix("")
    saida = tmp_path_factory.mktemp("runs")
    subprocess.run(
        [str(exe), "selfplay", "8", "3000", "11", "--out", str(saida), "--run-id", "t1"],
        cwd=RAIZ,
        check=True,
        capture_output=True,
    )
    return saida / "t1"


def eventos(pasta: Path) -> list[dict]:
    return [
        json.loads(l) for l in (pasta / "events.jsonl").read_text(encoding="utf-8").splitlines()
    ]


def test_esquema_dos_eventos(corrida: Path) -> None:
    evs = eventos(corrida)
    assert evs[0]["type"] == "run_start"
    assert evs[0]["purpose"] == "selfplay" and "commit" in evs[0] and "seed" in evs[0]
    assert [e["seq"] for e in evs] == list(range(len(evs)))
    for e in evs:
        assert e["v"] == 1 and e["run"] == "t1"
        assert re.fullmatch(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ", e["ts"]), e["ts"]
    tipos = {e["type"] for e in evs}
    assert {"run_start", "game_start", "move", "game_end", "counters"} <= tipos
    for e in evs:
        if e["type"] == "move":
            assert {"game", "ply", "uci", "fen_after", "source", "time_ms"} <= e.keys()
            if e["source"] == "engine":
                assert {"depth", "nodes", "pv"} <= e.keys() and ("cp" in e or "mate" in e)
        if e["type"] == "game_end":
            assert e["result"] in {"1-0", "0-1", "1/2-1/2"} and "reason" in e


def test_pgn_bate_com_os_eventos_e_com_o_python_chess(corrida: Path) -> None:
    evs = eventos(corrida)
    por_partida: dict[str, list[str]] = {}
    san_evento: dict[str, list[str]] = {}
    for e in evs:
        if e["type"] == "move":
            por_partida.setdefault(e["game"], []).append(e["uci"])
            san_evento.setdefault(e["game"], []).append(e["san"])
    fins = {e["game"]: e for e in evs if e["type"] == "game_end"}
    assert len(por_partida) == 8 and len(fins) == 8

    pgn = (corrida / "games.pgn").read_text(encoding="utf-8")
    with open(corrida / "games.pgn", encoding="utf-8") as f:
        jogos = []
        while (g := chess.pgn.read_game(f)) is not None:
            jogos.append(g)
    assert len(jogos) == 8
    textos = re.split(r"\n\n(?=\[Event )", pgn.strip())

    for i, (jogo, texto) in enumerate(zip(jogos, textos), start=1):
        ucis = por_partida[f"g{i}"]
        # 1) os lances do PGN são exatamente os dos eventos
        assert [m.uci() for m in jogo.mainline_moves()] == ucis
        # 2) a SAN que escrevemos é a SAN do python-chess, caractere por caractere
        board = chess.Board()
        esperada = []
        for u in ucis:
            m = chess.Move.from_uci(u)
            assert m in board.legal_moves, f"partida {i}: {u} ilegal"
            esperada.append(board.san(m))
            board.push(m)
        movetext = " ".join(l for l in texto.splitlines() if not l.startswith("["))
        fichas = [t for t in movetext.split() if not re.fullmatch(r"\d+\.|1-0|0-1|1/2-1/2|\*", t)]
        assert fichas == esperada, f"partida {i}"
        # 2b) o campo `san` de cada evento `move` é a mesma SAN
        assert san_evento[f"g{i}"] == esperada, f"partida {i}: san dos eventos"
        # 3) resultado e motivo
        assert jogo.headers["Result"] == fins[f"g{i}"]["result"]
        if fins[f"g{i}"]["reason"] == "mate":
            assert board.is_checkmate()
        assert fins[f"g{i}"]["plies"] == len(ucis)
