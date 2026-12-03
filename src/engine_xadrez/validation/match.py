"""Match entre dois binários UCI, em pares de jogos com cores trocadas.

Cada abertura é jogada duas vezes: A de brancas e depois A de pretas. O par é a
unidade estatística (ver docs/03_MATEMATICA.md, 5.5). Os resultados vão para
`stats.PentaResult`, que calcula Elo, IC e SPRT.

Limite por NÓS é o padrão porque é determinístico: o mesmo match refeito dá os
mesmos jogos. Limite por tempo (`movetime_ms`) existe para a medição "de verdade",
mas depende da carga da máquina.

Os eventos vão para `<pasta>/events.jsonl` (esquema v1, docs/08_EVENTOS.md).
"""

from __future__ import annotations

import json
import random
import subprocess
import time
from dataclasses import dataclass, field
from datetime import UTC, datetime
from pathlib import Path

import chess
import chess.engine
import chess.pgn

from engine_xadrez.validation.stats import (
    PentaResult,
    elo_with_ci_penta,
    pair_category,
    sprt_bounds,
    sprt_decision_penta,
    sprt_llr_penta,
)


@dataclass(frozen=True)
class EngineSpec:
    """Um participante: binário UCI e limite de busca por lance."""

    name: str
    path: str
    nodes: int | None = None
    movetime_ms: int | None = None
    args: tuple[str, ...] = ()

    def limit(self) -> chess.engine.Limit:
        if self.nodes is not None:
            return chess.engine.Limit(nodes=self.nodes)
        if self.movetime_ms is not None:
            return chess.engine.Limit(time=self.movetime_ms / 1000)
        raise ValueError(f"{self.name}: defina nodes ou movetime_ms")

    def tc(self) -> dict:
        return (
            {"nodes": self.nodes} if self.nodes is not None else {"movetime_ms": self.movetime_ms}
        )


@dataclass
class MatchOutcome:
    penta: PentaResult
    wins: int
    draws: int
    losses: int
    decision: str
    llr: float
    run_dir: Path
    games: list[dict] = field(default_factory=list)
    warning: str | None = None


def degenerate_warning(penta: PentaResult) -> str | None:
    """Aviso quando todos os pares têm o mesmo resultado (variância zero).

    Nesse caso o erro padrão é 0 e o IC sai como [x, x], o que parece precisão e não é:
    é falta de variedade. Acontece com engine determinística contra ela mesma.
    """
    if penta.pairs > 0 and penta.score_variance <= 1e-12:
        return (
            "IC degenerado: todos os pares iguais; o intervalo [x, x] NÃO é precisão. "
            "Use aberturas variadas ou engines diferentes."
        )
    return None


def pair_result_from_scores(score_white_game: float, score_black_game: float) -> int:
    """Categoria 0..4 do par, com os pontos de A nos dois jogos."""
    return pair_category(score_white_game, score_black_game)


def load_openings(
    path: str | Path | None,
    plies: int | None = None,
    seed: int | None = None,
    random_plies: int = 4,
    count: int = 100,
) -> list[str]:
    """Lista de FENs de abertura.

    `path`: `.pgn` (joga os primeiros `plies` lances; todos se None), ou texto/EPD com
    uma posição por linha (campos extras do EPD, como `bm e5;`, são ignorados).
    Sem `path`: `count` aberturas de `random_plies` lances aleatórios (reprodutíveis
    pela `seed`), sempre terminando em posição com lances legais.
    `seed` também embaralha as aberturas de arquivo.
    """
    rng = random.Random(seed)
    fens: list[str] = []
    if path is None:
        while len(fens) < count:
            b = chess.Board()
            for _ in range(random_plies):
                moves = list(b.legal_moves)
                if not moves:
                    break
                b.push(rng.choice(moves))
            if not b.is_game_over() and b.fen() not in fens:
                fens.append(b.fen())
        return fens
    p = Path(path)
    if p.suffix.lower() == ".pgn":
        with p.open(encoding="utf-8", errors="replace") as fh:
            while (game := chess.pgn.read_game(fh)) is not None:
                b = game.board()
                for i, m in enumerate(game.mainline_moves()):
                    if plies is not None and i >= plies:
                        break
                    b.push(m)
                fens.append(b.fen())
    else:
        for linha in p.read_text(encoding="utf-8", errors="replace").splitlines():
            linha = linha.strip()
            if not linha or linha.startswith("#"):
                continue
            campos = linha.split()
            fen = (
                " ".join(campos[:4]) + " 0 1"
                if len(campos) < 6 or not campos[4].isdigit()
                else " ".join(campos[:6])
            )
            fens.append(chess.Board(fen).fen())
    if seed is not None:
        rng.shuffle(fens)
    return fens


