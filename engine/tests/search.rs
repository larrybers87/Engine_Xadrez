//! Busca: alpha-beta tem de dar o mesmo valor que o minimax puro, e achar mates.

mod common;

use common::{espelhar, posicoes_aleatorias, CANONICAS};
use xadrez::search::{
    minimax, minimax_opts, minimax_q, search, search_opts, search_q_ctl, Control, SearchResult,
    MATE,
};
use xadrez::tt::TranspositionTable;
use xadrez::{perft, Game};

const QFULL: u32 = 64; // = MAX_PLY (quiescência sem limite prático)

/// Busca de profundidade fixa SEM a extensão de xeque. Os minimax de referência não estendem,
/// então a equivalência de valor só vale com a extensão desligada (ela muda o valor de propósito;
/// seus testes estão em `xeque.rs`). Esta é uma exceção deliberada, registrada na retomada
/// (seção 10.5): estes testes falhavam com a extensão ligada e ficaram escondidos atrás de
/// `mates.rs` até o `pre_push` passar a usar `cargo test --no-fail-fast`.
fn sem_ext(game: &mut Game, depth: u32, qdepth: u32) -> SearchResult {
    let ctl = Control {
        no_check_ext: true,
        no_lmr: true,
        ..Control::default()
    };
    search_q_ctl(
        game,
        depth,
        qdepth,
        &mut TranspositionTable::disabled(),
        &ctl,
    )
}

