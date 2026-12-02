//! Busca: negamax com poda alpha-beta de profundidade fixa e quiescência.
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
//! # Quiescência (Fase 2, passo 4)
//! Ao fim da profundidade, a busca não avalia direto: continua só com capturas (e promoção a
//! dama) até a posição "sossegar". Sem isso, a avaliação estática pode parar no meio de uma
//! troca (efeito horizonte): dama toma peão defendido e o valor ignora a recaptura. O jogador
//! pode "não capturar" (`stand pat`: a avaliação estática é um piso para quem joga). Em xeque
//! não há stand pat, porque não dá para ignorar o xeque: todas as evasões são buscadas, e a
//! ausência delas é mate. Fora de xeque a quiescência não detecta afogamento (usa stand pat),
//! como a maioria das engines, e não busca xeques dados por lances quietos.
//!
//! As capturas são tentadas da mais valiosa para a menos valiosa (MVV-LVA: vítima mais
//! valiosa, atacante menos valioso). Isso não muda o valor, só quantos nós a poda poupa.
//!
//! # Regras de empate (Fase 2, passo 5)
//! A busca opera sobre `Game`, que guarda o histórico de posições. Dentro da árvore (ply > 0),
//! repetição, material insuficiente e regra dos 50 lances valem 0 (ver `draw_score`). A
//! quiescência não checa isso: captura zera o contador e torna a repetição impossível.
//!
//! Limitação atual: sem ordenação de lances na busca principal.

use crate::board::Board;
use crate::eval::{evaluate, PIECE_VALUE};
use crate::game::Game;
use crate::types::{Move, MoveList, PieceType};

/// Valor de um mate no ply 0. Muito acima de qualquer avaliação de material.
pub const MATE: i32 = 30_000;
/// Maior valor possível, usado como "infinito" na janela alpha-beta.
pub const INF: i32 = 31_000;
/// Limite de profundidade total (ply) da quiescência, para não girar em cadeias de xeques.
const MAX_PLY: i32 = 64;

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

/// O lance é "barulhento" (captura, en passant ou promoção a dama)? Esses são os que a
/// quiescência continua a buscar.
fn is_tactical(board: &Board, m: Move) -> bool {
    if board.piece_on(m.to).is_some() {
        return true;
    }
    match board.piece_on(m.from) {
        Some(p) if p.kind == PieceType::Pawn => {
            (Some(m.to) == board.ep && m.from % 8 != m.to % 8) || m.promo == Some(PieceType::Queen)
        }
        _ => false,
    }
}

/// Nota de ordenação MVV-LVA: quanto maior, mais cedo o lance é tentado.
fn mvv_lva(board: &Board, m: Move) -> i32 {
    let attacker = board
        .piece_on(m.from)
        .map_or(0, |p| PIECE_VALUE[p.kind.idx()]);
    let victim = match board.piece_on(m.to) {
        Some(v) => PIECE_VALUE[v.kind.idx()],
        None => PIECE_VALUE[PieceType::Pawn.idx()], // en passant
    };
    let promo = m.promo.map_or(0, |k| PIECE_VALUE[k.idx()]);
    10 * (victim + promo) - attacker
}

/// Lances tentados na quiescência fora de xeque: só os barulhentos, em ordem MVV-LVA.
/// Podem ser ilegais (deixar o rei em xeque): quem usa confere depois de jogar.
fn tactical_moves(board: &Board) -> MoveList {
    let mut all = MoveList::new();
    board.pseudo_legal_moves(&mut all);
    let mut list = MoveList::new();
    for &m in all.as_slice() {
        if is_tactical(board, m) {
            list.push(m);
        }
    }
    // Ordenação por seleção, estável o bastante: em empate vale a ordem do gerador.
    let n = list.len();
    let moves = list.as_mut_slice();
    for i in 0..n {
        let mut best = i;
        let mut best_score = mvv_lva(board, moves[i]);
        for (j, &mj) in moves.iter().enumerate().skip(i + 1) {
            let s = mvv_lva(board, mj);
            if s > best_score {
                best = j;
                best_score = s;
            }
        }
        moves.swap(i, best);
    }
    list
}