def _now() -> str:
    return datetime.now(UTC).strftime("%Y-%m-%dT%H:%M:%SZ")


def _git_commit() -> str:
    try:
        out = subprocess.run(
            ["git", "rev-parse", "--short", "HEAD"],
            capture_output=True,
            text=True,
            timeout=5,
            check=False,
        )
        return out.stdout.strip() or "desconhecido"
    except (OSError, subprocess.SubprocessError):
        return "desconhecido"


class _Events:
    def __init__(self, run_dir: Path, run_id: str):
        run_dir.mkdir(parents=True, exist_ok=True)
        self.fh = (run_dir / "events.jsonl").open("w", encoding="utf-8", newline="\n")
        self.run_id = run_id
        self.seq = 0

    def emit(self, type_: str, **campos) -> None:
        ev = {"v": 1, "type": type_, "run": self.run_id, "seq": self.seq, "ts": _now(), **campos}
        self.fh.write(json.dumps(ev, ensure_ascii=False) + "\n")
        self.fh.flush()
        self.seq += 1

    def close(self) -> None:
        self.fh.close()


def _score_info(info: chess.engine.InfoDict) -> dict:
    out: dict = {}
    sc = info.get("score")
    if sc is not None:
        rel = sc.relative  # do ponto de vista de quem joga
        if rel.is_mate():
            out["mate"] = rel.mate()
        else:
            out["cp"] = rel.score()
    if "depth" in info:
        out["depth"] = info["depth"]
    if "nodes" in info:
        out["nodes"] = info["nodes"]
    if info.get("pv"):
        out["pv"] = [m.uci() for m in info["pv"]]
    return out


def _play_game(
    ev: _Events,
    game_id: str,
    fen: str,
    white: tuple[EngineSpec, chess.engine.SimpleEngine],
    black: tuple[EngineSpec, chess.engine.SimpleEngine],
    max_plies: int,
    acc: dict[str, int] | None = None,
) -> tuple[str, str, int]:
    """Joga uma partida. Retorna (resultado, motivo, plies)."""
    board = chess.Board(fen)
    ev.emit(
        "game_start",
        game=game_id,
        white=white[0].name,
        black=black[0].name,
        start_fen=fen,
        tc=white[0].tc()
        if white[0].tc() == black[0].tc()
        else {"white": white[0].tc(), "black": black[0].tc()},
    )
    plies = 0
    result, reason = "1/2-1/2", "max_plies"
    while True:
        if board.is_checkmate():
            result, reason = ("0-1" if board.turn == chess.WHITE else "1-0"), "mate"
            break
        if board.is_stalemate():
            reason = "stalemate"
            break
        if board.is_insufficient_material():
            reason = "material"
            break
        if board.can_claim_threefold_repetition() or board.is_repetition(3):
            reason = "repetition"
            break
        if board.can_claim_fifty_moves():
            reason = "fifty"
            break
        if plies >= max_plies:
            break
        spec, eng = white if board.turn == chess.WHITE else black
        t0 = time.perf_counter()
        try:
            r = eng.play(board, spec.limit(), info=chess.engine.INFO_ALL, game=game_id)
        except (chess.engine.EngineError, chess.engine.EngineTerminatedError):
            result = "0-1" if board.turn == chess.WHITE else "1-0"
            reason = "illegal"
            break
        ms = round((time.perf_counter() - t0) * 1000)
        if r.move is None or r.move not in board.legal_moves:
            result = "0-1" if board.turn == chess.WHITE else "1-0"
            reason = "illegal"
            break
        san = board.san(r.move)
        board.push(r.move)
        plies += 1
        info = _score_info(r.info)
        if acc is not None:
            acc["nodes"] += info.get("nodes", 0)
            acc["ms"] += ms
            acc["positions"] += 1
        ev.emit(
            "move",
            game=game_id,
            ply=plies,
            uci=r.move.uci(),
            san=san,
            fen_after=board.fen(),
            source="engine",
            time_ms=ms,
            **info,
        )
    ev.emit("game_end", game=game_id, result=result, reason=reason, plies=plies)
    return result, reason, plies


