"""Testes da infraestrutura de experimentos (engine_xadrez.validation.experimento)."""

from __future__ import annotations

import json
import subprocess
from pathlib import Path

import pytest

from engine_xadrez.validation.experimento import (
    Resultado,
    build_ref,
    concurrency_maxima,
    decidir,
    escrever_relatorio,
    linha_historico,
    parse_blocos,
    parse_decisao_fastchess,
    promover,
)
from engine_xadrez.validation.stats import PentaResult, sprt_llr_penta

TEXTO = """
Results of Cand vs Camp (8000 nodes - 800 nodes, 1t, 16MB, 8moves_v3.pgn):
Elo: 283.09 +/- 58.32, nElo: 379.09 +/- 50.76
Games: 180, Wins: 139, Losses: 18, Draws: 23, Points: 150.5 (83.61 %)
Ptnml(0-2): [0, 2, 18, 17, 53], WL/DD Ratio: 8.00
LLR: 2.55 (86.7%) (-2.94, 2.94) [0.00, 10.00]
--------------------------------------------------
Results of Cand vs Camp (8000 nodes - 800 nodes, 1t, 16MB, 8moves_v3.pgn):
Games: 208, Wins: 164, Losses: 18, Draws: 26, Points: 177.0 (85.10 %)
Ptnml(0-2): [0, 2, 18, 20, 64], WL/DD Ratio: 8.00
LLR: 2.95 (100.2%) (-2.94, 2.94) [0.00, 10.00]
--------------------------------------------------
SPRT ([0.00, 10.00]) completed - H1 was accepted
Finished match
"""


def test_parse_blocos_do_fastchess():
    b = parse_blocos(TEXTO)
    assert len(b) == 2
    assert (b[0].games, b[0].wins, b[0].draws, b[0].losses) == (180, 139, 23, 18)
    assert b[0].penta == (0, 2, 18, 17, 53)
    assert b[1].llr_fastchess == pytest.approx(2.95)
    assert b[1].limites == (pytest.approx(-2.94), pytest.approx(2.94))


def test_parse_decisao():
    assert parse_decisao_fastchess(TEXTO) == "H1"
    assert parse_decisao_fastchess("SPRT ([0.00, 5.00]) completed - H0 was accepted") == "H0"
    assert parse_decisao_fastchess("Finished match") is None


def test_parse_ignora_lixo():
    assert parse_blocos("nada aqui\nGames: x\nPtnml(0-2): [a]\n") == []


def test_decidir_prioriza_fastchess_e_avisa_divergencia():
    penta = PentaResult(0, 2, 18, 20, 64)
    llr = sprt_llr_penta(penta, 0, 10)
    d, aviso = decidir("H1", penta, 0, 10, 0.05, 0.05)
    assert d == "H1" and (aviso is None or "divergên" in aviso)
    assert llr > 0
    # fastchess disse H1 mas o nosso LLR ficou dentro dos limites: registra a divergência
    pouco = PentaResult(5, 15, 40, 25, 15)
    d, aviso = decidir("H1", pouco, 0, 10, 0.05, 0.05)
    assert d == "H1" and aviso and "divergên" in aviso
    # sem decisão do fastchess e sem cruzar limite: inconclusivo
    d, _ = decidir(None, pouco, 0, 10, 0.05, 0.05)
    assert d == "inconclusivo"
    # sem decisão do fastchess mas o nosso LLR cruzou: aceita pelo nosso
    d, _ = decidir(None, PentaResult(0, 2, 18, 20, 64), 0, 10, 0.05, 0.05)
    assert d == "H1"


def test_concurrency_maxima_e_nucleos_fisicos_menos_um():
    assert concurrency_maxima(6) == 5
    assert concurrency_maxima(2) == 1
    assert concurrency_maxima(1) == 1


def test_linha_historico_segue_o_formato(tmp_path):
    h = linha_historico(
        commit="abc1234",
        versao="v1 + TT",
        reference="Stockfish 19 UCI_Elo 1800",
        kind="reference",
        tc="10+0.1",
        penta=(12, 4, 20, 2, 12),
        data="2026-12-02",
        nota="teste",
    )
    assert {
        "v",
        "date",
        "commit",
        "reference",
        "kind",
        "tc",
        "elo_diff",
        "ci_low",
        "ci_high",
        "games",
    } <= h.keys()
    assert h["games"] == 100 and "elo" not in h and h["ci_low"] <= h["elo_diff"] <= h["ci_high"]