/// Depois de `make_move`, o rei de quem jogou ficou em xeque? (lance ilegal)
fn left_king_in_check(board: &Board, mover: crate::types::Color) -> bool {
    board.is_attacked(board.king_square(mover), mover.flip())
}

/// Quiescência com poda. Devolve valor exato quando está dentro da janela (fail-soft).
fn quiescence(
    board: &mut Board,
    ply: i32,
    mut alpha: i32,
    beta: i32,
    qleft: u32,
    nodes: &mut u64,
) -> i32 {
    *nodes += 1;
    if ply >= MAX_PLY || qleft == 0 {
        return evaluate(board);
    }
    let us = board.side;
    if board.in_check() {
        let moves = board.legal_moves();
        if moves.is_empty() {
            return -(MATE - ply);
        }
        let mut best = -INF;
        for &m in moves.as_slice() {
            let undo = board.make_move(m);
            let score = -quiescence(board, ply + 1, -beta, -alpha, qleft - 1, nodes);
            board.unmake_move(m, undo);
            if score > best {
                best = score;
                alpha = alpha.max(score);
            }
            if alpha >= beta {
                break;
            }
        }
        return best;
    }
    let stand_pat = evaluate(board);
    if stand_pat >= beta {
        return stand_pat;
    }
    alpha = alpha.max(stand_pat);
    let mut best = stand_pat;
    let moves = tactical_moves(board);
    for &m in moves.as_slice() {
        let undo = board.make_move(m);
        if left_king_in_check(board, us) {
            board.unmake_move(m, undo);
            continue;
        }
        let score = -quiescence(board, ply + 1, -beta, -alpha, qleft - 1, nodes);
        board.unmake_move(m, undo);
        if score > best {
            best = score;
            alpha = alpha.max(score);
        }
        if alpha >= beta {
            break;
        }
    }
    best
}

/// A mesma quiescência, sem poda e sem ordenação: referência para os testes.
fn quiescence_ref(board: &mut Board, ply: i32, qleft: u32) -> i32 {
    if ply >= MAX_PLY || qleft == 0 {
        return evaluate(board);
    }
    let us = board.side;
    if board.in_check() {
        let moves = board.legal_moves();
        if moves.is_empty() {
            return -(MATE - ply);
        }
        let mut best = -INF;
        for &m in moves.as_slice() {
            let undo = board.make_move(m);
            best = best.max(-quiescence_ref(board, ply + 1, qleft - 1));
            board.unmake_move(m, undo);
        }
        return best;
    }
    let mut best = evaluate(board);
    let mut all = MoveList::new();
    board.pseudo_legal_moves(&mut all);
    for &m in all.as_slice() {
        if !is_tactical(board, m) {
            continue;
        }
        let undo = board.make_move(m);
        if !left_king_in_check(board, us) {
            best = best.max(-quiescence_ref(board, ply + 1, qleft - 1));
        }
        board.unmake_move(m, undo);
    }
    best
}

/// Profundidade máxima da quiescência no uso normal (efetivamente ilimitada: vale `MAX_PLY`).
const QDEPTH_FULL: u32 = MAX_PLY as u32;

/// Empate por regra dentro da árvore (não na raiz): repetição, material insuficiente ou
/// 50 lances. Devolve `Some(0)` se for empate. Xeque-mate no 100º meio-lance vence a regra
/// dos 50 lances, então esse caso segue o fluxo normal (a busca acha o mate).
///
/// Repetição: basta **uma** ocorrência anterior da posição (a 2ª vez já vale empate). É o
/// que as engines fazem dentro da busca: se um lado pode repetir, a partida pode ser forçada
/// a repetir a 3ª vez. Na partida de verdade o árbitro só declara na 3ª (`Game::draw_reason`).
fn draw_score(game: &mut Game) -> Option<i32> {
    if game.repetition_count() >= 2 || game.insufficient_material() {
        return Some(0);
    }
    if game.board.halfmove >= 100 {
        let mate = game.board.in_check() && game.board.legal_moves().is_empty();
        if !mate {
            return Some(0);
        }
    }
    None
}

