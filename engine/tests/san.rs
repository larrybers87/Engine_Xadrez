//! Notação algébrica padrão (SAN), a que o PGN usa: "e4", "Nf3", "exd5", "O-O", "e8=Q+", "Qh4#".

use xadrez::Board;

fn san(fen: &str, uci: &str) -> String {
    let mut b = Board::from_fen(fen).unwrap();
    let m = b
        .parse_uci(uci)
        .unwrap_or_else(|| panic!("{uci} ilegal em {fen}"));
    b.san(m)
}

#[test]
fn lances_simples() {
    let ini = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    assert_eq!(san(ini, "e2e4"), "e4");
    assert_eq!(san(ini, "e2e3"), "e3");
    assert_eq!(san(ini, "g1f3"), "Nf3");
    assert_eq!(san(ini, "b1c3"), "Nc3");
}

#[test]
fn capturas_e_en_passant() {
    assert_eq!(
        san(
            "rnbqkbnr/ppp1pppp/8/3p4/4P3/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 2",
            "e4d5"
        ),
        "exd5"
    );
    assert_eq!(
        san(
            "rnbqkbnr/ppp1pppp/8/8/3pP3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 3",
            "d4e3"
        ),
        "dxe3"
    );
    assert_eq!(san("4k3/8/8/8/3q4/8/8/3RK3 w - - 0 1", "d1d4"), "Rxd4");
}

#[test]
fn roques() {
    let f = "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1";
    assert_eq!(san(f, "e1g1"), "O-O");
    assert_eq!(san(f, "e1c1"), "O-O-O");
    let f = "r3k2r/8/8/8/8/8/8/R3K2R b KQkq - 0 1";
    assert_eq!(san(f, "e8g8"), "O-O");
    assert_eq!(san(f, "e8c8"), "O-O-O");
}

#[test]
fn promocao_com_xeque_e_sem() {
    assert_eq!(san("6k1/4P3/8/8/8/8/8/6K1 w - - 0 1", "e7e8q"), "e8=Q+");
    assert_eq!(san("6k1/4P3/8/8/8/8/8/6K1 w - - 0 1", "e7e8n"), "e8=N");
    assert_eq!(san("1n2k3/P7/8/8/8/8/8/4K3 w - - 0 1", "a7b8q"), "axb8=Q+");
}

#[test]
fn desambiguacao_por_coluna_linha() {
    assert_eq!(san("4k3/8/8/8/8/8/4K3/R6R w - - 0 1", "a1d1"), "Rad1");
    assert_eq!(san("4k3/8/8/8/8/8/4K3/R6R w - - 0 1", "h1d1"), "Rhd1");
    assert_eq!(san("4k3/8/8/R7/8/8/8/R3K3 w - - 0 1", "a1a3"), "R1a3");
    assert_eq!(san("4k3/8/8/R7/8/8/8/R3K3 w - - 0 1", "a5a3"), "R5a3");
    // Só um dos cavalos pode ir à casa: sem desambiguação.
    assert_eq!(san("4k3/8/8/8/8/8/8/1N2K1N1 w - - 0 1", "b1c3"), "Nc3");
    assert_eq!(san("4k3/8/8/8/8/8/8/1N2K1N1 w - - 0 1", "b1d2"), "Nd2");
    // Dois cavalos chegam a d2 e f3? Aqui b1 e f3 atacam d2: desambigua pela coluna.
    assert_eq!(san("4k3/8/8/8/8/5N2/8/1N2K3 w - - 0 1", "b1d2"), "Nbd2");
    assert_eq!(san("4k3/8/8/8/8/5N2/8/1N2K3 w - - 0 1", "f3d2"), "Nfd2");
}

#[test]
fn xeque_e_mate() {
    assert_eq!(san("3k4/8/8/8/8/8/4Q3/4K3 w - - 0 1", "e2e7"), "Qe7+");
    assert_eq!(
        san(
            "rnbqkbnr/pppp1ppp/8/4p3/6P1/5P2/PPPPP2P/RNBQKBNR b KQkq g3 0 2",
            "d8h4"
        ),
        "Qh4#"
    );
    assert_eq!(san("6k1/5ppp/8/8/8/8/8/R3K3 w - - 0 1", "a1a8"), "Ra8#");
}

#[test]
fn rei_e_peao_duplo() {
    assert_eq!(san("4k3/8/8/8/8/8/8/4K3 w - - 0 1", "e1e2"), "Ke2");
    assert_eq!(san("4k3/8/8/8/8/8/4P3/4K3 w - - 0 1", "e2e4"), "e4");
}
