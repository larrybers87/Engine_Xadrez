//! Tabuleiro: peças, FEN, executar e desfazer lances, hash incremental.

use crate::attacks::{bishop_attacks, pawn_attacks, rook_attacks, KING_ATTACKS, KNIGHT_ATTACKS};
use crate::types::*;
use crate::zobrist::ZOBRIST;

pub const START_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

/// Estado que `make_move` guarda para `unmake_move` restaurar sem recalcular nada.
pub struct Undo {
    captured: Option<Piece>,
    castling: u8,
    ep: Option<u8>,
    halfmove: u32,
    hash: u64,
}

/// Quais direitos de roque sobrevivem quando um lance toca a casa indicada.
const fn castle_masks() -> [u8; 64] {
    let mut m = [15u8; 64];
    m[0] = 15 & !WHITE_QUEEN_SIDE; // a1
    m[4] = 15 & !(WHITE_KING_SIDE | WHITE_QUEEN_SIDE); // e1
    m[7] = 15 & !WHITE_KING_SIDE; // h1
    m[56] = 15 & !BLACK_QUEEN_SIDE; // a8
    m[60] = 15 & !(BLACK_KING_SIDE | BLACK_QUEEN_SIDE); // e8
    m[63] = 15 & !BLACK_KING_SIDE; // h8
    m
}
static CASTLE_MASK: [u8; 64] = castle_masks();

#[derive(Clone)]
pub struct Board {
    /// `pieces[cor][tipo]`: um bitboard (64 bits, um por casa) para cada tipo de peça.
    pub pieces: [[u64; 6]; 2],
    /// Todas as peças de cada cor.
    pub occ: [u64; 2],
    /// A peça em cada casa, para saber rápido "o que está em e4?".
    pub mailbox: [Option<Piece>; 64],
    pub side: Color,
    pub castling: u8,
    /// Casa de en passant (a casa "atrás" do peão que avançou duas casas).
    pub ep: Option<u8>,
    pub halfmove: u32,
    pub fullmove: u32,
    pub hash: u64,
}

impl Board {
    pub fn empty() -> Board {
        Board {
            pieces: [[0; 6]; 2],
            occ: [0; 2],
            mailbox: [None; 64],
            side: Color::White,
            castling: 0,
            ep: None,
            halfmove: 0,
            fullmove: 1,
            hash: 0,
        }
    }

    pub fn startpos() -> Board {
        Board::from_fen(START_FEN).expect("FEN inicial é válida")
    }

    #[inline]
    pub fn all_occ(&self) -> u64 {
        self.occ[0] | self.occ[1]
    }

    #[inline]
    pub fn piece_on(&self, sq: u8) -> Option<Piece> {
        self.mailbox[sq as usize]
    }

    pub fn king_square(&self, color: Color) -> u8 {
        self.pieces[color.idx()][PieceType::King.idx()].trailing_zeros() as u8
    }

    /// Coloca uma peça (atualiza bitboards, mailbox e hash).
    #[inline]
    fn put(&mut self, p: Piece, sq: u8) {
        let bit = 1u64 << sq;
        self.pieces[p.color.idx()][p.kind.idx()] |= bit;
        self.occ[p.color.idx()] |= bit;
        self.mailbox[sq as usize] = Some(p);
        self.hash ^= ZOBRIST.piece[p.color.idx()][p.kind.idx()][sq as usize];
    }

    #[inline]
    fn remove(&mut self, p: Piece, sq: u8) {
        let bit = 1u64 << sq;
        self.pieces[p.color.idx()][p.kind.idx()] &= !bit;
        self.occ[p.color.idx()] &= !bit;
        self.mailbox[sq as usize] = None;
        self.hash ^= ZOBRIST.piece[p.color.idx()][p.kind.idx()][sq as usize];
    }

    /// Recalcula o hash do zero. Serve para conferir o hash incremental nos testes.
    pub fn compute_hash(&self) -> u64 {
        let mut h = 0u64;
        for sq in 0..64usize {
            if let Some(p) = self.mailbox[sq] {
                h ^= ZOBRIST.piece[p.color.idx()][p.kind.idx()][sq];
            }
        }
        if self.side == Color::Black {
            h ^= ZOBRIST.side;
        }
        h ^= ZOBRIST.castling[self.castling as usize];
        if let Some(e) = self.ep {
            if self.ep_capturable(e, self.side) {
                h ^= ZOBRIST.ep_file[(e % 8) as usize];
            }
        }
        h
    }

    /// Algum peão de `side` ataca a casa de en passant `ep`?
    ///
    /// Só nesse caso a casa ep muda o conjunto de lances, então só nesse caso ela entra
    /// no hash (regra da FIDE para repetição, e o que o Stockfish faz). Sem isso, duas
    /// posições idênticas teriam hashes diferentes e a repetição passaria despercebida.
    /// Conta o ataque pseudo-legal: se a captura deixaria o rei em xeque, o hash ainda a inclui.
    #[inline]
    fn ep_capturable(&self, ep: u8, side: Color) -> bool {
        pawn_attacks(side.flip(), ep) & self.pieces[side.idx()][PieceType::Pawn.idx()] != 0
    }

