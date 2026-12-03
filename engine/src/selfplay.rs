//! Autojogo: a engine joga contra ela mesma e grava as partidas em PGN e os eventos em
//! `events.jsonl` (esquema em docs/08_EVENTOS.md).
//!
//! Como a busca é determinística, duas cópias idênticas jogariam sempre a mesma partida. A
//! variedade vem dos primeiros `random_plies` lances, sorteados a partir da semente. O resto é
//! busca com limite de nós (regra 8 do CLAUDE.md): a mesma semente repete as mesmas partidas.

use crate::board::START_FEN;
use crate::game::{DrawReason, Game};
use crate::play::Rng;
use crate::search::{search_iterative, Limits, MATE};
use crate::types::{Color, Move};
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::PathBuf;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

pub struct SelfplayConfig {
    pub games: u32,
    pub limits: Limits,
    pub seed: u64,
    /// Lances sorteados no início de cada partida, para variar a abertura.
    pub random_plies: u32,
    pub max_plies: usize,
    /// Pasta-mãe; a corrida grava em `<out_dir>/<run_id>/`.
    pub out_dir: PathBuf,
    pub run_id: String,
    /// Hash curto do commit, para reproduzir a corrida (regra 7 do CLAUDE.md).
    pub commit: String,
}

#[derive(Debug, Default)]
pub struct Summary {
    pub games: u32,
    pub white_wins: u32,
    pub black_wins: u32,
    pub draws: u32,
}

/// Escapa uma string para JSON.
fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Data e hora UTC do instante atual: (ano, mês, dia, hora, minuto, segundo).
fn utc_now() -> (i64, u32, u32, u32, u32, u32) {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs()) as i64;
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400) as u32;
    // Dias desde 1970-01-01 para data civil (algoritmo de Howard Hinnant, domínio público).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d, rem / 3600, rem % 3600 / 60, rem % 60)
}