def run_match(
    a: EngineSpec,
    b: EngineSpec,
    openings: list[str],
    run_dir: str | Path,
    max_plies: int = 300,
    sprt: tuple[float, float] | None = None,
    alpha: float = 0.05,
    beta: float = 0.05,
    seed: int | None = None,
    purpose: str = "sprt",
) -> MatchOutcome:
    """Joga um par por abertura (A de brancas, depois A de pretas), em ordem.

    Com `sprt=(elo0, elo1)`, para assim que o LLR cruza um limite. O resultado é
    sempre do ponto de vista de A.
    """
    run_dir = Path(run_dir)
    run_id = run_dir.name
    ev = _Events(run_dir, run_id)
    ev.emit(
        "run_start",
        commit=_git_commit(),
        data_hash=None,
        seed=seed if seed is not None else 0,
        engine=f"{a.name} vs {b.name}",
        purpose=purpose,
        config={
            "a": {"name": a.name, "path": a.path, "tc": a.tc()},
            "b": {"name": b.name, "path": b.path, "tc": b.tc()},
            "openings": len(openings),
            "max_plies": max_plies,
            "sprt": list(sprt) if sprt else None,
            "alpha": alpha,
            "beta": beta,
        },
    )
    counts = [0] * 5
    wins = draws = losses = 0
    decision = "continue"
    llr = 0.0
    lower, upper = sprt_bounds(alpha, beta)
    games: list[dict] = []
    acc = {"nodes": 0, "ms": 0, "positions": 0}
    eng_a = chess.engine.SimpleEngine.popen_uci([str(Path(a.path).resolve()), *a.args])
    eng_b = chess.engine.SimpleEngine.popen_uci([str(Path(b.path).resolve()), *b.args])
    try:
        for i, fen in enumerate(openings):
            pontos: list[float] = []
            for jogo, a_branco in enumerate((True, False)):
                gid = f"p{i + 1}g{jogo + 1}"
                white, black = ((a, eng_a), (b, eng_b)) if a_branco else ((b, eng_b), (a, eng_a))
                res, reason, plies = _play_game(ev, gid, fen, white, black, max_plies, acc)
                s_white = {"1-0": 1.0, "0-1": 0.0}.get(res, 0.5)
                s_a = s_white if a_branco else 1.0 - s_white
                pontos.append(s_a)
                wins += s_a == 1.0
                losses += s_a == 0.0
                draws += s_a == 0.5
                games.append(
                    {
                        "game": gid,
                        "white": white[0].name,
                        "result": res,
                        "reason": reason,
                        "plies": plies,
                    }
                )
                ev.emit(
                    "counters",
                    nps=acc["nodes"] * 1000 // max(acc["ms"], 1),
                    positions=acc["positions"],
                    games=len(games),
                    wins=wins,
                    draws=draws,
                    losses=losses,
                )
            counts[pair_result_from_scores(*pontos)] += 1
            penta = PentaResult(*counts)
            if sprt:
                llr = sprt_llr_penta(penta, *sprt)
                decision = sprt_decision_penta(penta, *sprt, alpha, beta)
                ev.emit(
                    "sprt_update",
                    test=run_id,
                    candidate=a.name,
                    champion=b.name,
                    games=penta.games,
                    wins=wins,
                    draws=draws,
                    losses=losses,
                    penta=list(penta.counts),
                    llr=llr,
                    lower=lower,
                    upper=upper,
                    elo0=sprt[0],
                    elo1=sprt[1],
                    alpha=alpha,
                    beta=beta,
                )
                if decision != "continue":
                    break
            else:
                ev.emit(
                    "sprt_update",
                    test=run_id,
                    candidate=a.name,
                    champion=b.name,
                    games=penta.games,
                    wins=wins,
                    draws=draws,
                    losses=losses,
                    penta=list(penta.counts),
                )
    finally:
        for e in (eng_a, eng_b):
            try:
                e.quit()
            except (chess.engine.EngineError, chess.engine.EngineTerminatedError):
                e.close()
    penta = PentaResult(*counts)
    if penta.pairs:
        elo, low, high = elo_with_ci_penta(penta)
        ev.emit(
            "sprt_result",
            test=run_id,
            decision=decision if decision != "continue" else "inconclusive",
            games=penta.games,
            elo=elo,
            elo_ci=[low, high],
            llr=llr,
            **({"warning": aviso} if (aviso := degenerate_warning(penta)) else {}),
        )
    ev.close()
    return MatchOutcome(
        penta, wins, draws, losses, decision, llr, run_dir, games, degenerate_warning(penta)
    )
