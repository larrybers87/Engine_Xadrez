# Adendo ao relatório da PVS: auditoria das partidas dos lotes

Data: 2026-12-03. Relatório principal: `2026-12-03_pvs.md`. Motivo: os três lotes novos (aberturas 401 a 600, 601 a 800, 801 a 1000) tiveram pentanomiais quase idênticas (`[17,26,87,44,26]`, `[17,25,87,43,28]`, `[17,25,88,42,28]`), o que pareceu improvável. Nada no código nem na `main` foi alterado.

## Método

Leitura dos quatro PGNs (`C:/xadrez_bin/exp/pvs/partidas.pgn` e `C:/xadrez_bin/exp/pvs_ext/partidas_{401,601,801}.pgn`, 2000 partidas) com hash SHA-1 da sequência de lances de cada partida (sem comentários de tempo), hash dos 16 primeiros plies (a abertura), posição EPD após 16 plies (python-chess) para pegar transposições, e comparação com o índice de cada abertura no livro `8moves_v3.pgn` (34.700 entradas). Scripts não versionados (pasta temporária da sessão). Verificação do método: a pentanomial do PGN dos 400 pares originais soma exatamente `[33, 70, 160, 80, 57]`, igual à do fastchess.

## Resultados

**(a) Partidas idênticas entre lotes: 0.** Entre os 4 blocos, 0 partidas com a mesma sequência de lances. Em 2000 partidas há 1972 sequências distintas; as 28 repetições são todas **dentro do mesmo round** (mesma abertura, cores trocadas, lances iguais nos dois jogos: caso normal de duas engines determinísticas jogando a mesma linha).

**(b) Aberturas distintas realmente usadas: 1000 de 1000.** 400 + 200 + 200 + 200 aberturas distintas por 16 plies, e também 200 posições EPD distintas por lote. Em comum entre blocos: 0 (nem por texto, nem por posição/transposição).

**(c) `start` respeitado: sim.** O round *r* de cada bloco usa a abertura de índice `start + r − 1` do livro, em ordem sequencial, sem falhas: blocos nos índices 1 a 400, 401 a 600, 601 a 800, 801 a 1000. Não há semente aleatória de aberturas (`order=sequential`). Os jogos são por tempo, então não são reproduzíveis lance a lance (e não são).

**Coincidência par a par: nenhuma.** Comparando o par *r* de um lote com o par *r* de outro: 60, 46 e 52 pares de 200 com a mesma categoria, contra ~55,6 esperados por acaso. As semelhanças estão só nos totais, não em pares correspondentes.

## Quão improvável é a semelhança

Teste qui-quadrado de homogeneidade da pentanomial entre lotes de 200 pares:

| Conjunto | χ² | gl | P(χ² tão baixo ou menor) |
|---|---|---|---|
| 5 blocos de 200 (os 2 do teste original + 3 novos) | 7,37 | 16 | 0,035 |
| só os 3 lotes novos | 0,18 | 8 | 2,4 × 10⁻⁶ |

Os 3 lotes novos são mais parecidos entre si do que o acaso explica com facilidade: P ≈ 2 em 1 milhão. **Ressalva importante:** escolhi esse subconjunto depois de ver os dados (viés de seleção; com muitos subconjuntos possíveis, um p baixo aparece). Em cima dos 5 blocos, que é a leitura menos enviesada, P = 0,035.

## Conclusão e leitura

- **Não achei duplicação, nem erro de `start`, nem de contagem.** As 1000 aberturas são distintas, as partidas são distintas, e a contagem por PGN reproduz a do fastchess. Não há motivo para recalcular LLR só com "partidas únicas": todas são únicas. **A decisão do SPRT (H1 aceita com 1000 pares, LLR 3,655, +30,1 Elo, IC95 [+18,2, +42,1]) se sustenta nesta auditoria.**
- **O que fica sem explicação:** a semelhança dos totais dos três lotes. Pode ser coincidência (com seleção do subconjunto após a observação), ou algum mecanismo que não detectei (por exemplo, uma estrutura do livro que faz aberturas consecutivas de 200 em 200 terem balanço parecido; **hipótese, não verificada**). Se houvesse um mecanismo, ele afetaria a variância (a estimativa pontual de ~+30 Elo seria igualmente válida, o IC poderia estar um pouco estreito demais), não criaria evidência a favor da PVS.
- Elo aproximado por bloco de 200 pares (score convertido em Elo, sem IC): +19, +31, +31, +35 e +34. Nenhum bloco ficou negativo; o primeiro bloco do teste original foi o mais baixo.
