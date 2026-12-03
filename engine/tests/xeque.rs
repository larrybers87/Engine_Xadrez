//! Extensão de xeque: muda a árvore de busca, então não há equivalência de valor de raiz com a
//! busca sem extensão. A rede de segurança é outra: a busca tem de terminar, o custo tem de ficar
//! limitado em posições com xeques em sequência (teto de extensões por caminho) e os mates
//! continuam sendo achados.

mod common;

use common::{posicoes_aleatorias, CANONICAS};
use xadrez::search::{search_iterative, search_q_ctl, Control, Limits, SearchResult, MATE};
use xadrez::tt::TranspositionTable;
use xadrez::Game;

/// Posições com xeques em sequência: rainhas soltas, rei exposto, xeque perpétuo possível.
const COM_XEQUES: &[&str] = &[
    "6k1/5ppp/8/8/8/8/1q3PPP/3Q2K1 w - - 0 1",
    "3r2k1/5ppp/8/8/8/8/3Q1PPP/3R2K1 w - - 0 1",
    "3q2k1/5ppp/8/8/8/8/5PPP/3Q2K1 w - - 0 1",
    "6k1/6pp/8/8/8/2q5/6PP/5QK1 w - - 0 1",
    "8/8/8/8/8/6k1/4q3/5K1R w - - 0 1",
    "4k3/8/8/8/8/8/4q3/R3K2R w KQ - 0 1",
    "k7/8/8/8/8/8/1q6/K2Q4 w - - 0 1",
    "q5k1/5ppp/8/8/8/8/5PPP/Q5K1 w - - 0 1",
    "2r3k1/5ppp/8/8/8/8/5PPP/2R1Q1K1 w - - 0 1",
    "r2q1rk1/ppp2ppp/2n5/3Np3/2B1P3/8/PPP2PPP/R2Q1RK1 b - - 0 1",
];

fn rodar(fen: &str, depth: u32, sem_ext: bool) -> SearchResult {
    let ctl = Control {
        no_check_ext: sem_ext,
        ..Control::default()
    };
    let mut tt = TranspositionTable::disabled();
    search_q_ctl(&mut Game::from_fen(fen).unwrap(), depth, 64, &mut tt, &ctl)
}

#[test]
fn a_busca_termina_com_custo_limitado_em_posicoes_com_muitos_xeques() {
    let mut aleatorias: Vec<String> = posicoes_aleatorias(200, 33)
        .into_iter()
        .filter(|f| Game::from_fen(f).unwrap().board.in_check())
        .take(10)
        .collect();
    let mut fens: Vec<String> = COM_XEQUES.iter().map(|s| s.to_string()).collect();
    fens.append(&mut aleatorias);
    // Posições já em mate ou afogamento não têm lance a buscar.
    fens.retain(|f| !Game::from_fen(f).unwrap().board.legal_moves().is_empty());
    assert!(fens.len() >= 12, "só {} posições", fens.len());
    let (mut com, mut sem) = (0u64, 0u64);
    for fen in &fens {
        for depth in 1..=5 {
            let a = rodar(fen, depth, true);
            let b = rodar(fen, depth, false);
            assert!(b.best.is_some(), "{fen}");
            assert!(b.score.abs() <= MATE, "{fen}");
            // O teto de extensões limita o crescimento: sem ele, este limite seria estourado
            // por uma sequência de xeques. 40x é folga larga, não uma medida.
            assert!(
                b.nodes <= 40 * a.nodes + 5_000,
                "explosão em profundidade {depth}: {fen} ({} contra {} nós)",
                b.nodes,
                a.nodes
            );
            sem += a.nodes;
            com += b.nodes;
        }
    }
    eprintln!(
        "nós sem extensão {sem}, com extensão {com} ({:.2}x)",
        com as f64 / sem as f64
    );
}

#[test]
fn varias_posicoes_variadas_terminam_e_dao_lance_legal() {
    let mut fens: Vec<String> = CANONICAS.iter().map(|s| s.to_string()).collect();
    fens.extend(posicoes_aleatorias(40, 21));
    for fen in &fens {
        let r = rodar(fen, 4, false);
        let mut g = Game::from_fen(fen).unwrap();
        let legais = g.board.legal_moves();
        if legais.is_empty() {
            continue;
        }
        assert!(legais.as_slice().contains(&r.best.unwrap()), "{fen}");
    }
}

#[test]
fn iterativo_com_extensao_respeita_o_limite_de_nos_no_xeque_perpetuo() {
    // Rainha adversária dando xeques: com o teto, a profundidade nominal volta a diminuir e o
    // limite de nós é obedecido com folga (a iteração em curso é abandonada, não corre solta).
    for fen in COM_XEQUES {
        if Game::from_fen(fen).unwrap().board.legal_moves().is_empty() {
            continue;
        }
        let lim = Limits {
            max_depth: 12,
            max_nodes: 200_000,
        };
        let r = search_iterative(&mut Game::from_fen(fen).unwrap(), lim);
        assert!(r.best.is_some(), "{fen}");
        assert!(
            r.nodes < 400_000,
            "limite de nós ignorado: {fen} ({})",
            r.nodes
        );
    }
}

#[test]
fn mates_continuam_sendo_achados() {
    for (fen, plies) in [
        ("8/8/8/8/3P3k/8/5K2/1Q6 w - - 0 1", 3),
        ("8/7R/8/4R1K1/8/8/8/k7 w - - 0 1", 3),
    ] {
        let lim = Limits {
            max_depth: 8,
            max_nodes: u64::MAX,
        };
        let r = search_iterative(&mut Game::from_fen(fen).unwrap(), lim);
        assert!(r.score >= MATE - 16, "{fen}: {}", r.score);
        assert!(r.pv.len() <= 16, "{fen}");
        let _ = plies;
    }
}
