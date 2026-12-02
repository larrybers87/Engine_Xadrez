# Primeira medição de força: Engine_Xadrez × Stockfish 19 limitado (2026-12-02)

## Resultado

| UCI_Elo do Stockfish | Jogos | V / E / D | Score da nossa engine | Elo relativo (fastchess) |
|---|---|---|---|---|
| 1320 (mínimo real) | 200 | 185 / 3 / 12 | 93,25% | +456 ± 97 |
| 1500 | 100 | 77 / 4 / 19 | 79,0% | +230 ± 100 |
| 1800 | 100 | 46 / 6 / 48 | **49,0%** | −7 ± 70 |

A escada parou no 1800, onde o score é ≈50%. Não há timeouts em nenhum degrau. Pentanomial
[LL LD DD+WL WD WW]: 1320 = [0,0,12,3,85]; 1500 = [5,0,9,4,32]; 1800 = [12,4,20,2,12].

**Leitura honesta.** O `UCI_Elo` do Stockfish é uma **régua relativa**, calibrada pelos autores
em outro controle de tempo e contra outro conjunto de adversários (ver
`docs/pesquisa/07_prior_art.md`); **não é Elo absoluto** e não é Elo CCRL/FIDE/Lichess. O que
medimos é: *com 10 s + 0,1 s, 1 thread, nossa engine empata com o Stockfish 19 configurado em
UCI_Elo 1800*. Não afirmo "nossa engine tem 1800 Elo". O IC do degrau 1800 é largo (±70 Elo,
100 jogos), então o ponto de equilíbrio está em algum lugar entre ~1700 e ~1900 desta régua.
Nos degraus com score alto o Elo calculado (+456) é pouco informativo: perto de 93% a conversão
score→Elo é muito sensível. No 1800 os pares têm muitos LL e WW (12 e 12 de 50): o mesmo resultado
nas duas cores, o que indica que a abertura e o sorteio de lances do Stockfish limitado pesam
tanto quanto a cor (especulação sobre a causa).

## Condições

- Máquina: Windows 11, Intel Core i5-10400F, 1 thread por engine, 4 partidas em paralelo.
- Data: 2026-12-02. Engine: `xadrez 0.0.1`, commit `34af629` (com `Move Overhead`), build release.
- Stockfish 19 (`sf_19`, build universal, rede NNUE embutida), `UCI_LimitStrength=true`,
  `UCI_Elo=<degrau>` (mínimo 1320 e máximo 3190 conferidos em `uci`), Hash 16 MB padrão.
- fastchess v1.8.3-alpha; aberturas `8moves_v3.pgn`, 16 plies, em ordem; pares com cores trocadas.
- Comando (degrau 1320 com `-rounds 100`; os demais com `-rounds 50`):
  `fastchess -engine cmd=xadrez.exe name=Xadrez -engine cmd=stockfish.exe name=SF19-1320
  option.UCI_LimitStrength=true option.UCI_Elo=1320 -each proto=uci tc=10+0.1 -openings
  file=8moves_v3.pgn format=pgn order=sequential plies=16 -games 2 -rounds 100 -repeat
  -concurrency 4 -report penta=true`
- Os degraus 1500 e 1800 usam as primeiras 50 aberturas; o 1320 usa as primeiras 100.

## Por que não nós fixos nem tempo fixo por lance

O Stockfish com `UCI_LimitStrength` gerencia o tempo por conta própria, e o modo `st=0,2` do
fastchess derrubou as duas engines por 1 a 50 ms de estouro (inclusive o Stockfish). O piloto
revelou que a nossa engine gastava o `movetime` inteiro; corrigido com a opção `Move Overhead`
(commit `34af629`). A medição final usa relógio com incremento, igual para os dois.

## Limites desta medição

Uma configuração de tempo, uma máquina, 100 a 200 jogos por degrau, um livro de aberturas.
Resultados em outro controle de tempo podem diferir (a escala do `UCI_Elo` depende dele).
Serve de **linha de base** para comparar versões futuras com o mesmo comando.
