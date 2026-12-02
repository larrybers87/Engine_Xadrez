//! Busca: alpha-beta tem de dar o mesmo valor que o minimax puro, e achar mates.

mod common;

use common::{espelhar, posicoes_aleatorias, CANONICAS};
use xadrez::search::{minimax, search, MATE};
use xadrez::{perft, Board};

fn board(fen: &str) -> Board {
    Board::from_fen(fen).unwrap()
}

#[test]
fn alpha_beta_igual_ao_minimax_em_50_posicoes() {
    let mut fens: Vec<String> = CANONICAS.iter().map(|s| s.to_string()).collect();
    fens.extend(posicoes_aleatorias(60, 21));
    assert!(fens.len() >= 50);
    for fen in &fens {
        for depth in 1..=3 {
            let mut b = board(fen);
            let esperado = minimax(&mut b, depth);
            let r = search(&mut b, depth);
            assert_eq!(r.score, esperado, "{fen} profundidade {depth}");
        }
    }
}

#[test]
fn melhor_lance_tem_o_valor_devolvido() {
    // O lance escolhido, jogado e avaliado com uma busca um nível mais raso, dá o mesmo valor.
    for fen in posicoes_aleatorias(20, 5) {
        for depth in 1..=3 {
            let mut b = board(&fen);
            let r = search(&mut b, depth);
            let m = r.best.expect("há lances legais");
            let undo = b.make_move(m);
            let valor = -minimax(&mut b, depth - 1);
            b.unmake_move(m, undo);
            // Distância de mate: vista da raiz, o filho está um ply mais longe.
            let esperado = if valor.abs() > MATE - 100 {
                valor - valor.signum()
            } else {
                valor
            };
            assert_eq!(r.score, esperado, "{fen} profundidade {depth}");
        }
    }
}

#[test]
fn poda_visita_menos_nos_que_a_arvore_inteira() {
    let mut b = board(CANONICAS[1]); // Kiwipete
    let r = search(&mut b, 3);
    let arvore: u64 = (1..=3).map(|d| perft(&mut b, d)).sum();
    assert!(
        r.nodes < arvore,
        "alpha-beta {} nós contra árvore inteira {}",
        r.nodes,
        arvore
    );
}

#[test]
fn mate_em_1_e_encontrado() {
    let r = search(&mut board("6k1/5ppp/8/8/8/8/8/R3K3 w - - 0 1"), 2);
    assert_eq!(r.score, MATE - 1);
    assert_eq!(r.best.unwrap().to_uci(), "a1a8");
    let r = search(&mut board("7k/8/6K1/8/8/8/8/R7 w - - 0 1"), 2);
    assert_eq!(r.score, MATE - 1);
    // O mesmo mate com as cores trocadas: as pretas é que dão mate.
    let r = search(
        &mut board(&espelhar("6k1/5ppp/8/8/8/8/8/R3K3 w - - 0 1")),
        2,
    );
    assert_eq!(r.score, MATE - 1);
    assert_eq!(r.best.unwrap().to_uci(), "a8a1");
}

/// Mates em exatamente 2 lances, confirmados com o python-chess (solver independente).
const MATES_EM_2: [&str; 4] = [
    "8/8/8/8/3P3k/8/5K2/1Q6 w - - 0 1",
    "8/8/8/8/1Q6/7k/7P/5K2 w - - 0 1",
    "8/6P1/8/8/k7/8/5K2/1Q6 w - - 0 1",
    "8/7R/8/4R1K1/8/8/8/k7 w - - 0 1",
];

#[test]
fn mate_em_2_e_encontrado() {
    for fen in MATES_EM_2 {
        let r = search(&mut board(fen), 4);
        assert_eq!(r.score, MATE - 3, "{fen}");
        // Com profundidade 3 não dá para ver o mate: o 4º ply é o do mate.
        let raso = search(&mut board(fen), 3);
        assert!(raso.score < MATE - 100, "{fen}: mate visto cedo demais");
    }
}

#[test]
fn mate_e_afogamento_na_raiz() {
    let mut b = board("rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3");
    let r = search(&mut b, 3);
    assert_eq!(r.score, -MATE);
    assert!(r.best.is_none());
    let mut b = board("7k/5Q2/8/8/8/8/8/K7 b - - 0 1");
    let r = search(&mut b, 3);
    assert_eq!(r.score, 0);
    assert!(r.best.is_none());
}

#[test]
fn busca_e_deterministica_e_nao_altera_o_tabuleiro() {
    let mut b = board(CANONICAS[5]);
    let antes = (b.to_fen(), b.hash);
    let a = search(&mut b, 3);
    assert_eq!((b.to_fen(), b.hash), antes);
    let c = search(&mut b, 3);
    assert_eq!((a.score, a.nodes, a.best), (c.score, c.nodes, c.best));
}
