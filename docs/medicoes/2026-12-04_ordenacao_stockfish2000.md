# `ordenacao` (killers e history) contra Stockfish 19 `UCI_Elo` 2000

Data: 2026-12-04, 23:28 a 23:46 (hora local; o histórico, em UTC, registra 2026-12-05). Régua relativa, não é Elo absoluto.

## Condições (iguais às medições anteriores)

```
python tools/experimento.py referencia --exe tools/bin/campeoes/ordenacao.exe --versao "v4: v3 + killers e history" --commit 680b161 --elo-ref 2000 --pares 100 --tc 10+0.1 --kind ladder --nota "..."
```

Comando do fastchess: `-engine cmd=...cand.exe name=cand -engine cmd=...stockfish.exe name=camp option.UCI_LimitStrength=true option.UCI_Elo=2000 -each proto=uci tc=10+0.1 -openings ...8moves_v3.pgn format=pgn order=sequential plies=16 -games 2 -rounds 100 -repeat -concurrency 5 -report penta=true`.

- Commit `680b161`. Binário `ordenacao.exe` SHA-256 `efa01b5d6dc074141cf3292e6146d97f2ed66da940bc5b5b8913620858295030` (igual ao `cand.exe` usado pelo `referencia`).
- Stockfish 19 `stockfish.exe` SHA-256 `45bc8e4969147db9c2eb533810637994619bff0eacc81ccfd9854394901bcbd0`. fastchess v1.8.3-alpha. i5-10400F.
- CPU antes: 11,5% (trava ligada, sem aborto).
- PGN: `C:\xadrez_bin\ref\ref.pgn` é cumulativo (1000 jogos das 5 medições contra o Stockfish; as últimas 200 são esta). Comprimido em `C:\xadrez_bin\backup_artigo\ref_ordenacao_sf2000.zip`, SHA-256 em `docs/artigo/manifesto_pgns.txt`. Conferido: pontos do candidato nas últimas 200 partidas = 54,5%.

## Resultado

Pentanomial [15, 5, 52, 3, 25] (100 pares, 200 jogos). **Score 54,5%, +31,4 Elo relativo, IC95 [−12,4, +76,2].** Dentro de 25–75%: sem degrau acima.

## Comparação com as versões anteriores (mesma régua, 2000)

| Versão | Score | Elo relativo | IC95 |
|---|---|---|---|
| v1 (TT) | 40,75% | −65,0 | [−114, −19] |
| v3 (+PVS, xeque, null-move) | 58,25% | +57,9 | [+7,3, +111,0] |
| **v4 (+killers e history)** | **54,5%** | **+31,4** | **[−12,4, +76,2]** |

## Leitura

- **A régua externa não confirmou o +96 do self-play.** A estimativa pontual da v4 (+31) é menor que a da v3 (+58), embora os ICs se sobreponham muito: com 100 pares não distingue v3 de v4, nem mostra ganho nem perda. O IC da v4 inclui zero.
- Isso não refuta o SPRT (a ordenação reduziu nós em 22%, medido): self-play contra o `nullmove` mede um efeito, e a régua do Stockfish com 100 pares tem ruído de ±45 Elo. Mas **o +96 não deve ser citado como força absoluta**. Uma explicação possível é o self-play inflar ganhos de busca (o adversário tem as mesmas fraquezas) [hipótese, não testada].
- Para distinguir v3 de v4 na régua externa seriam precisos bem mais pares (o IC encolhe com √N; ~400 pares dariam ±22). Não fiz.
