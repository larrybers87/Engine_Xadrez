"""Infraestrutura de experimentos: uma mudança na engine vira um teste com braço de controle.

Fluxo (docs/04_DECISOES.md, Fase 4; ROADMAP):
  1. o **campeão** (tag, branch ou binário) e o **candidato** (branch) são compilados em
     `git worktree` temporários, sem tocar na árvore de trabalho de quem chamou;
  2. um match em pares com cores trocadas, aberturas do 8moves_v3, SPRT pentanomial;
  3. um relatório em `docs/medicoes/<data>_<nome>.md` com comando, máquina, commits, resultado e
     decisão. **Rejeição é registrada do mesmo jeito que aceitação.**

O match roda no fastchess (concorrência e relógio estrito). O fastchess exige caminhos ASCII, e a
pasta do projeto tem acento; por isso binários e livro são copiados para uma pasta ASCII.
Cada bloco de resultado que o fastchess imprime vira um evento `sprt_update` em
`runs/<id>/events.jsonl`, e o Observatório mostra o SPRT andando.

Método (decisão do Larry): mudanças que alteram a velocidade (TT, poda, ordenação) são testadas
por **TEMPO**; nós fixos só verificam que a lógica não regrediu. Os limites do SPRT (elo0, elo1)
são ESTIMATIVAS do Larry, não medições.
"""

from __future__ import annotations

import hashlib
import json
import os
import platform
import re
import shutil
import subprocess
import tempfile
import threading
import time
from dataclasses import asdict, dataclass
from datetime import UTC, datetime
from pathlib import Path

import psutil

from engine_xadrez.validation.match import _Events, _git_commit
from engine_xadrez.validation.stats import (
    PentaResult,
    elo_with_ci_penta,
    sprt_bounds,
    sprt_decision_penta,
    sprt_llr_penta,
)

EXE = "xadrez.exe" if os.name == "nt" else "xadrez"
RAIZ = Path(__file__).resolve().parents[3]
CAMPEOES = RAIZ / "tools" / "bin" / "campeoes"
FASTCHESS = RAIZ / "tools" / "bin" / "fastchess" / "fastchess-windows-x86-64" / "fastchess.exe"
LIVRO = RAIZ / "tools" / "bin" / "books" / "8moves_v3.pgn"
STOCKFISH = (
    RAIZ / "tools" / "bin" / "stockfish" / "stockfish" / "stockfish-windows-x86-64-universal.exe"
)
ASCII_DIR = Path(os.environ.get("SystemDrive", "C:") + "/xadrez_bin")
HISTORICO = RAIZ / "docs" / "medicoes" / "historico_elo.jsonl"
REFERENCIA = "Stockfish 19 UCI_Elo 1800"


# --- Parsing da saída do fastchess ----------------------------------------------------------


@dataclass(frozen=True)
class Bloco:
    games: int
    wins: int
    draws: int
    losses: int
    penta: tuple[int, int, int, int, int]
    llr_fastchess: float
    limites: tuple[float, float]


_RE_GAMES = re.compile(r"Games:\s*(\d+),\s*Wins:\s*(\d+),\s*Losses:\s*(\d+),\s*Draws:\s*(\d+)")
_RE_PENTA = re.compile(r"Ptnml\(0-2\):\s*\[\s*(\d+),\s*(\d+),\s*(\d+),\s*(\d+),\s*(\d+)\s*\]")
_RE_LLR = re.compile(r"LLR:\s*(-?[\d.]+).*?\(\s*(-?[\d.]+),\s*(-?[\d.]+)\s*\)")
_RE_DEC = re.compile(r"SPRT\s*\(.*?\)\s*completed\s*-\s*(H[01])\s+was accepted")


class _Acumulador:
    """Monta blocos linha a linha (Games -> Ptnml -> LLR), para uso em fluxo."""

    def __init__(self) -> None:
        self._games: tuple[int, int, int, int] | None = None
        self._penta: tuple[int, int, int, int, int] | None = None

    def linha(self, texto: str) -> Bloco | None:
        if m := _RE_GAMES.search(texto):
            g, w, l, d = (int(x) for x in m.groups())
            self._games, self._penta = (g, w, d, l), None
        elif m := _RE_PENTA.search(texto):
            self._penta = tuple(int(x) for x in m.groups())  # type: ignore[assignment]
        elif (m := _RE_LLR.search(texto)) and self._games and self._penta:
            g, w, d, l = self._games
            b = Bloco(
                g, w, d, l, self._penta, float(m.group(1)), (float(m.group(2)), float(m.group(3)))
            )
            self._games = self._penta = None
            return b
        return None


