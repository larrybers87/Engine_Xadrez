//! Notação algébrica padrão (SAN), a que o PGN usa: `e4`, `Nf3`, `exd5`, `O-O`, `e8=Q+`, `Qh4#`.
//!
//! Gerar SAN exige conhecer os lances legais (para desambiguar `Rad1` de `Rhd1`) e jogar o
//! lance (para saber se dá xeque ou mate), por isso `san` recebe `&mut self`: a posição volta
//! exatamente como estava.

use crate::board::Board;
use crate::types::{Move, PieceType};

fn file_char(sq: u8) -> char {
    (b'a' + sq % 8) as char
}

fn rank_char(sq: u8) -> char {
    (b'1' + sq / 8) as char
}

impl Board {
    /// Notação SAN de `m` na posição atual (o lance tem de ser legal nela).
    pub fn san(&mut self, m: Move) -> String {
        let Some(piece) = self.piece_on(m.from) else {
            return m.to_uci(); // lance sem peça na origem: não é SAN, mas não derruba nada
        };
        let capture = self.piece_on(m.to).is_some()
            || (piece.kind == PieceType::Pawn && m.from % 8 != m.to % 8);
        let mut s = String::new();

        if piece.kind == PieceType::King && m.from.abs_diff(m.to) == 2 {
            s.push_str(if m.to > m.from { "O-O" } else { "O-O-O" });
        } else if piece.kind == PieceType::Pawn {
            if capture {
                s.push(file_char(m.from));
                s.push('x');
            }
            s.push(file_char(m.to));
            s.push(rank_char(m.to));
            if let Some(p) = m.promo {
                s.push('=');
                s.push(Piece::letter(p));
            }
        } else {
            s.push(Piece::letter(piece.kind));
            // Outras peças do mesmo tipo que também chegam à casa de destino.
            let rivals: Vec<u8> = self
                .legal_moves()
                .as_slice()
                .iter()
                .filter(|o| o.to == m.to && o.from != m.from)
                .filter(|o| self.piece_on(o.from).is_some_and(|p| p.kind == piece.kind))
                .map(|o| o.from)
                .collect();
            if !rivals.is_empty() {
                let same_file = rivals.iter().any(|&f| f % 8 == m.from % 8);
                let same_rank = rivals.iter().any(|&f| f / 8 == m.from / 8);
                if !same_file {
                    s.push(file_char(m.from));
                } else if !same_rank {
                    s.push(rank_char(m.from));
                } else {
                    s.push(file_char(m.from));
                    s.push(rank_char(m.from));
                }
            }
            if capture {
                s.push('x');
            }
            s.push(file_char(m.to));
            s.push(rank_char(m.to));
        }

        let undo = self.make_move(m);
        if self.in_check() {
            s.push(if self.legal_moves().is_empty() {
                '#'
            } else {
                '+'
            });
        }
        self.unmake_move(m, undo);
        s
    }
}

/// Letras das peças na SAN (em inglês, como o PGN manda).
struct Piece;

impl Piece {
    fn letter(kind: PieceType) -> char {
        match kind {
            PieceType::Pawn => 'P',
            PieceType::Knight => 'N',
            PieceType::Bishop => 'B',
            PieceType::Rook => 'R',
            PieceType::Queen => 'Q',
            PieceType::King => 'K',
        }
    }
}
