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
use crate::tt::{score_from_tt, score_to_tt, Bound, TranspositionTable};
use crate::types::{Move, MoveList, PieceType, NULL_MOVE};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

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
    /// Profundidade da última iteração completa (em `search_q`, a pedida).
    pub depth: u32,
    /// Variante principal (linha que a busca espera ser jogada), começando em `best`.
    pub pv: Vec<Move>,
    /// Ocupação da tabela de transposição em permil (0 se desligada).
    pub hashfull: u32,
}

/// Limites do aprofundamento iterativo. Preferimos `max_nodes` a tempo (regra 8 do CLAUDE.md):
/// o resultado é o mesmo em qualquer máquina.
#[derive(Copy, Clone, Debug)]
pub struct Limits {
    pub max_depth: u32,
    pub max_nodes: u64,
}

/// Controle externo da busca: pedido de parada vindo de outra thread (comando `stop` do UCI)
/// e prazo de tempo. Sem isto (valor padrão) a busca só obedece aos limites de profundidade e
/// de nós, e fica determinística.
#[derive(Clone, Default)]
pub struct Control {
    pub stop: Option<Arc<AtomicBool>>,
    /// Prazo duro: ao passar dele a iteração em curso é abandonada.
    pub hard_deadline: Option<Instant>,
    /// Prazo suave: depois dele não se começa uma nova profundidade.
    pub soft_deadline: Option<Instant>,
    /// Desliga a PVS (janela nula nos lances depois do primeiro). Só para testes de correção e
    /// comparações: a PVS não pode mudar o valor da raiz, só o custo de chegar nele.
    pub no_pvs: bool,
    /// Desliga a extensão de xeque. Só para testes e comparações de custo.
    pub no_check_ext: bool,
    /// Desliga o null-move pruning. Só para testes e comparações.
    pub no_null: bool,
    /// Redução R do null-move (padrão `NULL_R`). Só para experimentos.
    pub null_r: Option<u32>,
    /// Desliga killers e history (lances quietos voltam à ordem do gerador). Só para testes e
    /// comparações: a ordenação não pode mudar o valor da raiz sem poda, só o custo.
    pub no_ordering: bool,
    /// Desliga a redução de lances tardios (LMR). Só para testes e comparações de custo.
    pub no_lmr: bool,
}

/// Redução do null-move pruning: depois de "passar a vez", a busca de verificação tem
/// `depth - 1 - R` plies. R = 2 é o valor clássico e conservador.
const NULL_R: u32 = 2;

/// LMR: profundidade mínima do nó e índice (a partir de 0) do primeiro lance reduzível.
const LMR_MIN_DEPTH: u32 = 3;
const LMR_MIN_INDEX: u32 = 3;

const MAX_PV: usize = 64;

/// Teto de extensões de xeque num mesmo caminho da raiz até o nó. Sem teto, uma sequência de
/// xeques (xeque perpétuo, rainhas soltas) faria a profundidade nunca diminuir e a árvore
/// explodir. Com o teto, a busca nominal de profundidade `d` vai no máximo a `d + 8` plies.
const MAX_CHECK_EXT: u32 = 8;

/// Estado compartilhado da busca: contador de nós, aborto por limite e tabela da variante principal.
struct Ctx {
    nodes: u64,
    limit: u64,
    stopped: bool,
    /// Contador de chamadas, para olhar o relógio e a flag só de vez em quando.
    tick: u32,
    /// Falso na profundidade 1, que sempre completa.
    interruptible: bool,
    control: Control,
    /// O nó que está sendo aberto veio de um lance nulo (proíbe dois nulos seguidos).
    after_null: bool,
    /// Tabela de transposição (desligada por padrão: tamanho 0).
    tt: TranspositionTable,
    /// `pv[ply][..pv_len[ply]]`: melhor linha a partir daquele ply.
    pv: Box<[[Move; MAX_PV]; MAX_PV]>,
    pv_len: [usize; MAX_PV + 1],
    /// Dois lances quietos que causaram corte em cada ply (heurística dos killers).
    killers: Box<[[Move; 2]; KILLER_PLIES]>,
    /// Pontuação de history: quanto cada lance quieto (cor, de, para) costuma causar corte.
    history: Box<[i32; 2 * 64 * 64]>,
}

/// Teto de plies com tabela de killers (além disso, o ply é limitado ao último índice).
const KILLER_PLIES: usize = 256;

