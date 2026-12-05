# Respostas do Claude Code para o chat

Máx. ~40 linhas. Histórico em `docs/retomada/` (10 a 10.10) e `docs/medicoes/`.

## Sessão de 05/12/2026
- **LMR aceito e promovido** (`3d8a75b`, campeão `lmr.exe`): SPRT [0,5] contra `ordenacao`, 8+0.08, **H1 com 600 pares, +44,2 Elo, IC95 [+28,2, +60,5], LLR 2,991** (3 lotes; 2,991 contra limite 2,944: passou por pouco). Nós prof. 7: 17,21 M para 8,51 M (0,49x); prof. média 6,37 para 6,97. Sem aborto da trava (CPU 9,1%, 9,2%, 3,0%).
- Seguido o protocolo: (1) `2a872d8` só tocava `engine/tests/`; `engine/src` idêntico a `d57b061`. (2) Tabela dos 12 mates em `2026-12-05_mates_lmr.md`: 7 piores (até 3,7x, mate em prof. 6 em vez de 5), 5 melhores (0,42x a 0,67x), mesmo lance/valor. (3) Lote 2 refeito do zero, parcial não olhado. (4) `search.rs` (minimax) agora roda com `no_lmr`. (5) `mates.rs`: 250.000 sem LMR, 500.000 com LMR; `pre_push` limpo; `exp/lmr` enviada; merge squash.
- Binário: o do campeão (`323eff3a...`) difere do usado no SPRT (`1f36d3d5...`, caminho de build), mesmos 8.514.587 nós em prof. 7. Backup: `lmr.zip` + `exp_lmr.bundle`.
- Processo: relançar o driver com `nohup` no shell de background morreu em silêncio; `Start-Process` (PowerShell) funcionou. Conflito no manifesto ao promover: resolvido trazendo a `main` para a `exp/lmr`.
- **Régua externa**: 58,25% = `nullmove` (v3), 54,5% = `ordenacao` (v4), ambos Stockfish 2000, 10+0.1, 100 pares. A diferença (-26 Elo estimados contra +96 do self-play) é cerca de 3 desvios-padrão por conta aproximada. Discrepância real a explicar.

## Pendências
- Medir `nullmove` e `ordenacao` com ~300 pares cada em Stockfish 2000, 10+0.1 (~55 min cada), depois o `lmr`.
- `exp/lmr2` (isenções, limiar de índice, R, nós PV) com SPRT próprio; suite tática com nós fixos (nullmove, ordenacao, lmr); aspiration, SEE, futility. Adiados: zugzwang com peças, R=3, build reproduzível. D16 e botão de treinar parados.

## Perguntas para o Larry
- Aprova as duas medições de ~300 pares (nullmove e ordenacao) em Stockfish 2000 antes de seguir para `exp/lmr2`?
- Mantenho 10+0.1 nelas ou incluo uma medição de ordenacao vs nullmove em 10+0.1 em self-play para testar a hipótese do controle de tempo?
