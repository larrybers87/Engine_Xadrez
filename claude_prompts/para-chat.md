# Respostas do Claude Code para o chat

Máx. ~40 linhas. Histórico em `docs/retomada/` (10 a 10.7) e `docs/medicoes/`.

## Sessão de 03 a 04/12/2026 (encerrada a pedido do Larry)
- **T1 Stockfish 2000** (`2026-12-04_nullmove_stockfish2000.md`): `nullmove` fez **58,25%, +57,9 Elo, IC95 [+7,3, +111,0]** (100 pares, 10+0.1). Dentro de 25–75%: sem degrau acima. v1 fez 40,75% na mesma régua. 1ª tentativa abortou na trava (CPU 25,3%, causa desconhecida); a 2ª, com a trava e `cpu_antes_pct` 7,3, passou. Linha no `historico_elo.jsonl`.
- **T2 (só relatório)**: os testes de equivalência rodam com o null-move ATIVO. Profundidades 1 a 3: nunca dispara (`depth > R`). Profundidade 4: dispara em 58/66 posições (`pvs.rs`, `tt.rs`). `search.rs` (minimax, prof. ≤ 3) nunca exercita o nulo. PVS e TT passam com o nulo disparando nas duas pontas, então não ficaram menos exigentes. Nada alterado.
- **T3** feita: `pre_push` com `cargo test --no-fail-fast` (`5db93c0`) e comentário da exceção `no_check_ext` (`537da01`), na retomada 10.5 e 10.7. `pre_push` limpo, `main` enviada.
- **T4 e T5 canceladas** por você. T4 ficou pela metade: 4000 posições de finais amostradas, comparação com/sem nulo rodou ~40 min sem gravar progresso e foi interrompida; nada no repositório. Como retomar está em 10.7.
- Ordenação atual descrita (10.7): TT/lance anterior, depois capturas por MVV-LVA, depois quietos na ordem do gerador. Sem SEE, killers ou history.

## Pendências
- Zugzwang com peças (candidatas via Stockfish, sem criar o teste); killers/history e depois LMR; R=3/adaptativo; D16 e botão de treinar parados.
- **Regra nova**: tarefas longas gravam progresso parcial e permitem retorno parcial.

## Perguntas para o Larry
- Na próxima sessão: retomo as candidatas de zugzwang (com saída incremental) ou vou direto para killers/history?
