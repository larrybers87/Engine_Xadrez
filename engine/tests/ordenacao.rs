//! Killers e history (ordenação dos lances quietos): só mudam a ORDEM em que os lances são
//! tentados, então o valor de raiz tem de ser idêntico ao da busca sem eles. O que muda é o
//! número de nós.

mod common;

use common::{posicoes_aleatorias, CANONICAS};
use xadrez::search::{search_q_ctl, Control};
use xadrez::tt::TranspositionTable;
use xadrez::Game;

fn variadas() -> Vec<String> {
    let mut fens: Vec<String> = CANONICAS.iter().map(|s| s.to_string()).collect();
    fens.extend(posicoes_aleatorias(60, 21));
    fens
}

fn rodar(fen: &str, depth: u32, no_ordering: bool, tt_estrita: bool) -> (i32, u64) {
    let mut tt = if tt_estrita {
        let mut t = TranspositionTable::new(16);
        t.strict_depth = true;
        t
    } else {
        TranspositionTable::disabled()
    };
    let ctl = Control {
        no_ordering,
        no_lmr: true,
        ..Control::default()
    };
    let r = search_q_ctl(&mut Game::from_fen(fen).unwrap(), depth, 64, &mut tt, &ctl);
    (r.score, r.nodes)
}

#[test]
fn ordenacao_mesmo_valor_sem_tt() {
    let (mut com, mut sem) = (0u64, 0u64);
    for fen in &variadas() {
        for depth in 1..=4 {
            let a = rodar(fen, depth, true, false);
            let b = rodar(fen, depth, false, false);
            assert_eq!(a.0, b.0, "divergência (sem TT) prof {depth}: {fen}");
            sem += a.1;
            com += b.1;
        }
    }
    eprintln!("nós sem ordenação {sem}, com ordenação {com}");
    assert!(com < sem, "killers e history deveriam reduzir nós");
}

#[test]
fn ordenacao_mesmo_valor_com_tt_estrita() {
    for fen in &variadas() {
        for depth in 1..=4 {
            let a = rodar(fen, depth, true, true);
            let b = rodar(fen, depth, false, true);
            assert_eq!(a.0, b.0, "divergência (TT estrita) prof {depth}: {fen}");
        }
    }
}
