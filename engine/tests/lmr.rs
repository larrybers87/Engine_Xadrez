//! LMR (redução de lances tardios): poda de propósito, então NÃO preserva o valor da raiz.
//! O que se testa: ela reduz nós, devolve lance legal, e não mexe em quem não tem lance tardio
//! reduzível (profundidade 1 e 2: `depth >= 3` é exigido).

mod common;

use common::{posicoes_aleatorias, CANONICAS};
use xadrez::search::{search_q_ctl, Control};
use xadrez::tt::TranspositionTable;
use xadrez::Game;

fn rodar(fen: &str, depth: u32, no_lmr: bool) -> (i32, u64, Option<xadrez::types::Move>) {
    let ctl = Control {
        no_lmr,
        ..Control::default()
    };
    let mut tt = TranspositionTable::new(16);
    let g = &mut Game::from_fen(fen).unwrap();
    let r = search_q_ctl(g, depth, 64, &mut tt, &ctl);
    (r.score, r.nodes, r.best)
}

fn variadas() -> Vec<String> {
    let mut fens: Vec<String> = CANONICAS.iter().map(|s| s.to_string()).collect();
    fens.extend(posicoes_aleatorias(30, 33));
    fens
}

#[test]
fn lmr_nao_muda_profundidades_rasas() {
    for fen in &variadas() {
        for depth in 1..=2 {
            let a = rodar(fen, depth, true);
            let b = rodar(fen, depth, false);
            assert_eq!(a, b, "prof {depth}: {fen}");
        }
    }
}

#[test]
fn lmr_reduz_nos_e_devolve_lance_legal() {
    let (mut com, mut sem) = (0u64, 0u64);
    for fen in &variadas() {
        let a = rodar(fen, 6, true);
        let b = rodar(fen, 6, false);
        sem += a.1;
        com += b.1;
        if let Some(m) = b.2 {
            let legais = Game::from_fen(fen).unwrap().board.legal_moves();
            assert!(legais.as_slice().contains(&m), "lance ilegal: {fen}");
        }
    }
    eprintln!("nós sem LMR {sem}, com LMR {com}");
    assert!(com < sem, "a LMR deveria reduzir nós");
}
