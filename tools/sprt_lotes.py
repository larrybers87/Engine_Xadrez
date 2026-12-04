"""SPRT por tempo em lotes de pares somados, com registro incremental e retomada.

Por que existe: o `experimento.py testar` não retoma um SPRT e roda tudo de uma vez. Aqui cada lote
(padrão 200 pares) usa `start=N` no livro de aberturas (sem repetir aberturas), roda o fastchess
SEM `-sprt` interno, lê a pentanomial do PGN, soma à acumulada e avalia a regra de parada ao fim do
lote. Cada lote é gravado em `--log` (JSONL) assim que termina: se for interrompido, rodar de novo
com o mesmo `--nome` continua do primeiro lote que falta. A trava de carga vale antes de cada lote;
se abortar, o script PARA (código 3) e não tenta de novo nem contorna.

Uso (exemplo):
    python tools/sprt_lotes.py --nome ordenacao --campeao tools/bin/campeoes/nullmove.exe \
        --candidato <exe> --elo0 0 --elo1 5 --tc 8+0.08 --lote 200 --max-pares 1200
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from datetime import UTC, datetime
from pathlib import Path

from engine_xadrez.validation import experimento as ex
from engine_xadrez.validation.stats import (
    PentaResult,
    elo_with_ci_penta,
    sprt_bounds,
    sprt_llr_penta,
)

_TAG = re.compile(r'^\[(\w+) "(.*)"\]$')


def penta_do_pgn(texto: str, candidato: str = "cand") -> tuple[int, int, int, int, int]:
    """Pentanomial do candidato a partir do PGN: pares pelo campo Round, pontos por jogo."""
    pontos: dict[str, float] = {}
    n_jogos: dict[str, int] = {}
    tags: dict[str, str] = {}

    def fecha() -> None:
        if not tags:
            return
        r, res = tags.get("Round", "?"), tags.get("Result", "*")
        if res == "1/2-1/2":
            p = 0.5
        elif res in ("1-0", "0-1"):
            venceu_branco = res == "1-0"
            p = 1.0 if (tags.get("White") == candidato) == venceu_branco else 0.0
        else:
            return  # jogo sem resultado: o par fica incompleto
        pontos[r] = pontos.get(r, 0.0) + p
        n_jogos[r] = n_jogos.get(r, 0) + 1

    for linha in texto.splitlines():
        m = _TAG.match(linha.strip())
        if m:
            if m.group(1) == "Event":
                fecha()
                tags = {}
            tags[m.group(1)] = m.group(2)
    fecha()
    contagem = [0] * 5
    for r, p in pontos.items():
        if n_jogos[r] == 2:
            contagem[round(p * 2)] += 1
    return tuple(contagem)  # type: ignore[return-value]


def ler_lotes(log: Path) -> list[dict]:
    if not log.exists():
        return []
    return [json.loads(x) for x in log.read_text(encoding="utf-8").splitlines() if x.strip()]


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    ap.add_argument("--nome", required=True)
    ap.add_argument("--campeao", required=True, type=Path, help=".exe do campeão")
    ap.add_argument("--candidato", required=True, type=Path, help=".exe do candidato")
    ap.add_argument("--tc", default="8+0.08")
    ap.add_argument("--elo0", type=float, default=0.0)
    ap.add_argument("--elo1", type=float, default=5.0)
    ap.add_argument("--alpha", type=float, default=0.05)
    ap.add_argument("--beta", type=float, default=0.05)
    ap.add_argument("--lote", type=int, default=200)
    ap.add_argument("--max-pares", type=int, default=1200)
    ap.add_argument("--plies", type=int, default=16)
    ap.add_argument("--concurrency", type=int, default=5)
    ap.add_argument(
        "--log", type=Path, required=True, help="JSONL de progresso (um lote por linha)"
    )
    a = ap.parse_args()

    maq = ex.maquina()
    if a.concurrency > ex.concurrency_maxima(maq["nucleos_fisicos"]):
        raise SystemExit("concurrency acima do teto (núcleos físicos - 1)")
    pasta = ex.ASCII_DIR / "exp" / a.nome
    fc = ex.ascii_copy(ex.FASTCHESS, pasta)
    c1 = ex.ascii_copy(a.candidato, pasta, "cand.exe")
    c2 = ex.ascii_copy(a.campeao, pasta, "camp.exe")
    bk = ex.ascii_copy(ex.LIVRO, pasta)
    lower, upper = sprt_bounds(a.alpha, a.beta)

    feitos = ler_lotes(a.log)
    soma = [0] * 5
    for lote in feitos:
        soma = [x + y for x, y in zip(soma, lote["penta_lote"], strict=True)]
    pares = sum(soma)
    print(f"retomando: {len(feitos)} lotes feitos, {pares} pares", flush=True)

    while pares < a.max_pares:
        if pares and (d := _decisao(PentaResult(*soma), a, lower, upper)):
            print(f"decisão: {d}", flush=True)
            return 0
        cpu = ex.carga_cpu()
        if cpu > ex.LIMITE_CARGA_PCT:
            # mesma mensagem da trava (com os 5 maiores consumidores); não repete nem contorna
            try:
                ex.verificar_carga()
            except SystemExit as e:
                print(f"ABORTADO PELA TRAVA DE CARGA no lote {len(feitos) + 1}: {e}", flush=True)
            return 3
        inicio = pares + 1
        n = min(a.lote, a.max_pares - pares)
        pgn = pasta / f"partidas_{inicio}.pgn"
        pgn.unlink(missing_ok=True)
        cmd = ex.comando_fastchess(
            fc, c1, c2, modo="tempo", tc=a.tc, nos=None, livro=bk, plies=a.plies, pares=n,
            concurrency=a.concurrency, sprt=None, pgn=pgn,
        )  # fmt: skip
        i = next(k for k, x in enumerate(cmd) if x.startswith("plies="))
        cmd.insert(i + 1, f"start={inicio}")
        print(
            f"lote {len(feitos) + 1}: aberturas {inicio}..{inicio + n - 1}, CPU {cpu:.1f}%",
            flush=True,
        )
        _, dur, _ = ex.rodar_fastchess(cmd, None)
        penta = penta_do_pgn(pgn.read_text(encoding="utf-8", errors="replace"))
        if sum(penta) != n:
            print(f"INCONSISTENTE: lote com {sum(penta)} pares, esperado {n}", flush=True)
            return 4
        soma = [x + y for x, y in zip(soma, penta, strict=True)]
        pares += n
        p = PentaResult(*soma)
        elo, lo, hi = elo_with_ci_penta(p)
        reg = {
            "quando": datetime.now(UTC).isoformat(timespec="seconds"),
            "lote": len(feitos) + 1, "start": inicio, "pares_lote": n,
            "penta_lote": list(penta), "penta_acum": soma, "pares_acum": pares,
            "llr": sprt_llr_penta(p, a.elo0, a.elo1), "elo": elo, "ic95": [lo, hi],
            "cpu_antes_pct": round(cpu, 1), "duracao_s": round(dur), "pgn": str(pgn),
        }  # fmt: skip
        feitos.append(reg)
        with a.log.open("a", encoding="utf-8") as f:
            f.write(json.dumps(reg, ensure_ascii=False) + "\n")
        print(
            f"  penta lote {penta}  acum {soma}  LLR {reg['llr']:.3f} [{lower:.3f}, {upper:.3f}]  "
            f"Elo {elo:+.1f} [{lo:+.1f}, {hi:+.1f}]  {dur / 60:.1f} min",
            flush=True,
        )
    d = _decisao(PentaResult(*soma), a, lower, upper)
    print(f"decisão: {d or 'INCONCLUSIVO no limite de pares'}", flush=True)
    return 0 if d else 5


def _decisao(p: PentaResult, a, lower: float, upper: float) -> str | None:
    llr = sprt_llr_penta(p, a.elo0, a.elo1)
    return "H1" if llr > upper else "H0" if llr < lower else None


if __name__ == "__main__":
    sys.exit(main())
