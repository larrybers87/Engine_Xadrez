"""Experimento: candidato (branch) contra campeão (tag, branch ou .exe), com SPRT e relatório.

Exemplos:
    # teste por TEMPO (mudanças que alteram a velocidade), limites [0, 10]
    python tools/experimento.py testar --nome tt --campeao fase2 --candidato exp/tt \
        --modo tempo --tc 8+0.08 --elo0 0 --elo1 10 --motivo "tabela de transposição"

    # só para conferir a lógica (determinístico), não mede força
    python tools/experimento.py testar --nome tt-logica --campeao fase2 --candidato exp/tt --modo nos --nos 20000

    # depois de aceito: merge squash na main + reconstrói o campeão (sem push)
    python tools/experimento.py promover --nome tt --branch exp/tt --mensagem "feat(search): tabela de transposição"

    # mede o campeão contra a referência fixa (Stockfish 19 UCI_Elo 1800) e anexa ao historico_elo.jsonl
    python tools/experimento.py referencia --exe tools/bin/campeoes/tt.exe --versao "v1 + TT"

O relatório vai para docs/medicoes/<data>_<nome>.md (aceitação OU rejeição). Os limites do SPRT são
estimativas do Larry, não medições. Veja src/engine_xadrez/validation/experimento.py.
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

from engine_xadrez.validation import experimento as ex


def main() -> int:
    p = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    sub = p.add_subparsers(dest="cmd", required=True)

    t = sub.add_parser("testar", help="candidato contra campeão, SPRT e relatório")
    t.add_argument("--nome", required=True)
    t.add_argument("--campeao", required=True, help="tag, branch ou caminho de um .exe")
    t.add_argument("--candidato", required=True, help="branch (ou tag/.exe)")
    t.add_argument("--modo", choices=["tempo", "nos"], default="tempo")
    t.add_argument("--tc", default="8+0.08")
    t.add_argument("--nos", type=int, default=20000)
    t.add_argument("--elo0", type=float, default=0.0)
    t.add_argument("--elo1", type=float, default=10.0)
    t.add_argument("--alpha", type=float, default=0.05)
    t.add_argument("--beta", type=float, default=0.05)
    t.add_argument("--max-pares", type=int, default=500)
    t.add_argument("--plies", type=int, default=16)
    t.add_argument("--concurrency", type=int)
    t.add_argument("--limite-min", type=float, default=180)
    t.add_argument("--motivo", default="")
    t.add_argument(
        "--forcar", action="store_true", help="ignora o teto de concorrência e a checagem de carga"
    )

    r = sub.add_parser(
        "referencia", help="mede contra Stockfish 19 UCI_Elo fixo e anexa ao historico_elo.jsonl"
    )
    r.add_argument("--exe", required=True)
    r.add_argument("--versao", required=True)
    r.add_argument("--commit", default=None)
    r.add_argument("--elo-ref", type=int, default=1800)
    r.add_argument("--pares", type=int, default=50)
    r.add_argument("--tc", default="10+0.1")
    r.add_argument("--kind", choices=["reference", "ladder"], default="reference")
    r.add_argument("--nota", default="")
    r.add_argument("--sem-anexar", action="store_true")
    r.add_argument("--forcar", action="store_true", help="ignora a trava de carga de CPU")

    m = sub.add_parser(
        "promover", help="merge squash da branch na main e reconstrói o campeão (sem push)"
    )
    m.add_argument("--nome", required=True)
    m.add_argument("--branch", required=True)
    m.add_argument("--mensagem", required=True)

    a = p.parse_args()
    if a.cmd == "testar":
        res, arq = ex.testar(
            nome=a.nome,
            campeao=a.campeao,
            candidato=a.candidato,
            modo=a.modo,
            tc=a.tc,
            nos=a.nos,
            elo0=a.elo0,
            elo1=a.elo1,
            alpha=a.alpha,
            beta=a.beta,
            max_pares=a.max_pares,
            plies=a.plies,
            concurrency=a.concurrency,
            limite_min=a.limite_min,
            motivo=a.motivo,
            forcar=a.forcar,
        )
        print(f"{res.decisao}: V/E/D {res.wins}/{res.draws}/{res.losses}; relatório {arq}")
        return 0
    if a.cmd == "referencia":
        exe = Path(a.exe).resolve()
        commit = a.commit or ex.commit_de(ex.RAIZ, "HEAD")
        linha = ex.medir_referencia(
            exe=exe,
            commit=commit,
            versao=a.versao,
            elo_ref=a.elo_ref,
            pares=a.pares,
            tc=a.tc,
            nota=a.nota,
            kind=a.kind,
            anexar=not a.sem_anexar,
            forcar=a.forcar,
        )
        print(linha)
        return 0
    commit = ex.promover(ex.RAIZ, a.branch, a.mensagem, a.nome)
    print(
        f"promovido em {commit}; campeão reconstruído em {ex.CAMPEOES / (a.nome + '.exe')}. Falta rodar tools/pre_push.sh e dar push."
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