fn board(fen: &str) -> Game {
    Game::from_fen(fen).unwrap()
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
            let r = sem_ext(&mut b, depth, 0);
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
            let r = sem_ext(&mut b, depth, 2);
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
            let r = sem_ext(&mut b, depth, QFULL);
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
            let r = sem_ext(&mut b, depth, 0);
            let m = r.best.expect("há lances legais");
            b.play(m);
            let valor = -minimax_opts(&mut b, depth - 1, false);
            b.undo();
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
    let arvore: u64 = (1..=3).map(|d| perft(&mut b.board, d)).sum();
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
    let antes = (b.board.to_fen(), b.board.hash);
    let a = search(&mut b, 3);
    assert_eq!((b.board.to_fen(), b.board.hash), antes);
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

/// A regra dos 50 lances vale dentro da busca: com 99 meios-lances, lance de torre empata.
#[test]
fn busca_respeita_a_regra_dos_50_lances() {
    // Só lance de peão (ou captura) evita o empate no próximo meio-lance.
    let mut g = board("4k3/8/8/8/8/8/P7/R3K3 w - - 99 80");
    let r = search(&mut g, 2);
    let lance = r.best.unwrap().to_uci();
    assert!(lance == "a2a3" || lance == "a2a4", "escolheu {lance}");
    assert!(r.score > 400, "valor {}", r.score);
}

/// Xeque-mate no 100º meio-lance vence a regra dos 50 lances.
#[test]
fn mate_vence_a_regra_dos_50_lances() {
    let mut g = board("6k1/5ppp/8/8/8/8/8/R3K3 w - - 99 80");
    let r = search(&mut g, 1);
    assert_eq!(r.score, MATE - 1);
    assert_eq!(r.best.unwrap().to_uci(), "a1a8");
}

/// Quem está perdendo escolhe repetir: a posição resultante já ocorreu, então vale 0.
#[test]
fn busca_prefere_repeticao_a_perder_uma_dama() {
    let mut g = board("rnb1kbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    for m in ["g1f3", "g8f6", "f3g1", "f6g8", "g1f3"] {
        let mv = g.board.parse_uci(m).unwrap();
        g.play(mv);
    }
    // Pretas jogam: g8f6 repete a posição que já ocorreu depois de 1.Cf3 Cf6.
    let r = search(&mut g, 1);
    assert_eq!(r.best.unwrap().to_uci(), "g8f6");
    assert_eq!(r.score, 0);
}

/// A raiz não é declarada empate: mesmo repetida, a busca devolve um lance.
#[test]
fn raiz_repetida_ainda_devolve_lance() {
    let mut g = board("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    for m in ["g1f3", "g8f6", "f3g1", "f6g8"] {
        let mv = g.board.parse_uci(m).unwrap();
        g.play(mv);
    }
    assert_eq!(g.repetition_count(), 2);
    assert!(search(&mut g, 2).best.is_some());
}

#[test]
fn material_insuficiente_vale_zero_na_busca() {
    // Bispo contra rei é empate, apesar dos +330 da avaliação estática.
    let mut g = board("4k3/8/8/8/8/8/8/3BK3 w - - 0 1");
    assert_eq!(search(&mut g, 2).score, 0);
}

// ---- Aprofundamento iterativo com limite de nós ----

use xadrez::search::{search_iterative, Limits};

fn ilimitado(depth: u32) -> Limits {
    Limits {
        max_depth: depth,
        max_nodes: u64::MAX,
    }
}

#[test]
fn iterativo_chega_a_profundidade_pedida_com_o_mesmo_valor() {
    for fen in posicoes_aleatorias(15, 41) {
        let fixa = search(&mut board(&fen), 3);
        let it = search_iterative(&mut board(&fen), ilimitado(3));
        assert_eq!(it.depth, 3, "{fen}");
        assert_eq!(it.score, fixa.score, "{fen}");
        assert!(it.best.is_some());
    }
}

#[test]
fn iterativo_respeita_o_limite_de_nos_e_devolve_lance_legal() {
    let mut g = board(CANONICAS[1]); // Kiwipete: profundidade 5 custa 147 milhões de nós
    let limite = 20_000;
    let r = search_iterative(
        &mut g,
        Limits {
            max_depth: 12,
            max_nodes: limite,
        },
    );
    assert!(r.depth >= 1 && r.depth < 12, "profundidade {}", r.depth);
    assert!(r.nodes < 2 * limite, "{} nós para limite {limite}", r.nodes);
    let m = r.best.expect("deve haver lance");
    assert!(g.board.legal_moves().as_slice().contains(&m));
    // A busca não mexe na posição.
    assert_eq!(g.board.to_fen(), CANONICAS[1]);
}

#[test]
fn iterativo_e_deterministico_com_limite_de_nos() {
    let lim = Limits {
        max_depth: 10,
        max_nodes: 50_000,
    };
    let a = search_iterative(&mut board(CANONICAS[5]), lim);
    let b = search_iterative(&mut board(CANONICAS[5]), lim);
    assert_eq!(
        (a.score, a.nodes, a.depth, a.best),
        (b.score, b.nodes, b.depth, b.best)
    );
}

#[test]
fn iterativo_mais_nos_nunca_busca_menos_fundo() {
    let mut anterior = 0;
    for limite in [1_000, 10_000, 100_000, 1_000_000] {
        let r = search_iterative(
            &mut board(CANONICAS[4]),
            Limits {
                max_depth: 20,
                max_nodes: limite,
            },
        );
        assert!(
            r.depth >= anterior,
            "limite {limite}: {} < {anterior}",
            r.depth
        );
        anterior = r.depth;
    }
}

#[test]
fn iterativo_para_ao_achar_o_mate() {
    for fen in MATES_EM_2 {
        let r = search_iterative(&mut board(fen), ilimitado(10));
        assert_eq!(r.score, MATE - 3, "{fen}");
        assert!(
            r.depth <= 3,
            "{fen}: continuou até a profundidade {}",
            r.depth
        );
    }
}

#[test]
fn iterativo_sempre_completa_a_profundidade_1() {
    // Mesmo com limite de 1 nó, há um lance legal para jogar.
    let r = search_iterative(
        &mut board(CANONICAS[0]),
        Limits {
            max_depth: 8,
            max_nodes: 1,
        },
    );
    assert_eq!(r.depth, 1);
    assert!(r.best.is_some());
}

// ---- Ordenação de lances (MVV-LVA) na busca principal ----

/// Nós e valor da busca de profundidade 4 **sem** ordenação, medidos em 02/12/2026 no commit
/// eb30597 (ver docs/medicoes/). A ordenação não pode mudar o valor, e deve cortar nós.
const SEM_ORDENACAO_PROF4: [(usize, u64, i32); 4] = [
    (1, 5_026_709, 45),   // Kiwipete
    (3, 5_274_830, -483), // posição 4
    (4, 976_629, 518),    // posição 5
    (5, 3_568_334, 30),   // posição 6
];

#[test]
fn ordenacao_corta_pelo_menos_metade_dos_nos_sem_mudar_o_valor() {
    for (i, nos_antes, valor) in SEM_ORDENACAO_PROF4 {
        let r = search(&mut board(CANONICAS[i]), 4);
        assert_eq!(r.score, valor, "{}", CANONICAS[i]);
        assert!(
            r.nodes * 2 <= nos_antes,
            "posição {i}: {} nós contra {nos_antes} sem ordenação",
            r.nodes
        );
    }
}
