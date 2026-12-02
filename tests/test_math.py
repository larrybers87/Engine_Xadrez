"""Testes dos exemplos numéricos de docs/03_MATEMATICA.md."""

import math

import pytest

from engine_xadrez.analysis.classify import MoveClass, classify, expected_points_lost
from engine_xadrez.analysis.winprob import (
    accuracy_pct,
    cp_to_win_pct,
    elo_from_score,
    score_from_elo,
    win_pct_to_cp,
)
from engine_xadrez.validation.stats import (
    MatchResult,
    elo_with_ci,
    likelihood_of_superiority,
    sprt_bounds,
    sprt_decision,
    sprt_llr,
)


def test_win_pct_known_values():
    assert cp_to_win_pct(0) == pytest.approx(50.0)
    assert cp_to_win_pct(100) == pytest.approx(59.10, abs=0.01)
    assert cp_to_win_pct(300) == pytest.approx(75.11, abs=0.01)
    assert cp_to_win_pct(-300) == pytest.approx(100 - 75.11, abs=0.01)


def test_win_pct_roundtrip():
    for cp in (-800, -120, 0, 35, 400):
        assert win_pct_to_cp(cp_to_win_pct(cp)) == pytest.approx(cp, abs=1e-6)


def test_accuracy_pct():
    assert accuracy_pct(60, 70) == pytest.approx(99.9999, abs=1e-3)  # melhorou: queda zero
    assert accuracy_pct(60, 50) == pytest.approx(63.58, abs=0.01)
    assert accuracy_pct(60, 30) == pytest.approx(24.78, abs=0.01)


def test_elo_score_roundtrip():
    assert elo_from_score(0.55) == pytest.approx(34.86, abs=0.01)
    assert score_from_elo(elo_from_score(0.62)) == pytest.approx(0.62)


def test_elo_confidence_interval_example():
    elo, low, high = elo_with_ci(MatchResult(400, 300, 300))
    assert elo == pytest.approx(34.86, abs=0.01)
    assert low == pytest.approx(16.8, abs=0.2)
    assert high == pytest.approx(53.0, abs=0.2)


def test_los_symmetric_is_half():
    assert likelihood_of_superiority(MatchResult(300, 400, 300)) == pytest.approx(0.5)


def test_sprt_bounds_and_example():
    low, high = sprt_bounds(0.05, 0.05)
    assert low == pytest.approx(-2.944, abs=1e-3)
    assert high == pytest.approx(2.944, abs=1e-3)
    result = MatchResult(400, 300, 300)
    assert sprt_llr(result, 0, 5) == pytest.approx(1.935, abs=1e-3)
    assert sprt_decision(result, 0, 5) == "continue"


def test_sprt_accepts_h1_with_more_games():
    assert sprt_decision(MatchResult(800, 600, 600), 0, 5) == "H1"  # mesmo perfil, 2x jogos


def test_move_classification_example():
    # Antes: +150 cp. Depois do lance: -50 cp. Perda de ~0,18 pontos esperados.
    assert expected_points_lost(150, -50) == pytest.approx(0.1806, abs=1e-3)
    assert classify(150, -50) is MoveClass.MISTAKE
    assert classify(150, 150) is MoveClass.BEST
    assert classify(30, -400) is MoveClass.BLUNDER
    assert classify(0, 5) is MoveClass.BEST  # ruído do oráculo nunca gera perda negativa


def test_alpha_beta_leaf_counts():
    # Documentado em docs/03_MATEMATICA.md: b=35, d=6.
    assert 35**6 == 1_838_265_625
    assert 2 * 35**3 - 1 == 85_749
    assert math.isclose(35**6 / (2 * 35**3 - 1), 21_437, rel_tol=1e-3)
