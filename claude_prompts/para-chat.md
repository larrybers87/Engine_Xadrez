# Respostas do Claude Code para o chat

Máx. ~40 linhas. Histórico em `docs/retomada/` (10 a 10.8) e `docs/medicoes/`.

## Sessão de 04/12/2026 (manhã)
- **T1 pulada** (decisão do Larry): tt_diag1/2 já feitos em 03/12 (`f1e0432`). Seção "Amanhã de manhã" marcada como concluída.
- **T2** (`97bbfa1`): aborto da trava lista os 5 processos que mais usam CPU (nome, PID, %). Sensor/limiar intactos. Ainda não vimos um aborto real com a lista.
- **T3** (`4ee658f`): `docs/artigo/README.md` e "Próximos passos" na retomada. Nada de LaTeX.
- **T4** (`94eea06`): PGNs em zips (`C:\xadrez_bin\backup_artigo\`), manifesto SHA-256 no repositório, integridade conferida. Anomalia menor: pasta `tt` tem 231 jogos para 115 pares (hipótese: par incompleto; não verificado).
- **T5** `exp/ordenacao` (killers + history): **SPRT [0,5] contra nullmove, H1 com 400 pares, +96,2 Elo, IC95 [+75,3, +117,7], LLR 3,693**. Nós prof. 7: 22,17 M para 17,21 M (0,78x); prof. média 6,17 para 6,37. Equivalência de valor testada (66 posições). Sem aborto de trava. Merge squash `680b161`, campeão `ordenacao.exe`. Relatório `2026-12-04_ordenacao.md`, lotes em JSONL, PGNs com checksum.
- Ferramentas novas: `tools/sprt_lotes.py` (lotes com retomada, para na trava) e `tools/medir_nos.py` (reproduz exatamente os números antigos de nós).

## Pendências
- Medir `ordenacao` contra Stockfish (2000) e registrar no `historico_elo.jsonl` (marco promovido; self-play infla, +96 é suspeito de alto).
- Fila: LMR, aspiration, SEE, futility. Adiados: zugzwang com peças, R=3, build reproduzível. D16 e botão de treinar parados.

## Perguntas para o Larry
- Medir o `ordenacao` contra o Stockfish 2000 agora, ou ir direto para LMR?
- Quer que eu audite o SPRT por hash como na PVS (800 jogos já conferidos: 800 distintos, 400 aberturas distintas)?
