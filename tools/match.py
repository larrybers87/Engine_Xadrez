"""Match entre dois binários UCI, com pares de jogos de cores trocadas e SPRT.

Exemplos:
    # a mesma engine contra ela mesma, 20 pares, 2000 nós por lance
    python tools/match.py --a target/release/xadrez.exe --nodes-a 2000 \
        --b target/release/xadrez.exe --nodes-b 2000 --pairs 20

    # com livro de aberturas e SPRT [0, 5]
    python tools/match.py --a novo.exe --b antigo.exe --nodes-a 20000 --nodes-b 20000 \
        --openings tools/bin/8moves_v3.pgn --plies 16 --sprt 0 5

Saída: W/D/L, pentanomial, Elo com IC95 e estado do SPRT, do ponto de vista de A.
Eventos em runs/<id>/events.jsonl (docs/08_EVENTOS.md).
"""

from __future__ import annotations

import argparse
import sys
from datetime import UTC, datetime
from pathlib import Path

from engine_xadrez.validation.match import EngineSpec, load_openings, run_match
from engine_xadrez.validation.stats import elo_with_ci_penta, sprt_bounds


def main() -> int:
    p = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    p.add_argument("--a", required=True, help="binário UCI do candidato (A)")
    p.add_argument("--b", required=True, help="binário UCI do adversário (B)")
    p.add_argument("--name-a", default="A")
    p.add_argument("--name-b", default="B")
    p.add_argument("--nodes-a", type=int)
    p.add_argument("--nodes-b", type=int)
    p.add_argument("--movetime-a", type=int, help="ms por lance (use nós em testes automáticos)")
    p.add_argument("--movetime-b", type=int)
    p.add_argument(
        "--openings",
        help=".pgn, .epd ou .txt (uma FEN por linha); sem ele, usa aberturas aleatórias",
    )
    p.add_argument("--plies", type=int, help="lances da abertura a aproveitar do PGN")
    p.add_argument("--pairs", type=int, default=50, help="máximo de pares (2 jogos cada)")
    p.add_argument("--random-plies", type=int, default=4)
    p.add_argument("--seed", type=int, default=1)
    p.add_argument(
        "--no-shuffle", action="store_true", help="aberturas do arquivo em ordem (sem embaralhar)"
    )
    p.add_argument("--max-plies", type=int, default=300)
    p.add_argument("--sprt", nargs=2, type=float, metavar=("ELO0", "ELO1"))
    p.add_argument("--alpha", type=float, default=0.05)
    p.add_argument("--beta", type=float, default=0.05)
    p.add_argument("--run-id")
    p.add_argument("--runs-dir", default="runs")
    args = p.parse_args()

    a = EngineSpec(args.name_a, args.a, args.nodes_a, args.movetime_a)
    b = EngineSpec(args.name_b, args.b, args.nodes_b, args.movetime_b)
    openings = load_openings(
        args.openings,
        plies=args.plies,
        seed=None if (args.no_shuffle and args.openings) else args.seed,
        random_plies=args.random_plies,
        count=args.pairs,
    )[: args.pairs]
    run_id = args.run_id or datetime.now(UTC).strftime("%Y%m%d-%H%M%S-match")
    r = run_match(
        a,
        b,
        openings,
        Path(args.runs_dir) / run_id,
        args.max_plies,
        sprt=tuple(args.sprt) if args.sprt else None,
        alpha=args.alpha,
        beta=args.beta,
        seed=args.seed,
    )
    elo, low, high = elo_with_ci_penta(r.penta)
    lo, up = sprt_bounds(args.alpha, args.beta)
    print(f"{a.name} vs {b.name}: {r.penta.games} jogos ({r.penta.pairs} pares)")
    print(
        f"W/D/L = {r.wins}/{r.draws}/{r.losses}   pentanomial [LL LD DD+WL WD WW] = {list(r.penta.counts)}"
    )
    print(f"Elo = {elo:+.1f}  IC95 [{low:+.1f}, {high:+.1f}]  score = {r.penta.score:.4f}")
    if args.sprt:
        print(
            f"SPRT [{args.sprt[0]:g}, {args.sprt[1]:g}]: LLR = {r.llr:.3f} (limites {lo:.3f}, {up:.3f}) -> {r.decision}"
        )
    if r.warning:
        print(f"AVISO: {r.warning}")
    print(f"eventos: {r.run_dir / 'events.jsonl'}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
