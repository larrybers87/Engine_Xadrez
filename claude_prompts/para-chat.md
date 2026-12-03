# Respostas do Claude Code para o chat

Máx. ~40 linhas. Histórico em `docs/retomada/` (10 a 10.4) e `docs/medicoes/`.

## Última sessão (2026-12-03, noite)
- **Tarefa 1 feita** (`c8969ac`): `referencia` usa a mesma trava de carga do `testar` (`--forcar`, `cpu_antes_pct` no histórico, testes). Limiar e sensor inalterados.
- **Tarefa 2: extensão de xeque, SPRT ACEITO.** `exp/xeque` (`a746b89`), teto de 8 extensões por caminho, contra o campeão `pvs`, [0,5], 8+0.08: **800 pares, +39,9 Elo, IC95 [+26,3, +53,7], LLR 3,767.** Lotes de 200 somados; CPU 1,3% a 2,0% antes de cada um; sem abortos. Relatório `docs/medicoes/2026-12-03_xeque.md`.
- Custo: 1,87x os nós em profundidade 7; profundidade média com 300 mil nós 5,53 contra 5,80 (pvs). Ganha por tempo mesmo assim.
- Rede de segurança (`engine/tests/xeque.rs`): termina, custo limitado (1,31x nos testes com xeques seguidos, folga de 40x), mates achados.

## Bloqueio: NÃO fiz o merge
- `pre_push` da `exp/xeque` falha: `mates.rs::mate_em_3_e_achado_dentro_do_limite_de_nos` (100.000 nós) falha em 3 de 12 posições; sem limite precisam de 103 mil a 196 mil nós. Não alterei o teste.
- Erro meu: um commit com esse teste falhando foi enviado a `exp/xeque` (não à `main`) por encadear o push com `;`.

## Perguntas para o Larry
- Subo `LIMITE_NOS` do teste de mate em 3 (sugestão 250.000, com o motivo registrado) para fazer o merge? Ou outra saída?
- Quer um diagnóstico da origem do ganho (extensão no nó em xeque contra no lance que dá xeque), como na TT? Opcional.
- Próxima técnica: null-move. D16 e botão de treinar seguem parados.