/// Limite do valor de history. Fica abaixo de qualquer nota de killer e de captura.
const HISTORY_MAX: i32 = 16_384;
const KILLER_SCORE: i32 = 90_000;

fn history_idx(color: usize, m: Move) -> usize {
    (color * 64 + m.from as usize) * 64 + m.to as usize
}

impl Ctx {
    /// History com "gravidade": o valor cresce com `bonus` mas satura em `HISTORY_MAX`, e um
    /// `bonus` negativo (lance que foi tentado e não cortou) puxa para baixo.
    fn history_update(&mut self, color: usize, m: Move, bonus: i32) {
        let h = &mut self.history[history_idx(color, m)];
        *h += bonus - *h * bonus.abs() / HISTORY_MAX;
    }

    fn record_quiet_cutoff(
        &mut self,
        color: usize,
        ply: usize,
        depth: u32,
        m: Move,
        tried: &[Move],
    ) {
        let k = &mut self.killers[ply.min(KILLER_PLIES - 1)];
        if k[0] != m {
            k[1] = k[0];
            k[0] = m;
        }
        let bonus = (depth * depth).min(1600) as i32;
        self.history_update(color, m, bonus);
        for &t in tried {
            if t != m {
                self.history_update(color, t, -bonus);
            }
        }
    }
}

impl Ctx {
    fn new(control: &Control) -> Ctx {
        Ctx {
            nodes: 1,
            limit: u64::MAX,
            stopped: false,
            tick: 0,
            interruptible: false,
            control: control.clone(),
            after_null: false,
            tt: TranspositionTable::disabled(),
            pv: Box::new([[NULL_MOVE; MAX_PV]; MAX_PV]),
            pv_len: [0; MAX_PV + 1],
            killers: Box::new([[NULL_MOVE; 2]; KILLER_PLIES]),
            history: Box::new([0; 2 * 64 * 64]),
        }
    }

    /// A flag de parada foi levantada ou o prazo duro passou?
    fn external_stop(&self) -> bool {
        if let Some(flag) = &self.control.stop {
            if flag.load(Ordering::Relaxed) {
                return true;
            }
        }
        self.control
            .hard_deadline
            .is_some_and(|d| Instant::now() >= d)
    }

    /// Registra `m` como melhor lance do `ply` e herda a linha do filho.
    fn update_pv(&mut self, ply: usize, m: Move) {
        if ply + 1 >= MAX_PV {
            return;
        }
        let n = self.pv_len[ply + 1].min(MAX_PV - 1);
        let (head, tail) = self.pv.split_at_mut(ply + 1);
        head[ply][0] = m;
        head[ply][1..=n].copy_from_slice(&tail[0][..n]);
        self.pv_len[ply] = n + 1;
    }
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

/// Entrega os lances do mais promissor ao menos: o lance `first` (se houver), depois capturas
/// em ordem MVV-LVA, depois os quietos: killers do ply e, no resto, ordem de history. Seleção preguiçosa: acha o próximo
/// só quando pedido, porque a maioria dos nós corta antes de usar todos os lances.
///
/// A ordem não muda o valor da busca (a poda é exata), só quantos nós ela visita.
struct MovePicker {
    moves: MoveList,
    scores: [i32; 256],
    next: usize,
}

impl MovePicker {
    fn new(
        board: &Board,
        moves: MoveList,
        first: Option<Move>,
        order: Option<(&[Move; 2], &[i32; 2 * 64 * 64])>,
    ) -> MovePicker {
        let mut scores = [0i32; 256];
        let color = board.side.idx();
        for (i, &m) in moves.as_slice().iter().enumerate() {
            scores[i] = if Some(m) == first {
                i32::MAX
            } else if is_tactical(board, m) {
                CAPTURE_BONUS + mvv_lva(board, m)
            } else if let Some((killers, history)) = order {
                if m == killers[0] {
                    KILLER_SCORE
                } else if m == killers[1] {
                    KILLER_SCORE - 1
                } else {
                    history[history_idx(color, m)]
                }
            } else {
                0
            };
        }
        MovePicker {
            moves,
            scores,
            next: 0,
        }
    }

