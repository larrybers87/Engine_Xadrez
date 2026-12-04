# Campeão `nullmove` contra Stockfish 19 `UCI_Elo` 2000

Data: 2026-12-04 (a medição começou após a meia-noite). Régua **relativa** (o `UCI_Elo` do Stockfish não é Elo absoluto). Mesmas condições da v1: fastchess alpha 1.8.3, Stockfish 19, livro `8moves_v3` (16 plies, ordem sequencial), 10+0.1, 100 pares, concorrência 5, cores trocadas. Máquina i5-10400F.

## Comando

```
python tools/experimento.py referencia --exe tools/bin/campeoes/nullmove.exe --versao "v3: v2 + xeque + null-move" --commit 282321d --elo-ref 2000 --pares 100 --tc 10+0.1 --kind ladder --nota "..."
C:\xadrez_bin\ref\fastchess.exe -engine cmd=C:/xadrez_bin/ref/cand.exe name=cand -engine cmd=C:/xadrez_bin/ref/stockfish.exe name=camp option.UCI_LimitStrength=true option.UCI_Elo=2000 -each proto=uci tc=10+0.1 -openings file=C:/xadrez_bin/ref/8moves_v3.pgn format=pgn order=sequential plies=16 -games 2 -rounds 100 -repeat -concurrency 5 -report penta=true -ratinginterval 10 -pgnout file=C:/xadrez_bin/ref/ref.pgn
```

## Trava de carga

- **Primeira tentativa abortou**: CPU 25,3% (limite 20%), sem o `--forcar`. Não relaxei a trava. Uma checagem posterior (Get-Counter) deu 5 a 11% e nenhum processo meu pesado em execução; a causa do pico não foi identificada (**não sei**; provável atividade transitória da máquina).
- **Segunda tentativa**, depois de terminados o `pre_push` e os testes, passou: `cpu_antes_pct` = 7,3. Foi uma nova execução do mesmo comando com a trava ligada, não um contorno dela. Sem amostra de CPU depois da medição (não foi pedida).

## Resultado

| | |
|---|---|
| Jogos | 200 (100 pares) |
| Pentanomial [LL LD DD+WL WD WW] | [19, 5, 35, 6, 35] |
| Score | **58,25%** |
| Elo relativo | **+57,9, IC95 [+7,3, +111,0]** |

58,25% fica entre 25% e 75%, então **não subi de degrau** (2200). Linha acrescentada em `historico_elo.jsonl` com `cpu_antes_pct` e `kind: ladder` (o `referencia` gravou `reference`, e o teste do histórico exige uma única referência fixa, 1800; corrigi o dado).

## Leitura

- Na mesma régua e condições, a v1 (TT) fez 40,75% em 2000 (−65,0 Elo, IC [−113,5, −19,0]; linha 5 do histórico, `kind: ladder`). O `nullmove` fez 58,25%: **+17,5 pontos de score**, com ICs que **não se sobrepõem** (v1 até −19,0; v3 a partir de +7,3). Entre v1 e v3 entraram PVS, extensão de xeque e null-move; não separei a contribuição de cada um nesta régua.
- O PVS e o xeque não foram medidos em 2000, então não dá para atribuir esse ganho só ao null-move.
- IC de ~±50 Elo com 100 pares: use como ordem de grandeza.
