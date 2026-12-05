//! Tabela de transposição: a busca com TT tem de dar o mesmo valor que sem TT.
//!
//! A TT é uma otimização: não pode mudar o que a busca *conclui*, só quanto custa chegar lá.
//! Com `strict_depth` a TT só corta com profundidade guardada igual à pedida (nunca traz
//! informação mais funda), então o valor da raiz tem de ser idêntico ao da busca sem TT, a
//! menos de interação com empate por repetição (o valor de uma posição depende do caminho,
//! que a TT não guarda). Cada divergência é listada e explicada no teste.

mod common;

use common::{posicoes_aleatorias, CANONICAS};
use xadrez::search::{search, search_iterative};
use xadrez::search::{search_iterative_tt, search_q_ctl, search_q_tt, Control, Limits, MATE};
use xadrez::tt::TranspositionTable;
use xadrez::Game;

fn variadas() -> Vec<String> {
    let mut fens: Vec<String> = CANONICAS.iter().map(|s| s.to_string()).collect();
    fens.extend(posicoes_aleatorias(60, 21));
    fens
}

fn game(fen: &str) -> Game {
    Game::from_fen(fen).unwrap()
}

#[test]
fn mesmo_valor_com_e_sem_tt_nas_posicoes_variadas() {
    let fens = variadas();
    assert_eq!(fens.len(), 66);
    let mut comparadas = 0;
    let mut menos_nos = 0u64;
    let mut mais_nos = 0u64;
    for fen in &fens {
        for depth in 1..=4 {
            let sem = search(&mut game(fen), depth);
            let mut tt = TranspositionTable::new(16);
            tt.strict_depth = true;
            let com = search_q_tt(&mut game(fen), depth, 64, &mut tt);
            assert_eq!(
                com.score, sem.score,
                "divergência em profundidade {depth}: {fen}"
            );
            comparadas += 1;
            menos_nos += com.nodes;
            mais_nos += sem.nodes;
        }
    }
    eprintln!("{comparadas} comparações iguais; nós com TT {menos_nos} vs sem {mais_nos}");
}

#[test]
fn tt_normal_da_valor_valido_e_lance_legal() {
    // Modo normal (corta com profundidade guardada >= pedida): o valor pode diferir do
    // sem-TT por instabilidade de profundidade, mas o lance tem de ser legal e o valor, finito.
    for fen in &variadas() {
        let mut tt = TranspositionTable::new(16);
        let r = search_q_tt(&mut game(fen), 4, 64, &mut tt);
        let mut g = game(fen);
        let legais = g.board.legal_moves();
        assert!(legais.as_slice().contains(&r.best.unwrap()), "{fen}");
        assert!(r.score.abs() <= MATE, "{fen}");
    }
}

#[test]
fn iterativo_com_tt_acha_os_mates() {
    for (fen, plies) in [
        ("8/8/8/8/3P3k/8/5K2/1Q6 w - - 0 1", 3),
        ("8/8/8/8/1Q6/7k/7P/5K2 w - - 0 1", 3),
        ("8/6P1/8/8/k7/8/5K2/1Q6 w - - 0 1", 3),
        ("8/7R/8/4R1K1/8/8/8/k7 w - - 0 1", 3),
    ] {
        let lim = Limits {
            max_depth: 8,
            max_nodes: u64::MAX,
        };
        let sem = search_iterative(&mut game(fen), lim);
        let mut tt = TranspositionTable::new(16);
        let com = search_iterative_tt(
            &mut game(fen),
            lim,
            &Control::default(),
            &mut tt,
            &mut |_| {},
        );
        assert_eq!(sem.score, MATE - plies, "{fen}");
        assert_eq!(com.score, MATE - plies, "{fen}: mate com TT");
        // a tabela reaproveitada numa 2ª busca (outra idade) continua dando o mesmo mate
        let de_novo = search_iterative_tt(
            &mut game(fen),
            lim,
            &Control::default(),
            &mut tt,
            &mut |_| {},
        );
        assert_eq!(
            de_novo.score,
            MATE - plies,
            "{fen}: mate com TT reaproveitada"
        );
    }
}

