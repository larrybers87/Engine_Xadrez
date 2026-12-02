//! Perft: conta as posições alcançáveis em N lances legais.
//!
//! Os valores corretos são conhecidos (ver docs/05_VALIDACAO.md). Se a contagem
//! diverge, há bug no gerador de lances. `perft_divide` mostra a contagem por lance
//! inicial, o que aponta qual ramo está errado.

use crate::board::Board;
use crate::types::Move;

pub fn perft(board: &mut Board, depth: u32) -> u64 {
    if depth == 0 {
        return 1;
    }
    let moves = board.legal_moves();
    if depth == 1 {
        return moves.len() as u64; // contagem em bloco: não precisa executar cada lance
    }
    let mut nodes = 0;
    for &m in moves.as_slice() {
        let undo = board.make_move(m);
        nodes += perft(board, depth - 1);
        board.unmake_move(m, undo);
    }
    nodes
}

pub fn perft_divide(board: &mut Board, depth: u32) -> Vec<(Move, u64)> {
    let moves = board.legal_moves();
    let mut out = Vec::with_capacity(moves.len());
    for &m in moves.as_slice() {
        let undo = board.make_move(m);
        let n = if depth <= 1 {
            1
        } else {
            perft(board, depth - 1)
        };
        board.unmake_move(m, undo);
        out.push((m, n));
    }
    out
}
