//! Tabela de transposição (TT): memória de posições já buscadas.
//!
//! A mesma posição aparece por caminhos diferentes (transposição: 1.Cf3 d5 2.d4 e 1.d4 d5 2.Cf3
//! chegam ao mesmo lugar). Sem memória, a busca refaz o trabalho. A TT guarda, por posição, o
//! valor encontrado, a profundidade, o melhor lance e o **tipo** do valor:
//!
//! - `Exact`: o valor é o valor da posição naquela profundidade;
//! - `Lower`: houve corte beta; o valor real é **pelo menos** este (fail-high);
//! - `Upper`: nenhum lance chegou a alpha; o valor real é **no máximo** este (fail-low).
//!
//! Chave: o hash de Zobrist completo de 64 bits fica **guardado** na entrada e é comparado por
//! inteiro. Usar só o índice (parte do hash) como identidade faria posições diferentes
//! passarem uma pela outra. A chance de duas posições distintas terem o mesmo hash de 64
//! bits é ~2^-64 por par, desprezível aqui; o teste `chave_diferente_nao_acerta` cobre o caso.
//!
//! Substituição (uma entrada por casa da tabela): troca-se se a casa está vazia, é da mesma
//! posição (e a nova é pelo menos tão funda, ou a antiga é de uma busca anterior), é de uma
//! busca mais antiga (idade diferente) ou a nova é pelo menos tão funda quanto a guardada.
//! Entradas fundas da busca atual protegem-se contra rasas de outras posições.
//!
//! Mates: o valor de um mate é `MATE - ply` (distância até a raiz), então o mesmo mate vale
//! coisas diferentes em plies diferentes. Ao guardar, converte-se para distância **desde esta
//! posição** (`score_to_tt`); ao ler, de volta para o ply atual (`score_from_tt`).

use crate::search::MATE;
use crate::types::{Move, PieceType};

/// Tipo do valor guardado.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Bound {
    Lower = 1,
    Upper = 2,
    Exact = 3,
}

impl Bound {
    fn from_bits(b: u8) -> Option<Bound> {
        match b {
            1 => Some(Bound::Lower),
            2 => Some(Bound::Upper),
            3 => Some(Bound::Exact),
            _ => None,
        }
    }
}

/// Uma entrada, em 16 bytes (8 de chave + 2 + 2 + 1 + 1, alinhado a 8).
#[derive(Copy, Clone)]
struct Entry {
    key: u64,
    mv: u16,
    score: i16,
    depth: u8,
    /// bits 0-1: `Bound` (0 = vazia); bits 2-7: idade da busca.
    flags: u8,
}

impl Entry {
    const EMPTY: Entry = Entry {
        key: 0,
        mv: 0,
        score: 0,
        depth: 0,
        flags: 0,
    };

    fn bound(&self) -> Option<Bound> {
        Bound::from_bits(self.flags & 3)
    }

    fn age(&self) -> u8 {
        self.flags >> 2
    }
}

/// O que `probe` devolve.
#[derive(Copy, Clone, Debug)]
pub struct TtHit {
    pub mv: Option<Move>,
    /// Valor como foi guardado (relativo à posição); use `score_from_tt` com o ply atual.
    pub score: i32,
    pub depth: u8,
    pub bound: Bound,
}

pub struct TranspositionTable {
    entries: Vec<Entry>,
    age: u8,
    /// Só para testes: se verdadeiro, um corte só vale quando a profundidade guardada é
    /// **igual** à pedida. Assim a TT não traz informação mais funda e o valor da raiz tem de
    /// ser idêntico ao da busca sem TT (ver `engine/tests/tt.rs`).
    pub strict_depth: bool,
}

const ENTRY_BYTES: usize = 16;

impl TranspositionTable {
    /// Tabela com `mb` megabytes (0 = desligada: nunca acerta nem guarda).
    pub fn new(mb: usize) -> TranspositionTable {
        let mut t = TranspositionTable {
            entries: Vec::new(),
            age: 0,
            strict_depth: false,
        };
        t.resize(mb);
        t
    }

    pub fn disabled() -> TranspositionTable {
        TranspositionTable::new(0)
    }

    /// Redimensiona (e zera). `mb = 0` desliga. Devolve `false`, sem mexer na tabela atual,
    /// se não há memória para `mb` megabytes (em vez de abortar o processo).
    pub fn resize(&mut self, mb: usize) -> bool {
        let Some(n) = mb.checked_mul(1024 * 1024).map(|bytes| bytes / ENTRY_BYTES) else {
            return false;
        };
        let mut novo: Vec<Entry> = Vec::new();
        if novo.try_reserve_exact(n).is_err() {
            return false;
        }
        novo.resize(n, Entry::EMPTY);
        self.entries = novo;
        self.age = 0;
        true
    }

