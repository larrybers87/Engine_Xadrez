//! Utilidades compartilhadas pelos testes de avaliação e busca.
#![allow(dead_code)]

use xadrez::Board;

pub const CANONICAS: [&str; 6] = [
    "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
    "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
    "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
    "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
    "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
    "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10",
];

/// Gerador pseudoaleatório determinístico (xorshift64*), para testes reproduzíveis.
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
}

/// `n` FEN variadas: passeios aleatórios de até 80 lances a partir das posições canônicas.
/// Só devolve posições em que o jogo não acabou.
pub fn posicoes_aleatorias(n: usize, seed: u64) -> Vec<String> {
    let mut rng = Rng(seed);
    let mut out = Vec::new();
    while out.len() < n {
        let mut b = Board::from_fen(CANONICAS[(rng.next() % 6) as usize]).unwrap();
        let passos = rng.next() % 80;
        for _ in 0..passos {
            let moves = b.legal_moves();
            if moves.is_empty() {
                break;
            }
            let m = moves.as_slice()[(rng.next() % moves.len() as u64) as usize];
            b.make_move(m);
        }
        if !b.legal_moves().is_empty() {
            out.push(b.to_fen());
        }
    }
    out
}

/// Espelha a posição: inverte as fileiras, troca as cores, o lado a jogar, o roque e o en passant.
pub fn espelhar(fen: &str) -> String {
    let f: Vec<&str> = fen.split_whitespace().collect();
    let troca = |c: char| {
        if c.is_ascii_uppercase() {
            c.to_ascii_lowercase()
        } else {
            c.to_ascii_uppercase()
        }
    };
    let pecas: Vec<String> = f[0]
        .split('/')
        .rev()
        .map(|r| r.chars().map(troca).collect())
        .collect();
    let lado = if f[1] == "w" { "b" } else { "w" };
    let roque = if f[2] == "-" {
        "-".to_string()
    } else {
        let mut v: Vec<char> = f[2].chars().map(troca).collect();
        v.sort_by_key(|c| "KQkq".find(*c).unwrap());
        v.into_iter().collect()
    };
    let ep = if f[3] == "-" {
        "-".to_string()
    } else {
        let b = f[3].as_bytes();
        format!("{}{}", b[0] as char, (b'1' + (7 - (b[1] - b'1'))) as char)
    };
    format!(
        "{} {} {} {} {} {}",
        pecas.join("/"),
        lado,
        roque,
        ep,
        f[4],
        f[5]
    )
}
