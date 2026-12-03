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


# --- Pentanomial (pares de jogos com cores trocadas) --------------------------------
# Exemplo à mão (docs/03_MATEMATICA.md, 5.5): LL=5, LD=15, DD/WL=40, WD=25, WW=15 (N=100 pares)
#   s     = (0*5 + .25*15 + .5*40 + .75*25 + 1*15)/100 = 0,575
#   E[x²] = (.0625*15 + .25*40 + .5625*25 + 15)/100    = 0,40
#   var   = 0,40 - 0,575² = 0,069375 ; EP = sqrt(var/100) = 0,026339
#   Elo   = 400*log10(0,575/0,425) = 52,51
#   LLR(0,+5) = 100*(s1-s0)*(2s-s0-s1)/(2*var), s0 = 0,5, s1 = 0,507192 -> 0,7405


def test_penta_category_of_pair():
    from engine_xadrez.validation.stats import pair_category

    assert pair_category(0.0, 0.0) == 0  # LL
    assert pair_category(0.0, 0.5) == 1  # LD
    assert pair_category(0.5, 0.0) == 1
    assert pair_category(0.5, 0.5) == 2  # DD
    assert pair_category(1.0, 0.0) == 2  # WL
    assert pair_category(1.0, 0.5) == 3  # WD
    assert pair_category(1.0, 1.0) == 4  # WW


def test_penta_score_variance_and_elo():
    from engine_xadrez.validation.stats import PentaResult, elo_with_ci_penta

    r = PentaResult(5, 15, 40, 25, 15)
    assert r.pairs == 100 and r.games == 200
    assert r.score == pytest.approx(0.575)
    assert r.score_variance == pytest.approx(0.069375)
    elo, low, high = elo_with_ci_penta(r)
    assert elo == pytest.approx(52.51, abs=0.01)
    # s ± 1,96*0,026339 = 0,52338 .. 0,62662
    assert low == pytest.approx(elo_from_score(0.575 - 1.96 * 0.026339), abs=0.01)
    assert high == pytest.approx(elo_from_score(0.575 + 1.96 * 0.026339), abs=0.01)
    assert low == pytest.approx(16.2, abs=0.2)
    assert high == pytest.approx(89.9, abs=0.3)


def test_penta_llr_example_and_decision():
    from engine_xadrez.validation.stats import (
        PentaResult,
        sprt_decision_penta,
        sprt_llr_penta,
        sprt_llr_penta_normal,
    )

    r = PentaResult(5, 15, 40, 25, 15)
    # Efeito pequeno: a aproximação normal (0,7405, conta à mão) e a exata (MLE) quase coincidem.
    assert sprt_llr_penta_normal(r, 0, 5) == pytest.approx(0.7405, abs=1e-3)
    assert sprt_llr_penta(r, 0, 5) == pytest.approx(0.6889, abs=1e-3)
    assert sprt_decision_penta(r, 0, 5) == "continue"
    big = PentaResult(30, 90, 240, 150, 90)  # 6x mais pares, mesmo perfil
    assert sprt_llr_penta(big, 0, 5) == pytest.approx(4.133, abs=2e-3)
    assert sprt_decision_penta(big, 0, 5) == "H1"
    # perfil invertido: H0
    assert sprt_decision_penta(PentaResult(90, 150, 240, 90, 30), 0, 5) == "H0"


def test_penta_llr_bate_com_o_fastchess():
    """Valores de referência: LLR impresso pelo fastchess 1.8.3-alpha (model=logistic, [0,10])
    para o mesmo pentanomial final (docs/medicoes/2026-12-03_tt*.json)."""
    from engine_xadrez.validation.stats import PentaResult, sprt_llr_penta

    assert sprt_llr_penta(PentaResult(3, 3, 27, 33, 49), 0, 10) == pytest.approx(2.97, abs=0.01)
    assert sprt_llr_penta(PentaResult(1, 1, 17, 10, 11), 0, 10) == pytest.approx(0.99, abs=0.01)


def test_aproximacao_normal_superestima_com_efeito_grande():
    """Causa da divergência 6,86 x 2,97 (docs/03_MATEMATICA.md 5.6)."""
    from engine_xadrez.validation.stats import PentaResult, sprt_llr_penta, sprt_llr_penta_normal

    r = PentaResult(3, 3, 27, 33, 49)
    assert sprt_llr_penta_normal(r, 0, 10) == pytest.approx(6.86, abs=0.01)
    assert sprt_llr_penta(r, 0, 10) < 0.5 * sprt_llr_penta_normal(r, 0, 10)


def test_penta_symmetric_and_variance_reflects_pair_correlation():
    from engine_xadrez.validation.stats import PentaResult, elo_with_ci_penta

    # LL=10, DD/WL=80, WW=10: s = 0,5. E[x²] = (80*.25 + 10)/100 = 0,30 -> var = 0,05
    r = PentaResult(10, 0, 80, 0, 10)
    elo, low, high = elo_with_ci_penta(r)
    assert elo == pytest.approx(0.0, abs=1e-9)
    assert r.score_variance == pytest.approx(0.05)
    assert low < 0 < high
    # Pares quase sempre empatados/trocados (correlação negativa entre as cores): variância
    # bem menor. LD=10, mid=80, WD=10: E[x²] = (10*.0625 + 80*.25 + 10*.5625)/100 = 0,2625
    # -> var = 0,2625 - 0,25 = 0,0125
    assert PentaResult(0, 10, 80, 10, 0).score_variance == pytest.approx(0.0125)


def test_penta_sem_variancia_nao_quebra_e_nao_aceita_h1():
    from engine_xadrez.validation.stats import PentaResult, sprt_llr_penta

    # só empates: como no fastchess, zeros viram 1e-3; o LLR é finito e negativo (favorece H0)
    llr = sprt_llr_penta(PentaResult(0, 0, 50, 0, 0), 0, 5)
    assert -2.944 < llr < 0
    assert sprt_llr_penta(PentaResult(0, 0, 0, 0, 0), 0, 5) == 0.0
