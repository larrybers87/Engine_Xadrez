//! Geração de lances: primeiro os pseudo-legais, depois descarta os que deixam o rei em xeque.

use crate::attacks::{
    bishop_attacks, pawn_attacks, queen_attacks, rook_attacks, KING_ATTACKS, KNIGHT_ATTACKS,
};
use crate::board::Board;
use crate::types::*;

#[inline]
fn pop_lsb(bb: &mut u64) -> u8 {
    let s = bb.trailing_zeros() as u8;
    *bb &= *bb - 1;
    s
}

#[inline]
fn bit(sq: u8) -> u64 {
    1u64 << sq
}

fn push_pawn_move(list: &mut MoveList, from: u8, to: u8, promo_rank: u8) {
    if to / 8 == promo_rank {
        for k in [
            PieceType::Queen,
            PieceType::Rook,
            PieceType::Bishop,
            PieceType::Knight,
        ] {
            list.push(Move {
                from,
                to,
                promo: Some(k),
            });
        }
    } else {
        list.push(Move {
            from,
            to,
            promo: None,
        });
    }
}

impl Board {
    /// Lances que seguem o movimento das peças mas ainda podem deixar o próprio rei em xeque.
    pub fn pseudo_legal_moves(&self, list: &mut MoveList) {
        let us = self.side;
        let them = us.flip();
        let own = self.occ[us.idx()];
        let enemy = self.occ[them.idx()];
        let all = own | enemy;

        // Peões.
        let (dir, start_rank, promo_rank): (i8, u8, u8) = match us {
            Color::White => (8, 1, 7),
            Color::Black => (-8, 6, 0),
        };
        let mut pawns = self.pieces[us.idx()][PieceType::Pawn.idx()];
        while pawns != 0 {
            let from = pop_lsb(&mut pawns);
            let one = (from as i8 + dir) as u8;
            if all & bit(one) == 0 {
                push_pawn_move(list, from, one, promo_rank);
                if from / 8 == start_rank {
                    let two = (one as i8 + dir) as u8;
                    if all & bit(two) == 0 {
                        list.push(Move {
                            from,
                            to: two,
                            promo: None,
                        });
                    }
                }
            }
            let attacks = pawn_attacks(us, from);
            let mut caps = attacks & enemy;
            while caps != 0 {
                push_pawn_move(list, from, pop_lsb(&mut caps), promo_rank);
            }
            if let Some(e) = self.ep {
                if attacks & bit(e) != 0 {
                    list.push(Move {
                        from,
                        to: e,
                        promo: None,
                    });
                }
            }
        }

        // Cavalos, bispos, torres e damas.
        for kind in [
            PieceType::Knight,
            PieceType::Bishop,
            PieceType::Rook,
            PieceType::Queen,
        ] {
            let mut bb = self.pieces[us.idx()][kind.idx()];
            while bb != 0 {
                let from = pop_lsb(&mut bb);
                let attacks = match kind {
                    PieceType::Knight => KNIGHT_ATTACKS[from as usize],
                    PieceType::Bishop => bishop_attacks(from, all),
                    PieceType::Rook => rook_attacks(from, all),
                    _ => queen_attacks(from, all),
                };
                let mut targets = attacks & !own;
                while targets != 0 {
                    list.push(Move {
                        from,
                        to: pop_lsb(&mut targets),
                        promo: None,
                    });
                }
            }
        }

        // Rei e roque.
        let king = self.king_square(us);
        let mut targets = KING_ATTACKS[king as usize] & !own;
        while targets != 0 {
            list.push(Move {
                from: king,
                to: pop_lsb(&mut targets),
                promo: None,
            });
        }
        self.castling_moves(list, all);
    }

    fn castling_moves(&self, list: &mut MoveList, all: u64) {
        let us = self.side;
        let them = us.flip();
        let (king_sq, ks_bit, qs_bit) = match us {
            Color::White => (4u8, WHITE_KING_SIDE, WHITE_QUEEN_SIDE),
            Color::Black => (60u8, BLACK_KING_SIDE, BLACK_QUEEN_SIDE),
        };
        if self.castling & (ks_bit | qs_bit) == 0 || self.is_attacked(king_sq, them) {
            return;
        }
        let rook = Some(Piece {
            color: us,
            kind: PieceType::Rook,
        });
        // Lado do rei: f e g livres, rei não passa por casa atacada, torre em h.
        if self.castling & ks_bit != 0
            && self.mailbox[(king_sq + 3) as usize] == rook
            && all & (bit(king_sq + 1) | bit(king_sq + 2)) == 0
            && !self.is_attacked(king_sq + 1, them)
            && !self.is_attacked(king_sq + 2, them)
        {
            list.push(Move {
                from: king_sq,
                to: king_sq + 2,
                promo: None,
            });
        }
        // Lado da dama: b, c e d livres, rei não passa por casa atacada (c, d), torre em a.
        if self.castling & qs_bit != 0
            && self.mailbox[(king_sq - 4) as usize] == rook
            && all & (bit(king_sq - 1) | bit(king_sq - 2) | bit(king_sq - 3)) == 0
            && !self.is_attacked(king_sq - 1, them)
            && !self.is_attacked(king_sq - 2, them)
        {
            list.push(Move {
                from: king_sq,
                to: king_sq - 2,
                promo: None,
            });
        }
    }

    /// Todos os lances legais da posição atual.
    pub fn legal_moves(&mut self) -> MoveList {
        let us = self.side;
        let mut pseudo = MoveList::new();
        self.pseudo_legal_moves(&mut pseudo);
        let mut legal = MoveList::new();
        for &m in pseudo.as_slice() {
            let undo = self.make_move(m);
            if !self.is_attacked(self.king_square(us), us.flip()) {
                legal.push(m);
            }
            self.unmake_move(m, undo);
        }
        legal
    }

    /// Converte "e2e4" ou "e7e8q" no lance legal correspondente.
    pub fn parse_uci(&mut self, text: &str) -> Option<Move> {
        let moves = self.legal_moves();
        moves
            .as_slice()
            .iter()
            .copied()
            .find(|m| m.to_uci() == text)
    }
}