    /// Lê uma FEN completa (6 campos) e rejeita posições que o gerador de lances não suporta.
    ///
    /// A UCI recebe FEN de fora, então nada aqui pode virar panic mais adiante: o que é
    /// ilegal no xadrez (rei em xeque do lado que não joga, peão na fileira de promoção,
    /// roque sem rei ou torre) é recusado já na leitura.
    pub fn from_fen(fen: &str) -> Result<Board, String> {
        let fields: Vec<&str> = fen.split_whitespace().collect();
        if fields.len() != 6 {
            return Err(format!("FEN precisa de 6 campos, achei {}", fields.len()));
        }
        let mut b = Board::empty();

        let ranks: Vec<&str> = fields[0].split('/').collect();
        if ranks.len() != 8 {
            return Err(format!("FEN precisa de 8 fileiras, achei {}", ranks.len()));
        }
        for (i, row) in ranks.iter().enumerate() {
            let rank = 7 - i as u8;
            let mut file = 0u8;
            for c in row.chars() {
                if file > 7 {
                    return Err("fileira com mais de 8 casas".into());
                }
                if let Some(d) = c.to_digit(10) {
                    if !(1..=8).contains(&d) {
                        return Err(format!("dígito inválido '{c}' na fileira {}", rank + 1));
                    }
                    file += d as u8;
                    if file > 8 {
                        return Err("fileira com mais de 8 casas".into());
                    }
                } else {
                    let p = Piece::from_char(c).ok_or(format!("peça inválida '{c}'"))?;
                    b.put(p, rank * 8 + file);
                    file += 1;
                }
            }
            if file != 8 {
                return Err(format!("fileira {} não soma 8 casas", rank + 1));
            }
        }

        b.side = match fields[1] {
            "w" => Color::White,
            "b" => Color::Black,
            s => return Err(format!("lado a jogar inválido '{s}'")),
        };

        if fields[2] != "-" {
            for c in fields[2].chars() {
                let bit = match c {
                    'K' => WHITE_KING_SIDE,
                    'Q' => WHITE_QUEEN_SIDE,
                    'k' => BLACK_KING_SIDE,
                    'q' => BLACK_QUEEN_SIDE,
                    _ => return Err(format!("direito de roque inválido '{c}'")),
                };
                if b.castling & bit != 0 {
                    return Err(format!("direito de roque repetido '{c}'"));
                }
                b.castling |= bit;
            }
        }

        if fields[3] != "-" {
            let bytes = fields[3].as_bytes();
            if bytes.len() != 2
                || !(b'a'..=b'h').contains(&bytes[0])
                || !(b'1'..=b'8').contains(&bytes[1])
            {
                return Err(format!("casa de en passant inválida '{}'", fields[3]));
            }
            b.ep = Some((bytes[1] - b'1') * 8 + (bytes[0] - b'a'));
        }

        b.halfmove = fields[4]
            .parse()
            .map_err(|_| "contador de 50 lances inválido")?;
        b.fullmove = fields[5].parse().map_err(|_| "número do lance inválido")?;

        b.validate()?;
        b.hash = b.compute_hash();
        Ok(b)
    }

