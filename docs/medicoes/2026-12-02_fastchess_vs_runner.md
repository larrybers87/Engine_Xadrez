# Conferência: fastchess × tools/match.py (2026-12-02)

Objetivo: provar que o nosso runner (`tools/match.py` + `validation/stats.py`) mede o
mesmo que uma ferramenta estabelecida, antes de confiar nele para medir força.

## Compliance

`fastchess --compliance` na engine (commit `22f94a2`): **passou nos 40 passos**, sem
necessidade de correção.

Observação de ambiente: o fastchess 1.8.3-alpha falha com `filesystem_error: Illegal byte
sequence` quando o caminho do executável contém acento (`C:\Users\<nome com acento>\...`). Os binários
foram copiados para `C:\xadrez_bin\` (fora do git). Limitação do fastchess, não da engine.

## Match de comparação

- Máquina: Windows 11, Intel Core i5-10400F, 1 thread por engine, concurrency 1.
- Engine: a mesma `xadrez.exe` nas duas pontas: A com 6000 nós/lance, B com 3000.
- Aberturas: `8moves_v3.pgn`, primeiros 16 plies, **em ordem** (sem embaralhar), 40 pares.
- fastchess v1.8.3-alpha:
  `fastchess -engine cmd=xadrez.exe name=A nodes=6000 -engine cmd=xadrez.exe name=B nodes=3000
  -each proto=uci tc=inf -openings file=8moves_v3.pgn format=pgn order=sequential plies=16
  -games 2 -rounds 40 -repeat -concurrency 1 -sprt elo0=0 elo1=20 alpha=0.05 beta=0.05
  model=logistic -report penta=true`
- Nosso: `python tools/match.py --a xadrez.exe --b xadrez.exe --nodes-a 6000 --nodes-b 3000
  --openings 8moves_v3.pgn --plies 16 --no-shuffle --pairs 40 --sprt 0 20`

| | fastchess | tools/match.py |
|---|---|---|
| W/D/L (de A) | 43 / 14 / 23 | 43 / 14 / 23 |
| Pentanomial [LL LD DD+WL WD WW] | [1, 6, 16, 6, 11] | [1, 6, 16, 6, 11] |
| Elo | +88,74 ± 65,09 | +88,7, IC95 [+26,7, +156,9] (≈ +68/−62) |
| LLR (limites ±2,94) | 1,53 | 1,63 |
| Decisão do SPRT | continua | continua |

Os 80 jogos são **idênticos lance a lance** (a engine é determinística com nós fixos, e as duas
ferramentas mandam as mesmas posições). Isso valida o protocolo (pares, cores, aberturas, nós).

## Divergências e por que

1. **Fim de jogo por repetição.** O nosso runner declara empate na terceira repetição; o
   fastchess deixou 12 desses jogos continuarem (mais lances, mesmo resultado: empate, em todos
   os 12). Não mudou nenhuma contagem aqui, mas **pode mudar** em outras amostras: o runner
   encerra mais cedo, o fastchess pode ver um lance a mais e transformar um empate em vitória.
2. **LLR 1,63 contra 1,53.** Mesmas contagens, estimador diferente. O nosso usa a aproximação
   normal com a variância do par (docs/03_MATEMATICA.md, 5.5). O fastchess usa o seu próprio
   cálculo, que não conferi no código; **especulação**: uma versão mais exata da razão de
   verossimilhança, que difere da aproximação normal quando o Elo medido está longe de elo0 e
   elo1. A diferença é de 6% e as duas decisões coincidem; com LLR perto de ±2,94 a
   diferença pode decidir um teste um par antes ou depois. Anotado para acompanhar.
3. **IC.** O fastchess mostra ± simétrico em Elo; o nosso converte as pontas do IC do score,
   por isso é levemente assimétrico. Meia-largura praticamente igual (65,1).

Conclusão: o runner reproduz W/D/L, pentanomial e Elo do fastchess exatamente; o LLR difere
em 6% por estimador. Seguro para medir, mantendo `fastchess` como segunda opinião nos SPRTs
que decidirem mudanças.
