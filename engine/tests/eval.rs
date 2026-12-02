//! Avaliação clássica: material + tabelas de peça-casa + interpolação meio-jogo/final.

mod common;

use common::{espelhar, posicoes_aleatorias, CANONICAS};
use xadrez::eval::{evaluate, evaluate_white};
use xadrez::Board;

fn board(fen: &str) -> Board {
    Board::from_fen(fen).unwrap()
}

#[test]
fn posicao_inicial_vale_zero() {
    let b = Board::startpos();
    assert_eq!(evaluate_white(&b), 0);
    assert_eq!(evaluate(&b), 0);
}

#[test]
fn espelhar_cores_e_tabuleiro_inverte_o_sinal() {
    let mut fens: Vec<String> = CANONICAS.iter().map(|s| s.to_string()).collect();
    fens.extend(posicoes_aleatorias(200, 7));
    for fen in fens {
        let a = evaluate_white(&board(&fen));
        let b = evaluate_white(&board(&espelhar(&fen)));
        assert_eq!(a, -b, "{fen}");
    }
}

#[test]
fn espelhar_duas_vezes_devolve_a_mesma_fen() {
    for fen in posicoes_aleatorias(50, 3) {
        assert_eq!(espelhar(&espelhar(&fen)), fen);
    }
}

#[test]
fn avaliacao_e_do_ponto_de_vista_de_quem_joga() {
    // Brancas com uma dama a mais. A mesma posição vista por quem joga muda só o sinal.
    let brancas = board("4k3/8/8/8/8/8/8/Q3K3 w - - 0 1");
    let pretas = board("4k3/8/8/8/8/8/8/Q3K3 b - - 0 1");
    assert!(evaluate(&brancas) > 800);
    assert_eq!(evaluate(&pretas), -evaluate(&brancas));
    assert_eq!(evaluate_white(&brancas), evaluate_white(&pretas));
}

#[test]
fn material_ordena_as_pecas() {
    // A mesma peça branca em d4, contra reis nus.
    let valor =
        |peca: &str| evaluate_white(&board(&format!("4k3/8/8/8/3{peca}4/8/8/4K3 w - - 0 1")));
    assert!(valor("Q") > valor("R"));
    assert!(valor("R") > valor("B"));
    assert!(valor("B") > valor("P"));
    assert!(valor("N") > valor("P"));
}

#[test]
fn rei_vai_para_o_centro_no_final_e_fica_no_canto_no_meio_jogo() {
    // Final (só rei e peão): rei central é melhor que rei no canto.
    let canto = evaluate_white(&board("4k3/8/8/8/8/8/P7/K7 w - - 0 1"));
    let centro = evaluate_white(&board("4k3/8/8/8/4K3/8/P7/8 w - - 0 1"));
    assert!(
        centro > canto,
        "final: centro {centro} deveria superar canto {canto}"
    );
    // Meio-jogo (muitas peças): rei roquedo vale mais que rei no centro.
    let roque = evaluate_white(&board(
        "r1bq1rk1/pppp1ppp/2n2n2/2b1p3/2B1P3/2N2N2/PPPP1PPP/R1BQ1RK1 w - - 0 1",
    ));
    let centro_mj = evaluate_white(&board(
        "r1bq1rk1/pppp1ppp/2n2n2/2b1p3/2B1P3/2N2N2/PPPPKPPP/R1BQ3R w - - 0 1",
    ));
    assert!(roque > centro_mj);
}

#[test]
fn avaliacao_nao_estoura_em_nenhuma_posicao() {
    for fen in posicoes_aleatorias(100, 11) {
        let v = evaluate_white(&board(&fen)).abs();
        assert!(v < 10_000, "{fen}: {v}");
    }
}