    pub fn clear(&mut self) {
        self.entries.fill(Entry::EMPTY);
        self.age = 0;
    }

    pub fn is_enabled(&self) -> bool {
        !self.entries.is_empty()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Começa uma nova busca: entradas antigas passam a ser substituíveis.
    pub fn new_search(&mut self) {
        self.age = (self.age + 1) & 63;
    }

    #[inline]
    fn index(&self, key: u64) -> usize {
        // Redução "multiply-shift": mapeia o hash em [0, len) sem exigir potência de 2.
        ((key as u128 * self.entries.len() as u128) >> 64) as usize
    }

    pub fn probe(&self, key: u64) -> Option<TtHit> {
        if self.entries.is_empty() {
            return None;
        }
        let e = &self.entries[self.index(key)];
        let bound = e.bound()?;
        if e.key != key {
            return None; // verificação da chave completa de 64 bits
        }
        Some(TtHit {
            mv: unpack_move(e.mv),
            score: e.score as i32,
            depth: e.depth,
            bound,
        })
    }

    /// Guarda um resultado. `score` já convertido por `score_to_tt`.
    pub fn store(&mut self, key: u64, mv: Option<Move>, score: i32, depth: u32, bound: Bound) {
        if self.entries.is_empty() {
            return;
        }
        let i = self.index(key);
        let age = self.age;
        let depth = depth.min(255) as u8;
        let old = self.entries[i];
        let mut mv_packed = mv.map_or(0, pack_move);
        let replace = match old.bound() {
            None => true,
            Some(_) if old.key == key => {
                if mv_packed == 0 {
                    mv_packed = old.mv; // não perde o lance que já se conhecia
                }
                depth >= old.depth || old.age() != age
            }
            Some(_) => old.age() != age || depth >= old.depth,
        };
        if replace {
            self.entries[i] = Entry {
                key,
                mv: mv_packed,
                score: score.clamp(-32_000, 32_000) as i16,
                depth,
                flags: bound as u8 | (age << 2),
            };
        }
    }

    /// Ocupação em permil (0..=1000), amostrando as primeiras entradas, como o campo
    /// `hashfull` do UCI. Conta só entradas da busca atual.
    pub fn hashfull(&self) -> u32 {
        let n = self.entries.len().min(1000);
        if n == 0 {
            return 0;
        }
        let used = self.entries[..n]
            .iter()
            .filter(|e| e.bound().is_some() && e.age() == self.age)
            .count();
        (used * 1000 / n) as u32
    }
}

impl Default for TranspositionTable {
    fn default() -> Self {
        TranspositionTable::disabled()
    }
}

/// Valor de busca (relativo à raiz) -> valor guardado (relativo a esta posição).
#[inline]
pub fn score_to_tt(score: i32, ply: i32) -> i32 {
    if score > MATE - 100 {
        score + ply
    } else if score < -(MATE - 100) {
        score - ply
    } else {
        score
    }
}

/// Valor guardado -> valor de busca no ply atual.
#[inline]
pub fn score_from_tt(score: i32, ply: i32) -> i32 {
    if score > MATE - 100 {
        score - ply
    } else if score < -(MATE - 100) {
        score + ply
    } else {
        score
    }
}

fn pack_move(m: Move) -> u16 {
    let promo = match m.promo {
        None => 0,
        Some(PieceType::Knight) => 1,
        Some(PieceType::Bishop) => 2,
        Some(PieceType::Rook) => 3,
        Some(_) => 4,
    };
    (m.from as u16) | ((m.to as u16) << 6) | (promo << 12)
}

fn unpack_move(p: u16) -> Option<Move> {
    if p == 0 {
        return None;
    }
    let promo = match p >> 12 {
        0 => None,
        1 => Some(PieceType::Knight),
        2 => Some(PieceType::Bishop),
        3 => Some(PieceType::Rook),
        _ => Some(PieceType::Queen),
    };
    Some(Move {
        from: (p & 63) as u8,
        to: ((p >> 6) & 63) as u8,
        promo,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entrada_tem_16_bytes() {
        assert_eq!(std::mem::size_of::<Entry>(), ENTRY_BYTES);
    }

    #[test]
    fn lance_empacota_e_desempacota() {
        for from in [0u8, 12, 63] {
            for to in [1u8, 28, 62] {
                for promo in [
                    None,
                    Some(PieceType::Knight),
                    Some(PieceType::Bishop),
                    Some(PieceType::Rook),
                    Some(PieceType::Queen),
                ] {
                    let m = Move { from, to, promo };
                    assert_eq!(unpack_move(pack_move(m)), Some(m));
                }
            }
        }
        assert_eq!(unpack_move(0), None);
    }

    #[test]
    fn mate_vai_e_volta_com_o_ply() {
        // mate dado no ply absoluto 7, visto de uma posição no ply 3: faltam 4 plies
        let visto_na_raiz = MATE - 7;
        let guardado = score_to_tt(visto_na_raiz, 3);
        assert_eq!(guardado, MATE - 4);
        // lido numa posição que está no ply 5: o mesmo mate agora fica em 5 + 4 = 9
        assert_eq!(score_from_tt(guardado, 5), MATE - 9);
        // sofrido: simétrico
        assert_eq!(score_to_tt(-(MATE - 7), 3), -(MATE - 4));
        assert_eq!(score_from_tt(-(MATE - 4), 5), -(MATE - 9));
        // valores comuns não mudam
        for s in [-500, 0, 123, 29_000] {
            assert_eq!(score_from_tt(score_to_tt(s, 9), 2), s);
        }
    }

    fn mv(from: u8, to: u8) -> Move {
        Move {
            from,
            to,
            promo: None,
        }
    }

    #[test]
    fn guarda_e_le() {
        let mut t = TranspositionTable::new(1);
        t.store(0xABCD_1234_5678_9ABC, Some(mv(12, 28)), 57, 5, Bound::Exact);
        let h = t.probe(0xABCD_1234_5678_9ABC).unwrap();
        assert_eq!(
            (h.mv, h.score, h.depth, h.bound),
            (Some(mv(12, 28)), 57, 5, Bound::Exact)
        );
        assert!(t.probe(1).is_none());
    }

    #[test]
    fn chave_diferente_nao_acerta() {
        // Duas chaves que caem na MESMA casa (mesmos bits altos) mas diferem nos baixos.
        let mut t = TranspositionTable::new(1);
        let a = 0x1234_5678_0000_0001u64;
        let b = 0x1234_5678_0000_0002u64;
        assert_eq!(t.index(a), t.index(b));
        t.store(a, None, 10, 3, Bound::Lower);
        assert!(t.probe(a).is_some());
        assert!(t.probe(b).is_none(), "chave completa tem de ser verificada");
    }

    #[test]
    fn substituicao_por_profundidade_e_idade() {
        let mut t = TranspositionTable::new(1);
        let a = 0x1234_5678_0000_0001u64;
        let b = 0x1234_5678_0000_0002u64; // mesma casa
        t.store(a, None, 1, 8, Bound::Exact);
        // mesma busca, mais raso e outra posição: não substitui
        t.store(b, None, 2, 3, Bound::Exact);
        assert!(t.probe(a).is_some() && t.probe(b).is_none());
        // mesma busca, igual ou mais fundo: substitui
        t.store(b, None, 2, 8, Bound::Exact);
        assert!(t.probe(b).is_some() && t.probe(a).is_none());
        // busca nova: a raso substitui a funda velha
        t.new_search();
        t.store(a, None, 3, 1, Bound::Exact);
        assert!(t.probe(a).is_some() && t.probe(b).is_none());
    }

    #[test]
    fn mesma_posicao_mantem_o_lance_conhecido() {
        let mut t = TranspositionTable::new(1);
        let k = 0x42u64 << 40;
        t.store(k, Some(mv(1, 18)), 5, 4, Bound::Lower);
        t.store(k, None, -9, 6, Bound::Upper);
        let h = t.probe(k).unwrap();
        assert_eq!((h.mv, h.depth, h.bound), (Some(mv(1, 18)), 6, Bound::Upper));
    }

    #[test]
    fn resize_impossivel_nao_aborta_e_mantem_a_tabela() {
        let mut t = TranspositionTable::new(1);
        t.store(5 << 40, None, 1, 1, Bound::Exact);
        assert!(!t.resize(usize::MAX / (1024 * 1024))); // pede ~16 exabytes
        assert!(!t.resize(usize::MAX)); // overflow na conta de bytes
        assert!(
            t.probe(5 << 40).is_some(),
            "a tabela antiga tem de continuar"
        );
        assert!(t.resize(2));
    }

    #[test]
    fn desligada_nao_guarda() {
        let mut t = TranspositionTable::disabled();
        t.store(7, None, 1, 1, Bound::Exact);
        assert!(t.probe(7).is_none());
        assert!(!t.is_enabled());
    }
}
