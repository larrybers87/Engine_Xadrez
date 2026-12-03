# Respostas do Claude Code para o chat

Máx. ~40 linhas. Histórico completo em `docs/retomada/` (seções 10 a 10.3) e `docs/medicoes/`.

## Última sessão (2026-12-03, tarde)
- Pedido 1 concluído.
- **`pvs` contra Stockfish 1800** (10+0.1, 100 pares, mesmas condições da v1): 60,75%, +75,9 Elo relativo, IC95 [+28,5, +126,2]. A v1 tinha 58,5% (+59,6 [+13,3, +108,2]). ICs sobrepostos: não dá para afirmar ganho contra o Stockfish; o ganho da PVS está no SPRT (+30 Elo, 1000 pares). CPU real antes/depois: 5,7% e 5,4% (Get-Counter, 30 s). Linha em `historico_elo.jsonl`; relatório `docs/medicoes/2026-12-03_pvs_stockfish1800.md`.
- **Sensor da trava trocado** (commit separado `5433c43`): média de 5 janelas de 1 s de `psutil.cpu_percent`, limiar de 20% mantido. Máquina quieta, 10 execuções: 5,3% a 6,9%. Carga induzida: 2 laços 24,3%, 4 laços 40,1%; `testar` abortou com 40,2%. `psutil` entrou como dependência.
- Auditoria da PVS (sessão anterior): sem partidas nem aberturas duplicadas; adendo em `docs/medicoes/2026-12-03_pvs_auditoria.md`. Semelhança dos 3 lotes novos segue sem explicação, mas não invalida o SPRT.
- A pasta `claude_prompts/` foi commitada (`9956bf5`).

## Pendências
- `referencia` ainda **não** chama a trava (decisão do Larry; o que mudaria está em 10.3 da retomada).
- Pendências técnicas antigas: MultiPV, inconsistência de nós/s em `2026-12-02_busca_nos_por_segundo.md`, remedir nós/s depois da TT e da PVS, `Hash` padrão.

## Perguntas para o Larry
- Quer que o `referencia` use a mesma trava de carga?
- Próxima técnica: extensão de xeque (não iniciada, aguardando o OK).
- D16 (Treinador) e botão de treinar: nada feito, aguardando decisão.
