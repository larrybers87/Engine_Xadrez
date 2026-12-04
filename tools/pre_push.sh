#!/usr/bin/env bash
# Verificação obrigatória antes de cada push (regra 4 do CLAUDE.md, seção Git e GitHub):
# cargo fmt, cargo clippy, cargo test e pytest limpos. Sai com código != 0 no primeiro problema.
# O cargo test usa --no-fail-fast: lista TODAS as falhas de todos os binários de teste. Sem isso
# ele para no primeiro binário que falha e esconde o resto (em 03/12/2026 quatro falhas de
# tests/search.rs ficaram atrás de uma falha de tests/mates.rs).
# Uso (Git Bash, na raiz do projeto):  tools/pre_push.sh
set -u
cd "$(dirname "$0")/.."

fail() { echo "FALHOU: $1" >&2; exit 1; }

cargo fmt --check >/dev/null 2>&1 || fail "cargo fmt --check (rode cargo fmt)"
n=$(cargo clippy --all-targets 2>&1 | grep -cE '^(warning|error)') || true
[ "${n:-1}" = "0" ] || fail "cargo clippy tem $n aviso(s)/erro(s)"
cargo test --no-fail-fast >"${TMPDIR:-/tmp}/pre_push_cargo.log" 2>&1 || {
  grep -E "FAILED|panicked|^error" "${TMPDIR:-/tmp}/pre_push_cargo.log" | head -30 >&2
  fail "cargo test"
}
conda run -n engine-xadrez python -m pytest -q >"${TMPDIR:-/tmp}/pre_push_pytest.log" 2>&1 || {
  tail -15 "${TMPDIR:-/tmp}/pre_push_pytest.log" >&2
  fail "pytest"
}
conda run -n engine-xadrez python -m ruff check src tests tools >/dev/null 2>&1 || fail "ruff check"
conda run -n engine-xadrez python -m ruff format --check src tests tools >/dev/null 2>&1 || fail "ruff format --check"
echo "pre-push OK"