    /// Confere se a posição é uma posição de xadrez que o gerador sabe tratar.
    fn validate(&self) -> Result<(), String> {
        for color in [Color::White, Color::Black] {
            let c = color.idx();
            if self.pieces[c][PieceType::King.idx()].count_ones() != 1 {
                return Err("cada lado precisa de exatamente um rei".into());
            }
            if self.pieces[c][PieceType::Pawn.idx()].count_ones() > 8 {
                return Err("mais de 8 peões de uma cor".into());
            }
            if self.occ[c].count_ones() > 16 {
                return Err("mais de 16 peças de uma cor".into());
            }
        }
        let pawns = self.pieces[0][PieceType::Pawn.idx()] | self.pieces[1][PieceType::Pawn.idx()];
        if pawns & (0xFF | (0xFFu64 << 56)) != 0 {
            return Err("peão na primeira ou na última fileira".into());
        }

        // Quem não joga não pode estar em xeque: senão o lado a jogar capturaria o rei.
        let waiting = self.side.flip();
        if self.is_attacked(self.king_square(waiting), self.side) {
            return Err("o rei do lado que não joga está em xeque".into());
        }

        // Cada direito de roque exige o rei e a torre nas casas de origem.
        for (bit, color, king_sq, rook_sq) in [
            (WHITE_KING_SIDE, Color::White, 4u8, 7u8),
            (WHITE_QUEEN_SIDE, Color::White, 4, 0),
            (BLACK_KING_SIDE, Color::Black, 60, 63),
            (BLACK_QUEEN_SIDE, Color::Black, 60, 56),
        ] {
            if self.castling & bit != 0
                && (self.mailbox[king_sq as usize]
                    != Some(Piece {
                        color,
                        kind: PieceType::King,
                    })
                    || self.mailbox[rook_sq as usize]
                        != Some(Piece {
                            color,
                            kind: PieceType::Rook,
                        }))
            {
                return Err("direito de roque sem rei ou torre na casa de origem".into());
            }
        }

        // En passant: o peão que avançou duas casas tem de estar à frente da casa ep,
        // e a casa ep e a de origem do peão têm de estar vazias.
        if let Some(e) = self.ep {
            let (rank, mover, behind, origin) = match self.side {
                // Brancas jogam: o peão preto acabou de avançar de e7 para e5 (ep em e6).
                Color::White => (5u8, Color::Black, e.wrapping_sub(8), e.wrapping_add(8)),
                Color::Black => (2u8, Color::White, e.wrapping_add(8), e.wrapping_sub(8)),
            };
            if e / 8 != rank {
                return Err("casa de en passant na fileira errada".into());
            }
            if self.mailbox[e as usize].is_some()
                || self.mailbox[origin as usize].is_some()
                || self.mailbox[behind as usize]
                    != Some(Piece {
                        color: mover,
                        kind: PieceType::Pawn,
                    })
            {
                return Err("casa de en passant incoerente com os peões".into());
            }
        }
        Ok(())
    }

    pub fn to_fen(&self) -> String {
        let mut s = String::new();
        for rank in (0..8u8).rev() {
            let mut empty = 0;
            for file in 0..8u8 {
                match self.mailbox[(rank * 8 + file) as usize] {
                    Some(p) => {
                        if empty > 0 {
                            s.push_str(&empty.to_string());
                            empty = 0;
                        }
                        s.push(p.to_char());
                    }
                    None => empty += 1,
                }
            }
            if empty > 0 {
                s.push_str(&empty.to_string());
            }
            if rank > 0 {
                s.push('/');
            }
        }
        s.push(' ');
        s.push(if self.side == Color::White { 'w' } else { 'b' });
        s.push(' ');
        if self.castling == 0 {
            s.push('-');
        } else {
            for (bit, c) in [
                (WHITE_KING_SIDE, 'K'),
                (WHITE_QUEEN_SIDE, 'Q'),
                (BLACK_KING_SIDE, 'k'),
                (BLACK_QUEEN_SIDE, 'q'),
            ] {
                if self.castling & bit != 0 {
                    s.push(c);
                }
            }
        }
        s.push(' ');
        match self.ep {
            Some(e) => {
                s.push((b'a' + e % 8) as char);
                s.push((b'1' + e / 8) as char);
            }
            None => s.push('-'),
        }
        s.push_str(&format!(" {} {}", self.halfmove, self.fullmove));
        s
    }

    /// A casa `sq` é atacada por alguma peça da cor `by`?
    pub fn is_attacked(&self, sq: u8, by: Color) -> bool {
        let b = by.idx();
        let all = self.all_occ();
        // Um peão da cor `by` ataca `sq` se `sq` está no ataque de um peão da cor oposta colocado em `sq`.
        if pawn_attacks(by.flip(), sq) & self.pieces[b][PieceType::Pawn.idx()] != 0 {
            return true;
        }
        if KNIGHT_ATTACKS[sq as usize] & self.pieces[b][PieceType::Knight.idx()] != 0 {
            return true;
        }
        if KING_ATTACKS[sq as usize] & self.pieces[b][PieceType::King.idx()] != 0 {
            return true;
        }
        let diag = self.pieces[b][PieceType::Bishop.idx()] | self.pieces[b][PieceType::Queen.idx()];
        if bishop_attacks(sq, all) & diag != 0 {
            return true;
        }
        let line = self.pieces[b][PieceType::Rook.idx()] | self.pieces[b][PieceType::Queen.idx()];
        rook_attacks(sq, all) & line != 0
    }

    pub fn in_check(&self) -> bool {
        self.is_attacked(self.king_square(self.side), self.side.flip())
    }

    /// "Passa a vez" (lance nulo): só troca o lado a jogar e zera o en passant. Serve ao
    /// null-move pruning da busca; nunca é um lance de verdade. Não pode ser usado em xeque.
    pub fn make_null(&mut self) -> Undo {
        let undo = Undo {
            captured: None,
            castling: self.castling,
            ep: self.ep,
            halfmove: self.halfmove,
            hash: self.hash,
        };
        if let Some(e) = self.ep {
            if self.ep_capturable(e, self.side) {
                self.hash ^= ZOBRIST.ep_file[(e % 8) as usize];
            }
        }
        self.ep = None;
        self.side = self.side.flip();
        self.hash ^= ZOBRIST.side;
        self.halfmove += 1;
        undo
    }

