//! Valida o gerador de lances contra os valores de referência de
//! https://www.chessprogramming.org/Perft_Results (os mesmos de tests/test_perft_oracle.py,
//! conferidos com o python-chess).
//!
//! `cargo test` roda as profundidades rápidas. As profundas ficam em testes `#[ignore]`:
//! `cargo test --release -- --ignored`.

use xadrez::{perft, Board, START_FEN};

const KIWIPETE: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
const POS3: &str = "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1";
const POS4: &str = "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1";
const POS5: &str = "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8";
const POS6: &str = "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10";

fn check(fen: &str, expected: &[u64]) {
    let mut board = Board::from_fen(fen).unwrap();
    for (i, &nodes) in expected.iter().enumerate() {
        let depth = (i + 1) as u32;
        assert_eq!(
            perft(&mut board, depth),
            nodes,
            "{fen} profundidade {depth}"
        );
    }
}

#[test]
fn posicao_inicial() {
    check(START_FEN, &[20, 400, 8_902, 197_281]);
}

#[test]
fn kiwipete() {
    check(KIWIPETE, &[48, 2_039, 97_862]);
}

#[test]
fn posicao_3() {
    check(POS3, &[14, 191, 2_812, 43_238, 674_624]);
}

#[test]
fn posicao_4() {
    check(POS4, &[6, 264, 9_467, 422_333]);
}

#[test]
fn posicao_5() {
    check(POS5, &[44, 1_486, 62_379]);
}

#[test]
fn posicao_6() {
    check(POS6, &[46, 2_079, 89_890]);
}

#[test]
#[ignore]
fn profundo_posicao_inicial() {
    check(
        START_FEN,
        &[20, 400, 8_902, 197_281, 4_865_609, 119_060_324],
    );
}

#[test]
#[ignore]
fn profundo_kiwipete() {
    check(KIWIPETE, &[48, 2_039, 97_862, 4_085_603, 193_690_690]);
}

#[test]
#[ignore]
fn profundo_posicao_3() {
    check(POS3, &[14, 191, 2_812, 43_238, 674_624, 11_030_083]);
}

#[test]
#[ignore]
fn profundo_posicao_4() {
    check(POS4, &[6, 264, 9_467, 422_333, 15_833_292]);
}

#[test]
#[ignore]
fn profundo_posicao_5() {
    check(POS5, &[44, 1_486, 62_379, 2_103_487, 89_941_194]);
}

#[test]
#[ignore]
fn profundo_posicao_6() {
    check(POS6, &[46, 2_079, 89_890, 3_894_594, 164_075_551]);
}

#[test]
fn fen_ida_e_volta() {
    for fen in [START_FEN, KIWIPETE, POS3, POS4, POS5, POS6] {
        assert_eq!(Board::from_fen(fen).unwrap().to_fen(), fen);
    }
}

