"""Observatório (D14), v1: servidor local, só leitura, de `runs/<id>/events.jsonl`.

Não controla a engine: apenas lê os eventos (esquema em docs/08_EVENTOS.md) e serve a página
do painel. Só biblioteca padrão: são poucas rotas de leitura e FastAPI não acrescentaria nada.

Segurança (o servidor roda no seu computador, e uma página maliciosa aberta no navegador pode
tentar falar com ele):
- escuta SÓ em 127.0.0.1 (não há opção para mudar);
- recusa (421) qualquer requisição cujo cabeçalho Host não seja 127.0.0.1 ou localhost, com a
  porta do servidor ou sem porta. Isso barra o DNS rebinding, em que um domínio do atacante
  passa a apontar para 127.0.0.1 e o navegador envia o Host dele;
- não envia cabeçalhos CORS: outra origem não consegue ler as respostas;
- só GET/HEAD; só serve a página do painel, o histórico e arquivos `events.jsonl` de pastas
  diretas de `runs/`. O id da corrida é validado por expressão regular, e o caminho resolvido
  (symlinks incluídos) precisa ficar dentro de `runs/`;
- linhas malformadas de eventos são puladas e contadas; a linha incompleta no final (escrita em
  andamento) é ignorada até ser completada.

Uso:  python -m engine_xadrez.ui.observatorio [--runs runs] [--port 8765]
"""

from __future__ import annotations

import argparse
import json
import re
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import parse_qs, unquote, urlsplit

LOOPBACK = "127.0.0.1"
ID_OK = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]{0,127}")
ROTA_EVENTOS = re.compile(r"/api/runs/([^/]+)/(events|stream)")
LIMITE_PADRAO = 5000
LIMITE_MAX = 50000
CSP = (
    "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; "
    "img-src 'self' data:; connect-src 'self'; base-uri 'none'; form-action 'none'; "
    "frame-ancestors 'none'"
)


def ler_eventos(
    arquivo: Path, desde: int = 0, limite: int = LIMITE_PADRAO
) -> tuple[list[dict], int, int, bool]:
    """Lê eventos com `seq >= desde`. Retorna (eventos, linhas_ruins, proximo_seq, tem_mais)."""
    dados = arquivo.read_bytes()
    pedacos = dados.split(b"\n")
    pedacos.pop()  # o último pedaço não terminou em \n: linha incompleta (ou vazio)
    eventos: list[dict] = []
    ruins = 0
    proximo = desde
    tem_mais = False
    for p in pedacos:
        if not p.strip():
            continue
        ev = _parse(p)
        if ev is None:
            ruins += 1
            continue
        if ev["seq"] < desde:
            continue
        if len(eventos) >= limite:
            tem_mais = True
            break
        eventos.append(ev)
        proximo = ev["seq"] + 1
    return eventos, ruins, proximo, tem_mais


def _parse(linha: bytes) -> dict | None:
    try:
        ev = json.loads(linha.decode("utf-8", errors="replace"))
    except ValueError:
        return None
    if (
        not isinstance(ev, dict)
        or not isinstance(ev.get("seq"), int)
        or isinstance(ev["seq"], bool)
    ):
        return None
    return ev


def _inteiro(q: dict, nome: str, padrao: int, minimo: int, maximo: int) -> int:
    try:
        return max(minimo, min(maximo, int(q.get(nome, [padrao])[0])))
    except (ValueError, IndexError):
        return padrao


