//! Ferramenta de linha de comando da fase 1.
//!
//!   xadrez perft <profundidade> [FEN]      total de posições e velocidade
//!   xadrez divide <profundidade> [FEN]     contagem por lance inicial
//!   xadrez perft-batch <profundidade>      lê FENs da entrada padrão, uma contagem por linha
//!   xadrez search <profundidade> [FEN]     melhor lance, valor (cp, de quem joga), nós e nós/s
//!
//! Sem FEN, usa a posição inicial.

use std::io::{self, BufRead, Write};
use std::time::Instant;
use xadrez::search::search;
use xadrez::{perft, perft_divide, Board, Game, START_FEN};

fn usage() -> ! {
    eprintln!("uso: xadrez <perft|divide|perft-batch> <profundidade> [FEN]");
    std::process::exit(2);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 2 {
        usage();
    }
    let depth: u32 = args[1].parse().unwrap_or_else(|_| usage());
    let fen = if args.len() > 2 {
        args[2..].join(" ")
    } else {
        START_FEN.to_string()
    };

    match args[0].as_str() {
        "perft" => {
            let mut board = Board::from_fen(&fen).unwrap_or_else(|e| {
                eprintln!("FEN inválida: {e}");
                std::process::exit(2);
            });
            let t = Instant::now();
            let nodes = perft(&mut board, depth);
            let secs = t.elapsed().as_secs_f64();
            println!("{nodes}");
            eprintln!(
                "{:.3}s, {:.1} M nós/s",
                secs,
                nodes as f64 / secs.max(1e-9) / 1e6
            );
        }
        "divide" => {
            let mut board = Board::from_fen(&fen).unwrap_or_else(|e| {
                eprintln!("FEN inválida: {e}");
                std::process::exit(2);
            });
            let mut total = 0;
            let mut rows: Vec<(String, u64)> = perft_divide(&mut board, depth)
                .into_iter()
                .map(|(m, n)| (m.to_uci(), n))
                .collect();
            rows.sort();
            for (m, n) in &rows {
                println!("{m}: {n}");
                total += n;
            }
            println!("\nlances: {}  nós: {total}", rows.len());
        }
        "search" => {
            let mut game = Game::from_fen(&fen).unwrap_or_else(|e| {
                eprintln!("FEN inválida: {e}");
                std::process::exit(2);
            });
            let t = Instant::now();
            let r = search(&mut game, depth);
            let secs = t.elapsed().as_secs_f64();
            let best = r.best.map_or("(nenhum)".to_string(), |m| m.to_uci());
            println!(
                "profundidade {depth}  lance {best}  valor {} cp  nós {}  {:.3}s  {:.2} M nós/s",
                r.score,
                r.nodes,
                secs,
                r.nodes as f64 / secs.max(1e-9) / 1e6
            );
        }
        "perft-batch" => {
            let stdin = io::stdin();
            let mut out = io::BufWriter::new(io::stdout());
            for line in stdin.lock().lines() {
                let line = line.expect("erro de leitura");
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                match Board::from_fen(line) {
                    Ok(mut b) => writeln!(out, "{}", perft(&mut b, depth)).unwrap(),
                    Err(e) => writeln!(out, "erro: {e}").unwrap(),
                }
            }
        }
        _ => usage(),
    }
}
