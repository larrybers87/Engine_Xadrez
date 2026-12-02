//! Avaliação clássica: material + tabelas de peça-casa (PST) + interpolação por fase.
//!
//! Tudo em centipawns. `evaluate` devolve o valor do ponto de vista de **quem joga**
//! (positivo = bom para o lado a jogar), que é o que o negamax precisa.
//!
//! # Origem dos números (regra 5 do CLAUDE.md)
//! Valores das peças e tabelas de peça-casa: "Simplified Evaluation Function" de Tomasz
//! Michniewski, publicada na Chess Programming Wiki
//! (<https://www.chessprogramming.org/Simplified_Evaluation_Function>). São números curtos
//! usados como ponto de partida didático. Conferidos número a número com a página em
//! 02/12/2026 (7 tabelas e valores de material, sem divergência; ver D15). O wiki declara
//! licença CC BY-SA 3.0 (autoria listada: Gerd Isenberg; método de Michniewski); as tabelas
//! são dados numéricos curtos e a origem fica registrada aqui. A página usa rei = 20000 e
//! troca a tabela do rei por regra binária; aqui o rei vale 0 e há interpolação (decisão
//! nossa). Quando a avaliação for ajustada por medição (SPRT), estes valores serão trocados.
//!
//! # Interpolação
//! A página original troca a tabela do rei por um "final de jogo" com uma regra binária.
//! Aqui o rei tem duas tabelas (meio-jogo e final) e o resultado é uma média ponderada pela
//! fase, calculada pelo material que ainda está no tabuleiro: cavalo e bispo valem 1, torre 2,
//! dama 4, total 24 na posição inicial. As outras peças usam a mesma tabela nas duas fases.

use crate::board::Board;
use crate::types::{Color, PieceType};

/// Valor de cada peça em centipawns, na ordem de `PieceType` (peão ... rei).
/// O rei vale 0: nunca é capturado, e o valor dele só entraria como constante.
pub const PIECE_VALUE: [i32; 6] = [100, 320, 330, 500, 900, 0];

/// Peso de cada peça na fase do jogo.
const PHASE_WEIGHT: [i32; 6] = [0, 1, 1, 2, 4, 0];
const MAX_PHASE: i32 = 24;

