//! Partida completa: a engine contra um jogador que escolhe lances legais ao acaso.
//!
//! Critério da Fase 2 (ROADMAP): vence 100 de 100 partidas, com 0 lances ilegais.
//! O de 100 partidas é `#[ignore]` (roda no release: `cargo test --release -- --ignored`).

use xadrez::play::{play_vs_random, Outcome, PlayConfig};
use xadrez::search::Limits;
use xadrez::Color;

fn config(nodes: u64) -> PlayConfig {
    PlayConfig {
        limits: Limits {
            max_depth: 8,
            max_nodes: nodes,
        },
        max_plies: 400,
    }
}

#[test]
fn partidas_curtas_contra_aleatorio_sem_lance_ilegal_e_com_vitoria() {
    for seed in 1..=6u64 {
        let cor = if seed % 2 == 0 {
            Color::White
        } else {
            Color::Black
        };
        let r = play_vs_random(cor, &config(5_000), seed);
        assert_eq!(r.illegal_moves, 0, "semente {seed}");
        assert_eq!(
            r.outcome,
            Outcome::Win(cor),
            "semente {seed}: {:?} em {} plies",
            r.outcome,
            r.plies
        );
    }
}

#[test]
fn partida_e_deterministica() {
    let a = play_vs_random(Color::White, &config(3_000), 7);
    let b = play_vs_random(Color::White, &config(3_000), 7);
    assert_eq!(a.moves, b.moves);
    assert_eq!(a.outcome, b.outcome);
}

#[test]
fn partida_termina_por_xeque_mate_com_lances_registrados() {
    let r = play_vs_random(Color::White, &config(5_000), 3);
    assert!(matches!(r.outcome, Outcome::Win(_)));
    assert_eq!(r.moves.len(), r.plies);
    assert!(r.plies < 400);
}

#[test]
#[ignore]
fn cem_partidas_contra_aleatorio() {
    let mut vitorias = 0;
    let mut ilegais = 0;
    for seed in 1..=100u64 {
        let cor = if seed % 2 == 0 {
            Color::White
        } else {
            Color::Black
        };
        let r = play_vs_random(cor, &config(20_000), seed);
        ilegais += r.illegal_moves;
        if r.outcome == Outcome::Win(cor) {
            vitorias += 1;
        } else {
            eprintln!("semente {seed}: {:?} em {} plies", r.outcome, r.plies);
        }
    }
    assert_eq!(ilegais, 0, "lances ilegais");
    assert_eq!(vitorias, 100, "vitórias em 100 partidas");
}