def parse_blocos(texto: str) -> list[Bloco]:
    acc, out = _Acumulador(), []
    for linha in texto.splitlines():
        if b := acc.linha(linha):
            out.append(b)
    return out


def parse_decisao_fastchess(texto: str) -> str | None:
    m = _RE_DEC.search(texto)
    return m.group(1) if m else None


def decidir(
    decisao_fastchess: str | None,
    penta: PentaResult,
    elo0: float,
    elo1: float,
    alpha: float,
    beta: float,
) -> tuple[str, str | None]:
    """Decisão final e um aviso opcional. O fastchess é quem para o match (regra de parada).

    O nosso LLR (máxima verossimilhança, igual ao do fastchess; `validation/stats.py`) é calculado como segunda opinião: se
    discordar, o aviso registra a margem estreita (as duas contas são a mesma máxima verossimilhança).
    """
    ours = sprt_decision_penta(penta, elo0, elo1, alpha, beta)
    llr = sprt_llr_penta(penta, elo0, elo1)
    if decisao_fastchess in ("H0", "H1"):
        if ours != decisao_fastchess:
            return decisao_fastchess, (
                f"divergência: o fastchess aceitou {decisao_fastchess}, mas o nosso LLR "
                f"({llr:.2f}) ainda está dentro dos limites; margem estreita"
            )
        return decisao_fastchess, None
    if ours in ("H0", "H1"):
        return ours, "o fastchess não declarou decisão; decidido pelo nosso LLR"
    return "inconclusivo", None


def concurrency_maxima(nucleos_fisicos: int) -> int:
    """Teste por tempo: no máximo núcleos físicos menos 1 (sobra um para o resto do sistema)."""
    return max(1, nucleos_fisicos - 1)


# --- Ambiente -------------------------------------------------------------------------------


def _powershell(cmd: str) -> str:
    try:
        r = subprocess.run(
            ["powershell", "-NoProfile", "-Command", cmd],
            capture_output=True,
            text=True,
            timeout=30,
            check=False,
        )
        return r.stdout.strip()
    except (OSError, subprocess.SubprocessError):
        return ""


