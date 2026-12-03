//! Protocolo UCI (Universal Chess Interface): o texto que GUIs e `fastchess` usam para falar
//! com uma engine, linha por linha, pela entrada e saída padrão.
//!
//! Regras de robustez: entrada inválida **nunca** derruba o processo. Comando desconhecido é
//! ignorado (o protocolo manda isso); comando conhecido com argumento ruim vira uma linha
//! `info string ...` e é ignorado, sem alterar o estado anterior.
//!
//! A busca roda numa thread própria, para `stop` e `isready` serem atendidos durante `go`.
//! A thread só imprime; quem lê a entrada é a thread principal.

use crate::board::START_FEN;
use crate::game::Game;
use crate::search::{search_iterative_tt, Control, Limits, SearchResult, MATE};
use crate::tt::TranspositionTable;
use crate::types::Move;
use std::io::{BufRead, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

pub const NAME: &str = concat!("Engine_Xadrez ", env!("CARGO_PKG_VERSION"));
pub const AUTHOR: &str = "projeto Engine_Xadrez";

/// Profundidade máxima aceita (limite da tabela da variante principal).
const MAX_DEPTH: u32 = 63;

type Out = Arc<Mutex<Box<dyn Write + Send>>>;

fn say(out: &Out, line: &str) {
    if let Ok(mut w) = out.lock() {
        let _ = writeln!(w, "{line}");
        let _ = w.flush();
    }
}

/// Posição atual: FEN de partida mais os lances jogados a partir dela. A busca reconstrói o
/// `Game` a partir disto, o que dá a ela o histórico completo para a regra de repetição.
#[derive(Clone)]
struct Position {
    start_fen: String,
    moves: Vec<Move>,
}

impl Position {
    fn startpos() -> Position {
        Position {
            start_fen: START_FEN.to_string(),
            moves: Vec::new(),
        }
    }

    fn to_game(&self) -> Game {
        let mut g = Game::from_fen(&self.start_fen).expect("FEN já validada");
        for &m in &self.moves {
            g.play(m);
        }
        g
    }
}

/// `position startpos|fen <FEN> [moves m1 m2 ...]`. Aceita FEN com 4, 5 ou 6 campos
/// (completa meio-lance 0 e lance 1). Devolve erro em texto, sem mexer no estado.
fn parse_position(tokens: &[&str]) -> Result<Position, String> {
    let (fen, mut i) = match tokens.get(1).copied() {
        Some("startpos") => (START_FEN.to_string(), 2),
        Some("fen") => {
            let fim = tokens
                .iter()
                .skip(2)
                .position(|t| *t == "moves")
                .map_or(tokens.len(), |p| p + 2);
            let campos = &tokens[2..fim];
            let fen = match campos.len() {
                4 => format!("{} 0 1", campos.join(" ")),
                5 => format!("{} 1", campos.join(" ")),
                6 => campos.join(" "),
                n => return Err(format!("FEN precisa de 4 a 6 campos, recebi {n}")),
            };
            (fen, fim)
        }
        _ => return Err("position espera 'startpos' ou 'fen'".to_string()),
    };
    let mut game = Game::from_fen(&fen).map_err(|e| format!("FEN inválida: {e}"))?;
    let mut moves = Vec::new();
    if tokens.get(i).copied() == Some("moves") {
        i += 1;
        for t in &tokens[i..] {
            let m = game.board.parse_uci(t).ok_or_else(|| {
                format!(
                    "lance ilegal ou inválido '{}'",
                    t.chars().take(12).collect::<String>()
                )
            })?;
            game.play(m);
            moves.push(m);
        }
    } else if i < tokens.len() {
        return Err("esperava 'moves' depois da posição".to_string());
    }
    Ok(Position {
        start_fen: fen,
        moves,
    })
}

#[derive(Default, Debug, PartialEq)]
struct GoParams {
    depth: Option<u32>,
    nodes: Option<u64>,
    movetime: Option<u64>,
    wtime: Option<i64>,
    btime: Option<i64>,
    winc: Option<i64>,
    binc: Option<i64>,
    movestogo: Option<u32>,
    infinite: bool,
}

/// Lê os parâmetros de `go`. Parâmetro numérico inválido rejeita o comando inteiro.
fn parse_go(tokens: &[&str]) -> Result<GoParams, String> {
    fn num<T: std::str::FromStr>(tokens: &[&str], i: usize, nome: &str) -> Result<T, String> {
        tokens
            .get(i + 1)
            .and_then(|t| t.parse().ok())
            .ok_or_else(|| format!("go {nome} espera um número válido"))
    }
    let mut p = GoParams::default();
    let mut i = 1;
    while i < tokens.len() {
        match tokens[i] {
            "depth" => p.depth = Some(num(tokens, i, "depth")?),
            "nodes" => p.nodes = Some(num(tokens, i, "nodes")?),
            "movetime" => p.movetime = Some(num(tokens, i, "movetime")?),
            "wtime" => p.wtime = Some(num(tokens, i, "wtime")?),
            "btime" => p.btime = Some(num(tokens, i, "btime")?),
            "winc" => p.winc = Some(num(tokens, i, "winc")?),
            "binc" => p.binc = Some(num(tokens, i, "binc")?),
            "movestogo" => p.movestogo = Some(num(tokens, i, "movestogo")?),
            "infinite" => {
                p.infinite = true;
                i += 1;
                continue;
            }
            // `searchmoves`, `ponder`, `mate` e palavras desconhecidas: ignorados.
            _ => {
                i += 1;
                continue;
            }
        }
        i += 2;
    }
    Ok(p)
}

/// Tempo (ms) que vale a pena gastar neste lance, ou `None` se não há relógio.
fn time_allotted(p: &GoParams, white_to_move: bool) -> Option<u64> {
    if let Some(mt) = p.movetime {
        return Some(mt);
    }
    let (time, inc) = if white_to_move {
        (p.wtime, p.winc)
    } else {
        (p.btime, p.binc)
    };
    let time = time?.max(0) as u64;
    let inc = inc.unwrap_or(0).max(0) as u64;
    let moves_left = u64::from(p.movestogo.unwrap_or(30).clamp(1, 60));
    let base = time / moves_left + inc * 3 / 4;
    // Nunca gastar mais que 80% do que resta, e deixar uma folga fixa para a comunicação.
    Some(base.min(time * 8 / 10).min(time.saturating_sub(30)).max(1))
}

fn info_line(r: &SearchResult, started: Instant) -> String {
    let ms = started.elapsed().as_millis() as u64;
    let score = if r.score.abs() > MATE - 100 {
        let plies = MATE - r.score.abs();
        let moves = (plies + 1) / 2;
        format!("mate {}", if r.score > 0 { moves } else { -moves })
    } else {
        format!("cp {}", r.score)
    };
    let pv: Vec<String> = r.pv.iter().map(|m| m.to_uci()).collect();
    format!(
        "info depth {} score {} nodes {} nps {} hashfull {} time {} pv {}",
        r.depth,
        score,
        r.nodes,
        r.nodes * 1000 / ms.max(1),
        r.hashfull,
        ms,
        pv.join(" ")
    )
}

struct Searching {
    handle: JoinHandle<()>,
    stop: Arc<AtomicBool>,
    infinite: bool,
}

struct Uci {
    position: Position,
    out: Out,
    searching: Option<Searching>,
    hash_mb: u32,
    /// Tabela de transposição, compartilhada com a thread de busca (que a trava enquanto busca).
    tt: Arc<Mutex<TranspositionTable>>,
    threads: u32,
    overhead_ms: u64,
}

impl Uci {
    fn info_string(&self, text: &str) {
        say(&self.out, &format!("info string {text}"));
    }

    /// Recolhe a thread de busca, se terminou.
    fn reap(&mut self) {
        if self
            .searching
            .as_ref()
            .is_some_and(|s| s.handle.is_finished())
        {
            if let Some(s) = self.searching.take() {
                let _ = s.handle.join();
            }
        }
    }

    fn stop_and_wait(&mut self) {
        if let Some(s) = self.searching.take() {
            s.stop.store(true, Ordering::Relaxed);
            let _ = s.handle.join();
        }
    }

    fn cmd_go(&mut self, tokens: &[&str]) {
        self.reap();
        if self.searching.is_some() {
            self.info_string("já existe uma busca em andamento; comando go ignorado");
            return;
        }
        let params = match parse_go(tokens) {
            Ok(p) => p,
            Err(e) => {
                self.info_string(&e);
                return;
            }
        };
        let game = self.position.to_game();
        let white = game.side() == crate::types::Color::White;
        // `go movetime X` é um teto firme para quem mede o relógio (fastchess): descontamos a
        // folga de comunicação. Com relógio (wtime/btime) a folga já está em `time_allotted`.
        let allot = time_allotted(&params, white).map(|ms| {
            if params.movetime.is_some() {
                ms.saturating_sub(self.overhead_ms).max(1)
            } else {
                ms
            }
        });
        let no_limit = params.depth.is_none() && params.nodes.is_none() && allot.is_none();
        let started = Instant::now();
        let stop = Arc::new(AtomicBool::new(false));
        let control = Control {
            stop: Some(stop.clone()),
            hard_deadline: allot.map(|ms| started + Duration::from_millis(ms)),
            soft_deadline: allot.map(|ms| started + Duration::from_millis(ms * 6 / 10)),
        };
        let limits = Limits {
            max_depth: params.depth.unwrap_or(MAX_DEPTH).min(MAX_DEPTH),
            max_nodes: params.nodes.unwrap_or(u64::MAX),
        };
        let out = self.out.clone();
        let tt = self.tt.clone();
        let handle = thread::spawn(move || {
            let mut game = game;
            let mut tt = tt.lock().unwrap_or_else(|e| e.into_inner());
            let res = search_iterative_tt(&mut game, limits, &control, &mut tt, &mut |r| {
                say(&out, &info_line(r, started));
            });
            drop(tt);
            let line = match res.best {
                Some(m) => match res.pv.get(1) {
                    Some(p) => format!("bestmove {} ponder {}", m.to_uci(), p.to_uci()),
                    None => format!("bestmove {}", m.to_uci()),
                },
                None => "bestmove 0000".to_string(),
            };
            say(&out, &line);
        });
        self.searching = Some(Searching {
            handle,
            stop,
            infinite: params.infinite || no_limit,
        });
    }

    fn cmd_setoption(&mut self, tokens: &[&str]) {
        let value_at = tokens.iter().position(|t| *t == "value");
        let name_end = value_at.unwrap_or(tokens.len());
        if tokens.get(1).copied() != Some("name") || name_end <= 2 {
            self.info_string("setoption espera 'name <nome> [value <valor>]'");
            return;
        }
        let name = tokens[2..name_end].join(" ").to_lowercase();
        let value = value_at.map(|v| tokens[v + 1..].join(" "));
        match name.as_str() {
            "hash" | "threads" => match value.as_deref().and_then(|v| v.parse::<u32>().ok()) {
                Some(v) if name == "hash" => {
                    self.reap();
                    if self.searching.is_some() {
                        self.info_string("Hash ignorado durante a busca");
                    } else {
                        self.hash_mb = v.clamp(1, 4096);
                        let mut tt = self.tt.lock().unwrap_or_else(|e| e.into_inner());
                        tt.resize(self.hash_mb as usize);
                    }
                }
                Some(v) => self.threads = v.clamp(1, 1),
                None => self.info_string("valor inválido para a opção"),
            },
            "ttdiag" => match value.as_deref().and_then(|v| v.parse::<u8>().ok()) {
                Some(v) => {
                    self.reap();
                    if self.searching.is_none() {
                        self.tt.lock().unwrap_or_else(|e| e.into_inner()).diag_mode = v.min(2);
                    }
                }
                None => self.info_string("valor inválido para a opção"),
            },
            "move overhead" => match value.as_deref().and_then(|v| v.parse::<u64>().ok()) {
                Some(v) => self.overhead_ms = v.min(5000),
                None => self.info_string("valor inválido para a opção"),
            },
            _ => self.info_string(&format!("opção desconhecida ignorada: {name}")),
        }
    }

    /// Trata uma linha. Devolve `false` quando é hora de sair.
    fn handle(&mut self, line: &str) -> bool {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        match tokens.first().copied() {
            None => {}
            Some("uci") => {
                say(&self.out, &format!("id name {NAME}"));
                say(&self.out, &format!("id author {AUTHOR}"));
                say(
                    &self.out,
                    "option name Hash type spin default 16 min 1 max 4096",
                );
                say(
                    &self.out,
                    "option name Threads type spin default 1 min 1 max 1",
                );
                say(
                    &self.out,
                    "option name Move Overhead type spin default 10 min 0 max 5000",
                );
                say(
                    &self.out,
                    "option name TTDiag type spin default 0 min 0 max 2",
                );
                say(&self.out, "uciok");
            }
            Some("isready") => say(&self.out, "readyok"),
            Some("ucinewgame") => {
                self.stop_and_wait();
                self.position = Position::startpos();
                self.tt.lock().unwrap_or_else(|e| e.into_inner()).clear();
            }
            Some("position") => {
                self.reap();
                if self.searching.is_some() {
                    self.info_string("position ignorado durante a busca");
                } else {
                    match parse_position(&tokens) {
                        Ok(p) => self.position = p,
                        Err(e) => self.info_string(&e),
                    }
                }
            }
            Some("go") => self.cmd_go(&tokens),
            Some("stop") => self.stop_and_wait(),
            Some("setoption") => self.cmd_setoption(&tokens),
            Some("quit") => {
                self.stop_and_wait();
                return false;
            }
            Some(_) => {} // desconhecido: ignorado, como manda o protocolo
        }
        true
    }
}

/// Laço principal: lê comandos de `input` até `quit` ou fim da entrada.
pub fn run(mut input: impl BufRead, output: Box<dyn Write + Send>) {
    let mut uci = Uci {
        position: Position::startpos(),
        out: Arc::new(Mutex::new(output)),
        searching: None,
        hash_mb: 16,
        tt: Arc::new(Mutex::new(TranspositionTable::new(16))),
        threads: 1,
        overhead_ms: 10,
    };
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match input.read_until(b'\n', &mut buf) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        // Bytes que não são UTF-8 viram U+FFFD em vez de derrubar o processo.
        let line = String::from_utf8_lossy(&buf);
        if !uci.handle(&line) {
            return;
        }
    }
    // Fim da entrada: uma busca com limite termina e responde; uma infinita é parada.
    if let Some(s) = uci.searching.take() {
        if s.infinite {
            s.stop.store(true, Ordering::Relaxed);
        }
        let _ = s.handle.join();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toks(s: &str) -> Vec<&str> {
        s.split_whitespace().collect()
    }

    #[test]
    fn go_le_parametros_e_rejeita_numero_invalido() {
        let p = parse_go(&toks(
            "go wtime 1000 btime 900 winc 10 binc 20 movestogo 5 depth 7",
        ))
        .unwrap();
        assert_eq!(
            (p.wtime, p.btime, p.winc, p.binc),
            (Some(1000), Some(900), Some(10), Some(20))
        );
        assert_eq!((p.movestogo, p.depth), (Some(5), Some(7)));
        assert!(parse_go(&toks("go depth abc")).is_err());
        assert!(parse_go(&toks("go depth")).is_err());
        assert!(parse_go(&toks("go nodes -1")).is_err());
        assert!(parse_go(&toks("go infinite")).unwrap().infinite);
        assert!(parse_go(&toks("go ponder searchmoves e2e4 mate 3")).is_ok());
    }

    #[test]
    fn tempo_nunca_passa_do_que_resta() {
        for time in [0i64, 1, 10, 50, 500, 60_000, 3_600_000] {
            let p = GoParams {
                wtime: Some(time),
                winc: Some(5_000),
                ..Default::default()
            };
            let t = time_allotted(&p, true).unwrap();
            assert!(t <= (time as u64).max(1), "{t} para {time}");
        }
        assert_eq!(time_allotted(&GoParams::default(), true), None);
        let p = GoParams {
            movetime: Some(123),
            ..Default::default()
        };
        assert_eq!(time_allotted(&p, false), Some(123));
    }

    #[test]
    fn position_completa_fen_de_4_e_5_campos() {
        let p = parse_position(&toks("position fen 4k3/8/8/8/8/8/8/4K2R w K -")).unwrap();
        assert!(p.start_fen.ends_with("w K - 0 1"));
        let p = parse_position(&toks("position fen 4k3/8/8/8/8/8/8/4K2R w K - 7")).unwrap();
        assert!(p.start_fen.ends_with("w K - 7 1"));
        assert!(parse_position(&toks("position fen 4k3/8/8/8/8/8/8/4K2R w")).is_err());
        assert!(parse_position(&toks("position startpos moves e2e5")).is_err());
        assert!(
            parse_position(&toks("position startpos moves e2e4 e7e5"))
                .unwrap()
                .moves
                .len()
                == 2
        );
    }
}
