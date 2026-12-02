//! Busca: negamax com poda alpha-beta de profundidade fixa.
//!
//! Negamax usa o fato de que `valor para quem joga = -valor para o adversário`: uma só
//! função serve às duas cores, e a avaliação já vem do ponto de vista de quem joga
//! (`eval::evaluate`). A poda alpha-beta descarta ramos que não podem mudar o resultado,
//! sem alterar o valor final: é por isso que `minimax` (sem poda) existe aqui, como
//! referência para os testes provarem que a poda não muda a resposta.
//!
//! Pontuação de mate: `MATE - ply`, para preferir o mate mais curto (e adiar o que se
//! sofre). Um mate dado no ply 1 vale `MATE - 1` para quem dá, `-(MATE - 1)` para quem toma.
//!
//! Limitações desta etapa (Fase 2, passo 3): sem quiescência (o valor no horizonte é a
//! avaliação estática), sem ordenação de lances, sem regras de repetição e dos 50 lances
//! (o `Board` não guarda histórico; a integração com `Game` vem depois).

use crate::board::Board;
use crate::eval::evaluate;
use crate::types::Move;

/// Valor de um mate no ply 0. Muito acima de qualquer avaliação de material.
pub const MATE: i32 = 30_000;
/// Maior valor possível, usado como "infinito" na janela alpha-beta.
pub const INF: i32 = 31_000;

pub struct SearchResult {
    /// Melhor lance, ou `None` se a posição não tem lance legal (mate ou afogamento).
    pub best: Option<Move>,
    /// Valor em centipawns do ponto de vista de quem joga.
    pub score: i32,
    /// Posições visitadas. Determinístico: serve de limite e de métrica nos testes.
    pub nodes: u64,
}

/// Valor da posição quando não há lance legal.
fn terminal_score(board: &Board, ply: i32) -> i32 {
    if board.in_check() {
        -(MATE - ply)
    } else {
        0
    }
}

/// Minimax sem poda (negamax puro). Só existe para conferir o alpha-beta; é lento.
pub fn minimax(board: &mut Board, depth: u32) -> i32 {
    minimax_ply(board, depth, 0)
}

fn minimax_ply(board: &mut Board, depth: u32, ply: i32) -> i32 {
    if depth == 0 {
        return evaluate(board);
    }
    let moves = board.legal_moves();
    if moves.is_empty() {
        return terminal_score(board, ply);
    }
    let mut best = -INF;
    for &m in moves.as_slice() {
        let undo = board.make_move(m);
        let score = -minimax_ply(board, depth - 1, ply + 1);
        board.unmake_move(m, undo);
        best = best.max(score);
    }
    best
}

fn alpha_beta(
    board: &mut Board,
    depth: u32,
    ply: i32,
    mut alpha: i32,
    beta: i32,
    nodes: &mut u64,
) -> i32 {
    *nodes += 1;
    if depth == 0 {
        return evaluate(board);
    }
    let moves = board.legal_moves();
    if moves.is_empty() {
        return terminal_score(board, ply);
    }
    let mut best = -INF;
    for &m in moves.as_slice() {
        let undo = board.make_move(m);
        let score = -alpha_beta(board, depth - 1, ply + 1, -beta, -alpha, nodes);
        board.unmake_move(m, undo);
        if score > best {
            best = score;
            if score > alpha {
                alpha = score;
            }
        }
        if alpha >= beta {
            break; // o adversário já tem uma alternativa melhor: este ramo não será escolhido
        }
    }
    best
}

/// Busca a profundidade fixa e devolve o melhor lance. Em empate de valor, fica o primeiro
/// lance na ordem do gerador, o que torna o resultado determinístico.
pub fn search(board: &mut Board, depth: u32) -> SearchResult {
    let mut nodes = 1;
    let moves = board.legal_moves();
    if moves.is_empty() {
        return SearchResult {
            best: None,
            score: terminal_score(board, 0),
            nodes,
        };
    }
    if depth == 0 {
        return SearchResult {
            best: Some(moves.as_slice()[0]),
            score: evaluate(board),
            nodes,
        };
    }
    let mut best_move = moves.as_slice()[0];
    let mut best_score = -INF;
    let mut alpha = -INF;
    for &m in moves.as_slice() {
        let undo = board.make_move(m);
        let score = -alpha_beta(board, depth - 1, 1, -INF, -alpha, &mut nodes);
        board.unmake_move(m, undo);
        if score > best_score {
            best_score = score;
            best_move = m;
            alpha = score;
        }
    }
    SearchResult {
        best: Some(best_move),
        score: best_score,
        nodes,
    }
}
