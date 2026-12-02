//! Ferramenta de linha de comando da fase 1.
//!
//!   xadrez perft <profundidade> [FEN]      total de posições e velocidade
//!   xadrez divide <profundidade> [FEN]     contagem por lance inicial
//!   xadrez perft-batch <profundidade>      lê FENs da entrada padrão, uma contagem por linha
//!   xadrez search <profundidade> [FEN]     melhor lance, valor (cp, de quem joga), nós e nós/s
//!   xadrez play-random <partidas> <nós> [semente]
//!                                          engine contra jogador aleatório (cores alternadas);
//!                                          com 1 partida, mostra o tabuleiro a cada lance
//!   xadrez selfplay <partidas> <nós> [semente] [--out PASTA] [--run-id ID]
//!                   [--random-plies N] [--max-plies N]
//!                                          engine contra ela mesma; grava games.pgn e
//!                                          events.jsonl em PASTA/ID (padrão: runs/<data>-selfplay)
//!
//! Sem FEN, usa a posição inicial. Sem argumentos, fala o protocolo UCI (é como GUIs e o
//! fastchess usam a engine).

use std::io::{self, BufRead, Write};
use std::time::Instant;
use xadrez::play::{play_vs_random_with, Outcome, PlayConfig};
use xadrez::search::{search, Limits};
use xadrez::selfplay::{self, SelfplayConfig};
use xadrez::{perft, perft_divide, Board, Color, Game, START_FEN};

fn usage() -> ! {
    eprintln!("uso: xadrez <perft|divide|perft-batch> <profundidade> [FEN]");
    std::process::exit(2);
}

/// Desenha o tabuleiro em texto, brancas embaixo.
fn print_board(board: &Board) {
    for rank in (0..8u8).rev() {
        let mut line = format!("{} ", rank + 1);
        for file in 0..8u8 {
            let c = board.piece_on(rank * 8 + file).map_or('.', |p| p.to_char());
            line.push(c);
            line.push(' ');
        }
        println!("{line}");
    }
    println!(
        "  a b c d e f g h
"
    );
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Sem argumentos (ou com `uci`), fala UCI pela entrada e saída padrão, como uma engine.
    if args.is_empty() || args[0] == "uci" {
        xadrez::uci::run(io::stdin().lock(), Box::new(io::stdout()));
        return;
    }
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
        "selfplay" => {
            let nodes: u64 = args
                .get(2)
                .and_then(|s| s.parse().ok())
                .unwrap_or_else(|| usage());
            // Argumentos: o 3º posicional é a semente; o resto são opções `--nome valor`.
            let mut seed = 1u64;
            let (mut out, mut run_id) = (String::from("runs"), None::<String>);
            let (mut random_plies, mut max_plies) = (6u32, 400usize);
            let mut i = 3;
            while i < args.len() {
                let value = args.get(i + 1);
                match (args[i].as_str(), value) {
                    ("--out", Some(v)) => out = v.clone(),
                    ("--run-id", Some(v)) => run_id = Some(v.clone()),
                    ("--random-plies", Some(v)) => {
                        random_plies = v.parse().unwrap_or_else(|_| usage())
                    }
                    ("--max-plies", Some(v)) => max_plies = v.parse().unwrap_or_else(|_| usage()),
                    (n, _) if i == 3 && !n.starts_with("--") => {
                        seed = n.parse().unwrap_or_else(|_| usage());
                        i += 1;
                        continue;
                    }
                    _ => usage(),
                }
                i += 2;
            }
            // Hash do commit para reproduzir a corrida (regra 7 do CLAUDE.md); sem git, "unknown".
            let commit = std::process::Command::new("git")
                .args(["rev-parse", "--short", "HEAD"])
                .output()
                .ok()
                .filter(|o| o.status.success())
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
                .unwrap_or_else(|| "unknown".to_string());
            let run_id = run_id.unwrap_or_else(selfplay::default_run_id);
            let config = SelfplayConfig {
                games: depth,
                limits: Limits {
                    max_depth: 8,
                    max_nodes: nodes,
                },
                seed,
                random_plies,
                max_plies,
                out_dir: out.into(),
                run_id,
                commit,
            };
            let t = Instant::now();
            match selfplay::run(&config) {
                Ok(r) => println!(
                    "{} partidas em {:.1}s: {} vitórias das brancas, {} das pretas, {} empates
saída: {}",
                    r.games,
                    t.elapsed().as_secs_f64(),
                    r.white_wins,
                    r.black_wins,
                    r.draws,
                    config.out_dir.join(&config.run_id).display()
                ),
                Err(e) => {
                    eprintln!("erro ao gravar a corrida: {e}");
                    std::process::exit(1);
                }
            }
        }
        "play-random" => {
            let nodes: u64 = args
                .get(2)
                .and_then(|s| s.parse().ok())
                .unwrap_or_else(|| usage());
            let seed0: u64 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(1);
            let config = PlayConfig {
                limits: Limits {
                    max_depth: 8,
                    max_nodes: nodes,
                },
                max_plies: 400,
            };
            let (mut wins, mut draws, mut losses, mut illegal) = (0, 0, 0, 0);
            for i in 0..depth as u64 {
                let engine = if i % 2 == 0 {
                    Color::White
                } else {
                    Color::Black
                };
                let verbose = depth == 1;
                let r = play_vs_random_with(engine, &config, seed0 + i, |game, m| {
                    if verbose {
                        println!("{}", m.to_uci());
                        print_board(&game.board);
                    }
                });
                illegal += r.illegal_moves;
                let label = match r.outcome {
                    Outcome::Win(c) if c == engine => {
                        wins += 1;
                        "engine vence".to_string()
                    }
                    Outcome::Win(_) => {
                        losses += 1;
                        "engine PERDE".to_string()
                    }
                    other => {
                        draws += 1;
                        format!("{other:?}")
                    }
                };
                let cor = if engine == Color::White {
                    "brancas"
                } else {
                    "pretas"
                };
                println!(
                    "partida {:>3}: engine {cor:<7} {label} em {} plies",
                    i + 1,
                    r.plies
                );
            }
            println!(
                "
{} partidas: {wins} vitórias, {draws} empates, {losses} derrotas, {illegal} lances ilegais",
                depth
            );
            if wins != depth as u64 || illegal > 0 {
                std::process::exit(1);
            }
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
