"""Testes do runner de matches (engine_xadrez.validation.match).

Usam o binário de verdade (`target/release/xadrez.exe`, ou `target/debug`), com
limite de NÓS para serem determinísticos. Se o binário não existe, são pulados.
"""

from __future__ import annotations

import json
from pathlib import Path

import chess
import pytest

from engine_xadrez.validation.match import (
    EngineSpec,
    load_openings,
    pair_result_from_scores,
    run_match,
)
from engine_xadrez.validation.stats import PentaResult, elo_with_ci_penta

ROOT = Path(__file__).resolve().parents[1]
BINARIO = next(
    (
        p
        for p in (ROOT / "target/release/xadrez.exe", ROOT / "target/debug/xadrez.exe")
        if p.exists()
    ),
    None,
)
precisa_binario = pytest.mark.skipif(BINARIO is None, reason="compile com cargo build --release")


def test_pair_result_from_scores():
    # (pontos de A jogando de brancas, pontos de A jogando de pretas)
    assert pair_result_from_scores(1.0, 1.0) == 4
    assert pair_result_from_scores(1.0, 0.0) == 2
    assert pair_result_from_scores(0.5, 0.0) == 1
    assert pair_result_from_scores(0.0, 0.0) == 0


def test_load_openings_epd_fen_and_pgn(tmp_path):
    epd = tmp_path / "a.epd"
    epd.write_text(
        "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - bm e5;\n"
        "\n"
        "# comentário\n"
        "rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq - 0 1\n",
        encoding="utf-8",
    )
    fens = load_openings(epd)
    assert len(fens) == 2
    assert all(chess.Board(f).turn == chess.BLACK for f in fens)
    pgn = tmp_path / "b.pgn"
    pgn.write_text('[Event "x"]\n\n1. e4 e5 2. Nf3 Nc6 *\n\n[Event "y"]\n\n1. d4 d5 *\n', "utf-8")
    fens = load_openings(pgn, plies=4)
    assert len(fens) == 2
    assert chess.Board(fens[0]).fullmove_number == 3  # 4 plies jogados
    assert chess.Board(fens[1]).fullmove_number == 2  # só tinha 2 plies


def test_load_openings_is_seeded_shuffle(tmp_path):
    f = tmp_path / "a.epd"
    f.write_text("\n".join(chess.Board().fen() for _ in range(1)) + "\n", "utf-8")
    assert load_openings(f, seed=1) == load_openings(f, seed=1)


@precisa_binario
def test_engine_vs_itself_is_about_zero(tmp_path):
    a = EngineSpec("A", str(BINARIO), nodes=1500)
    b = EngineSpec("B", str(BINARIO), nodes=1500)
    aberturas = load_openings(None, random_plies=4, count=12, seed=7)
    r = run_match(a, b, aberturas, tmp_path / "self", max_plies=200)
    assert r.penta.pairs == 12
    _elo, low, high = elo_with_ci_penta(r.penta)
    assert r.warning is not None and "IC degenerado" in r.warning
    # Mesma engine, mesmos nós: o par é espelhado, a diferença tem de ser exatamente 0.
    assert r.penta.score == pytest.approx(0.5)
    assert low <= 0 <= high or r.penta.score_variance == 0


@precisa_binario
def test_detects_much_weaker_version(tmp_path):
    forte = EngineSpec("forte", str(BINARIO), nodes=4000)
    fraca = EngineSpec("fraca", str(BINARIO), nodes=60)
    aberturas = load_openings(None, random_plies=4, count=15, seed=3)
    r = run_match(fraca, forte, aberturas, tmp_path / "fraca", max_plies=200)
    elo, low, high = elo_with_ci_penta(r.penta)
    assert isinstance(r.penta, PentaResult)
    assert high < 0, (
        f"esperava Elo significativamente negativo, obtive {elo:.0f} [{low:.0f},{high:.0f}]"
    )


@precisa_binario
def test_events_file_follows_schema(tmp_path):
    a = EngineSpec("A", str(BINARIO), nodes=500)
    r = run_match(
        a, a, load_openings(None, random_plies=2, count=2, seed=1), tmp_path / "ev", max_plies=60
    )
    linhas = [
        json.loads(x) for x in (tmp_path / "ev" / "events.jsonl").read_text("utf-8").splitlines()
    ]
    assert linhas[0]["type"] == "run_start" and linhas[0]["purpose"] == "sprt"
    assert [e["seq"] for e in linhas] == list(range(len(linhas)))
    tipos = {e["type"] for e in linhas}
    assert {"run_start", "game_start", "move", "game_end", "sprt_update"} <= tipos
    assert sum(e["type"] == "game_end" for e in linhas) == 4  # 2 pares
    mv = next(e for e in linhas if e["type"] == "move")
    assert {"game", "ply", "uci", "san", "fen_after", "source", "time_ms"} <= set(mv)
    # `san` confere com o python-chess, lance a lance
    boards: dict[str, chess.Board] = {}
    for e in linhas:
        if e["type"] == "game_start":
            boards[e["game"]] = chess.Board(e["start_fen"])
        elif e["type"] == "move":
            b = boards[e["game"]]
            m = chess.Move.from_uci(e["uci"])
            assert e["san"] == b.san(m)
            b.push(m)
    # `counters`: um por partida, do ponto de vista de A, com nps e posições acumulados
    cont = [e for e in linhas if e["type"] == "counters"]
    assert len(cont) == 4
    assert [c["games"] for c in cont] == [1, 2, 3, 4]
    assert cont[-1]["wins"] + cont[-1]["draws"] + cont[-1]["losses"] == 4
    assert cont[-1]["positions"] == sum(e["type"] == "move" for e in linhas)
    assert all(c["nps"] > 0 for c in cont)
    assert r.penta.pairs == 2


def test_degenerate_warning_only_when_variance_is_zero():
    from engine_xadrez.validation.match import degenerate_warning

    assert degenerate_warning(PentaResult(0, 0, 20, 0, 0)) is not None
    assert degenerate_warning(PentaResult(0, 0, 0, 0, 7)) is not None  # todos os pares iguais
    assert degenerate_warning(PentaResult(1, 6, 16, 6, 11)) is None
    assert degenerate_warning(PentaResult(0, 0, 0, 0, 0)) is None  # sem pares: nada a dizer
