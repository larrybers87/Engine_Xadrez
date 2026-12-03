"""Testes do servidor do Observatório: eventos, path traversal, DNS rebinding, linhas ruins."""

from __future__ import annotations

import http.client
import json
import os
import subprocess
import threading
from pathlib import Path

import pytest

from engine_xadrez.ui.observatorio import make_server


def _linha(seq: int, tipo: str = "move", **extra) -> str:
    return json.dumps(
        {"v": 1, "type": tipo, "run": "r1", "seq": seq, "ts": "2026-12-02T00:00:00Z", **extra}
    )


@pytest.fixture
def ambiente(tmp_path: Path):
    runs = tmp_path / "runs"
    (runs / "r1").mkdir(parents=True)
    (runs / "r1" / "events.jsonl").write_text(
        "\n".join(
            [
                _linha(0, "run_start", purpose="selfplay"),
                _linha(1, "game_start", game="g1"),
                "isto não é json",  # linha malformada no meio
                '{"sem_seq": true}',  # objeto sem seq: também descartado
                _linha(2, "game_end", game="g1", result="1-0"),
            ]
        )
        + "\n"
        + '{"v":1,"type":"mo',  # linha incompleta no final (escrita em andamento)
        encoding="utf-8",
    )
    (tmp_path / "segredo.txt").write_text("SEGREDO", encoding="utf-8")
    painel = tmp_path / "painel.html"
    painel.write_text("<html>painel</html>", encoding="utf-8")
    hist = tmp_path / "historico_elo.jsonl"
    hist.write_text(
        '{"commit":"abc","elo_diff":1}\nlixo\n{"commit":"def","elo_diff":2}\n', encoding="utf-8"
    )
    srv = make_server(runs, painel, hist, port=0)
    th = threading.Thread(target=srv.serve_forever, kwargs={"poll_interval": 0.02}, daemon=True)
    th.start()
    yield srv, runs, tmp_path
    srv.shutdown()
    srv.server_close()


def get(srv, path: str, host: str | None = None, method: str = "GET"):
    porta = srv.server_address[1]
    c = http.client.HTTPConnection("127.0.0.1", porta, timeout=5)
    c.putrequest(method, path, skip_host=True)
    c.putheader("Host", host if host is not None else f"127.0.0.1:{porta}")
    c.endheaders()
    r = c.getresponse()
    corpo = r.read()
    heads = {k.lower(): v for k, v in r.getheaders()}
    c.close()
    return r.status, heads, corpo


def test_escuta_so_em_loopback(ambiente):
    srv, *_ = ambiente
    assert srv.server_address[0] == "127.0.0.1"


def test_painel_e_lista_de_corridas(ambiente):
    srv, *_ = ambiente
    st, h, corpo = get(srv, "/")
    assert st == 200 and b"painel" in corpo and h["content-type"].startswith("text/html")
    st, _, corpo = get(srv, "/api/runs")
    corridas = json.loads(corpo)
    assert [c["id"] for c in corridas] == ["r1"]
    assert corridas[0]["purpose"] == "selfplay" and corridas[0]["games"] == 1


def test_eventos_ignoram_linha_ruim_e_incompleta(ambiente):
    srv, *_ = ambiente
    st, _, corpo = get(srv, "/api/runs/r1/events")
    d = json.loads(corpo)
    assert st == 200
    assert [e["seq"] for e in d["events"]] == [0, 1, 2]
    assert d["bad_lines"] == 2  # texto solto + objeto sem seq; a linha incompleta NÃO conta
    assert d["next"] == 3


def test_eventos_a_partir_de_seq_e_limite(ambiente):
    srv, *_ = ambiente
    d = json.loads(get(srv, "/api/runs/r1/events?from=1")[2])
    assert [e["seq"] for e in d["events"]] == [1, 2]
    d = json.loads(get(srv, "/api/runs/r1/events?limit=2")[2])
    assert [e["seq"] for e in d["events"]] == [0, 1] and d["more"] is True and d["next"] == 2
    # parâmetros absurdos não derrubam
    for q in ("from=abc", "from=-5", "limit=0", "limit=xx"):
        assert get(srv, f"/api/runs/r1/events?{q}")[0] == 200


def test_corrida_inexistente_404(ambiente):
    srv, *_ = ambiente
    assert get(srv, "/api/runs/nao_existe/events")[0] == 404


@pytest.mark.parametrize(
    "caminho",
    [
        "/api/runs/../segredo.txt/events",
        "/api/runs/..%2fsegredo.txt/events",
        "/api/runs/%2e%2e/events",
        "/api/runs/%2e%2e%2f%2e%2e%2fsegredo.txt/events",
        "/api/runs/..%5csegredo.txt/events",
        "/api/runs/..\\segredo.txt/events",
        "/api/runs/r1%2f..%2f..%2fsegredo.txt/events",
        "/api/runs/%00/events",
        "/api/runs/C:%5cWindows/events",
        "/api/runs//etc/passwd/events",
        "/../segredo.txt",
        "/%2e%2e/segredo.txt",
        "/segredo.txt",
        "/painel.html/../segredo.txt",
    ],
)
def test_path_traversal_bloqueado(ambiente, caminho):
    srv, *_ = ambiente
    st, _, corpo = get(srv, caminho)
    assert st in (400, 404), (caminho, st)
    assert b"SEGREDO" not in corpo


