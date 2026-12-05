//! Mate em 3: posições com mate forçado em exatamente 3 lances, verificadas pelo python-chess
//! (`tools/gera_mates_em_3.py`, solver independente da engine). A busca tem de achar um dos
//! primeiros lances vencedores dentro de um limite FIXO de nós; se não achar, o teste falha
//! dizendo quais posições e quantos nós foram precisos. O limite não deve ser aumentado só
//! para passar.

use xadrez::search::{search_iterative_ctl, Control, Limits, MATE};
use xadrez::Game;

const DADOS: &str = include_str!("data/mates_em_3.txt");

/// Limite de nós por posição. Histórico:
/// - 02/12/2026: as 12 posições precisaram de 12.779 a 50.702 nós; limite 100.000 (~2x o pior caso).
/// - 03/12/2026: a extensão de xeque (custa ~1,87x nós em profundidade 7) subiu o pior caso para
///   196.000 nós (a posição `1R6/8/R7/4k3/8/2K5/8/8`); sem a extensão (campeão pvs) o pior é
///   51.000. Lance e valor do mate são idênticos com e sem a extensão nas 12 posições (valor
///   29995, profundidade 5), então foi custo, não mudança de comportamento. Limite 250.000
///   (~27% de folga sobre o pior caso). Não aumentar para fazer um teste passar: se uma
///   posição não for achada, o relatório do teste diz quantos nós foram necessários.
const LIMITE_NOS: u64 = 250_000;

/// Limite com o LMR ligado (05/12/2026). O LMR reduz lances quietos tardios; em mates de torres
/// sem xeque o lance vencedor é quieto e o mate sai 1 ply depois (profundidade 6 em vez de 5) em
/// 7 das 12 posições, e o custo sobe até 3,7x (pior caso: 383.342 nós, `3Q4/3K4/…`). Nas outras
/// 5 posições os nós caem para 0,42x a 0,67x. Tabela: `docs/medicoes/2026-12-05_mates_lmr.md`.
/// Lance e valor do mate são os mesmos. Sem LMR (`no_lmr`) o limite continua 250.000, para o teste
/// seguir pegando regressão de ordenação e poda nas outras técnicas.
const LIMITE_NOS_LMR: u64 = 500_000;

fn posicoes() -> Vec<(String, Vec<String>)> {
    DADOS
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let (fen, lances) = l.split_once(';').expect("linha FEN;lances");
            (
                fen.to_string(),
                lances.split_whitespace().map(String::from).collect(),
            )
        })
        .collect()
}

#[test]
fn ha_pelo_menos_10_posicoes() {
    assert!(posicoes().len() >= 10, "só {} posições", posicoes().len());
}

#[test]
fn mate_em_3_e_achado_dentro_do_limite_de_nos() {
    mates_dentro_do_limite(true, LIMITE_NOS);
}

#[test]
fn mate_em_3_e_achado_dentro_do_limite_de_nos_com_lmr() {
    mates_dentro_do_limite(false, LIMITE_NOS_LMR);
}

fn mates_dentro_do_limite(no_lmr: bool, limite: u64) {
    let ctl = Control {
        no_lmr,
        ..Control::default()
    };
    let mut falhas = Vec::new();
    let mut nos_usados = Vec::new();
    for (fen, solucoes) in posicoes() {
        let mut g = Game::from_fen(&fen).unwrap();
        let r = search_iterative_ctl(
            &mut g,
            Limits {
                max_depth: 10,
                max_nodes: limite,
            },
            &ctl,
            &mut |_| {},
        );
        nos_usados.push(r.nodes);
        let lance = r.best.map(|m| m.to_uci()).unwrap_or_default();
        let achou_mate = r.score > MATE - 100;
        if !solucoes.contains(&lance) || !achou_mate {
            // Quantos nós seriam necessários? Busca sem limite, só para diagnóstico.
            let mut g2 = Game::from_fen(&fen).unwrap();
            let livre = search_iterative_ctl(
                &mut g2,
                Limits {
                    max_depth: 10,
                    max_nodes: u64::MAX,
                },
                &ctl,
                &mut |_| {},
            );
            falhas.push(format!(
                "{fen}: com {limite} nós jogou {lance} (valor {}, profundidade {}); soluções {:?}; sem limite achou {} (valor {}) com {} nós",
                r.score,
                r.depth,
                solucoes,
                livre.best.map(|m| m.to_uci()).unwrap_or_default(),
                livre.score,
                livre.nodes
            ));
        }
    }
    // Visível com `cargo test -- --nocapture`: quão folgado está o limite.
    eprintln!("(no_lmr={no_lmr}) nós usados por posição: {nos_usados:?}");
    assert!(
        falhas.is_empty(),
        "{} falha(s):\n{}",
        falhas.len(),
        falhas.join("\n")
    );
}

/// Diagnóstico (não é teste): nós das 12 posições, sem limite, com e sem LMR.
/// `cargo test --release --test mates -- --ignored --nocapture`
#[test]
#[ignore]
fn diagnostico_nos_com_e_sem_lmr() {
    use xadrez::search::{search_iterative_ctl, Control};
    let rodar = |fen: &str, no_lmr: bool| {
        let ctl = Control {
            no_lmr,
            ..Control::default()
        };
        let mut g = Game::from_fen(fen).unwrap();
        search_iterative_ctl(
            &mut g,
            Limits {
                max_depth: 10,
                max_nodes: u64::MAX,
            },
            &ctl,
            &mut |_| {},
        )
    };
    let (mut ta, mut tb) = (0u64, 0u64);
    for (fen, solucoes) in posicoes() {
        let a = rodar(&fen, true);
        let b = rodar(&fen, false);
        let la = a.best.map(|m| m.to_uci()).unwrap_or_default();
        let lb = b.best.map(|m| m.to_uci()).unwrap_or_default();
        ta += a.nodes;
        tb += b.nodes;
        eprintln!(
            "{fen} | sem LMR {:>7} (prof {}, {}, {}) | com LMR {:>7} (prof {}, {}, {}) | razão {:.2}",
            a.nodes,
            a.depth,
            la,
            solucoes.contains(&la),
            b.nodes,
            b.depth,
            lb,
            solucoes.contains(&lb),
            b.nodes as f64 / a.nodes as f64
        );
    }
    eprintln!("total sem LMR {ta}, com LMR {tb}");
}