/// Minimax sem poda (negamax puro), com quiescência. Referência lenta para os testes.
pub fn minimax(game: &mut Game, depth: u32) -> i32 {
    minimax_q(game, depth, QDEPTH_FULL)
}

/// Como `minimax`, mas `quiesce = false` avalia estaticamente no horizonte.
pub fn minimax_opts(game: &mut Game, depth: u32, quiesce: bool) -> i32 {
    minimax_q(game, depth, if quiesce { QDEPTH_FULL } else { 0 })
}

/// Minimax cuja quiescência vai no máximo `qdepth` plies de capturas além do horizonte
/// (0 = avaliação estática). Limitar `qdepth` torna a referência viável em posições cheias.
pub fn minimax_q(game: &mut Game, depth: u32, qdepth: u32) -> i32 {
    minimax_ply(game, depth, 0, qdepth)
}

fn minimax_ply(game: &mut Game, depth: u32, ply: i32, qdepth: u32) -> i32 {
    if ply > 0 {
        if let Some(d) = draw_score(game) {
            return d;
        }
    }
    if depth == 0 {
        return if qdepth > 0 {
            quiescence_ref(&mut game.board, ply, qdepth)
        } else {
            evaluate(&game.board)
        };
    }
    let moves = game.board.legal_moves();
    if moves.is_empty() {
        return terminal_score(&game.board, ply);
    }
    let mut best = -INF;
    for &m in moves.as_slice() {
        game.play(m);
        let score = -minimax_ply(game, depth - 1, ply + 1, qdepth);
        game.undo();
        best = best.max(score);
    }
    best
}

fn alpha_beta(
    game: &mut Game,
    depth: u32,
    ply: i32,
    mut alpha: i32,
    beta: i32,
    qdepth: u32,
    nodes: &mut u64,
) -> i32 {
    if ply > 0 {
        if let Some(d) = draw_score(game) {
            *nodes += 1;
            return d;
        }
    }
    if depth == 0 {
        if qdepth > 0 {
            return quiescence(&mut game.board, ply, alpha, beta, qdepth, nodes);
        }
        *nodes += 1;
        return evaluate(&game.board);
    }
    *nodes += 1;
    let moves = game.board.legal_moves();
    if moves.is_empty() {
        return terminal_score(&game.board, ply);
    }
    let mut best = -INF;
    for &m in moves.as_slice() {
        game.play(m);
        let score = -alpha_beta(game, depth - 1, ply + 1, -beta, -alpha, qdepth, nodes);
        game.undo();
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

/// Busca a profundidade fixa, com quiescência, e devolve o melhor lance.
pub fn search(game: &mut Game, depth: u32) -> SearchResult {
    search_q(game, depth, QDEPTH_FULL)
}

/// Como `search`, mas `quiesce = false` avalia estaticamente no horizonte.
pub fn search_opts(game: &mut Game, depth: u32, quiesce: bool) -> SearchResult {
    search_q(game, depth, if quiesce { QDEPTH_FULL } else { 0 })
}

/// Busca com quiescência limitada a `qdepth` plies de capturas (0 = avaliação estática).
/// Em empate de valor, fica o primeiro lance na ordem do gerador: resultado determinístico.
/// A raiz nunca é declarada empate: a busca sempre escolhe um lance se houver algum.
pub fn search_q(game: &mut Game, depth: u32, qdepth: u32) -> SearchResult {
    let mut nodes = 1;
    let moves = game.board.legal_moves();
    if moves.is_empty() {
        return SearchResult {
            best: None,
            score: terminal_score(&game.board, 0),
            nodes,
        };
    }
    if depth == 0 {
        let score = if qdepth > 0 {
            quiescence(&mut game.board, 0, -INF, INF, qdepth, &mut nodes)
        } else {
            evaluate(&game.board)
        };
        return SearchResult {
            best: Some(moves.as_slice()[0]),
            score,
            nodes,
        };
    }
    let mut best_move = moves.as_slice()[0];
    let mut best_score = -INF;
    let mut alpha = -INF;
    for &m in moves.as_slice() {
        game.play(m);
        let score = -alpha_beta(game, depth - 1, 1, -INF, -alpha, qdepth, &mut nodes);
        game.undo();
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
