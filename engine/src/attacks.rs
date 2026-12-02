//! Tabelas de ataque e ataques de peças deslizantes.
//!
//! Cavalo, rei e peão têm ataques fixos por casa, calculados em tempo de compilação.
//! Torre, bispo e dama dependem das peças no caminho. Nesta fase usamos a versão mais
//! simples (andar pelos raios até encontrar uma peça). Na fase de desempenho ela será
//! substituída por magic bitboards, e a diferença de velocidade será medida.

use crate::types::Color;

const KNIGHT_STEPS: [(i32, i32); 8] = [
    (1, 2),
    (2, 1),
    (2, -1),
    (1, -2),
    (-1, -2),
    (-2, -1),
    (-2, 1),
    (-1, 2),
];
const KING_STEPS: [(i32, i32); 8] = [
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];

const fn step_table(steps: &[(i32, i32); 8]) -> [u64; 64] {
    let mut table = [0u64; 64];
    let mut sq = 0;
    while sq < 64 {
        let file = (sq % 8) as i32;
        let rank = (sq / 8) as i32;
        let mut i = 0;
        while i < 8 {
            let nf = file + steps[i].0;
            let nr = rank + steps[i].1;
            if nf >= 0 && nf < 8 && nr >= 0 && nr < 8 {
                table[sq] |= 1u64 << (nr * 8 + nf);
            }
            i += 1;
        }
        sq += 1;
    }
    table
}

const fn pawn_table(color: usize) -> [u64; 64] {
    let mut table = [0u64; 64];
    let dir: i32 = if color == 0 { 1 } else { -1 };
    let mut sq = 0;
    while sq < 64 {
        let file = (sq % 8) as i32;
        let rank = (sq / 8) as i32 + dir;
        if rank >= 0 && rank < 8 {
            if file > 0 {
                table[sq] |= 1u64 << (rank * 8 + file - 1);
            }
            if file < 7 {
                table[sq] |= 1u64 << (rank * 8 + file + 1);
            }
        }
        sq += 1;
    }
    table
}

pub static KNIGHT_ATTACKS: [u64; 64] = step_table(&KNIGHT_STEPS);
pub static KING_ATTACKS: [u64; 64] = step_table(&KING_STEPS);
/// `PAWN_ATTACKS[cor][casa]`: casas atacadas por um peão dessa cor nessa casa.
pub static PAWN_ATTACKS: [[u64; 64]; 2] = [pawn_table(0), pawn_table(1)];

#[inline]
pub fn pawn_attacks(color: Color, sq: u8) -> u64 {
    PAWN_ATTACKS[color.idx()][sq as usize]
}

fn slide(sq: u8, occ: u64, dirs: &[(i8, i8); 4]) -> u64 {
    let f0 = (sq % 8) as i8;
    let r0 = (sq / 8) as i8;
    let mut attacks = 0u64;
    for &(df, dr) in dirs {
        let mut f = f0 + df;
        let mut r = r0 + dr;
        while (0..8).contains(&f) && (0..8).contains(&r) {
            let bit = 1u64 << (r * 8 + f);
            attacks |= bit;
            if occ & bit != 0 {
                break;
            }
            f += df;
            r += dr;
        }
    }
    attacks
}

pub fn rook_attacks(sq: u8, occ: u64) -> u64 {
    slide(sq, occ, &[(1, 0), (-1, 0), (0, 1), (0, -1)])
}

pub fn bishop_attacks(sq: u8, occ: u64) -> u64 {
    slide(sq, occ, &[(1, 1), (1, -1), (-1, 1), (-1, -1)])
}

pub fn queen_attacks(sq: u8, occ: u64) -> u64 {
    rook_attacks(sq, occ) | bishop_attacks(sq, occ)
}
