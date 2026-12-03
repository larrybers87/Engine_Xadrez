//! Testes do protocolo UCI por processo: sobem o binário `xadrez`, conversam pela entrada e
//! saída padrão e conferem as respostas, inclusive com entradas malformadas (nunca pode dar
//! panic).

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};
use xadrez::Board;

struct Engine {
    child: Child,
    stdin: Option<ChildStdin>,
    lines: Receiver<String>,
    stderr: Receiver<String>,
}

impl Engine {
    fn start() -> Engine {
        let mut child = Command::new(env!("CARGO_BIN_EXE_xadrez"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("sobe o binário");
        let stdin = child.stdin.take();
        let out = child.stdout.take().unwrap();
        let err = child.stderr.take().unwrap();
        let (tx, lines) = mpsc::channel();
        thread::spawn(move || {
            for l in BufReader::new(out).lines().map_while(Result::ok) {
                if tx.send(l).is_err() {
                    break;
                }
            }
        });
        let (txe, stderr) = mpsc::channel();
        thread::spawn(move || {
            for l in BufReader::new(err).lines().map_while(Result::ok) {
                let _ = txe.send(l);
            }
        });
        Engine {
            child,
            stdin,
            lines,
            stderr,
        }
    }

    fn send(&mut self, text: &str) {
        let stdin = self.stdin.as_mut().expect("stdin aberta");
        stdin.write_all(text.as_bytes()).unwrap();
        stdin.write_all(b"\n").unwrap();
        stdin.flush().unwrap();
    }

    fn send_bytes(&mut self, bytes: &[u8]) {
        let stdin = self.stdin.as_mut().expect("stdin aberta");
        stdin.write_all(bytes).unwrap();
        stdin.write_all(b"\n").unwrap();
        stdin.flush().unwrap();
    }

    /// Lê linhas até uma começar com `prefix` (ou estourar `timeout`). Devolve todas as lidas.
    fn read_until(&mut self, prefix: &str, timeout: Duration) -> Vec<String> {
        let fim = Instant::now() + timeout;
        let mut lidas = Vec::new();
        loop {
            let resta = fim.saturating_duration_since(Instant::now());
            match self.lines.recv_timeout(resta) {
                Ok(l) => {
                    let achou = l.starts_with(prefix);
                    lidas.push(l);
                    if achou {
                        return lidas;
                    }
                }
                Err(_) => panic!("timeout esperando '{prefix}'; recebido: {lidas:?}"),
            }
        }
    }

    fn bestmove(&mut self, timeout: Duration) -> (String, Vec<String>) {
        let lidas = self.read_until("bestmove", timeout);
        let ultima = lidas.last().unwrap().clone();
        let lance = ultima.split_whitespace().nth(1).unwrap_or("").to_string();
        (lance, lidas)
    }

    fn quit(mut self) -> String {
        self.send("quit");
        drop(self.stdin.take());
        let inicio = Instant::now();
        loop {
            if let Some(st) = self.child.try_wait().unwrap() {
                assert!(st.success(), "saiu com {st:?}");
                break;
            }
            assert!(
                inicio.elapsed() < Duration::from_secs(5),
                "não saiu depois do quit"
            );
            thread::sleep(Duration::from_millis(10));
        }
        let mut erros = String::new();
        while let Ok(l) = self.stderr.try_recv() {
            erros.push_str(&l);
            erros.push('\n');
        }
        erros
    }
}

const S: Duration = Duration::from_secs(10);

fn e_legal(fen: &str, uci: &str) -> bool {
    let mut b = Board::from_fen(fen).unwrap();
    b.parse_uci(uci).is_some()
}

const INICIAL: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

#[test]
fn apresentacao_e_opcoes() {
    let mut e = Engine::start();
    e.send("uci");
    let l = e.read_until("uciok", S);
    assert!(l.iter().any(|x| x.starts_with("id name ")));
    assert!(l.iter().any(|x| x.starts_with("id author ")));
    assert!(l
        .iter()
        .any(|x| x.starts_with("option name Hash type spin")));
    assert!(l
        .iter()
        .any(|x| x.starts_with("option name Threads type spin")));
    e.send("isready");
    e.read_until("readyok", S);
    e.send("setoption name Hash value 64");
    e.send("setoption name Threads value 4");
    e.send("setoption name OpcaoQueNaoExiste value 1");
    e.send("isready");
    e.read_until("readyok", S);
    assert!(e.quit().is_empty(), "nada deve ir para o stderr");
}

#[test]
fn position_startpos_com_lances_e_go_depth() {
    let mut e = Engine::start();
    e.send("position startpos moves e2e4 e7e5 g1f3");
    e.send("go depth 3");
    let (lance, lidas) = e.bestmove(S);
    assert!(
        e_legal(
            "rnbqkbnr/pppp1ppp/8/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq - 1 2",
            &lance
        ),
        "{lance}"
    );
    let info = lidas
        .iter()
        .rev()
        .find(|l| l.starts_with("info depth"))
        .expect("há info");
    for campo in ["depth", "score cp", "nodes", "nps", "time", "pv"] {
        assert!(info.contains(campo), "info sem '{campo}': {info}");
    }
    e.quit();
}

#[test]
fn position_fen_aceita_4_5_e_6_campos() {
    for fen in [
        "4k3/8/8/8/8/8/8/4K2R w K -",
        "4k3/8/8/8/8/8/8/4K2R w K - 0",
        "4k3/8/8/8/8/8/8/4K2R w K - 0 1",
    ] {
        let mut e = Engine::start();
        e.send(&format!("position fen {fen}"));
        e.send("go depth 2");
        let (lance, _) = e.bestmove(S);
        assert!(
            e_legal("4k3/8/8/8/8/8/8/4K2R w K - 0 1", &lance),
            "{fen}: {lance}"
        );
        e.quit();
    }
}

#[test]
fn position_fen_seguida_de_lances() {
    let mut e = Engine::start();
    e.send("position fen 4k3/8/8/8/8/8/4P3/4K3 w - - moves e2e4 e8d8");
    e.send("go depth 2");
    let (lance, _) = e.bestmove(S);
    assert!(
        e_legal("3k4/8/8/8/4P3/8/8/4K3 w - - 1 2", &lance),
        "{lance}"
    );
    e.quit();
}

#[test]
fn go_nodes_respeita_o_limite() {
    let mut e = Engine::start();
    e.send("position startpos");
    e.send("go nodes 5000");
    let (lance, lidas) = e.bestmove(S);
    assert!(e_legal(INICIAL, &lance));
    let info = lidas
        .iter()
        .rev()
        .find(|l| l.starts_with("info depth"))
        .unwrap();
    let nos: u64 = info
        .split_whitespace()
        .skip_while(|t| *t != "nodes")
        .nth(1)
        .unwrap()
        .parse()
        .unwrap();
    assert!(nos < 20_000, "{nos} nós para limite 5000");
    e.quit();
}

#[test]
fn move_overhead_e_descontado_do_movetime() {
    let mut e = Engine::start();
    e.send("uci");
    let linhas = e.read_until("uciok", S);
    assert!(
        linhas
            .iter()
            .any(|x| x.starts_with("option name Move Overhead type spin")),
        "{linhas:?}"
    );
    e.send("setoption name Move Overhead value 100");
    e.send("position startpos");
    let t = Instant::now();
    e.send("go movetime 200");
    let (lance, _) = e.bestmove(S);
    assert!(e_legal(INICIAL, &lance));
    // Busca por ~100 ms (200 menos 100 de folga): bem antes dos 200 ms pedidos.
    assert!(
        t.elapsed() < Duration::from_millis(170),
        "levou {:?}",
        t.elapsed()
    );
    e.quit();
}

#[test]
fn go_movetime_volta_a_tempo() {
    let mut e = Engine::start();
    e.send("position startpos");
    let t = Instant::now();
    e.send("go movetime 200");
    let (lance, _) = e.bestmove(S);
    assert!(e_legal(INICIAL, &lance));
    assert!(
        t.elapsed() < Duration::from_millis(1500),
        "levou {:?}",
        t.elapsed()
    );
    e.quit();
}

#[test]
fn go_com_relogio_das_brancas_e_das_pretas() {
    let mut e = Engine::start();
    e.send("position startpos");
    let t = Instant::now();
    e.send("go wtime 2000 btime 2000 winc 100 binc 100");
    let (lance, _) = e.bestmove(S);
    assert!(e_legal(INICIAL, &lance));
    assert!(
        t.elapsed() < Duration::from_millis(1500),
        "levou {:?}",
        t.elapsed()
    );
    e.send("position startpos moves e2e4");
    e.send("go wtime 500 btime 500 movestogo 2");
    e.bestmove(S);
    e.quit();
}

#[test]
fn go_infinite_para_com_stop() {
    let mut e = Engine::start();
    e.send("position startpos");
    e.send("go infinite");
    thread::sleep(Duration::from_millis(300));
    e.send("stop");
    let (lance, _) = e.bestmove(S);
    assert!(e_legal(INICIAL, &lance));
    // Outra busca depois do stop funciona.
    e.send("go depth 2");
    e.bestmove(S);
    e.quit();
}

#[test]
fn mate_em_1_aparece_como_score_mate() {
    let mut e = Engine::start();
    e.send("position fen 6k1/5ppp/8/8/8/8/8/R3K3 w - - 0 1");
    e.send("go depth 3");
    let (lance, lidas) = e.bestmove(S);
    assert_eq!(lance, "a1a8");
    assert!(
        lidas.iter().any(|l| l.contains("score mate 1")),
        "{lidas:?}"
    );
    e.quit();
}

#[test]
fn posicao_sem_lance_devolve_bestmove_0000() {
    let mut e = Engine::start();
    e.send("position fen rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3");
    e.send("go depth 3");
    let (lance, _) = e.bestmove(S);
    assert_eq!(lance, "0000");
    e.quit();
}

#[test]
fn ucinewgame_volta_a_posicao_inicial() {
    let mut e = Engine::start();
    e.send("position startpos moves e2e4 e7e5");
    e.send("ucinewgame");
    e.send("go depth 2");
    let (lance, _) = e.bestmove(S);
    assert!(e_legal(INICIAL, &lance), "{lance}");
    e.quit();
}

#[test]
fn eof_depois_de_go_ainda_responde() {
    let mut e = Engine::start();
    e.send("position startpos");
    e.send("go depth 3");
    drop(e.stdin.take());
    let (lance, _) = e.bestmove(S);
    assert!(e_legal(INICIAL, &lance));
}

#[test]
fn entradas_malformadas_nunca_derrubam_o_processo() {
    let mut e = Engine::start();
    let ruins = [
        "",
        "   ",
        "\t\t",
        "banana",
        "position",
        "position fen",
        "position fen garbage",
        "position fen 8/8/8/8/8/8/8/8 w - - 0 1",
        "position fen rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR",
        "position fen 4k3/8/8/8/8/8/8/4K3 w - - 0 1 extra tokens here",
        "position startpos moves e2e5",
        "position startpos moves zzzz",
        "position startpos moves e2e4 e2e4",
        "position startpos moves",
        "position nada",
        "go depth",
        "go depth abc",
        "go depth -5",
        "go depth 99999999999999999999",
        "go nodes",
        "go nodes -1",
        "go movetime x",
        "go wtime",
        "go wtime x btime y",
        "go wtime -100 btime -100",
        "go movetime 0",
        "go searchmoves e2e4 depth 1",
        "setoption",
        "setoption name",
        "setoption name Hash",
        "setoption name Hash value abc",
        "setoption value 5",
        "stop",
        "stop stop stop",
        "ucinewgame ucinewgame",
        "isready extra",
        "uci uci",
        "debug on",
        "ponderhit",
        "register later",
    ];
    for r in ruins {
        e.send(r);
    }
    // Depois de tudo isso, a engine ainda está viva e correta.
    e.send("position startpos");
    e.send("go depth 2");
    // Algumas das linhas acima podem ter disparado buscas válidas (ex.: "go movetime 0"):
    // consome bestmoves até o da busca final.
    e.send("isready");
    let mut vistos = e.read_until("readyok", S);
    while vistos.iter().filter(|l| l.starts_with("bestmove")).count() < 1 {
        vistos.extend(e.read_until("bestmove", S));
    }
    let erros = e.quit();
    assert!(!erros.contains("panicked"), "panic no stderr:\n{erros}");
}

#[test]
fn bytes_invalidos_e_linhas_enormes_nao_derrubam() {
    let mut e = Engine::start();
    e.send_bytes(&[0xff, 0xfe, 0x80, b'u', b'c', b'i', 0xc3]);
    e.send_bytes(b"position startpos moves \xff\xff e2e4");
    let enorme = format!("position startpos moves {}", "e2e4 ".repeat(200_000));
    e.send(&enorme);
    e.send(&"x".repeat(1_000_000));
    e.send("isready");
    e.read_until("readyok", S);
    let erros = e.quit();
    assert!(!erros.contains("panicked"), "{erros}");
}

#[test]
fn go_enquanto_busca_nao_empilha_e_quit_encerra() {
    let mut e = Engine::start();
    e.send("position startpos");
    e.send("go infinite");
    e.send("go infinite"); // ignorado: já está buscando
    thread::sleep(Duration::from_millis(100));
    e.send("quit"); // encerra mesmo com a busca em andamento
    let inicio = Instant::now();
    loop {
        if let Some(st) = e.child.try_wait().unwrap() {
            assert!(st.success());
            break;
        }
        assert!(
            inicio.elapsed() < Duration::from_secs(5),
            "quit não encerrou a busca"
        );
        thread::sleep(Duration::from_millis(10));
    }
}

fn campo_info(linha: &str, nome: &str) -> u64 {
    linha
        .split_whitespace()
        .skip_while(|t| *t != nome)
        .nth(1)
        .unwrap()
        .parse()
        .unwrap()
}

/// Busca com nós fixos e devolve (lance, nós da última linha info).
fn busca_nos(e: &mut Engine, nos: u64) -> (String, u64, u64) {
    e.send(&format!("go nodes {nos}"));
    let (lance, lidas) = e.bestmove(S);
    let info = lidas
        .iter()
        .rev()
        .find(|l| l.starts_with("info depth"))
        .unwrap();
    (
        lance,
        campo_info(info, "nodes"),
        campo_info(info, "hashfull"),
    )
}

#[test]
fn opcao_hash_funciona_e_info_traz_hashfull() {
    let mut e = Engine::start();
    e.send("uci");
    let linhas = e.read_until("uciok", S);
    assert!(
        linhas
            .iter()
            .any(|x| x.starts_with("option name Hash type spin default 16")),
        "{linhas:?}"
    );
    e.send("setoption name Hash value 1");
    e.send("position startpos");
    let (lance, _, cheio) = busca_nos(&mut e, 200_000);
    assert!(e_legal(INICIAL, &lance));
    assert!(cheio > 0, "hashfull deveria subir com 1 MB e 200 mil nós");
    // aumentar a tabela esvazia: a mesma busca com 64 MB ocupa menos permil
    e.send("setoption name Hash value 64");
    e.send("isready");
    e.read_until("readyok", S);
    let (_, _, cheio64) = busca_nos(&mut e, 200_000);
    assert!(
        cheio64 < cheio,
        "{cheio64} (64 MB) deveria ser < {cheio} (1 MB)"
    );
    e.quit();
}

#[test]
fn ucinewgame_limpa_a_tabela_e_a_busca_se_repete() {
    let mut e = Engine::start();
    e.send("position startpos");
    let a = busca_nos(&mut e, 50_000);
    // sem limpar, a tabela cheia da busca anterior muda o caminho (menos nós ou outro valor)
    e.send("ucinewgame");
    e.send("position startpos");
    let b = busca_nos(&mut e, 50_000);
    assert_eq!(
        (a.0, a.1),
        (b.0, b.1),
        "após ucinewgame a busca tem de se repetir igual"
    );
    e.quit();
}
