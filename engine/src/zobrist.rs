//! Chaves de Zobrist: um número aleatório de 64 bits para cada fato da posição.
//!
//! O hash da posição é o XOR das chaves dos fatos verdadeiros. Como XOR é a própria
//! inversa, mover uma peça custa dois XOR, e desfazer o lance custa o mesmo.
//! Os números vêm de um gerador determinístico (splitmix64), então o hash de uma
//! posição é igual em qualquer máquina e em qualquer execução.

pub struct Zobrist {
    /// `piece[cor][tipo][casa]`
    pub piece: [[[u64; 64]; 6]; 2],
    pub side: u64,
    /// Indexada pelos 4 bits de direitos de roque (0 a 15).
    pub castling: [u64; 16],
    /// Indexada pela coluna da casa de en passant.
    pub ep_file: [u64; 8],
}

const fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

impl Zobrist {
    const fn new() -> Zobrist {
        let mut state: u64 = 0x5EED_C0FF_EE12_3456;
        let mut piece = [[[0u64; 64]; 6]; 2];
        let mut c = 0;
        while c < 2 {
            let mut p = 0;
            while p < 6 {
                let mut s = 0;
                while s < 64 {
                    piece[c][p][s] = splitmix64(&mut state);
                    s += 1;
                }
                p += 1;
            }
            c += 1;
        }
        let side = splitmix64(&mut state);
        let mut castling = [0u64; 16];
        let mut i = 0;
        while i < 16 {
            castling[i] = splitmix64(&mut state);
            i += 1;
        }
        let mut ep_file = [0u64; 8];
        let mut f = 0;
        while f < 8 {
            ep_file[f] = splitmix64(&mut state);
            f += 1;
        }
        Zobrist {
            piece,
            side,
            castling,
            ep_file,
        }
    }
}

pub static ZOBRIST: Zobrist = Zobrist::new();