fn timestamp() -> String {
    let (y, m, d, h, mi, s) = utc_now();
    format!("{y:04}-{m:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

/// Escritor de eventos: numera (`seq`) e carimba (`ts`) cada linha.
struct Events {
    w: BufWriter<File>,
    run: String,
    seq: u64,
}

impl Events {
    /// `fields` já vem em JSON (sem chaves externas), por exemplo `"game":"g1","ply":3`.
    fn emit(&mut self, kind: &str, fields: &str) -> io::Result<()> {
        let sep = if fields.is_empty() { "" } else { "," };
        writeln!(
            self.w,
            "{{\"v\":1,\"type\":\"{kind}\",\"run\":{},\"seq\":{},\"ts\":\"{}\"{sep}{fields}}}",
            json_str(&self.run),
            self.seq,
            timestamp()
        )?;
        self.seq += 1;
        Ok(())
    }
}

/// Identificador padrão da corrida: data, hora UTC e tipo (`20261202-193012-selfplay`).
pub fn default_run_id() -> String {
    let (y, m, d, h, mi, sec) = utc_now();
    format!("{y:04}{m:02}{d:02}-{h:02}{mi:02}{sec:02}-selfplay")
}

fn result_text(winner: Option<Color>) -> &'static str {
    match winner {
        Some(Color::White) => "1-0",
        Some(Color::Black) => "0-1",
        None => "1/2-1/2",
    }
}

/// Quebra o texto dos lances em linhas de até 80 colunas, como o PGN recomenda.
fn wrap(text: &str) -> String {
    let mut out = String::new();
    let mut line = 0;
    for tok in text.split(' ') {
        if line + tok.len() + 1 > 80 && line > 0 {
            out.push('\n');
            line = 0;
        } else if line > 0 {
            out.push(' ');
            line += 1;
        }
        out.push_str(tok);
        line += tok.len();
    }
    out
}

/// Joga `config.games` partidas e grava os arquivos. Devolve o resumo.
pub fn run(config: &SelfplayConfig) -> io::Result<Summary> {
    let dir = config.out_dir.join(&config.run_id);
    fs::create_dir_all(&dir)?;
    let mut events = Events {
        w: BufWriter::new(File::create(dir.join("events.jsonl"))?),
        run: config.run_id.clone(),
        seq: 0,
    };
    let mut pgn = BufWriter::new(File::create(dir.join("games.pgn"))?);
    let engine_name = format!("Engine_Xadrez {}", env!("CARGO_PKG_VERSION"));

    events.emit(
        "run_start",
        &format!(
            "\"commit\":{},\"data_hash\":null,\"config\":{{\"games\":{},\"max_depth\":{},\"max_nodes\":{},\"random_plies\":{},\"max_plies\":{}}},\"seed\":{},\"engine\":{},\"purpose\":\"selfplay\"",
            json_str(&config.commit),
            config.games,
            config.limits.max_depth,
            config.limits.max_nodes,
            config.random_plies,
            config.max_plies,
            config.seed,
            json_str(&engine_name)
        ),
    )?;

    let mut summary = Summary::default();
    let (mut total_nodes, mut total_ms, mut total_plies) = (0u64, 0u64, 0u64);

    for i in 0..config.games {
        let gid = format!("g{}", i + 1);
        let mut game = Game::from_fen(START_FEN).expect("FEN inicial é válida");
        let mut rng = Rng((config
            .seed
            .wrapping_add(u64::from(i))
            .wrapping_mul(0x9E37_79B9_7F4A_7C15))
            | 1);
        events.emit(
            "game_start",
            &format!(
                "\"game\":{},\"white\":{n},\"black\":{n},\"start_fen\":{},\"tc\":{{\"nodes\":{}}},\"opening\":\"random {} plies\"",
                json_str(&gid),
                json_str(START_FEN),
                config.limits.max_nodes,
                config.random_plies,
                n = json_str(&engine_name)
            ),
        )?;

        let mut san_moves: Vec<String> = Vec::new();
        let mut ply = 0usize;
        let (winner, reason): (Option<Color>, &str) = loop {
            let legal = game.board.legal_moves();
            if legal.is_empty() {
                break if game.board.in_check() {
                    (Some(game.side().flip()), "mate")
                } else {
                    (None, "stalemate")
                };
            }
            if let Some(r) = game.draw_reason() {
                break (
                    None,
                    match r {
                        DrawReason::Repetition => "repetition",
                        DrawReason::FiftyMoves => "fifty",
                        DrawReason::InsufficientMaterial => "material",
                    },
                );
            }
            if ply >= config.max_plies {
                break (None, "max_plies");
            }

            let t = Instant::now();
            let (m, detail): (Move, String) = if (ply as u32) < config.random_plies {
                let m = legal.as_slice()[(rng.next_u64() % legal.len() as u64) as usize];
                (m, "\"source\":\"random\"".to_string())
            } else {
                let r = search_iterative(&mut game, config.limits);
                let m = r.best.expect("há lance legal");
                total_nodes += r.nodes;
                let score = if r.score.abs() > MATE - 100 {
                    let moves = (MATE - r.score.abs() + 1) / 2;
                    format!("\"mate\":{}", if r.score > 0 { moves } else { -moves })
                } else {
                    format!("\"cp\":{}", r.score)
                };
                let pv: Vec<String> = r.pv.iter().map(|x| format!("\"{}\"", x.to_uci())).collect();
                (
                    m,
                    format!(
                        "\"source\":\"engine\",{score},\"depth\":{},\"nodes\":{},\"pv\":[{}]",
                        r.depth,
                        r.nodes,
                        pv.join(",")
                    ),
                )
            };
            let ms = t.elapsed().as_millis() as u64;
            if (ply as u32) >= config.random_plies {
                total_ms += ms;
            }

            let san = game.board.san(m);
            san_moves.push(san.clone());
            game.play(m);
            ply += 1;
            total_plies += 1;
            events.emit(
                "move",
                &format!(
                    "\"game\":{},\"ply\":{ply},\"uci\":\"{}\",\"san\":{},\"fen_after\":{},{detail},\"time_ms\":{ms}",
                    json_str(&gid),
                    m.to_uci(),
                    json_str(&san),
                    json_str(&game.board.to_fen())
                ),
            )?;
        };

        let result = result_text(winner);
        events.emit(
            "game_end",
            &format!(
                "\"game\":{},\"result\":\"{result}\",\"reason\":\"{reason}\",\"plies\":{ply}",
                json_str(&gid)
            ),
        )?;
        match winner {
            Some(Color::White) => summary.white_wins += 1,
            Some(Color::Black) => summary.black_wins += 1,
            None => summary.draws += 1,
        }
        summary.games += 1;
        events.emit(
            "counters",
            &format!(
                "\"nps\":{},\"positions\":{total_plies},\"games\":{},\"wins\":{},\"draws\":{},\"losses\":{}",
                total_nodes * 1000 / total_ms.max(1),
                summary.games,
                summary.white_wins,
                summary.draws,
                summary.black_wins
            ),
        )?;

        let (y, m, d, ..) = utc_now();
        let mut text = String::new();
        for (k, san) in san_moves.iter().enumerate() {
            if k % 2 == 0 {
                text.push_str(&format!("{}. ", k / 2 + 1));
            }
            text.push_str(san);
            text.push(' ');
        }
        text.push_str(result);
        writeln!(pgn, "[Event \"Engine_Xadrez autojogo\"]")?;
        writeln!(pgn, "[Site \"local\"]")?;
        writeln!(pgn, "[Date \"{y:04}.{m:02}.{d:02}\"]")?;
        writeln!(pgn, "[Round \"{}\"]", i + 1)?;
        writeln!(pgn, "[White \"{engine_name}\"]")?;
        writeln!(pgn, "[Black \"{engine_name}\"]")?;
        writeln!(pgn, "[Result \"{result}\"]")?;
        writeln!(pgn, "[Termination \"{reason}\"]")?;
        writeln!(pgn, "[TimeControl \"nodes {}\"]", config.limits.max_nodes)?;
        writeln!(pgn, "\n{}\n", wrap(&text))?;
    }
    events.w.flush()?;
    pgn.flush()?;
    Ok(summary)
}
