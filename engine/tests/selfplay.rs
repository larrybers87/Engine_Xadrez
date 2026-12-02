//! Autojogo: engine contra ela mesma, com PGN e eventos (docs/08_EVENTOS.md).

use std::fs;
use std::path::PathBuf;
use xadrez::search::Limits;
use xadrez::selfplay::{run, SelfplayConfig};

fn pasta_temporaria(nome: &str) -> PathBuf {
    let mut p = std::env::temp_dir();
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    p.push(format!("xadrez_{nome}_{}_{t}", std::process::id()));
    p
}

fn config(out: PathBuf, seed: u64) -> SelfplayConfig {
    SelfplayConfig {
        games: 3,
        limits: Limits {
            max_depth: 8,
            max_nodes: 1_500,
        },
        seed,
        random_plies: 4,
        max_plies: 300,
        out_dir: out,
        run_id: "teste".to_string(),
        commit: "abc1234".to_string(),
    }
}

/// O texto dos lances, sem os cabeçalhos (que têm data e hora).
fn lances_do_pgn(pgn: &str) -> String {
    pgn.lines()
        .filter(|l| !l.starts_with('['))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn autojogo_grava_pgn_e_eventos() {
    let out = pasta_temporaria("a");
    let resumo = run(&config(out.clone(), 5)).unwrap();
    assert_eq!(resumo.games, 3);
    assert_eq!(resumo.white_wins + resumo.black_wins + resumo.draws, 3);

    let dir = out.join("teste");
    let eventos = fs::read_to_string(dir.join("events.jsonl")).unwrap();
    let linhas: Vec<&str> = eventos.lines().collect();
    assert!(
        linhas[0].contains("\"type\":\"run_start\""),
        "{}",
        linhas[0]
    );
    assert!(linhas[0].contains("\"commit\":\"abc1234\""));
    for (i, l) in linhas.iter().enumerate() {
        assert!(l.starts_with('{') && l.ends_with('}'), "linha {i}: {l}");
        assert!(l.contains("\"v\":1"), "linha {i}");
        assert!(
            l.contains(&format!("\"seq\":{i},")),
            "seq errado na linha {i}: {l}"
        );
        assert!(l.contains("\"run\":\"teste\""), "linha {i}");
    }
    let conta = |t: &str| {
        linhas
            .iter()
            .filter(|l| l.contains(&format!("\"type\":\"{t}\"")))
            .count()
    };
    assert_eq!(conta("run_start"), 1);
    assert_eq!(conta("game_start"), 3);
    assert_eq!(conta("game_end"), 3);
    assert_eq!(conta("counters"), 3);
    assert!(conta("move") > 20);
    // Os 4 primeiros lances de cada partida são sorteados (sem busca); depois vem a engine.
    assert_eq!(
        linhas
            .iter()
            .filter(|l| l.contains("\"source\":\"random\""))
            .count(),
        12
    );
    assert!(linhas
        .iter()
        .any(|l| l.contains("\"source\":\"engine\"") && l.contains("\"cp\":")));

    let pgn = fs::read_to_string(dir.join("games.pgn")).unwrap();
    assert_eq!(pgn.matches("[Result \"").count(), 3);
    assert_eq!(pgn.matches("[Event \"").count(), 3);
    fs::remove_dir_all(&out).ok();
}

#[test]
fn autojogo_e_deterministico_pela_semente() {
    let (a, b, c) = (
        pasta_temporaria("d1"),
        pasta_temporaria("d2"),
        pasta_temporaria("d3"),
    );
    run(&config(a.clone(), 9)).unwrap();
    run(&config(b.clone(), 9)).unwrap();
    run(&config(c.clone(), 10)).unwrap();
    let ler = |p: &PathBuf| lances_do_pgn(&fs::read_to_string(p.join("teste/games.pgn")).unwrap());
    assert_eq!(ler(&a), ler(&b), "mesma semente, mesmas partidas");
    assert_ne!(ler(&a), ler(&c), "semente diferente, partidas diferentes");
    for p in [a, b, c] {
        fs::remove_dir_all(p).ok();
    }
}
