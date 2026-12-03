//! Partida em andamento: tabuleiro mais o histórico necessário para as regras de empate.
//!
//! O `Board` sabe só a posição atual. Repetição precisa lembrar as posições anteriores,
//! e isso fica aqui, fora do `Board`, para o perft não pagar por uma pilha que ele não usa.
//! A busca (Fase 2) joga por `Game::play` / `Game::undo` e consulta `draw_reason`.

use crate::board::{Board, Undo};
use crate::types::{Color, Move, PieceType};

/// Por que a partida está empatada.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum DrawReason {
    /// A mesma posição (mesmo lado a jogar, direitos de roque e en passant possível) pela 3ª vez.
    Repetition,
    /// 100 meios-lances sem captura nem lance de peão (e sem estar em xeque-mate).
    FiftyMoves,
    /// Nenhum dos lados consegue dar mate por regra (rei contra rei, um só bispo ou cavalo, etc.).
    InsufficientMaterial,
}

pub struct Game {
    pub board: Board,
    /// Hash de cada posição desde o início da partida, a atual por último.
    hashes: Vec<u64>,
    /// Lance e estado para desfazer, na mesma ordem em que foram jogados.
    played: Vec<(Option<Move>, Undo)>,
}

impl Game {
    pub fn new(board: Board) -> Game {
        let hashes = vec![board.hash];
        Game {
            board,
            hashes,
            played: Vec::new(),
        }
    }

    pub fn from_fen(fen: &str) -> Result<Game, String> {
        Board::from_fen(fen).map(Game::new)
    }

    pub fn play(&mut self, m: Move) {
        let undo = self.board.make_move(m);
        self.hashes.push(self.board.hash);
        self.played.push((Some(m), undo));
    }

    /// Passa a vez (lance nulo) para o null-move pruning; desfaz-se com `undo`.
    pub fn play_null(&mut self) {
        let undo = self.board.make_null();
        self.hashes.push(self.board.hash);
        self.played.push((None, undo));
    }

    /// Desfaz o último lance jogado. Sem efeito se não há lance a desfazer.
    pub fn undo(&mut self) {
        if let Some((m, undo)) = self.played.pop() {
            match m {
                Some(m) => self.board.unmake_move(m, undo),
                None => self.board.unmake_null(undo),
            }
            self.hashes.pop();
        }
    }

    /// Quantas vezes a posição atual apareceu, contando a atual (1 = nunca se repetiu).
    ///
    /// Só olha para trás até o último lance irreversível (captura ou lance de peão), pois
    /// antes dele a posição não pode ter sido a mesma. O passo é 2: só importam posições
    /// com o mesmo lado a jogar.
    pub fn repetition_count(&self) -> u32 {
        let last = self.hashes.len() - 1;
        let reach = (self.board.halfmove as usize).min(last);
        let mut count = 1;
        let mut back = 2;
        while back <= reach {
            if self.hashes[last - back] == self.hashes[last] {
                count += 1;
            }
            back += 2;
        }
        count
    }

    /// Material insuficiente para dar mate (regra da FIDE de posição morta, caso simples).
    pub fn insufficient_material(&self) -> bool {
        let b = &self.board;
        for c in 0..2 {
            let heavy = b.pieces[c][PieceType::Pawn.idx()]
                | b.pieces[c][PieceType::Rook.idx()]
                | b.pieces[c][PieceType::Queen.idx()];
            if heavy != 0 {
                return false;
            }
        }
        let knights = b.pieces[0][PieceType::Knight.idx()] | b.pieces[1][PieceType::Knight.idx()];
        let bishops = b.pieces[0][PieceType::Bishop.idx()] | b.pieces[1][PieceType::Bishop.idx()];
        let minors = knights.count_ones() + bishops.count_ones();
        if minors <= 1 {
            return true;
        }
        // Só bispos, todos em casas da mesma cor: nenhum mate é possível.
        const ESCURAS: u64 = 0xAA55_AA55_AA55_AA55; // a1 é escura
        knights == 0 && (bishops & ESCURAS == 0 || bishops & !ESCURAS == 0)
    }

    /// Empate pelas regras, se houver. Precisa de `&mut` porque, no 100º meio-lance,
    /// confere se não é xeque-mate (mate vence a regra dos 50 lances).
    pub fn draw_reason(&mut self) -> Option<DrawReason> {
        if self.repetition_count() >= 3 {
            return Some(DrawReason::Repetition);
        }
        if self.insufficient_material() {
            return Some(DrawReason::InsufficientMaterial);
        }
        if self.board.halfmove >= 100 {
            let mate = self.board.in_check() && self.board.legal_moves().is_empty();
            if !mate {
                return Some(DrawReason::FiftyMoves);
            }
        }
        None
    }

    /// Lado a jogar (atalho usado pela busca).
    pub fn side(&self) -> Color {
        self.board.side
    }
}