// Tabelas escritas como o tabuleiro é visto pelas brancas: primeira linha = 8ª fileira,
// primeira coluna = coluna a. Para uma peça branca na casa `sq` (a1 = 0) o índice é `sq ^ 56`;
// para uma peça preta é o próprio `sq`, o que espelha a tabela verticalmente.
#[rustfmt::skip]
const PAWN: [i32; 64] = [
     0,  0,  0,  0,  0,  0,  0,  0,
    50, 50, 50, 50, 50, 50, 50, 50,
    10, 10, 20, 30, 30, 20, 10, 10,
     5,  5, 10, 25, 25, 10,  5,  5,
     0,  0,  0, 20, 20,  0,  0,  0,
     5, -5,-10,  0,  0,-10, -5,  5,
     5, 10, 10,-20,-20, 10, 10,  5,
     0,  0,  0,  0,  0,  0,  0,  0,
];
#[rustfmt::skip]
const KNIGHT: [i32; 64] = [
   -50,-40,-30,-30,-30,-30,-40,-50,
   -40,-20,  0,  0,  0,  0,-20,-40,
   -30,  0, 10, 15, 15, 10,  0,-30,
   -30,  5, 15, 20, 20, 15,  5,-30,
   -30,  0, 15, 20, 20, 15,  0,-30,
   -30,  5, 10, 15, 15, 10,  5,-30,
   -40,-20,  0,  5,  5,  0,-20,-40,
   -50,-40,-30,-30,-30,-30,-40,-50,
];
#[rustfmt::skip]
const BISHOP: [i32; 64] = [
   -20,-10,-10,-10,-10,-10,-10,-20,
   -10,  0,  0,  0,  0,  0,  0,-10,
   -10,  0,  5, 10, 10,  5,  0,-10,
   -10,  5,  5, 10, 10,  5,  5,-10,
   -10,  0, 10, 10, 10, 10,  0,-10,
   -10, 10, 10, 10, 10, 10, 10,-10,
   -10,  5,  0,  0,  0,  0,  5,-10,
   -20,-10,-10,-10,-10,-10,-10,-20,
];
#[rustfmt::skip]
const ROOK: [i32; 64] = [
     0,  0,  0,  0,  0,  0,  0,  0,
     5, 10, 10, 10, 10, 10, 10,  5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
     0,  0,  0,  5,  5,  0,  0,  0,
];
#[rustfmt::skip]
const QUEEN: [i32; 64] = [
   -20,-10,-10, -5, -5,-10,-10,-20,
   -10,  0,  0,  0,  0,  0,  0,-10,
   -10,  0,  5,  5,  5,  5,  0,-10,
    -5,  0,  5,  5,  5,  5,  0, -5,
     0,  0,  5,  5,  5,  5,  0, -5,
   -10,  5,  5,  5,  5,  5,  0,-10,
   -10,  0,  5,  0,  0,  0,  0,-10,
   -20,-10,-10, -5, -5,-10,-10,-20,
];
#[rustfmt::skip]
const KING_MIDDLE: [i32; 64] = [
   -30,-40,-40,-50,-50,-40,-40,-30,
   -30,-40,-40,-50,-50,-40,-40,-30,
   -30,-40,-40,-50,-50,-40,-40,-30,
   -30,-40,-40,-50,-50,-40,-40,-30,
   -20,-30,-30,-40,-40,-30,-30,-20,
   -10,-20,-20,-20,-20,-20,-20,-10,
    20, 20,  0,  0,  0,  0, 20, 20,
    20, 30, 10,  0,  0, 10, 30, 20,
];
#[rustfmt::skip]
const KING_END: [i32; 64] = [
   -50,-40,-30,-20,-20,-30,-40,-50,
   -30,-20,-10,  0,  0,-10,-20,-30,
   -30,-10, 20, 30, 30, 20,-10,-30,
   -30,-10, 30, 40, 40, 30,-10,-30,
   -30,-10, 30, 40, 40, 30,-10,-30,
   -30,-10, 20, 30, 30, 20,-10,-30,
   -30,-30,  0,  0,  0,  0,-30,-30,
   -50,-30,-30,-30,-30,-30,-30,-50,
];

/// Tabelas de meio-jogo e de final, na ordem de `PieceType`.
const PST_MG: [&[i32; 64]; 6] = [&PAWN, &KNIGHT, &BISHOP, &ROOK, &QUEEN, &KING_MIDDLE];
const PST_EG: [&[i32; 64]; 6] = [&PAWN, &KNIGHT, &BISHOP, &ROOK, &QUEEN, &KING_END];

/// Avaliação do ponto de vista das **brancas** (positivo = brancas melhor).
pub fn evaluate_white(board: &Board) -> i32 {
    let mut mg = 0;
    let mut eg = 0;
    let mut phase = 0;
    for color in [Color::White, Color::Black] {
        let sign = if color == Color::White { 1 } else { -1 };
        for kind in PieceType::ALL {
            let k = kind.idx();
            let mut bb = board.pieces[color.idx()][k];
            phase += PHASE_WEIGHT[k] * bb.count_ones() as i32;
            while bb != 0 {
                let sq = bb.trailing_zeros() as usize;
                bb &= bb - 1;
                let idx = if color == Color::White { sq ^ 56 } else { sq };
                mg += sign * (PIECE_VALUE[k] + PST_MG[k][idx]);
                eg += sign * (PIECE_VALUE[k] + PST_EG[k][idx]);
            }
        }
    }
    let phase = phase.min(MAX_PHASE);
    (mg * phase + eg * (MAX_PHASE - phase)) / MAX_PHASE
}

/// Avaliação do ponto de vista de **quem joga**, em centipawns.
pub fn evaluate(board: &Board) -> i32 {
    let v = evaluate_white(board);
    if board.side == Color::White {
        v
    } else {
        -v
    }
}
