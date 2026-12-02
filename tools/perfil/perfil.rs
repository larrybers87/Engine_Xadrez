//! Harness TEMPORÁRIO de perfil (não está no repositório).
use std::time::Instant;
use xadrez::prof;
use xadrez::search::{search_iterative, Limits};
use xadrez::{Board, Game};

const POSICOES: [(&str, &str, u32); 5] = [
    ("inicial", "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1", 7),
    ("kiwipete", "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1", 5),
    ("final-torres", "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1", 9),
    ("tatica", "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1", 5),
    ("meio-jogo", "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10", 6),
];

fn tsc_hz() -> f64 {
    let t = Instant::now();
    let c0 = unsafe { core::arch::x86_64::_rdtsc() };
    while t.elapsed().as_millis() < 300 {}
    let c1 = unsafe { core::arch::x86_64::_rdtsc() };
    (c1 - c0) as f64 / t.elapsed().as_secs_f64()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let reps: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(3);
    let hz = tsc_hz();
    // custo de um par enter/exit vazio (ciclos), para estimar o viés da instrumentação
    prof::reset();
    let n = 2_000_000u64;
    let t = Instant::now();
    for _ in 0..n {
        let _g = prof::enter(prof::DRAW);
    }
    let scope_cycles = t.elapsed().as_secs_f64() * hz / n as f64;
    println!("TSC {:.0} MHz; custo de um enter/exit vazio: {:.1} ciclos", hz / 1e6, scope_cycles);
    let mut total_acc = [0f64; prof::N];
    let mut total_calls = [0f64; prof::N];
    let mut total_cycles = 0f64;
    let mut total_nodes = 0u64;
    for (nome, fen, depth) in POSICOES {
        let mut tempos = vec![];
        let mut nodes = 0;
        let mut frac_runs: Vec<[f64; prof::N]> = vec![];
        for _ in 0..reps {
            let mut game = Game::new(Board::from_fen(fen).unwrap());
            prof::reset();
            let t = Instant::now();
            let r = search_iterative(&mut game, Limits { max_depth: depth, max_nodes: u64::MAX });
            let dt = t.elapsed().as_secs_f64();
            let (acc, calls) = prof::snapshot();
            let tot: u64 = acc.iter().sum();
            nodes = r.nodes;
            tempos.push(dt);
            let mut fr = [0f64; prof::N];
            for i in 0..prof::N {
                fr[i] = acc[i] as f64 / tot as f64;
                total_acc[i] += acc[i] as f64;
                total_calls[i] += calls[i] as f64;
            }
            total_cycles += tot as f64;
            total_nodes += r.nodes;
            frac_runs.push(fr);
        }
        let media = tempos.iter().sum::<f64>() / reps as f64;
        let dp = (tempos.iter().map(|t| (t - media).powi(2)).sum::<f64>() / reps as f64).sqrt();
        print!("{nome:13} prof {depth} nós {nodes:>9} tempo {:.3}s ±{:.3} ({:.2} Mnós/s) |", media, dp, nodes as f64 / media / 1e6);
        for i in 0..prof::N {
            let m = frac_runs.iter().map(|f| f[i]).sum::<f64>() / reps as f64;
            let s = (frac_runs.iter().map(|f| (f[i] - m).powi(2)).sum::<f64>() / reps as f64).sqrt();
            print!(" {:.1}±{:.1}%", m * 100.0, s * 100.0);
        }
        println!();
    }
    println!("\nCategorias: {:?}", prof::NAMES);
    println!("\nAGREGADO (todas as posições e repetições), nós totais {total_nodes}");
    let mut rows: Vec<(usize, f64)> = (0..prof::N).map(|i| (i, total_acc[i] / total_cycles)).collect();
    rows.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    for (i, f) in rows {
        let calls = total_calls[i];
        // viés: cada enter/exit custa ~scope_cycles, e metade cai dentro da categoria
        let vies = calls * scope_cycles / 2.0 / total_cycles;
        println!(
            "{:30} {:5.1}%  chamadas/nó {:6.1}  ciclos/chamada {:6.1}  (viés estimado até {:.1} pp)",
            prof::NAMES[i], f * 100.0, calls / total_nodes as f64,
            if calls > 0.0 { total_acc[i] / calls } else { 0.0 }, vies * 100.0
        );
    }
}