def _resultado(decisao: str) -> Resultado:
    return Resultado(
        nome="tt-teste",
        data="2026-12-02",
        modo="tempo",
        tc="8+0.08",
        comando="fastchess ...",
        maquina={"cpu": "CPU de teste", "nucleos_fisicos": 6, "logicos": 12, "so": "Windows"},
        campeao={"ref": "fase2", "commit": "aaaaaaa", "sha256": "11" * 32},
        candidato={"ref": "exp/tt", "commit": "bbbbbbb", "sha256": "22" * 32},
        elo0=0.0,
        elo1=10.0,
        alpha=0.05,
        beta=0.05,
        wins=164,
        draws=26,
        losses=18,
        penta=(0, 2, 18, 20, 64),
        decisao=decisao,
        decisao_fastchess="H1",
        aviso=None,
        concurrency=5,
        livro="8moves_v3 (16 plies)",
        fastchess="fastchess alpha 1.8.3",
        duracao_s=1234.0,
        motivo="TT muda a velocidade",
    )


def test_relatorio_registra_decisao_e_metodo(tmp_path):
    for dec in ("H1", "H0", "inconclusivo"):
        r = _resultado(dec)
        arq = escrever_relatorio(r, tmp_path)
        assert arq.name == "2026-12-02_tt-teste.md" or dec != "H1"
        txt = arq.read_text(encoding="utf-8")
        assert dec in txt
        for trecho in (
            "fase2",
            "exp/tt",
            "bbbbbbb",
            "CPU de teste",
            "8+0.08",
            "estimativa",
            "TEMPO",
        ):
            assert trecho in txt, trecho
        if dec == "H1":
            assert "ACEITA" in txt
        elif dec == "H0":
            assert "REJEITADA" in txt
        arq.unlink()


def test_build_ref_numa_arvore_separada(tmp_path):
    """Compila a tag fase2 num git worktree temporário sem tocar na árvore de trabalho."""
    raiz = Path(__file__).resolve().parents[1]
    if subprocess.run(
        ["git", "rev-parse", "fase2"], cwd=raiz, capture_output=True, check=False
    ).returncode:
        pytest.skip("tag fase2 ausente")
    antes = subprocess.run(
        ["git", "status", "--porcelain"], cwd=raiz, capture_output=True, text=True, check=True
    ).stdout
    exe = build_ref(raiz, "fase2", tmp_path / "fase2.exe", tmp_path / "alvo")
    assert exe.is_file() and exe.stat().st_size > 100_000
    saida = subprocess.run(
        [str(exe)], input="uci\nquit\n", capture_output=True, text=True, timeout=20, check=False
    ).stdout
    assert "uciok" in saida
    depois = subprocess.run(
        ["git", "status", "--porcelain"], cwd=raiz, capture_output=True, text=True, check=True
    ).stdout
    assert antes == depois  # árvore do usuário intacta
    wt = subprocess.run(
        ["git", "worktree", "list"], cwd=raiz, capture_output=True, text=True, check=True
    ).stdout
    assert wt.strip().count("\n") == 0  # worktree temporário removido


def test_json_do_resultado_serializa(tmp_path):
    r = _resultado("H1")
    d = json.loads(json.dumps(r.to_dict()))
    assert d["decisao"] == "H1" and d["penta"] == [0, 2, 18, 20, 64]


def test_testar_ponta_a_ponta_com_nos_fixos(tmp_path):
    """Pipeline inteiro com o fastchess real: campeão e candidato são o mesmo binário (H0/inconclusivo)."""
    from engine_xadrez.validation import experimento as ex

    raiz = Path(__file__).resolve().parents[1]
    exe = next(
        (
            p
            for p in (raiz / "target/release/xadrez.exe", raiz / "target/debug/xadrez.exe")
            if p.exists()
        ),
        None,
    )
    if exe is None or not ex.FASTCHESS.is_file() or not ex.LIVRO.is_file():
        pytest.skip("precisa de binário, fastchess e livro em tools/bin")
    res, arq = ex.testar(
        nome="e2e-teste",
        campeao=str(exe),
        candidato=str(exe),
        modo="nos",
        nos=1500,
        max_pares=8,
        concurrency=2,
        limite_min=5,
        saida_relatorio=tmp_path / "med",
        runs_dir=tmp_path / "runs",
        log=lambda *_: None,
    )
    assert res.penta and sum(res.penta) >= 6
    assert res.decisao in {"H0", "inconclusivo"}  # mesmo binário: nunca H1
    assert arq.read_text(encoding="utf-8").count("NÓS FIXOS") >= 1
    assert arq.with_suffix(".json").is_file()
    runs = list((tmp_path / "runs").iterdir())
    assert len(runs) == 1
    evs = [
        json.loads(x) for x in (runs[0] / "events.jsonl").read_text(encoding="utf-8").splitlines()
    ]
    assert evs[0]["type"] == "run_start" and any(e["type"] == "sprt_update" for e in evs)
    assert evs[-1]["type"] == "sprt_result"
    assert [e["seq"] for e in evs] == list(range(len(evs)))


