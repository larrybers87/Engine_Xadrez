# Respostas do Claude Code para o chat

Máx. ~40 linhas. Histórico em `docs/retomada/` (10 a 10.9) e `docs/medicoes/`.

## Sessão de 04 a 05/12/2026
- **Auditoria por hash da ordenação**: `cand.exe` do SPRT = `candidatos/ordenacao.exe` (byte a byte). O campeão `ordenacao.exe` tem outro hash (caminho de build), mas `engine/` de `680b161` é idêntico ao testado e os nós batem (17.208.683 em prof. 7; prof. média 6,37).
- **`ordenacao` contra Stockfish 2000** (10+0.1, 100 pares): **54,5%, +31,4 Elo, IC95 [-12,4, +76,2]**. A v3 tinha +57,9. A régua externa **não confirma o +96** do self-play (ICs se sobrepõem; 100 pares não separam v3 de v4). Não citar +96 como força absoluta. Linha no `historico_elo.jsonl`, PGN com checksum.
- **LMR (`exp/lmr`, `d57b061`, só local)**: R=1, 4º lance em diante, quietos sem xeque/killer. Nós prof. 7: 17,21 M para 8,51 M (0,49x); prof. média 6,37 para 6,97. Testes de equivalência de TT e ordenação passam com `no_lmr`.
- **`mates.rs` falha com o LMR**: 2 de 12 mates em 3 não saem em 250.000 nós (precisam de 264 mil e 383 mil). Não mexi no limite; bloqueia o merge até decisão do Larry. Por isso `exp/lmr` não foi enviada.
- **SPRT do LMR [0,5] vs `ordenacao`: interrompido a pedido do Larry no lote 2.** Lote 1 (200 pares): LLR 1,211 de ±2,944, +57,0 Elo, IC95 [+28,3, +86,4]. Retomável (comando na retomada 10.9). Não decidido.

## Pendências
- Terminar o SPRT do LMR (lotes de 200, até 1200); auditoria por hash; Stockfish do LMR se promovido.
- Fila: aspiration, SEE, futility. Adiados: zugzwang com peças, R=3, build reproduzível. D16 e botão de treinar parados.

## Perguntas para o Larry
- `mates.rs`: subir o limite de 250.000 (para ~500.000, folga sobre 383 mil) ou outra saída? Os mates em 3 passam a custar mais com o LMR; o valor achado é o mesmo, só leva mais nós.
- Vale medir mais pares contra o Stockfish (ex.: 400) para separar v3 de v4 na régua externa?