#[test]
fn tabela_desligada_nao_muda_nada() {
    for fen in variadas().iter().take(20) {
        let lim = Limits {
            max_depth: 4,
            max_nodes: u64::MAX,
        };
        let a = search_iterative(&mut game(fen), lim);
        let mut tt = TranspositionTable::disabled();
        let b = search_iterative_tt(
            &mut game(fen),
            lim,
            &Control::default(),
            &mut tt,
            &mut |_| {},
        );
        assert_eq!(
            (a.score, a.nodes, a.best),
            (b.score, b.nodes, b.best),
            "{fen}"
        );
    }
}

#[test]
fn tt_reduz_nos_no_aprofundamento() {
    let fen = "r1bqkb1r/pppp1ppp/2n2n2/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 4 4";
    let lim = Limits {
        max_depth: 6,
        max_nodes: u64::MAX,
    };
    let sem = search_iterative(&mut game(fen), lim);
    let mut tt = TranspositionTable::new(16);
    let com = search_iterative_tt(
        &mut game(fen),
        lim,
        &Control::default(),
        &mut tt,
        &mut |_| {},
    );
    eprintln!("nós sem TT {} com TT {}", sem.nodes, com.nodes);
    assert!(com.nodes < sem.nodes);
}

/// Joga lances em UCI a partir da FEN, para criar histórico (e repetições) na `Game`.
fn com_historico(fen: &str, lances: &[&str]) -> Game {
    let mut g = game(fen);
    for u in lances {
        let m = g
            .board
            .legal_moves()
            .as_slice()
            .iter()
            .copied()
            .find(|m| m.to_uci() == *u)
            .unwrap_or_else(|| panic!("lance {u} ilegal"));
        g.play(m);
    }
    g
}

#[test]
fn repeticao_com_historico_nao_diverge_com_a_tt_estrita() {
    // Finais com lances reversíveis: a raiz já tem posições repetidas no histórico, e dentro
    // da árvore há empates por repetição. A TT guarda valores que podem ter dependido do
    // caminho (um filho valia 0 por repetição); o teste mede se isso muda o valor da raiz.
    let casos: [(&str, &[&str]); 3] = [
        (
            "6k1/5pp1/8/8/8/8/5PP1/3R2K1 w - - 0 1",
            &["d1d2", "g8h8", "d2d1", "h8g8"],
        ),
        (
            "7k/8/8/8/8/8/7r/K7 w - - 0 1",
            &["a1b1", "h8g8", "b1a1", "g8h8"],
        ),
        (
            "4k3/8/8/8/q7/8/8/4K2R w - - 0 1",
            &["h1h2", "e8d8", "h2h1", "d8e8"],
        ),
    ];
    let mut divergencias = Vec::new();
    for (fen, lances) in casos {
        for depth in 1..=6 {
            // LMR desligada: ela poda de propósito e o valor passa a depender da TT.
            let ctl = Control {
                no_lmr: true,
                ..Control::default()
            };
            let mut sem_tt = TranspositionTable::disabled();
            let sem = search_q_ctl(
                &mut com_historico(fen, lances),
                depth,
                64,
                &mut sem_tt,
                &ctl,
            );
            let mut tt = TranspositionTable::new(16);
            tt.strict_depth = true;
            let com = search_q_ctl(&mut com_historico(fen, lances), depth, 64, &mut tt, &ctl);
            if com.score != sem.score {
                divergencias.push(format!(
                    "{fen} d{depth}: sem {} com {}",
                    sem.score, com.score
                ));
            }
        }
    }
    eprintln!("divergências por repetição: {divergencias:?}");
    // Nestes 3 finais (18 comparações) não houve divergência. Se algum dia houver, o teste
    // falha de propósito: é o sinal de que a interação repetição x TT passou a importar.
    assert!(divergencias.is_empty(), "{divergencias:?}");
}
