//! Regras de empate: repetição tripla, 50 lances e material insuficiente.

use xadrez::{DrawReason, Game};

fn jogar(game: &mut Game, lances: &[&str]) {
    for m in lances {
        let mv = game
            .board
            .parse_uci(m)
            .unwrap_or_else(|| panic!("lance ilegal {m}"));
        game.play(mv);
    }
}

fn game(fen: &str) -> Game {
    Game::from_fen(fen).unwrap()
}

const INICIAL: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

#[test]
fn repeticao_conta_ocorrencias_e_vira_empate_na_terceira() {
    let mut g = game(INICIAL);
    assert_eq!(g.repetition_count(), 1);
    jogar(&mut g, &["g1f3", "g8f6", "f3g1", "f6g8"]);
    assert_eq!(g.repetition_count(), 2);
    assert_eq!(g.draw_reason(), None, "duas ocorrências ainda não é empate");
    jogar(&mut g, &["g1f3", "g8f6", "f3g1", "f6g8"]);
    assert_eq!(g.repetition_count(), 3);
    assert_eq!(g.draw_reason(), Some(DrawReason::Repetition));
}

#[test]
fn desfazer_restaura_o_historico() {
    let mut g = game(INICIAL);
    jogar(&mut g, &["g1f3", "g8f6", "f3g1", "f6g8"]);
    assert_eq!(g.repetition_count(), 2);
    g.undo();
    assert_eq!(g.repetition_count(), 1);
    g.undo();
    g.undo();
    g.undo();
    assert_eq!(g.board.to_fen(), INICIAL);
    assert_eq!(g.repetition_count(), 1);
}

#[test]
fn lance_irreversivel_zera_a_contagem() {
    // Mesma posição de peças, mas com um avanço de peão no meio: não é repetição.
    let mut g = game(INICIAL);
    jogar(
        &mut g,
        &[
            "g1f3", "g8f6", "e2e4", "e7e5", "f3g1", "f6g8", "g1f3", "g8f6", "f3g1", "f6g8",
        ],
    );
    assert_eq!(
        g.repetition_count(),
        2,
        "só vale a partir do último lance irreversível"
    );
}

#[test]
fn so_conta_posicao_com_o_mesmo_lado_a_jogar() {
    let mut g = game("4k3/8/8/8/8/8/8/R3K3 w - - 0 1");
    jogar(&mut g, &["a1a2", "e8d8", "a2a1"]);
    assert_eq!(g.repetition_count(), 1, "rei preto em d8: posição nova");
    jogar(&mut g, &["d8e8"]);
    assert_eq!(
        g.repetition_count(),
        2,
        "voltou à posição inicial, brancas a jogar"
    );
    jogar(&mut g, &["a1a2"]);
    assert_eq!(
        g.repetition_count(),
        2,
        "é a posição do 1º lance, pretas a jogar"
    );
}

#[test]
fn regra_dos_50_lances() {
    let mut g = game("4k3/8/8/8/8/8/8/R3K3 w - - 98 80");
    assert_eq!(g.draw_reason(), None);
    jogar(&mut g, &["a1a2"]);
    assert_eq!(g.draw_reason(), None, "99 meios-lances ainda não");
    jogar(&mut g, &["e8d8"]);
    assert_eq!(g.draw_reason(), Some(DrawReason::FiftyMoves));
}

#[test]
fn captura_ou_peao_zera_o_contador_dos_50() {
    let mut g = game("4k3/8/8/8/8/8/P7/R3K3 w - - 99 80");
    jogar(&mut g, &["a2a3"]);
    assert_eq!(g.board.halfmove, 0);
    assert_eq!(g.draw_reason(), None);
}

#[test]
fn mate_no_centesimo_meio_lance_vence_e_nao_empata() {
    let g = &mut game("rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 100 3");
    assert_eq!(g.draw_reason(), None);
}

#[test]
fn material_insuficiente() {
    for fen in [
        "4k3/8/8/8/8/8/8/4K3 w - - 0 1",    // rei contra rei
        "4k3/8/8/8/8/8/8/3BK3 w - - 0 1",   // bispo contra rei
        "4k3/8/8/8/8/8/8/3NK3 w - - 0 1",   // cavalo contra rei
        "4kb2/8/8/8/8/8/8/2B1K3 w - - 0 1", // bispos em casas da mesma cor (c1 e f8, escuras)
    ] {
        assert_eq!(
            game(fen).draw_reason(),
            Some(DrawReason::InsufficientMaterial),
            "{fen}"
        );
    }
    // Bispos em cores opostas (d1 clara, f8 escura) podem dar mate com ajuda do adversário.
    assert_eq!(game("4kb2/8/8/8/8/8/8/3BK3 w - - 0 1").draw_reason(), None);
}

#[test]
fn material_suficiente() {
    for fen in [
        "4k3/8/8/8/8/8/8/2NNK3 w - - 0 1", // dois cavalos: mate é possível (não forçado)
        "4k3/8/8/8/8/8/8/R3K3 w - - 0 1",  // torre
        "4k3/8/8/8/8/8/4P3/4K3 w - - 0 1", // peão
        "4k3/8/8/8/8/8/8/Q3K3 w - - 0 1",  // dama
        "4k3/8/8/8/8/8/8/1BN1K3 w - - 0 1", // bispo e cavalo
    ] {
        assert_eq!(game(fen).draw_reason(), None, "{fen}");
    }
}