#[test]
fn fen_invalida_e_rejeitada() {
    assert!(Board::from_fen("").is_err());
    assert!(Board::from_fen("8/8/8/8/8/8/8 w - - 0 1").is_err()); // 7 fileiras
    assert!(Board::from_fen("8/8/8/8/8/8/8/8 w - - 0 1").is_err()); // sem reis
    assert!(Board::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR x KQkq - 0 1").is_err());
}

/// Percorre a árvore conferindo que o hash incremental é igual ao hash recalculado,
/// e que desfazer cada lance restaura a posição exata (FEN e hash).
fn walk(board: &mut Board, depth: u32) {
    if depth == 0 {
        return;
    }
    let before_fen = board.to_fen();
    let before_hash = board.hash;
    let moves = board.legal_moves();
    for &m in moves.as_slice() {
        let undo = board.make_move(m);
        assert_eq!(
            board.hash,
            board.compute_hash(),
            "hash incremental errado após {}",
            m.to_uci()
        );
        walk(board, depth - 1);
        board.unmake_move(m, undo);
        assert_eq!(
            board.hash,
            before_hash,
            "hash não restaurou após desfazer {}",
            m.to_uci()
        );
        assert_eq!(
            board.to_fen(),
            before_fen,
            "posição não restaurou após desfazer {}",
            m.to_uci()
        );
    }
}

#[test]
fn hash_incremental_e_desfazer() {
    for (fen, depth) in [
        (START_FEN, 3),
        (KIWIPETE, 3),
        (POS3, 4),
        (POS4, 3),
        (POS5, 3),
        (POS6, 3),
    ] {
        let mut board = Board::from_fen(fen).unwrap();
        walk(&mut board, depth);
    }
}

#[test]
fn transposicao_gera_mesmo_hash() {
    // 1.Cf3 Cf6 2.Cc3 Cc6 e 1.Cc3 Cc6 2.Cf3 Cf6 chegam na mesma posição.
    let play = |moves: &[&str]| {
        let mut b = Board::startpos();
        for m in moves {
            let mv = b.parse_uci(m).unwrap_or_else(|| panic!("lance ilegal {m}"));
            b.make_move(mv);
        }
        b
    };
    let a = play(&["g1f3", "g8f6", "b1c3", "b8c6"]);
    let b = play(&["b1c3", "b8c6", "g1f3", "g8f6"]);
    assert_eq!(a.hash, b.hash);
    assert_eq!(a.to_fen(), b.to_fen());
}

#[test]
fn en_passant_roque_e_promocao_pelo_uci() {
    // en passant
    let mut b =
        Board::from_fen("rnbqkbnr/ppp1pppp/8/8/3pP3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 3").unwrap();
    let m = b.parse_uci("d4e3").expect("en passant deve ser legal");
    b.make_move(m);
    assert!(
        b.piece_on(28).is_none(),
        "o peão branco de e4 deve ter sido capturado"
    );
    // roque curto
    let mut b = Board::from_fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1").unwrap();
    let m = b.parse_uci("e1g1").expect("roque curto deve ser legal");
    b.make_move(m);
    assert_eq!(b.to_fen(), "r3k2r/8/8/8/8/8/8/R4RK1 b kq - 1 1");
    // promoção com as quatro peças
    let mut b = Board::from_fen("8/P6k/8/8/8/8/8/K7 w - - 0 1").unwrap();
    for p in ["a7a8q", "a7a8r", "a7a8b", "a7a8n"] {
        assert!(b.parse_uci(p).is_some(), "{p} deve ser legal");
    }
}

#[test]
fn xeque_mate_e_afogamento_nao_tem_lances() {
    // Mate do louco.
    let mut b =
        Board::from_fen("rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3").unwrap();
    assert!(b.in_check());
    assert!(b.legal_moves().is_empty());
    // Afogamento.
    let mut b = Board::from_fen("7k/5Q2/8/8/8/8/8/K7 b - - 0 1").unwrap();
    assert!(!b.in_check());
    assert!(b.legal_moves().is_empty());
}

#[test]
fn fen_ilegal_e_rejeitada_sem_panic() {
    let ruins = [
        // lado que não joga está em xeque (o lado a jogar capturaria o rei)
        "4k3/8/8/8/8/8/4R3/4K3 w - - 0 1",
        // direito de roque sem rei em e1
        "4k3/8/8/8/8/8/8/3K3R w K - 0 1",
        // direito de roque sem torre em h1
        "4k3/8/8/8/8/8/8/R3K3 w K - 0 1",
        // peão na primeira e na última fileira
        "4k3/8/8/8/8/8/8/p3K3 b - - 0 1",
        "P3k3/8/8/8/8/8/8/4K3 w - - 0 1",
        // en passant: fileira errada, sem peão que avançou, casa ep ocupada
        "4k3/8/8/8/8/8/P7/4K3 w - b3 0 1",
        "4k3/8/8/8/8/8/8/4K3 b - e3 0 1",
        "4k3/8/8/8/4P3/4N3/8/4K3 b - e3 0 1",
        // mais de 8 peões, mais de 16 peças, dois reis
        "4k3/pppppppp/p7/8/8/8/8/4K3 b - - 0 1",
        "rnbqkbnr/pppppppp/8/8/8/QQQQ4/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        "4k3/8/8/8/8/8/8/3KK3 w - - 0 1",
        // dígitos 0 e 9, e fileira com dígitos que estouram u8
        "4k3/8/8/8/8/8/8/0K7 w - - 0 1",
        "4k3/8/8/8/8/8/8/K8 w - - 0 1",
        "k8888888888888888888888888888888888888888888888888888888888888888888888/8/8/8/8/8/8/K7 w - - 0 1",
        // campos faltando ou sobrando
        "4k3/8/8/8/8/8/8/4K3",
        "4k3/8/8/8/8/8/8/4K3 w",
        "4k3/8/8/8/8/8/8/4K3 w - -",
        "4k3/8/8/8/8/8/8/4K3 w - - 0 1 extra",
        // contadores inválidos
        "4k3/8/8/8/8/8/8/4K3 w - - x 1",
        "4k3/8/8/8/8/8/8/4K3 w - - 0 y",
    ];
    for fen in ruins {
        assert!(Board::from_fen(fen).is_err(), "deveria rejeitar: {fen}");
    }
}

#[test]
fn fen_legitima_continua_aceita() {
    for fen in [
        "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1",
        "rnbqkbnr/ppp1pppp/8/8/3pP3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 3",
        "rnbqkbnr/pppp1ppp/8/4pP2/8/8/PPPPP1PP/RNBQKBNR w KQkq e6 0 3",
        "8/P6k/8/8/8/8/8/K7 w - - 0 1",
    ] {
        assert!(Board::from_fen(fen).is_ok(), "deveria aceitar: {fen}");
    }
}

#[test]
fn hash_ignora_en_passant_sem_captura_possivel() {
    // Depois de 1.e4 nenhum peão preto ataca e3: a casa ep é inútil e não pode mudar o hash.
    let com_ep =
        Board::from_fen("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1").unwrap();
    let sem_ep =
        Board::from_fen("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1").unwrap();
    assert_eq!(com_ep.hash, sem_ep.hash);

    // O hash incremental (lance e2e4 jogado) precisa concordar com o das FEN.
    let mut jogado = Board::startpos();
    let m = jogado.parse_uci("e2e4").unwrap();
    jogado.make_move(m);
    assert_eq!(jogado.hash, sem_ep.hash);
    assert_eq!(jogado.hash, jogado.compute_hash());
}

#[test]
fn hash_inclui_en_passant_com_captura_possivel() {
    // Peão preto em d4 pode capturar em e3: aqui a casa ep muda a posição (e o hash).
    let base = "rnbqkbnr/ppp1pppp/8/8/3pP3/8/PPPP1PPP/RNBQKBNR b KQkq";
    let com_ep = Board::from_fen(&format!("{base} e3 0 3")).unwrap();
    let sem_ep = Board::from_fen(&format!("{base} - 0 3")).unwrap();
    assert_ne!(com_ep.hash, sem_ep.hash);

    // Jogar o lance que cria a casa ep dá o mesmo hash da FEN, e desfazer restaura.
    let mut b =
        Board::from_fen("rnbqkbnr/ppp1pppp/8/8/3p4/8/PPPPPPPP/RNBQKBNR w KQkq - 0 3").unwrap();
    let antes = b.hash;
    let m = b.parse_uci("e2e4").unwrap();
    let undo = b.make_move(m);
    assert_eq!(b.hash, com_ep.hash);
    b.unmake_move(m, undo);
    assert_eq!(b.hash, antes);
}