    fn next(&mut self) -> Option<Move> {
        let n = self.moves.len();
        if self.next >= n {
            return None;
        }
        let mut best = self.next;
        for j in self.next + 1..n {
            if self.scores[j] > self.scores[best] {
                best = j;
            }
        }
        self.moves.as_mut_slice().swap(self.next, best);
        self.scores.swap(self.next, best);
        let m = self.moves.as_slice()[self.next];
        self.next += 1;
        Some(m)
    }
}

/// Capturas vêm antes de qualquer lance quieto (a nota MVV-LVA é sempre positiva).
const CAPTURE_BONUS: i32 = 100_000;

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

/// Busca um filho com PVS (principal variation search). O primeiro lance (o que a ordenação
/// acha melhor) usa a janela cheia. Os demais são testados com janela nula `(alpha, alpha+1)`,
/// que só responde "melhora alpha ou não" e poda muito mais. Se a resposta for "melhora" e
/// ainda há folga até `beta`, o lance é refeito com janela cheia para obter o valor exato.
/// O valor devolvido é do ponto de vista de quem escolheu o lance (já negado).
#[allow(clippy::too_many_arguments)]
fn search_child(
    game: &mut Game,
    depth: u32,
    ply: i32,
    alpha: i32,
    beta: i32,
    first: bool,
    qdepth: u32,
    ext: u32,
    reduce: u32,
    ctx: &mut Ctx,
) -> i32 {
    // LMR: um lance tardio e quieto primeiro é testado com profundidade reduzida e janela nula;
    // só se ele surpreender (passar de alpha) é buscado de novo na profundidade cheia.
    if reduce > 0 {
        let s = -alpha_beta(
            game,
            depth - reduce,
            ply,
            -alpha - 1,
            -alpha,
            qdepth,
            ext,
            ctx,
        );
        if s <= alpha || ctx.stopped {
            return s;
        }
    }
    if first || ctx.control.no_pvs || beta - alpha == 1 {
        return -alpha_beta(game, depth, ply, -beta, -alpha, qdepth, ext, ctx);
    }
    let score = -alpha_beta(game, depth, ply, -alpha - 1, -alpha, qdepth, ext, ctx);
    if score > alpha && score < beta && !ctx.stopped {
        return -alpha_beta(game, depth, ply, -beta, -alpha, qdepth, ext, ctx);
    }
    score
}

/// O lado a jogar tem cavalo, bispo, torre ou dama? (Proteção contra zugzwang do null-move.)
fn tem_peca_pesada(board: &Board) -> bool {
    let c = board.side.idx();
    [
        PieceType::Knight,
        PieceType::Bishop,
        PieceType::Rook,
        PieceType::Queen,
    ]
    .iter()
    .any(|p| board.pieces[c][p.idx()] != 0)
}

#[allow(clippy::too_many_arguments)]
fn alpha_beta(
    game: &mut Game,
    depth: u32,
    ply: i32,
    mut alpha: i32,
    beta: i32,
    qdepth: u32,
    ext: u32,
    ctx: &mut Ctx,
) -> i32 {
    let pl = ply as usize;
    if pl < MAX_PV {
        ctx.pv_len[pl] = 0;
    }
    if ply > 0 {
        if let Some(d) = draw_score(game) {
            ctx.nodes += 1;
            return d;
        }
    }
    // Extensão de xeque: quem está em xeque tem poucas respostas e a posição é instável, então
    // a busca ganha 1 ply aqui (até `MAX_CHECK_EXT` por caminho). Vem antes do teste de
    // horizonte: um nó de profundidade 0 em xeque passa a ser buscado, não avaliado.
    let in_check = game.board.in_check();
    let (depth, ext) = if ext < MAX_CHECK_EXT && !ctx.control.no_check_ext && in_check {
        (depth + 1, ext + 1)
    } else {
        (depth, ext)
    };
    // `after_null` só vale para o nó logo abaixo de um lance nulo: lê e zera.
    let after_null = std::mem::replace(&mut ctx.after_null, false);
    if depth == 0 {
        if qdepth > 0 {
            return quiescence(&mut game.board, ply, alpha, beta, qdepth, &mut ctx.nodes);
        }
        ctx.nodes += 1;
        return evaluate(&game.board);
    }
    if ctx.nodes >= ctx.limit {
        ctx.stopped = true;
        return 0; // valor descartado: a iteração inteira é abandonada
    }
    ctx.tick = ctx.tick.wrapping_add(1);
    if ctx.interruptible && ctx.tick & 1023 == 0 && ctx.external_stop() {
        ctx.stopped = true;
        return 0;
    }
    ctx.nodes += 1;
    let alpha_orig = alpha;
    let key = game.board.hash;
    let mut tt_move = None;
    if let Some(hit) = ctx.tt.probe(key) {
        tt_move = hit.mv;
        let fundo = if ctx.tt.strict_depth {
            hit.depth as u32 == depth
        } else {
            hit.depth as u32 >= depth
        };
        if fundo {
            let v = score_from_tt(hit.score, ply);
            // Lower/Exact com v >= beta e Upper/Exact com v <= alpha valem para qualquer janela.
            // Exact dentro da janela só corta fora da variante principal (janela estreita):
            // cortar ali encurtaria a PV mostrada, pois a TT não guarda a linha inteira.
            let corta = match hit.bound {
                Bound::Lower => v >= beta,
                Bound::Upper => v <= alpha,
                Bound::Exact => v >= beta || v <= alpha || beta - alpha == 1,
            };
            if corta {
                return v;
            }
        }
    }
    // Null-move pruning: se, mesmo passando a vez, o lado a jogar ainda faz `beta` (busca
    // reduzida), um lance de verdade faria ao menos isso, e o nó é cortado. Salvaguardas:
    // nada de nulo em xeque (passar a vez seria ilegal), dois seguidos, nós de janela cheia
    // (PV), nem sem peça que não seja peão para o lado a jogar (zugzwang: em finais de
    // peões passar a vez pode ser pior que qualquer lance, e a premissa falha). Também só
    // com avaliação estática já >= beta e sem beta de mate (um nulo "vencedor" não prova mate).
    let r = ctx.control.null_r.unwrap_or(NULL_R);
    if !ctx.control.no_null
        && !in_check
        && !after_null
        && beta - alpha == 1
        && depth > r
        && beta.abs() < MATE - 100
        && tem_peca_pesada(&game.board)
        && evaluate(&game.board) >= beta
    {
        game.play_null();
        ctx.after_null = true;
        let v = -alpha_beta(
            game,
            depth - 1 - r,
            ply + 1,
            -beta,
            -beta + 1,
            qdepth,
            ext,
            ctx,
        );
        ctx.after_null = false;
        game.undo();
        if ctx.stopped {
            return 0;
        }
        if v >= beta {
            return beta;
        }
    }
    let moves = game.board.legal_moves();
    if moves.is_empty() {
        return terminal_score(&game.board, ply);
    }
    let mut best = -INF;
    let mut best_move = None;
    let order = if ctx.control.no_ordering {
        None
    } else {
        Some((&ctx.killers[pl.min(KILLER_PLIES - 1)], &*ctx.history))
    };
    let mut picker = MovePicker::new(&game.board, moves, tt_move, order);
    let color = game.board.side.idx();
    let mut tried = [NULL_MOVE; 64];
    let mut n_tried = 0;
    let mut first = true;
    let mut idx = 0u32;
    while let Some(m) = picker.next() {
        let quiet = !is_tactical(&game.board, m);
        let killer = ctx.killers[pl.min(KILLER_PLIES - 1)].contains(&m);
        game.play(m);
        // LMR (R = 1): só em lance tardio (4º em diante), quieto, que não é killer nem dá xeque,
        // fora de xeque, com profundidade para reduzir.
        let reduce = u32::from(
            !ctx.control.no_lmr
                && depth >= LMR_MIN_DEPTH
                && idx >= LMR_MIN_INDEX
                && quiet
                && m.promo.is_none()
                && !killer
                && !in_check
                && !game.board.in_check(),
        );
        idx += 1;
        let score = search_child(
            game,
            depth - 1,
            ply + 1,
            alpha,
            beta,
            first,
            qdepth,
            ext,
            reduce,
            ctx,
        );
        game.undo();
        first = false;
        if ctx.stopped {
            return 0;
        }
        if score > best {
            best = score;
            best_move = Some(m);
            if score > alpha {
                alpha = score;
                ctx.update_pv(pl, m);
            }
        }
        if alpha >= beta {
            if quiet && !ctx.control.no_ordering {
                ctx.record_quiet_cutoff(color, pl, depth, m, &tried[..n_tried]);
            }
            break; // o adversário já tem uma alternativa melhor: este ramo não será escolhido
        }
        if quiet && n_tried < tried.len() {
            tried[n_tried] = m;
            n_tried += 1;
        }
    }
    let bound = if best <= alpha_orig {
        Bound::Upper
    } else if best >= beta {
        Bound::Lower
    } else {
        Bound::Exact
    };
    let mv = if bound == Bound::Upper {
        None
    } else {
        best_move
    };
    ctx.tt.store(key, mv, score_to_tt(best, ply), depth, bound);
    best
}

/// Uma busca completa da raiz a `depth`. `first` é tentado primeiro (melhor lance da iteração
/// anterior). Devolve `None` se o limite de nós interrompeu a iteração.
fn root_search(
    game: &mut Game,
    depth: u32,
    qdepth: u32,
    first: Option<Move>,
    ctx: &mut Ctx,
) -> Option<(Move, i32)> {
    let moves = game.board.legal_moves();
    let mut best_move = moves.as_slice()[0];
    let mut best_score = -INF;
    let mut alpha = -INF;
    let order = if ctx.control.no_ordering {
        None
    } else {
        Some((&ctx.killers[0], &*ctx.history))
    };
    let mut picker = MovePicker::new(&game.board, moves, first, order);
    let mut first = true;
    while let Some(m) = picker.next() {
        game.play(m);
        let score = search_child(game, depth - 1, 1, alpha, INF, first, qdepth, 0, 0, ctx);
        game.undo();
        first = false;
        if ctx.stopped {
            return None;
        }
        if score > best_score {
            best_score = score;
            best_move = m;
            alpha = score;
            ctx.update_pv(0, m);
        }
    }
    Some((best_move, best_score))
}

/// Busca a profundidade fixa, com quiescência, e devolve o melhor lance.
pub fn search(game: &mut Game, depth: u32) -> SearchResult {
    search_q(game, depth, QDEPTH_FULL)
}

/// Como `search`, mas `quiesce = false` avalia estaticamente no horizonte.
pub fn search_opts(game: &mut Game, depth: u32, quiesce: bool) -> SearchResult {
    search_q(game, depth, if quiesce { QDEPTH_FULL } else { 0 })
}

/// Valor da raiz sem lance legal (mate ou afogamento).
fn no_move_result(game: &Game, depth: u32) -> SearchResult {
    SearchResult {
        best: None,
        score: terminal_score(&game.board, 0),
        nodes: 1,
        depth,
        pv: Vec::new(),
        hashfull: 0,
    }
}

/// Busca com quiescência limitada a `qdepth` plies de capturas (0 = avaliação estática).
/// Em empate de valor, fica o primeiro lance na ordem do gerador: resultado determinístico.
/// A raiz nunca é declarada empate: a busca sempre escolhe um lance se houver algum.
pub fn search_q(game: &mut Game, depth: u32, qdepth: u32) -> SearchResult {
    search_q_tt(game, depth, qdepth, &mut TranspositionTable::disabled())
}

/// Como `search_q`, com tabela de transposição.
pub fn search_q_tt(
    game: &mut Game,
    depth: u32,
    qdepth: u32,
    tt: &mut TranspositionTable,
) -> SearchResult {
    if game.board.legal_moves().is_empty() {
        return no_move_result(game, depth);
    }
    search_q_ctl(game, depth, qdepth, tt, &Control::default())
}

/// Como `search_q_tt`, com `Control` (permite desligar a PVS nos testes).
pub fn search_q_ctl(
    game: &mut Game,
    depth: u32,
    qdepth: u32,
    tt: &mut TranspositionTable,
    control: &Control,
) -> SearchResult {
    if game.board.legal_moves().is_empty() {
        return no_move_result(game, depth);
    }
    let mut ctx = Ctx::new(control);
    ctx.tt = std::mem::take(tt);
    ctx.tt.new_search();
    let r = fixed_depth(game, depth, qdepth, &mut ctx);
    *tt = std::mem::take(&mut ctx.tt);
    r
}

fn fixed_depth(game: &mut Game, depth: u32, qdepth: u32, ctx: &mut Ctx) -> SearchResult {
    let ctx = &mut *ctx;
    if depth == 0 {
        let first = game.board.legal_moves().as_slice()[0];
        let score = if qdepth > 0 {
            quiescence(&mut game.board, 0, -INF, INF, qdepth, &mut ctx.nodes)
        } else {
            evaluate(&game.board)
        };
        return SearchResult {
            best: Some(first),
            score,
            nodes: ctx.nodes,
            depth,
            pv: vec![first],
            hashfull: 0,
        };
    }
    let (best, score) = root_search(game, depth, qdepth, None, ctx).expect("sem limite");
    SearchResult {
        best: Some(best),
        score,
        nodes: ctx.nodes,
        depth,
        pv: ctx.pv[0][..ctx.pv_len[0]].to_vec(),
        hashfull: ctx.tt.hashfull(),
    }
}

/// Aprofundamento iterativo: busca profundidade 1, 2, 3... até `max_depth` ou até o limite de
/// nós. Cada iteração tenta primeiro o melhor lance da anterior. Uma iteração interrompida
/// pelo limite é descartada: vale o resultado da última completa. A profundidade 1 sempre
/// completa (sem limite), para haver sempre um lance. Para cedo ao achar um mate que já
/// cabe na profundidade buscada.
pub fn search_iterative(game: &mut Game, limits: Limits) -> SearchResult {
    search_iterative_ctl(game, limits, &Control::default(), &mut |_| {})
}

/// Como `search_iterative`, com controle externo (parada, prazos) e um aviso a cada
/// profundidade completa (`on_depth`), usado para imprimir `info` no UCI. Com prazo ou flag a
/// busca deixa de ser determinística; sem eles (`Control::default()`) continua sendo.
pub fn search_iterative_ctl(
    game: &mut Game,
    limits: Limits,
    control: &Control,
    on_depth: &mut dyn FnMut(&SearchResult),
) -> SearchResult {
    search_iterative_tt(
        game,
        limits,
        control,
        &mut TranspositionTable::disabled(),
        on_depth,
    )
}

/// Como `search_iterative_ctl`, usando (e preenchendo) a tabela de transposição `tt`, que
/// sobrevive entre buscas da mesma partida. A tabela volta ao dono ao final.
pub fn search_iterative_tt(
    game: &mut Game,
    limits: Limits,
    control: &Control,
    tt: &mut TranspositionTable,
    on_depth: &mut dyn FnMut(&SearchResult),
) -> SearchResult {
    if game.board.legal_moves().is_empty() {
        return no_move_result(game, 0);
    }
    let mut ctx = Ctx::new(control);
    ctx.tt = std::mem::take(tt);
    ctx.tt.new_search();
    let r = iterative_loop(game, limits, &mut ctx, on_depth);
    *tt = std::mem::take(&mut ctx.tt);
    r
}

fn iterative_loop(
    game: &mut Game,
    limits: Limits,
    ctx: &mut Ctx,
    on_depth: &mut dyn FnMut(&SearchResult),
) -> SearchResult {
    let mut best: Option<(Move, i32)> = None;
    let mut pv: Vec<Move> = Vec::new();
    let mut done = 0;
    for depth in 1..=limits.max_depth.clamp(1, MAX_PV as u32 - 1) {
        ctx.limit = if depth == 1 {
            u64::MAX
        } else {
            limits.max_nodes
        };
        ctx.interruptible = depth > 1;
        match root_search(game, depth, QDEPTH_FULL, best.map(|b| b.0), ctx) {
            Some(r) => {
                best = Some(r);
                done = depth;
                pv = ctx.pv[0][..ctx.pv_len[0]].to_vec();
            }
            None => break,
        }
        let (m, score) = best.expect("acabou de definir");
        on_depth(&SearchResult {
            best: Some(m),
            score,
            nodes: ctx.nodes,
            depth: done,
            pv: pv.clone(),
            hashfull: ctx.tt.hashfull(),
        });
        // Mate (dado ou sofrido) à distância de `MATE - |score|` plies, já visível nesta
        // profundidade: buscar mais fundo não muda a resposta.
        let abs = score.abs();
        if abs > MATE - 100 && depth as i32 >= MATE - abs {
            break;
        }
        if ctx.nodes >= limits.max_nodes {
            break;
        }
        if ctx
            .control
            .soft_deadline
            .is_some_and(|d| Instant::now() >= d)
        {
            break;
        }
        if ctx
            .control
            .stop
            .as_ref()
            .is_some_and(|f| f.load(Ordering::Relaxed))
        {
            break;
        }
    }
    let (m, score) = best.expect("a profundidade 1 sempre completa");
    SearchResult {
        best: Some(m),
        score,
        nodes: ctx.nodes,
        depth: done,
        pv,
        hashfull: ctx.tt.hashfull(),
    }
}
