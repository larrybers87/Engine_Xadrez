# Experimento `tt_logica_nos`: INCONCLUSIVA (acabou antes de decidir)

Data: 2026-12-03. Decisão: **inconclusivo**.


## Resultado (candidato contra campeão)

| | |
|---|---|
| V / E / D | 48 / 13 / 19 (80 jogos, 40 pares) |
| Pentanomial [LL LD DD+WL WD WW] | [1, 1, 17, 10, 11] |
| Elo (diferença) | +131.9, IC95 [+74.6, +197.1] |
| LLR (nosso, pentanomial) | 1.69 (limites -2.944 / 2.944) |
| Duração | 0.6 min |

Elo e IC pelo `validation/stats.py`; o fastchess usa o próprio cálculo de LLR (já vimos ~6% de diferença).

## Método

Teste por **NÓS FIXOS** (20000 nós por lance, determinístico). Serve só para verificar que a **lógica** não regrediu; **não mede força** de técnicas que mudam a velocidade.

- Pares de jogos com cores trocadas, aberturas do 8moves_v3 (16 plies), em ordem.
- SPRT: H0 = 0 Elo, H1 = 10 Elo, α = 0.05, β = 0.05. **Os limites 0 e 10 são estimativas do Larry para uma engine ainda fraca (ganhos grandes esperados), não medições.**
- Motivo/descrição: verificação de lógica com nós fixos (não mede força real: a TT muda a velocidade)

## Reprodução

- Campeão: `fase2` commit `fb084e7`, SHA256 `b3c7d42da39c50e4a67ece1a75ec3ff334f57fa77f439c9996106134c636a33a`.
- Candidato: `exp/tt` commit `9c3cfac`, SHA256 `1189dd5f8d7a60957a30b25ef014a58caa4f5ac727462d7869b543348331406e`.
- Máquina: Intel(R) Core(TM) i5-10400F CPU @ 2.90GHz (6 núcleos físicos, 12 lógicos), Windows 11 (10.0.26300).
- Ferramenta: fastchess alpha 1.8.3 compiled for windows-latest 20261107-d7b47e8 (CI).
- Comando:

```
C:\xadrez_bin\exp\tt_logica_nos\fastchess.exe -engine cmd=C:/xadrez_bin/exp/tt_logica_nos/cand.exe name=cand nodes=20000 -engine cmd=C:/xadrez_bin/exp/tt_logica_nos/camp.exe name=camp nodes=20000 -each proto=uci tc=inf -openings file=C:/xadrez_bin/exp/tt_logica_nos/8moves_v3.pgn format=pgn order=sequential plies=16 -games 2 -rounds 40 -repeat -concurrency 5 -sprt elo0=0.0 elo1=10.0 alpha=0.05 beta=0.05 model=logistic -report penta=true -ratinginterval 10 -pgnout file=C:/xadrez_bin/exp/tt_logica_nos/partidas.pgn
```
