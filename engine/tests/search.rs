//! Busca: alpha-beta tem de dar o mesmo valor que o minimax puro, e achar mates.

mod common;

use common::{espelhar, posicoes_aleatorias, CANONICAS};
use xadrez::search::{minimax, minimax_opts, minimax_q, search, search_opts, search_q, MATE};
use xadrez::{perft, Board};

fn board(fen: &str) -> Board {
    Board::from_fen(fen).unwrap()
}

fn variadas() -> Vec<String> {
    let mut fens: Vec<String> = CANONICAS.iter().map(|s| s.to_string()).collect();
    fens.extend(posicoes_aleatorias(60, 21));
    assert!(fens.len() >= 50);
    fens
}

#[test]
fn alpha_beta_igual_ao_minimax_sem_quiescencia_profundidades_1_a_3() {
    for fen in &variadas() {
        for depth in 1..=3 {
            let mut b = board(fen);
            let esperado = minimax_opts(&mut b, depth, false);
            let r = search_opts(&mut b, depth, false);
            assert_eq!(r.score, esperado, "{fen} profundidade {depth}");
        }
    }
}

/// Com quiescência ilimitada, o minimax de referência (sem poda e sem ordenação) é fatorial
/// em posições cheias de capturas (passou de 250 s na profundidade 1). Por isso a referência
/// aqui limita a quiescência a 2 plies de capturas, e a busca com poda recebe o mesmo limite:
/// confere a poda e a quiescência em posições cheias, nas profundidades 1 a 3.
#[test]
fn alpha_beta_igual_ao_minimax_com_quiescencia_limitada_profundidades_1_a_3() {
    for fen in &variadas() {
        for depth in 1..=3 {
            let mut b = board(fen);
            let esperado = minimax_q(&mut b, depth, 2);
            let r = search_q(&mut b, depth, 2);
            assert_eq!(r.score, esperado, "{fen} profundidade {depth}");
        }
    }
}

/// Quiescência ilimitada: só dá para conferir em posições com poucas peças.
#[test]
fn alpha_beta_igual_ao_minimax_com_quiescencia_em_posicoes_esparsas() {
    let pecas = |fen: &str| {
        fen.split(' ')
            .next()
            .unwrap()
            .chars()
            .filter(|c| c.is_alphabetic())
            .count()
    };
    let esparsas: Vec<String> = posicoes_aleatorias(1500, 33)
        .into_iter()
        .filter(|f| pecas(f) <= 9)
        .take(50)
        .collect();
    assert!(
        esparsas.len() >= 50,
        "só {} posições esparsas",
        esparsas.len()
    );
    for fen in &esparsas {
        for depth in 1..=2 {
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
            let r = search_opts(&mut b, depth, false);
            let m = r.best.expect("há lances legais");
            let undo = b.make_move(m);
            let valor = -minimax_opts(&mut b, depth - 1, false);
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
                                     // Sem quiescência: a árvore inteira de profundidade 3 é exatamente a soma dos perft.
    let r = search_opts(&mut b, 3, false);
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
    // Com quiescência o mate em 1 já aparece na profundidade 1: em xeque ela busca as evasões.
    let r = search(&mut board("6k1/5ppp/8/8/8/8/8/R3K3 w - - 0 1"), 1);
    assert_eq!(r.score, MATE - 1);
    assert_eq!(r.best.unwrap().to_uci(), "a1a8");
    let r = search(&mut board("7k/8/6K1/8/8/8/8/R7 w - - 0 1"), 1);
    assert_eq!(r.score, MATE - 1);
    // O mesmo mate com as cores trocadas: as pretas é que dão mate.
    let r = search(
        &mut board(&espelhar("6k1/5ppp/8/8/8/8/8/R3K3 w - - 0 1")),
        1,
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
        // Lance, resposta, lance-mate: 3 plies; a quiescência vê o mate no último.
        let r = search(&mut board(fen), 3);
        assert_eq!(r.score, MATE - 3, "{fen}");
        // Sem quiescência o mate só aparece um ply mais fundo.
        assert_eq!(
            search_opts(&mut board(fen), 4, false).score,
            MATE - 3,
            "{fen}"
        );
        let raso = search(&mut board(fen), 2);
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

#[test]
fn quiescencia_nao_troca_dama_por_peao_no_horizonte() {
    // O peão de d5 está defendido por c6. Em profundidade 1, sem quiescência, Dxd5 parece
    // ganhar um peão porque a busca para antes da recaptura cxd5.
    let mut b = board("4k3/8/2p5/3p4/8/8/8/3QK3 w - - 0 1");
    let r = search(&mut b, 1);
    assert_ne!(
        r.best.unwrap().to_uci(),
        "d1d5",
        "a dama foi dada por um peão"
    );
    assert!(r.score > 600, "dama contra dois peões: {}", r.score);
}

#[test]
fn quiescencia_ainda_captura_peao_indefeso() {
    let mut b = board("4k3/8/8/3p4/8/8/8/3QK3 w - - 0 1");
    assert_eq!(search(&mut b, 1).best.unwrap().to_uci(), "d1d5");
}

#[test]
fn quiescencia_enxerga_a_recaptura_longa() {
    // Torre toma o cavalo defendido por peão: perde a troca (R por N), mesmo no horizonte.
    let mut b = board("4k3/8/4p3/3n4/8/8/8/3RK3 w - - 0 1");
    let r = search(&mut b, 1);
    assert_ne!(r.best.unwrap().to_uci(), "d1d5");
}

#[test]
fn quiescencia_com_xeque_nao_trava() {
    // Muitas peças em xeque e capturas: a busca termina e é determinística.
    for fen in posicoes_aleatorias(30, 99) {
        let mut b = board(&fen);
        let a = search(&mut b, 2);
        let c = search(&mut b, 2);
        assert_eq!((a.score, a.nodes), (c.score, c.nodes), "{fen}");
    }
}
