//! Partida completa: a engine contra um jogador que sorteia lances legais.
//!
//! Serve de teste de sanidade da Fase 2 (a engine tem de vencer um jogador aleatório sem nunca
//! jogar um lance ilegal) e de base para o autojogo da Fase 3. Tudo é determinístico: o
//! sorteio vem de uma semente, e a busca usa limite de nós (regra 8 do CLAUDE.md).

use crate::board::START_FEN;
use crate::game::{DrawReason, Game};
use crate::search::{search_iterative, Limits};
use crate::types::{Color, Move};

/// Como a partida termina.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Outcome {
    /// Xeque-mate: a cor indicada venceu.
    Win(Color),
    /// Afogamento: o lado a jogar não tem lance e não está em xeque.
    Stalemate,
    /// Empate por regra (repetição, 50 lances, material insuficiente).
    Draw(DrawReason),
    /// Passou do limite de plies sem terminar.
    MaxPlies,
}

pub struct PlayConfig {
    /// Limites da busca da engine a cada lance.
    pub limits: Limits,
    /// Para a partida depois de tantos plies (meios-lances).
    pub max_plies: usize,
}

pub struct GameReport {
    pub outcome: Outcome,
    pub plies: usize,
    /// Lances que a engine devolveu e que não eram legais. Tem de ser 0.
    pub illegal_moves: u32,
    /// Todos os lances jogados, em notação UCI.
    pub moves: Vec<String>,
    /// Quem era a engine.
    pub engine: Color,
}

/// Gerador pseudoaleatório determinístico (xorshift64*).
pub struct Rng(pub u64);

impl Rng {
    pub fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
}

/// Uma partida a partir da posição inicial. `seed` decide o jogador aleatório.
pub fn play_vs_random(engine: Color, config: &PlayConfig, seed: u64) -> GameReport {
    play_vs_random_with(engine, config, seed, |_, _| {})
}

/// Como `play_vs_random`, chamando `on_move(jogo, lance)` depois de cada lance (para imprimir
/// o tabuleiro no terminal).
pub fn play_vs_random_with(
    engine: Color,
    config: &PlayConfig,
    seed: u64,
    mut on_move: impl FnMut(&Game, Move),
) -> GameReport {
    let mut game = Game::from_fen(START_FEN).expect("FEN inicial é válida");
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut moves = Vec::new();
    let mut illegal = 0;
    let outcome = loop {
        let legal = game.board.legal_moves();
        if legal.is_empty() {
            break if game.board.in_check() {
                Outcome::Win(game.side().flip())
            } else {
                Outcome::Stalemate
            };
        }
        if let Some(reason) = game.draw_reason() {
            break Outcome::Draw(reason);
        }
        if moves.len() >= config.max_plies {
            break Outcome::MaxPlies;
        }
        let m = if game.side() == engine {
            let chosen = search_iterative(&mut game, config.limits).best;
            match chosen {
                Some(m) if legal.as_slice().contains(&m) => m,
                _ => {
                    // Não deve acontecer; se acontecer, conta e segue com um lance legal.
                    illegal += 1;
                    legal.as_slice()[0]
                }
            }
        } else {
            legal.as_slice()[(rng.next_u64() % legal.len() as u64) as usize]
        };
        moves.push(m.to_uci());
        game.play(m);
        on_move(&game, m);
    };
    GameReport {
        outcome,
        plies: moves.len(),
        illegal_moves: illegal,
        moves,
        engine,
    }
}
