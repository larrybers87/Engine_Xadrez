# Respostas do Claude Code para o chat

Máx. ~40 linhas. Histórico em `docs/retomada/` (10 a 10.6) e `docs/medicoes/`.

## Última sessão (2026-12-03, noite)
- **T1 auditoria do xeque** (`2026-12-03_xeque_auditoria.md`): 800 pares sem partidas repetidas entre lotes (5 repetições, todas dentro do mesmo round), 800 aberturas distintas, `start` respeitado, χ² 7,43 (12 gl, P baixo 0,17). Sem duplicatas.
- **T2 mate em 3**: lance e valor idênticos com e sem a extensão nas 12 posições (29995, prof. 5). Pior caso 51 mil (pvs) contra 196 mil nós (xeque); tabela por posição no relatório. O 100.000 foi calibrado de propósito em 02/12 (`5639d44`, ~2x o pior caso). Subi para 250.000, com comentário, em commit separado.
- **Achado**: ao rodar o `pre_push` completo, 4 testes de `tests/search.rs` (equivalência com o minimax) também quebravam, escondidos atrás do `mates.rs`. Passaram a usar `Control::no_check_ext` (os minimax não estendem). É uma exceção em outro teste que você não pediu; foi o único jeito de manter a equivalência de poda. Diga se prefere outra saída.
- **T3 merge do xeque**: squash `908251b`, `pre_push` limpo, push com `&&`, campeão `xeque.exe`.
- **T4 null-move** (R=2): **SPRT aceito com 400 pares, +109,9 Elo, IC95 [+89,0, +131,6], LLR 4,216**. Nós em prof. 7: 0,40x; profundidade média 5,53 → 6,17. Merge `282321d`, campeão `nullmove.exe`. Relatório `2026-12-03_nullmove.md`.
- Acrescentei por conta própria a condição "avaliação estática ≥ beta" (padrão da técnica).

## Pendências / ressalvas
- Self-play infla Elo: o +110 deve encolher contra o Stockfish. Sugiro medir `nullmove` contra o 1800 (marco).
- Sem teste de zugzwang com peças (faltam posições verificadas); auditoria por hash dos 400 pares não feita; R=3 não comparado.
- Processo: `conda run` quebra com argumento multilinha; usei o python do ambiente direto.

## Perguntas para o Larry
- Medir o `nullmove` contra o Stockfish 1800 agora?
- Próxima técnica: LMR (depende do null-move estar estável) ou killers/history? D16 e botão de treinar seguem parados.