def _repo_de_teste(tmp_path: Path) -> Path:
    def g(*a: str) -> str:
        return subprocess.run(
            ["git", "-c", "user.name=t", "-c", "user.email=t@t", *a],
            cwd=tmp_path,
            capture_output=True,
            text=True,
            check=True,
        ).stdout.strip()

    g("init", "-q", "-b", "main")
    (tmp_path / "a.txt").write_text("base\n", encoding="utf-8")
    g("add", "a.txt")
    g("commit", "-q", "-m", "base")
    g("checkout", "-q", "-b", "exp/x")
    (tmp_path / "a.txt").write_text("da branch\n", encoding="utf-8")
    g("commit", "-q", "-am", "muda na branch")
    g("checkout", "-q", "main")
    return tmp_path


def test_promover_recusa_arvore_suja(tmp_path):
    raiz = _repo_de_teste(tmp_path)
    (raiz / "a.txt").write_text("sujo\n", encoding="utf-8")
    with pytest.raises(SystemExit, match="suja"):
        promover(raiz, "exp/x", "feat: x", "x")


def test_promover_recusa_fora_da_main(tmp_path):
    raiz = _repo_de_teste(tmp_path)
    subprocess.run(["git", "checkout", "-q", "exp/x"], cwd=raiz, check=True)
    with pytest.raises(SystemExit, match="main"):
        promover(raiz, "exp/x", "feat: x", "x")


def test_promover_com_conflito_deixa_a_main_intacta(tmp_path):
    raiz = _repo_de_teste(tmp_path)
    ident = ["git", "-c", "user.name=t", "-c", "user.email=t@t"]
    (raiz / "a.txt").write_text("da main\n", encoding="utf-8")
    subprocess.run([*ident, "commit", "-q", "-am", "muda na main"], cwd=raiz, check=True)
    antes = subprocess.run(
        ["git", "rev-parse", "HEAD"], cwd=raiz, capture_output=True, text=True, check=True
    ).stdout
    with pytest.raises(SystemExit, match="abortada"):
        promover(raiz, "exp/x", "feat: x", "x")
    depois = subprocess.run(
        ["git", "rev-parse", "HEAD"], cwd=raiz, capture_output=True, text=True, check=True
    ).stdout
    status = subprocess.run(
        ["git", "status", "--porcelain"], cwd=raiz, capture_output=True, text=True, check=True
    ).stdout
    assert antes == depois and status == ""
    assert (raiz / "a.txt").read_text(encoding="utf-8") == "da main\n"


def test_carga_cpu_e_a_media_das_amostras(monkeypatch):
    from engine_xadrez.validation import experimento as ex

    valores = iter([10.0, 20.0, 30.0, 0.0, 40.0])
    janelas = []

    def falso(interval=None):
        janelas.append(interval)
        return next(valores)

    monkeypatch.setattr(ex.psutil, "cpu_percent", falso)
    assert ex.carga_cpu(amostras=5, janela_s=1.0) == 20.0
    assert janelas == [1.0] * 5  # sempre com janela (sem janela, o psutil devolve 0 na 1ª chamada)


def test_verificar_carga_aborta_acima_do_limite_e_forcar_ignora(monkeypatch):
    from engine_xadrez.validation import experimento as ex

    monkeypatch.setattr(ex, "carga_cpu", lambda: 35.0)
    with pytest.raises(SystemExit, match="35.0%"):
        ex.verificar_carga()
    assert ex.verificar_carga(forcar=True) == 35.0
    monkeypatch.setattr(ex, "carga_cpu", lambda: 6.0)
    assert ex.verificar_carga() == 6.0


def test_aborto_da_trava_lista_os_5_processos_que_mais_usam_cpu(monkeypatch):
    from engine_xadrez.validation import experimento as ex

    monkeypatch.setattr(ex, "carga_cpu", lambda: 35.0)
    monkeypatch.setattr(
        ex,
        "top_processos_cpu",
        lambda: [(f"p{i}.exe", 100 + i, 10.0 - i) for i in range(5)],
    )
    with pytest.raises(SystemExit) as erro:
        ex.verificar_carga()
    msg = str(erro.value)
    assert "p0.exe (PID 100) 10.0%" in msg and "p4.exe (PID 104) 6.0%" in msg


def test_top_processos_cpu_real_devolve_ate_n_ordenado():
    from engine_xadrez.validation import experimento as ex

    top = ex.top_processos_cpu(n=5, janela_s=0.2)
    assert len(top) <= 5
    assert [x[2] for x in top] == sorted((x[2] for x in top), reverse=True)
    assert all(isinstance(nome, str) and pid >= 0 for nome, pid, _ in top)


def test_referencia_aborta_com_a_cpu_ocupada_antes_de_qualquer_jogo(monkeypatch, tmp_path):
    from engine_xadrez.validation import experimento as ex

    monkeypatch.setattr(ex, "carga_cpu", lambda: 50.0)
    chamou = []
    monkeypatch.setattr(ex, "rodar_fastchess", lambda *a, **k: chamou.append(1))
    with pytest.raises(SystemExit, match="50.0%"):
        ex.medir_referencia(exe=tmp_path / "x.exe", commit="c", versao="v", anexar=False)
    assert chamou == []