    /// Desfaz `make_null`.
    pub fn unmake_null(&mut self, undo: Undo) {
        self.side = self.side.flip();
        self.ep = undo.ep;
        self.halfmove = undo.halfmove;
        self.hash = undo.hash;
    }

    /// Executa um lance (supõe que é pseudo-legal) e devolve o necessário para desfazê-lo.
    pub fn make_move(&mut self, m: Move) -> Undo {
        let us = self.side;
        let from = m.from;
        let to = m.to;
        let piece = self.mailbox[from as usize].expect("lance sem peça na origem");
        let prev_ep = self.ep;

        let mut undo = Undo {
            captured: None,
            castling: self.castling,
            ep: prev_ep,
            halfmove: self.halfmove,
            hash: self.hash,
        };

        // Os peões ainda não se mexeram, então a condição vale para o `ep` antigo.
        if let Some(e) = self.ep {
            if self.ep_capturable(e, us) {
                self.hash ^= ZOBRIST.ep_file[(e % 8) as usize];
            }
        }
        self.ep = None;

        // Captura (inclui en passant, em que o peão capturado fica numa casa diferente de `to`).
        let mut cap_sq = to;
        if piece.kind == PieceType::Pawn && Some(to) == prev_ep && from % 8 != to % 8 {
            cap_sq = if us == Color::White { to - 8 } else { to + 8 };
        }
        if let Some(c) = self.mailbox[cap_sq as usize] {
            undo.captured = Some(c);
            self.remove(c, cap_sq);
        }

        // Move a peça (ou a peça promovida).
        self.remove(piece, from);
        let placed = match m.promo {
            Some(k) => Piece { color: us, kind: k },
            None => piece,
        };
        self.put(placed, to);

        // Roque: o rei andou duas casas, então movemos também a torre.
        if piece.kind == PieceType::King && from.abs_diff(to) == 2 {
            let (rf, rt) = if to > from {
                (from + 3, from + 1)
            } else {
                (from - 4, from - 1)
            };
            let rook = Piece {
                color: us,
                kind: PieceType::Rook,
            };
            self.remove(rook, rf);
            self.put(rook, rt);
        }

        // Avanço duplo de peão cria a casa de en passant.
        if piece.kind == PieceType::Pawn && from.abs_diff(to) == 16 {
            let e = (from + to) / 2;
            self.ep = Some(e);
            if self.ep_capturable(e, us.flip()) {
                self.hash ^= ZOBRIST.ep_file[(e % 8) as usize];
            }
        }

        // Direitos de roque.
        self.hash ^= ZOBRIST.castling[self.castling as usize];
        self.castling &= CASTLE_MASK[from as usize] & CASTLE_MASK[to as usize];
        self.hash ^= ZOBRIST.castling[self.castling as usize];

        if piece.kind == PieceType::Pawn || undo.captured.is_some() {
            self.halfmove = 0;
        } else {
            self.halfmove += 1;
        }
        if us == Color::Black {
            self.fullmove += 1;
        }
        self.side = us.flip();
        self.hash ^= ZOBRIST.side;
        undo
    }

    /// Desfaz o último lance. `m` e `undo` devem ser os do `make_move` correspondente.
    pub fn unmake_move(&mut self, m: Move, undo: Undo) {
        self.side = self.side.flip();
        let us = self.side;
        let from = m.from;
        let to = m.to;

        let now = self.mailbox[to as usize].expect("unmake sem peça no destino");
        let original = if m.promo.is_some() {
            Piece {
                color: us,
                kind: PieceType::Pawn,
            }
        } else {
            now
        };
        self.remove(now, to);
        self.put(original, from);

        if let Some(c) = undo.captured {
            let is_ep =
                original.kind == PieceType::Pawn && Some(to) == undo.ep && from % 8 != to % 8;
            let cap_sq = if is_ep {
                if us == Color::White {
                    to - 8
                } else {
                    to + 8
                }
            } else {
                to
            };
            self.put(c, cap_sq);
        }

        if original.kind == PieceType::King && from.abs_diff(to) == 2 {
            let (rf, rt) = if to > from {
                (from + 3, from + 1)
            } else {
                (from - 4, from - 1)
            };
            let rook = Piece {
                color: us,
                kind: PieceType::Rook,
            };
            self.remove(rook, rt);
            self.put(rook, rf);
        }

        self.castling = undo.castling;
        self.ep = undo.ep;
        self.halfmove = undo.halfmove;
        self.hash = undo.hash; // sobrescreve os XOR feitos por put/remove acima
        if us == Color::Black {
            self.fullmove -= 1;
        }
    }
}
