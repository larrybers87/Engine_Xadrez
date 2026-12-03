# Adendo ao relatório da extensão de xeque: auditoria das partidas dos lotes

Data: 2026-12-03. Relatório principal: `2026-12-03_xeque.md`. Mesmo formato de `2026-12-03_pvs_auditoria.md`. Nada no código nem na `main` foi alterado por esta auditoria.

## Método

Leitura dos quatro PGNs (`C:/xadrez_bin/exp/xeque_ext/partidas_{1,201,401,601}.pgn`, 1600 partidas, 800 pares): hash SHA-1 da sequência de lances de cada partida (sem comentários de tempo), hash dos 16 primeiros plies (a abertura) e comparação com o índice de cada abertura no livro `8moves_v3.pgn` (34.700 entradas). Script não versionado (pasta temporária da sessão). Aqui cada lote foi jogado com `start=N`, e o campo `Round` reinicia em 1 em cada PGN.

## Resultados

**(a) Partidas idênticas entre lotes: 0.** Em todos os 6 pares de lotes, 0 sequências de lances em comum. Em 1600 partidas há 1595 sequências distintas; as 5 repetições são todas **dentro do mesmo round** (mesma abertura, cores trocadas, lances iguais nos dois jogos), o mesmo caso normal visto na PVS.

**(b) Aberturas distintas: 800 de 800.** 200 por lote, 0 em comum entre lotes.

**(c) `start` respeitado: sim.** Os lotes usaram os índices do livro 1 a 200, 201 a 400, 401 a 600 e 601 a 800, em ordem sequencial, sem falhas e sem aberturas não encontradas.

## Homogeneidade entre lotes

Pentanomiais por lote (do PGN): `[18,28,74,46,34]`, `[17,28,71,51,33]`, `[13,38,81,43,25]`, `[13,32,81,41,33]`. χ² de homogeneidade = 7,43 com 12 gl; P(χ² tão baixo) = 0,17, P(tão alto) = 0,83. Variação normal entre lotes, sem o padrão "parecido demais" visto na PVS.

## Conclusão

Sem duplicação, sem erro de `start`, sem erro de contagem. **A decisão do SPRT (H1 aceita com 800 pares, LLR 3,767, +39,9 Elo, IC95 [+26,3, +53,7]) se sustenta.**