def test_symlink_para_fora_nao_vaza(ambiente):
    srv, runs, tmp = ambiente
    fora = tmp / "fora"
    fora.mkdir()
    (fora / "events.jsonl").write_text(_linha(0, "run_start") + "\n", encoding="utf-8")
    try:
        os.symlink(fora, runs / "ln", target_is_directory=True)
    except (OSError, NotImplementedError):
        # Windows sem privilégio de symlink: a junction (mklink /J) não exige admin
        r = subprocess.run(
            ["cmd", "/c", "mklink", "/J", str(runs / "ln"), str(fora)],
            capture_output=True,
            check=False,
        )
        if r.returncode != 0:
            pytest.skip("não foi possível criar symlink nem junction")
    assert get(srv, "/api/runs/ln/events")[0] == 404
    assert "ln" not in [c["id"] for c in json.loads(get(srv, "/api/runs")[2])]


@pytest.mark.parametrize(
    "host",
    [
        "evil.com",
        "127.0.0.1.evil.com",
        "localhost.evil.com:80",
        "10.0.0.5",
        "[::1]",
        "127.0.0.1:1",
        "",
    ],
)
def test_dns_rebinding_recusa_host_estranho(ambiente, host):
    srv, *_ = ambiente
    st, _, corpo = get(srv, "/api/runs", host=host)
    assert st in (421, 403, 400), (host, st)
    assert b"r1" not in corpo


def test_host_valido_aceito(ambiente):
    srv, *_ = ambiente
    porta = srv.server_address[1]
    for host in (
        "127.0.0.1",
        f"127.0.0.1:{porta}",
        "localhost",
        f"localhost:{porta}",
        f"LOCALHOST:{porta}",
    ):
        assert get(srv, "/api/runs", host=host)[0] == 200, host


def test_sem_cors_e_so_get(ambiente):
    srv, *_ = ambiente
    _, h, _ = get(srv, "/api/runs")
    assert not [k for k in h if k.startswith("access-control-")]
    assert h["x-content-type-options"] == "nosniff"
    for m in ("POST", "PUT", "DELETE", "OPTIONS"):
        assert get(srv, "/api/runs", method=m)[0] == 405, m


def test_historico_ignora_linha_ruim(ambiente):
    srv, *_ = ambiente
    d = json.loads(get(srv, "/api/historico")[2])
    assert [x["commit"] for x in d] == ["abc", "def"]


def test_stream_entrega_eventos_novos(ambiente):
    srv, runs, _ = ambiente
    porta = srv.server_address[1]
    c = http.client.HTTPConnection("127.0.0.1", porta, timeout=5)
    c.request("GET", "/api/runs/r1/stream?from=2")
    r = c.getresponse()
    assert r.status == 200 and r.getheader("Content-Type").startswith("text/event-stream")

    def le_evento():
        while True:
            linha = r.fp.readline().decode("utf-8")
            if linha.startswith("data: "):
                return json.loads(linha[6:])

    assert le_evento()["seq"] == 2  # já existia
    # a linha incompleta do final só vira evento depois de completada (aqui: "mo" + "ve...")
    with (runs / "r1" / "events.jsonl").open("a", encoding="utf-8") as f:
        f.write('ve","seq":3}\n')
        f.write("lixo no meio do fluxo\n")
        f.write(_linha(4, "game_start", game="g2") + "\n")
    assert le_evento()["seq"] == 3
    assert le_evento()["seq"] == 4  # a linha de lixo foi pulada sem derrubar o fluxo
    c.close()


def test_painel_nao_depende_de_nada_externo():
    """Funciona sem internet e sem bibliotecas de terceiros (nada de chessground/GPL)."""
    import re

    html = (Path(__file__).resolve().parents[1] / "src/engine_xadrez/ui/painel.html").read_text(
        encoding="utf-8"
    )
    assert not re.search(r"""(src|href)\s*=\s*["']?(https?:)?//""", html, re.IGNORECASE)
    assert not re.search(r"@import|url\(\s*[\"']?(https?:)?//", html, re.IGNORECASE)
    assert "<script src" not in html.lower() and "<link" not in html.lower()
    assert "chessground" not in html.lower()


def test_historico_elo_do_repositorio_segue_o_formato():
    raiz = Path(__file__).resolve().parents[1]
    linhas = [
        json.loads(x)
        for x in (raiz / "docs/medicoes/historico_elo.jsonl")
        .read_text(encoding="utf-8")
        .splitlines()
        if x.strip()
    ]
    assert linhas
    obrigatorios = {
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
    }
    for h in linhas:
        assert obrigatorios <= h.keys(), h
        assert "elo" not in h  # ambíguo: o nome certo é elo_diff
        assert h["kind"] in {"reference", "ladder"}
        assert h["ci_low"] <= h["elo_diff"] <= h["ci_high"]
        if "penta" in h:
            assert len(h["penta"]) == 5
    # a série de evolução usa uma única referência fixa
    assert len({h["reference"] for h in linhas if h["kind"] == "reference"}) == 1