class Servidor(ThreadingHTTPServer):
    daemon_threads = True
    allow_reuse_address = True

    def __init__(self, addr, handler, runs: Path, painel: Path, historico: Path):
        super().__init__(addr, handler)
        self.runs = runs.resolve()
        self.painel = painel
        self.historico = historico
        self.parar = threading.Event()

    def shutdown(self) -> None:
        self.parar.set()
        super().shutdown()

    def host_valido(self, host: str) -> bool:
        porta = self.server_address[1]
        h = host.strip().lower()
        return h in (LOOPBACK, "localhost", f"{LOOPBACK}:{porta}", f"localhost:{porta}")

    def pasta_da_corrida(self, ident: str) -> Path | None:
        """Pasta `runs/<ident>` se o id é seguro e fica de fato dentro de `runs/`."""
        if not ID_OK.fullmatch(ident):
            return None
        pasta = (self.runs / ident).resolve()
        if pasta.parent != self.runs or not (pasta / "events.jsonl").is_file():
            return None
        return pasta


class Handler(BaseHTTPRequestHandler):
    server: Servidor
    protocol_version = "HTTP/1.1"
    server_version = "Observatorio"
    sys_version = ""

    def log_message(self, *args) -> None:  # silencioso
        pass

    # --- utilidades -------------------------------------------------------------------
    def _cabecalhos_base(self) -> None:
        self.send_header("X-Content-Type-Options", "nosniff")
        self.send_header("Cache-Control", "no-store")
        self.send_header("Content-Security-Policy", CSP)
        self.send_header("Referrer-Policy", "no-referrer")

    def _responde(self, status: int, corpo: bytes, tipo: str) -> None:
        self.send_response(status)
        self.send_header("Content-Type", tipo)
        self.send_header("Content-Length", str(len(corpo)))
        self._cabecalhos_base()
        self.end_headers()
        if self.command != "HEAD":
            self.wfile.write(corpo)

    def _json(self, obj, status: int = 200) -> None:
        self._responde(
            status,
            json.dumps(obj, ensure_ascii=False).encode("utf-8"),
            "application/json; charset=utf-8",
        )

    def _erro(self, status: int, msg: str) -> None:
        self._json({"erro": msg}, status)

    # --- métodos ----------------------------------------------------------------------
    def do_GET(self) -> None:
        if not self.server.host_valido(self.headers.get("Host", "")):
            self.close_connection = True
            self._erro(421, "Host não permitido")
            return
        partes = urlsplit(self.path)
        caminho = unquote(partes.path)
        q = parse_qs(partes.query)
        if "\x00" in caminho or "\\" in caminho:
            self._erro(400, "caminho inválido")
            return
        try:
            self._rotear(caminho, q)
        except (BrokenPipeError, ConnectionResetError, ConnectionAbortedError):
            self.close_connection = True

    do_HEAD = do_GET

    def _metodo_proibido(self) -> None:
        self.send_response(405)
        self.send_header("Allow", "GET, HEAD")
        self.send_header("Content-Length", "0")
        self._cabecalhos_base()
        self.end_headers()

    do_POST = do_PUT = do_DELETE = do_PATCH = do_OPTIONS = _metodo_proibido

    # --- rotas ------------------------------------------------------------------------
    def _rotear(self, caminho: str, q: dict) -> None:
        if caminho in ("/", "/index.html"):
            if not self.server.painel.is_file():
                self._erro(404, "painel ainda não instalado")
                return
            self._responde(200, self.server.painel.read_bytes(), "text/html; charset=utf-8")
        elif caminho == "/api/runs":
            self._json(self._lista_corridas())
        elif caminho == "/api/historico":
            self._json(self._historico())
        elif m := ROTA_EVENTOS.fullmatch(caminho):
            pasta = self.server.pasta_da_corrida(m.group(1))
            if pasta is None:
                self._erro(404, "corrida não encontrada")
                return
            desde = _inteiro(q, "from", 0, 0, 2**62)
            if m.group(2) == "events":
                limite = _inteiro(q, "limit", LIMITE_PADRAO, 1, LIMITE_MAX)
                evs, ruins, prox, mais = ler_eventos(pasta / "events.jsonl", desde, limite)
                self._json({"events": evs, "bad_lines": ruins, "next": prox, "more": mais})
            else:
                self._stream(pasta / "events.jsonl", desde)
        else:
            self._erro(404, "não encontrado")

    def _lista_corridas(self) -> list[dict]:
        out = []
        for pasta in sorted(
            self.server.runs.iterdir(), key=lambda p: p.stat().st_mtime, reverse=True
        ):
            ident = pasta.name
            if self.server.pasta_da_corrida(ident) is None:
                continue
            arq = pasta / "events.jsonl"
            dados = arq.read_bytes()
            purpose, games = (
                None,
                dados.count(b'"type": "game_end"') + dados.count(b'"type":"game_end"'),
            )
            primeira = dados.split(b"\n", 1)[0]
            ev = _parse(primeira) if dados else None
            if ev and ev.get("type") == "run_start":
                purpose = ev.get("purpose")
            out.append(
                {
                    "id": ident,
                    "purpose": purpose,
                    "games": games,
                    "mtime": int(arq.stat().st_mtime),
                    "bytes": len(dados),
                }
            )
        return out

    def _historico(self) -> list[dict]:
        arq = self.server.historico
        if not arq.is_file():
            return []
        out = []
        for linha in arq.read_bytes().split(b"\n"):
            if not linha.strip():
                continue
            try:
                obj = json.loads(linha.decode("utf-8", errors="replace"))
            except ValueError:
                continue
            if isinstance(obj, dict):
                out.append(obj)
        return out

    def _stream(self, arquivo: Path, desde: int) -> None:
        """SSE: manda os eventos existentes e depois acompanha o fim do arquivo."""
        self.send_response(200)
        self.send_header("Content-Type", "text/event-stream; charset=utf-8")
        self._cabecalhos_base()
        self.send_header("Connection", "close")
        self.end_headers()
        self.close_connection = True
        offset = 0  # byte logo após a última linha completa já processada
        ultimo_envio = time.monotonic()
        while not self.server.parar.is_set():
            try:
                tam = arquivo.stat().st_size
            except OSError:
                return
            if tam < offset:  # arquivo recomeçou
                offset = 0
            if tam > offset:
                with arquivo.open("rb") as f:
                    f.seek(offset)
                    novo = f.read()
                fim = novo.rfind(b"\n")
                if fim >= 0:
                    for linha in novo[: fim + 1].split(b"\n"):
                        ev = _parse(linha) if linha.strip() else None
                        if ev is not None and ev["seq"] >= desde:
                            self.wfile.write(
                                b"data: "
                                + json.dumps(ev, ensure_ascii=False).encode("utf-8")
                                + b"\n\n"
                            )
                            desde = ev["seq"] + 1
                    self.wfile.flush()
                    offset += fim + 1
                    ultimo_envio = time.monotonic()
            if time.monotonic() - ultimo_envio > 15:
                self.wfile.write(b": keepalive\n\n")
                self.wfile.flush()
                ultimo_envio = time.monotonic()
            time.sleep(0.2)


def make_server(runs: Path, painel: Path, historico: Path, port: int = 8765) -> Servidor:
    """Cria o servidor (sempre em 127.0.0.1). `port=0` escolhe uma porta livre (testes)."""
    return Servidor((LOOPBACK, port), Handler, Path(runs), Path(painel), Path(historico))


def main() -> int:
    raiz = Path(__file__).resolve().parents[3]
    p = argparse.ArgumentParser(description="Observatório: painel local de runs/<id>/events.jsonl")
    p.add_argument("--runs", default="runs", help="pasta das corridas (padrão: runs)")
    p.add_argument("--port", type=int, default=8765)
    p.add_argument("--historico", default=str(raiz / "docs" / "medicoes" / "historico_elo.jsonl"))
    args = p.parse_args()
    runs = Path(args.runs)
    runs.mkdir(parents=True, exist_ok=True)
    srv = make_server(
        runs, Path(__file__).with_name("painel.html"), Path(args.historico), args.port
    )
    print(f"Observatório em http://127.0.0.1:{srv.server_address[1]}/  (Ctrl+C para sair)")
    try:
        srv.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        srv.server_close()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
