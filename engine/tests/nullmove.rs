//! Null-move pruning: passar a vez para provar que a posição já passa de beta.
//!
//! Ele NÃO preserva o valor da raiz (poda de propósito), então não há teste de equivalência
//! geral. O que se testa: o lance nulo é reversível e mantém o hash; ele nunca dispara em
//! finais sem peça pesada (zugzwang); a busca ainda termina e acha lances/mates; e reduz nós.

mod common;

use common::{posicoes_aleatorias, CANONICAS};
use xadrez::search::{search_q_ctl, Control, SearchResult};
use xadrez::tt::TranspositionTable;
use xadrez::{Board, Game};

fn busca(fen: &str, depth: u32, no_null: bool, tt: bool) -> SearchResult {
    let ctl = Control {
        no_null,
        ..Control::default()
    };
    let mut t = if tt {
        TranspositionTable::new(16)
    } else {
        TranspositionTable::disabled()
    };
    search_q_ctl(&mut Game::from_fen(fen).unwrap(), depth, 64, &mut t, &ctl)
}

/// Deixa só reis e peões (e tira os direitos de roque). `None` se a FEN resultante é inválida.
fn so_peoes(fen: &str) -> Option<String> {
    let mut campos = fen.split(' ');
    let linhas: Vec<String> = campos
        .next()?
        .split('/')
        .map(|l| {
            let mut s = String::new();
            let mut vazias = 0;
            for c in l.chars() {
                if let Some(n) = c.to_digit(10) {
                    vazias += n;
                } else if "pPkK".contains(c) {
                    if vazias > 0 {
                        s.push_str(&vazias.to_string());
                        vazias = 0;
                    }
                    s.push(c);
                } else {
                    vazias += 1;
                }
            }
            if vazias > 0 {
                s.push_str(&vazias.to_string());
            }
            s
        })
        .collect();
    // Peão longe da promoção: com uma dama nova o nulo passaria a valer, e o teste não vale.
    // FEN lista da 8ª à 1ª fileira: peão branco só até a 4ª, preto só a partir da 5ª.
    for (i, l) in linhas.iter().enumerate() {
        let rank = 8 - i;
        if (l.contains('P') && rank > 4) || (l.contains('p') && rank < 5) {
            return None;
        }
    }
    let lado = campos.next()?;
    let novo = format!("{} {} - - 0 1", linhas.join("/"), lado);
    Board::from_fen(&novo).ok()?;
    Some(novo)
}

#[test]
fn lance_nulo_e_reversivel_e_o_hash_incremental_confere() {
    let mut fens: Vec<String> = CANONICAS.iter().map(|s| s.to_string()).collect();
    fens.extend(posicoes_aleatorias(60, 77));
    for fen in fens {
        let mut g = Game::from_fen(&fen).unwrap();
        if g.board.in_check() {
            continue;
        }
        let antes = g.board.to_fen();
        let hash = g.board.hash;
        g.play_null();
        assert_eq!(
            g.board.hash,
            g.board.compute_hash(),
            "hash após nulo: {fen}"
        );
        assert_ne!(g.board.side, Board::from_fen(&antes).unwrap().side);
        g.undo();
        assert_eq!(g.board.to_fen(), antes);
        assert_eq!(g.board.hash, hash);
    }
}

/// Zugzwang: sem peça pesada para o lado a jogar o nulo não pode disparar, então a busca é
/// idêntica (valor E nós) com e sem null-move. Cobre finais só de peões gerados de posições
/// aleatórias e posições clássicas de zugzwang (Fine 70, oposição, peões bloqueados).
#[test]
fn em_finais_de_peoes_o_null_move_nunca_dispara() {
    let mut fens: Vec<String> = vec![
        // Zugzwang mútuo de peões bloqueados: quem joga cede casas-chave.
        "8/8/1p1k4/1P1P4/2K5/8/8/8 w - - 0 1".into(),
        "8/8/1p1k4/1P1P4/2K5/8/8/8 b - - 0 1".into(),
        // Fine nº 70.
        "8/k7/3p4/p2P1p2/P2P1P2/8/8/K7 w - - 0 1".into(),
        // Oposição simples: quem joga perde.
        "8/8/8/3k4/8/3K4/3P4/8 w - - 0 1".into(),
        "8/8/8/8/3k4/8/3P4/3K4 b - - 0 1".into(),
    ];
    for f in posicoes_aleatorias(3000, 9) {
        if let Some(p) = so_peoes(&f) {
            fens.push(p);
        }
    }
    assert!(fens.len() >= 100, "só {} posições", fens.len());
    for fen in &fens {
        for tt in [false, true] {
            let a = busca(fen, 5, false, tt);
            let b = busca(fen, 5, true, tt);
            assert_eq!(a.score, b.score, "{fen} (tt={tt})");
            assert_eq!(a.nodes, b.nodes, "{fen} (tt={tt}): o nulo disparou");
        }
    }
}

/// Com peças, o null-move reduz a árvore (o objetivo da técnica) e a busca continua legal.
#[test]
fn reduz_nos_em_posicoes_de_meio_jogo() {
    let fens = posicoes_aleatorias(30, 5);
    let (mut com, mut sem) = (0u64, 0u64);
    for fen in &fens {
        let a = busca(fen, 6, false, true);
        let b = busca(fen, 6, true, true);
        com += a.nodes;
        sem += b.nodes;
        let mut g = Game::from_fen(fen).unwrap();
        let legais = g.board.legal_moves();
        let m = a.best.expect("há lance legal");
        assert!(legais.as_slice().contains(&m), "{fen}: lance ilegal");
        // O nulo é só uma heurística de poda: o valor não pode se afastar de modo absurdo.
        assert!(
            (a.score - b.score).abs() < 600,
            "{fen}: {} contra {}",
            a.score,
            b.score
        );
    }
    eprintln!(
        "nós com null-move {com}, sem {sem}, razão {:.2}",
        com as f64 / sem as f64
    );
    assert!(com < sem, "o null-move não reduziu nós: {com} contra {sem}");
}