def maquina() -> dict:
    cpu = (
        _powershell("(Get-CimInstance Win32_Processor | Select-Object -First 1).Name")
        or platform.processor()
    )
    fis = _powershell("(Get-CimInstance Win32_Processor | Measure-Object NumberOfCores -Sum).Sum")
    nucleos = int(fis) if fis.isdigit() else max(1, (os.cpu_count() or 2) // 2)
    return {
        "cpu": cpu,
        "nucleos_fisicos": nucleos,
        "logicos": os.cpu_count(),
        "so": f"{platform.system()} {platform.release()} ({platform.version()})",
    }


# Acima disto, o teste por tempo não roda (a máquina precisa estar quieta).
LIMITE_CARGA_PCT = 20.0


def carga_cpu(amostras: int = 5, janela_s: float = 1.0) -> float:
    """Uso médio da CPU (%) em `amostras` janelas de `janela_s` segundo cada.

    Usa `psutil.cpu_percent`, que mede o tempo ocupado de todos os núcleos lógicos na janela
    (contador do sistema operacional). Substitui o `LoadPercentage` do WMI, que é uma amostra
    instantânea e oscilava entre 13% e 31% com a máquina quieta, em torno do limiar de 20%.
    """
    vals = [psutil.cpu_percent(interval=janela_s) for _ in range(amostras)]
    return sum(vals) / len(vals)


def top_processos_cpu(n: int = 5, janela_s: float = 1.0) -> list[tuple[str, int, float]]:
    """Os `n` processos que mais usam CPU numa janela de `janela_s` segundo: (nome, PID, %).

    O % é da CPU total (todos os núcleos lógicos), a mesma escala da trava. Serve só para
    explicar um aborto: roda depois da decisão e não entra no valor que a trava mede.
    Processos que somem ou negam acesso durante a janela são ignorados.
    """
    procs = []
    for p in psutil.process_iter(["pid", "name"]):
        if p.pid == 0:  # "System Idle Process" é o tempo ocioso, não um consumidor
            continue
        try:
            p.cpu_percent(None)  # a 1ª chamada só arma o contador
            procs.append(p)
        except psutil.Error:
            continue
    time.sleep(janela_s)
    nucleos = psutil.cpu_count(logical=True) or 1
    linhas = []
    for p in procs:
        try:
            linhas.append((p.info["name"] or "?", p.pid, p.cpu_percent(None) / nucleos))
        except psutil.Error:
            continue
    linhas.sort(key=lambda x: x[2], reverse=True)
    return linhas[:n]


def verificar_carga(forcar: bool = False) -> float:
    """Mede a carga e aborta (`SystemExit`) se passar de `LIMITE_CARGA_PCT`, salvo `forcar`.

    Devolve a carga medida, para quem quiser registrá-la. Critério único do `testar` e do
    `referencia`: as duas medições são por tempo e a carga afeta os dois lados.
    """
    carga = carga_cpu()
    if carga > LIMITE_CARGA_PCT and not forcar:
        try:
            top = top_processos_cpu()
            detalhe = "; ".join(f"{nome} (PID {pid}) {pct:.1f}%" for nome, pid, pct in top)
        except (psutil.Error, OSError) as erro:  # diagnóstico nunca pode esconder o aborto
            detalhe = f"indisponível ({erro})"
        raise SystemExit(
            f"CPU com {carga:.1f}% de uso (limite {LIMITE_CARGA_PCT:.0f}%): feche o que estiver "
            "pesado (medição por tempo exige máquina quieta) ou use --forcar\n"
            f"5 processos que mais usam CPU agora (% da CPU total): {detalhe}"
        )
    return carga


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    h.update(path.read_bytes())
    return h.hexdigest()


def ascii_copy(origem: Path, destino_dir: Path, nome: str | None = None) -> Path:
    """Copia para uma pasta ASCII (o fastchess falha com acento no caminho)."""
    destino_dir.mkdir(parents=True, exist_ok=True)
    dest = destino_dir / (nome or origem.name)
    if (
        not dest.exists()
        or dest.stat().st_size != origem.stat().st_size
        or sha256(dest) != sha256(origem)
    ):
        shutil.copy2(origem, dest)
    return dest


# --- Build em árvore separada ---------------------------------------------------------------


def _git(raiz: Path, *args: str) -> str:
    return subprocess.run(
        ["git", *args], cwd=raiz, capture_output=True, text=True, check=True
    ).stdout.strip()


def commit_de(raiz: Path, ref: str) -> str:
    return _git(raiz, "rev-parse", "--short", "--verify", f"{ref}^{{commit}}")


def build_ref(raiz: Path, ref: str, destino: Path, target_dir: Path) -> Path:
    """Compila `ref` (tag/branch/commit) num `git worktree` temporário e copia o binário.

    A árvore de trabalho do chamador não é tocada (nem arquivos, nem index, nem branch).
    """
    commit = _git(raiz, "rev-parse", "--verify", f"{ref}^{{commit}}")
    wt = Path(tempfile.mkdtemp(prefix="xadrez_wt_"))
    shutil.rmtree(wt)  # o git cria a pasta
    try:
        _git(raiz, "worktree", "add", "--detach", str(wt), commit)
        env = {**os.environ, "CARGO_TARGET_DIR": str(target_dir)}
        r = subprocess.run(
            ["cargo", "build", "--release", "-q"],
            cwd=wt,
            env=env,
            capture_output=True,
            text=True,
            check=False,
        )
        if r.returncode:
            raise RuntimeError(f"cargo build falhou para {ref}:\n{r.stderr[-2000:]}")
        destino.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(target_dir / "release" / EXE, destino)
    finally:
        subprocess.run(
            ["git", "worktree", "remove", "--force", str(wt)],
            cwd=raiz,
            capture_output=True,
            check=False,
        )
        subprocess.run(["git", "worktree", "prune"], cwd=raiz, capture_output=True, check=False)
    return destino


def resolver_binario(
    raiz: Path, ref: str, destino: Path, target_dir: Path, reconstruir: bool = False
) -> tuple[Path, str]:
    """Binário de `ref`: um .exe existente, ou o build de uma tag/branch. Retorna (exe, commit)."""
    p = Path(ref)
    if p.is_file():
        return p, "exe:" + sha256(p)[:8]
    commit = commit_de(raiz, ref)
    eh_tag = (
        subprocess.run(
            ["git", "rev-parse", "-q", "--verify", f"refs/tags/{ref}"],
            cwd=raiz,
            capture_output=True,
            check=False,
        ).returncode
        == 0
    )
    if destino.exists() and eh_tag and not reconstruir:  # tag é imutável: reaproveita o build
        return destino, commit
    return build_ref(raiz, ref, destino, target_dir), commit


# --- Execução do fastchess ------------------------------------------------------------------


def comando_fastchess(
    fc: Path,
    cand: Path,
    camp: Path,
    *,
    modo: str,
    tc: str | None,
    nos: int | None,
    livro: Path,
    plies: int,
    pares: int,
    concurrency: int,
    sprt: tuple[float, float, float, float] | None,
    pgn: Path | None,
    hash_mb: int | None = None,
    candidato_opcoes: tuple[str, ...] = (),
    campeao_opcoes: tuple[str, ...] = (),
) -> list[str]:
    def motor(exe: Path, nome: str, opcoes: tuple[str, ...]) -> list[str]:
        base = ["-engine", f"cmd={exe.as_posix()}", f"name={nome}"]
        if modo == "nos":
            base.append(f"nodes={nos}")
        if hash_mb:
            base.append(f"option.Hash={hash_mb}")
        return base + list(opcoes)

    each = ["-each", "proto=uci", "tc=inf" if modo == "nos" else f"tc={tc}"]
    cmd = [
        str(fc),
        *motor(cand, "cand", candidato_opcoes),
        *motor(camp, "camp", campeao_opcoes),
        *each,
    ]
    cmd += [
        "-openings",
        f"file={livro.as_posix()}",
        "format=pgn",
        "order=sequential",
        f"plies={plies}",
    ]
    cmd += ["-games", "2", "-rounds", str(pares), "-repeat", "-concurrency", str(concurrency)]
    if sprt:
        e0, e1, a, b = sprt
        cmd += ["-sprt", f"elo0={e0}", f"elo1={e1}", f"alpha={a}", f"beta={b}", "model=logistic"]
    cmd += ["-report", "penta=true", "-ratinginterval", "10"]
    if pgn:
        cmd += ["-pgnout", f"file={pgn.as_posix()}"]
    return cmd


def rodar_fastchess(
    cmd: list[str], limite_s: float | None, ao_bloco=None
) -> tuple[str, float, bool]:
    """Executa, repassa cada bloco de resultado a `ao_bloco` e devolve (texto, duração, estourou)."""
    t0 = time.monotonic()
    proc = subprocess.Popen(
        cmd,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
        encoding="utf-8",
        errors="replace",
        cwd=Path(cmd[0]).parent,  # o fastchess grava config.json no diretório de trabalho
    )
    estourou = False

    def vigia() -> None:
        nonlocal estourou
        estourou = True
        # só a árvore deste processo filho (nunca um kill geral por nome)
        subprocess.run(
            ["taskkill", "/T", "/F", "/PID", str(proc.pid)], capture_output=True, check=False
        )

    timer = threading.Timer(limite_s, vigia) if limite_s else None
    if timer:
        timer.start()
    linhas: list[str] = []
    acc = _Acumulador()
    try:
        assert proc.stdout is not None
        for linha in proc.stdout:
            linhas.append(linha)
            if (b := acc.linha(linha)) and ao_bloco:
                ao_bloco(b)
        proc.wait()
    finally:
        if timer:
            timer.cancel()
    return "".join(linhas), time.monotonic() - t0, estourou


# --- Resultado e relatório ------------------------------------------------------------------


@dataclass
class Resultado:
    nome: str
    data: str
    modo: str
    tc: str | None
    comando: str
    maquina: dict
    campeao: dict
    candidato: dict
    elo0: float
    elo1: float
    alpha: float
    beta: float
    wins: int
    draws: int
    losses: int
    penta: tuple[int, int, int, int, int]
    decisao: str
    decisao_fastchess: str | None
    aviso: str | None
    concurrency: int
    livro: str
    fastchess: str
    duracao_s: float
    motivo: str = ""
    nos: int | None = None
    estourou_limite: bool = False

    def to_dict(self) -> dict:
        d = asdict(self)
        d["penta"] = list(self.penta)
        return d


_BANNER = {
    "H1": "ACEITA (H1: ganho confirmado)",
    "H0": "REJEITADA (H0: sem ganho)",
    "inconclusivo": "INCONCLUSIVA (acabou antes de decidir)",
}


def escrever_relatorio(r: Resultado, pasta: Path) -> Path:
    penta = PentaResult(*r.penta)
    elo, lo, hi = elo_with_ci_penta(penta) if penta.pairs else (0.0, 0.0, 0.0)
    llr = sprt_llr_penta(penta, r.elo0, r.elo1) if penta.pairs else 0.0
    lower, upper = sprt_bounds(r.alpha, r.beta)
    if r.modo == "tempo":
        metodo = (
            f"Teste por **TEMPO** ({r.tc} por jogo, relógio com incremento, igual para os dois). Motivo: "
            "a mudança altera a velocidade da busca (nós por segundo), e um teste por nós fixos "
            "esconderia o custo ou o ganho em tempo. Concorrência "
            f"{r.concurrency} (no máximo núcleos físicos menos 1), sem outro processo pesado."
        )
    else:
        metodo = (
            f"Teste por **NÓS FIXOS** ({r.nos} nós por lance, determinístico). Serve só para verificar que a "
            "**lógica** não regrediu; **não mede força** de técnicas que mudam a velocidade."
        )
    texto = f"""# Experimento `{r.nome}`: {_BANNER.get(r.decisao, r.decisao)}

Data: {r.data}. Decisão: **{r.decisao}**{" (fastchess: " + str(r.decisao_fastchess) + ")" if r.decisao_fastchess else ""}.
{("**Aviso:** " + r.aviso) if r.aviso else ""}

## Resultado (candidato contra campeão)

| | |
|---|---|
| V / E / D | {r.wins} / {r.draws} / {r.losses} ({r.wins + r.draws + r.losses} jogos, {penta.pairs} pares) |
| Pentanomial [LL LD DD+WL WD WW] | {list(r.penta)} |
| Elo (diferença) | {elo:+.1f}, IC95 [{lo:+.1f}, {hi:+.1f}] |
| LLR (nosso, pentanomial) | {llr:.2f} (limites {lower:.3f} / {upper:.3f}) |
| Duração | {r.duracao_s / 60:.1f} min{" (interrompido pelo limite de tempo)" if r.estourou_limite else ""} |

Elo e IC pelo `validation/stats.py`; o nosso LLR usa a mesma conta (máxima verossimilhança) que o fastchess, então os dois devem coincidir; diferença maior que 0,05 merece investigação.

## Método

{metodo}

- Pares de jogos com cores trocadas, aberturas do {r.livro}, em ordem.
- SPRT: H0 = {r.elo0:g} Elo, H1 = {r.elo1:g} Elo, α = {r.alpha}, β = {r.beta}. **Os limites {r.elo0:g} e {r.elo1:g} são estimativas do Larry para uma engine ainda fraca (ganhos grandes esperados), não medições.**
{("- Motivo/descrição: " + r.motivo) if r.motivo else ""}

## Reprodução

- Campeão: `{r.campeao["ref"]}` commit `{r.campeao["commit"]}`, SHA256 `{r.campeao["sha256"]}`.
- Candidato: `{r.candidato["ref"]}` commit `{r.candidato["commit"]}`, SHA256 `{r.candidato["sha256"]}`.
- Máquina: {r.maquina.get("cpu")} ({r.maquina.get("nucleos_fisicos")} núcleos físicos, {r.maquina.get("logicos")} lógicos), {r.maquina.get("so")}.
- Ferramenta: {r.fastchess}.
- Comando:

```
{r.comando}
```
"""
    pasta.mkdir(parents=True, exist_ok=True)
    arq = pasta / f"{r.data}_{r.nome}.md"
    arq.write_text(texto, encoding="utf-8", newline="\n")
    return arq


# --- Histórico de Elo -----------------------------------------------------------------------


def linha_historico(
    *,
    commit: str,
    versao: str,
    reference: str,
    kind: str,
    tc: str,
    penta: tuple[int, int, int, int, int],
    data: str,
    nota: str = "",
    livro: str = "8moves_v3 (16 plies)",
) -> dict:
    """Uma linha de docs/medicoes/historico_elo.jsonl (formato em docs/08_EVENTOS.md)."""
    r = PentaResult(*penta)
    e, lo, hi = elo_with_ci_penta(r)
    return {
        "v": 1,
        "date": data,
        "commit": commit,
        "version": versao,
        "reference": reference,
        "kind": kind,
        "tc": tc,
        "opening_book": livro,
        "elo_diff": round(e, 1),
        "ci_low": round(lo, 1),
        "ci_high": round(hi, 1),
        "games": r.games,
        "penta": list(penta),
        "score": round(r.score, 4),
        "note": nota,
    }


def anexar_historico(linha: dict, arquivo: Path = HISTORICO) -> None:
    with arquivo.open("a", encoding="utf-8", newline="\n") as f:
        f.write(json.dumps(linha, ensure_ascii=False) + "\n")


# --- Orquestração ---------------------------------------------------------------------------


def _versao_fastchess(fc: Path) -> str:
    try:
        return subprocess.run(
            [str(fc), "--version"], capture_output=True, text=True, timeout=20, check=False
        ).stdout.strip()
    except (OSError, subprocess.SubprocessError):
        return "fastchess (versão desconhecida)"


def testar(
    *,
    nome: str,
    campeao: str,
    candidato: str,
    modo: str = "tempo",
    tc: str = "8+0.08",
    nos: int = 20000,
    elo0: float = 0.0,
    elo1: float = 10.0,
    alpha: float = 0.05,
    beta: float = 0.05,
    max_pares: int = 500,
    plies: int = 16,
    concurrency: int | None = None,
    limite_min: float | None = 180,
    motivo: str = "",
    forcar: bool = False,
    raiz: Path = RAIZ,
    saida_relatorio: Path | None = None,
    runs_dir: Path | None = None,
    log=print,
) -> tuple[Resultado, Path]:
    """Roda o teste candidato × campeão e escreve o relatório. Retorna (resultado, relatório)."""
    maq = maquina()
    cap = concurrency_maxima(maq["nucleos_fisicos"])
    conc = concurrency or cap
    if modo == "tempo":
        if conc > cap and not forcar:
            raise SystemExit(
                f"concurrency {conc} > {cap} (núcleos físicos {maq['nucleos_fisicos']} - 1); use --forcar para ignorar"
            )
        verificar_carga(forcar)
    for f, nome_f in ((FASTCHESS, "fastchess"), (LIVRO, "livro 8moves_v3")):
        if not f.is_file():
            raise SystemExit(f"{nome_f} não encontrado em {f} (ver tools/bin/HASHES.txt)")

    alvo = raiz / "tools" / "bin" / "trabalho" / "alvo"
    camp_exe, camp_commit = resolver_binario(
        raiz, campeao, CAMPEOES / f"{re.sub(r'[^A-Za-z0-9._-]', '_', campeao)}.exe", alvo
    )
    cand_exe, cand_commit = resolver_binario(
        raiz, candidato, CAMPEOES / "candidatos" / f"{nome}.exe", alvo, reconstruir=True
    )
    log(f"campeão {campeao} ({camp_commit}), candidato {candidato} ({cand_commit})")

    pasta = ASCII_DIR / "exp" / nome
    fc = ascii_copy(FASTCHESS, pasta)
    c1 = ascii_copy(cand_exe, pasta, "cand.exe")
    c2 = ascii_copy(camp_exe, pasta, "camp.exe")
    bk = ascii_copy(LIVRO, pasta)
    pgn = pasta / "partidas.pgn"
    pgn.unlink(missing_ok=True)
    cmd = comando_fastchess(
        fc,
        c1,
        c2,
        modo=modo,
        tc=tc,
        nos=nos,
        livro=bk,
        plies=plies,
        pares=max_pares,
        concurrency=conc,
        sprt=(elo0, elo1, alpha, beta),
        pgn=pgn,
    )

    data = datetime.now(UTC).strftime("%Y-%m-%d")
    run_id = f"{datetime.now(UTC).strftime('%Y%m%d-%H%M%S')}-exp-{nome}"
    ev = _Events((runs_dir or raiz / "runs") / run_id, run_id)
    ev.emit(
        "run_start",
        commit=_git_commit(),
        data_hash=None,
        seed=0,
        engine=f"{candidato} vs {campeao}",
        purpose="sprt",
        config={
            "nome": nome,
            "modo": modo,
            "tc": tc if modo == "tempo" else {"nodes": nos},
            "elo0": elo0,
            "elo1": elo1,
            "alpha": alpha,
            "beta": beta,
            "concurrency": conc,
            "max_pares": max_pares,
        },
    )
    lower, upper = sprt_bounds(alpha, beta)

    def ao_bloco(b: Bloco) -> None:
        p = PentaResult(*b.penta)
        llr = sprt_llr_penta(p, elo0, elo1) if p.pairs else 0.0
        ev.emit(
            "sprt_update",
            test=run_id,
            candidate=candidato,
            champion=campeao,
            games=b.games,
            wins=b.wins,
            draws=b.draws,
            losses=b.losses,
            penta=list(b.penta),
            llr=llr,
            lower=lower,
            upper=upper,
            elo0=elo0,
            elo1=elo1,
            alpha=alpha,
            beta=beta,
        )
        log(
            f"  {b.games} jogos  V/E/D {b.wins}/{b.draws}/{b.losses}  LLR nosso {llr:.2f} / fastchess {b.llr_fastchess:.2f}  [{lower:.2f}, {upper:.2f}]"
        )

    log("rodando: " + " ".join(cmd))
    texto, dur, estourou = rodar_fastchess(cmd, limite_min * 60 if limite_min else None, ao_bloco)
    blocos = parse_blocos(texto)
    if not blocos:
        ev.close()
        raise RuntimeError("o fastchess não produziu resultado:\n" + texto[-1500:])
    ultimo = blocos[-1]
    penta = PentaResult(*ultimo.penta)
    decisao, aviso = decidir(parse_decisao_fastchess(texto), penta, elo0, elo1, alpha, beta)
    if estourou and decisao == "inconclusivo":
        aviso = (aviso + "; " if aviso else "") + "parou pelo limite de tempo da execução"
    elo, lo, hi = elo_with_ci_penta(penta)
    ev.emit(
        "sprt_result",
        test=run_id,
        decision=decisao if decisao != "inconclusivo" else "inconclusive",
        games=ultimo.games,
        elo=elo,
        elo_ci=[lo, hi],
        llr=sprt_llr_penta(penta, elo0, elo1),
    )
    ev.close()

    res = Resultado(
        nome=nome,
        data=data,
        modo=modo,
        tc=tc if modo == "tempo" else None,
        comando=" ".join(cmd),
        maquina=maq,
        campeao={"ref": campeao, "commit": camp_commit, "sha256": sha256(camp_exe)},
        candidato={"ref": candidato, "commit": cand_commit, "sha256": sha256(cand_exe)},
        elo0=elo0,
        elo1=elo1,
        alpha=alpha,
        beta=beta,
        wins=ultimo.wins,
        draws=ultimo.draws,
        losses=ultimo.losses,
        penta=ultimo.penta,
        decisao=decisao,
        decisao_fastchess=parse_decisao_fastchess(texto),
        aviso=aviso,
        concurrency=conc,
        livro=f"8moves_v3 ({plies} plies)",
        fastchess=_versao_fastchess(FASTCHESS),
        duracao_s=dur,
        motivo=motivo,
        nos=nos if modo == "nos" else None,
        estourou_limite=estourou,
    )
    arq = escrever_relatorio(res, saida_relatorio or raiz / "docs" / "medicoes")
    (arq.with_suffix(".json")).write_text(
        json.dumps(res.to_dict(), ensure_ascii=False, indent=1), encoding="utf-8"
    )
    log(f"decisão: {decisao}; relatório: {arq}")
    return res, arq


def medir_referencia(
    *,
    exe: Path,
    commit: str,
    versao: str,
    elo_ref: int = 1800,
    pares: int = 50,
    tc: str = "10+0.1",
    concurrency: int | None = None,
    nota: str = "",
    kind: str = "reference",
    anexar: bool = True,
    forcar: bool = False,
    log=print,
) -> dict:
    """Mede a engine contra o Stockfish 19 limitado (régua relativa, não Elo absoluto).

    Aborta se a CPU estiver ocupada (mesma trava do `testar`; `forcar` ignora). A carga medida
    antes de começar vai na linha do histórico como `cpu_antes_pct`.
    """
    cpu_antes = verificar_carga(forcar)
    if not STOCKFISH.is_file():
        raise SystemExit(f"Stockfish não encontrado em {STOCKFISH}")
    maq = maquina()
    conc = concurrency or concurrency_maxima(maq["nucleos_fisicos"])
    pasta = ASCII_DIR / "ref"
    fc = ascii_copy(FASTCHESS, pasta)
    cand = ascii_copy(exe, pasta, "cand.exe")
    sf = ascii_copy(STOCKFISH, pasta, "stockfish.exe")
    bk = ascii_copy(LIVRO, pasta)
    cmd = comando_fastchess(
        fc,
        cand,
        sf,
        modo="tempo",
        tc=tc,
        nos=None,
        livro=bk,
        plies=16,
        pares=pares,
        concurrency=conc,
        sprt=None,
        pgn=pasta / "ref.pgn",
        campeao_opcoes=("option.UCI_LimitStrength=true", f"option.UCI_Elo={elo_ref}"),
    )
    log("rodando: " + " ".join(cmd))
    texto, _, _ = rodar_fastchess(cmd, 90 * 60)
    ultimo = _ultimo_bloco_sem_llr(texto)
    if ultimo is None:
        raise RuntimeError("sem resultado do fastchess:\n" + texto[-1500:])
    linha = linha_historico(
        commit=commit,
        versao=versao,
        reference=f"Stockfish 19 UCI_Elo {elo_ref}",
        kind=kind,
        tc=tc,
        penta=ultimo,
        data=datetime.now(UTC).strftime("%Y-%m-%d"),
        nota=nota,
    )
    linha["cpu_antes_pct"] = round(cpu_antes, 1)
    if anexar:
        anexar_historico(linha)
    return linha


def _ultimo_bloco_sem_llr(texto: str) -> tuple[int, int, int, int, int] | None:
    """Sem SPRT o fastchess não imprime LLR: pega o último Ptnml."""
    ms = _RE_PENTA.findall(texto)
    return tuple(int(x) for x in ms[-1]) if ms else None  # type: ignore[return-value]


def promover(raiz: Path, branch: str, mensagem: str, nome: str) -> str:
    """Merge squash da branch na main e reconstrução do campeão. Só com árvore limpa, na main.

    Não faz push: o fluxo do projeto roda `tools/pre_push.sh` antes.
    """
    if _git(raiz, "branch", "--show-current") != "main":
        raise SystemExit("promover só roda estando na main")
    if _git(raiz, "status", "--porcelain"):
        raise SystemExit("árvore de trabalho suja: faça commit ou stash antes de promover")
    try:
        _git(raiz, "merge", "--squash", branch)
        _git(raiz, "commit", "-m", mensagem)
    except subprocess.CalledProcessError as erro:
        # conflito ou nada a commitar: a árvore estava limpa, então voltar ao HEAD não perde nada
        subprocess.run(["git", "reset", "--merge"], cwd=raiz, capture_output=True, check=False)
        detalhe = (erro.stderr or erro.stdout or "").strip()
        raise SystemExit(f"promoção abortada, main intacta: {detalhe or erro}") from erro
    commit = _git(raiz, "rev-parse", "--short", "HEAD")
    destino = CAMPEOES / f"{nome}.exe"
    build_ref(raiz, "HEAD", destino, raiz / "tools" / "bin" / "trabalho" / "alvo")
    (CAMPEOES / "CAMPEAO").write_text(destino.name + "\n", encoding="utf-8")
    return commit
