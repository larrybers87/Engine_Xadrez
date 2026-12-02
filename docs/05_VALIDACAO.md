# Validação: como saber se a engine é boa e se melhorou

Há quatro perguntas diferentes, e cada uma tem sua régua. Misturá-las é o erro mais comum.

| Pergunta | Régua | Quando roda |
|---|---|---|
| O gerador de lances está **correto**? | Perft | A cada commit |
| A busca e a avaliação **não regrediram** em táticas e posições conhecidas? | Suítes de posições (WAC, STS) | A cada commit |
| Esta mudança **melhorou** a engine? | SPRT contra a versão anterior | A cada mudança de busca ou avaliação |
| Qual é a **força absoluta**? | Gauntlet contra engines de nível conhecido | Em cada marco |

## 1. Perft: correção das regras

Conta as posições alcançáveis em N lances legais. Os valores corretos são conhecidos. Se sua contagem difere, há bug em roque, en passant, promoção, xeque ou cravada.

| Posição | Profundidade 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|
| Inicial | 20 | 400 | 8.902 | 197.281 | 4.865.609 |
| Kiwipete | 48 | 2.039 | 97.862 | 4.085.603 | 193.690.690 |
| Posição 3 | 14 | 191 | 2.812 | 43.238 | 674.624 |
| Posição 4 | 6 | 264 | 9.467 | 422.333 | 15.833.292 |
| Posição 5 | 44 | 1.486 | 62.379 | 2.103.487 | 89.941.194 |
| Posição 6 | 46 | 2.079 | 89.890 | 3.894.594 | 164.075.551 |

FENs completos em `tests/test_perft_oracle.py`. Os valores até a profundidade 3 ou 4 já estão conferidos com o python-chess nos testes. Quando o perft total não bate, use **perft divide** (contagem por lance inicial) e compare com o Stockfish (`go perft N`) para achar o lance culpado.

## 2. Suítes de posições

- **WAC** (300 posições táticas): teste de sanidade. Engines modernas resolvem quase todas em 1 segundo.
- **STS** (1.500 posições em 15 temas): detecta regressões posicionais.
- **Puzzles do Lichess** (6,2 milhões, com campo de temas): permitem medir a taxa de acerto **por tema tático**, que alimenta o diagnóstico de fraquezas.

Limite importante: resolver suítes não mede Elo. É diagnóstico. Quem decide se a engine melhorou são as partidas.

## 3. Partidas: o único teste de força de verdade

Ferramenta: `fastchess` (ou `cutechess-cli`). Exemplo:

```powershell
fastchess.exe -engine cmd=.\candidato.exe name=cand -engine cmd=.\campeao.exe name=camp ^
  -each proto=uci tc=10+0.1 option.Hash=16 option.Threads=1 ^
  -openings file=livro.epd format=epd order=random ^
  -rounds 1000 -games 2 -repeat -concurrency 4 ^
  -draw movenumber=40 movecount=8 score=10 -resign movecount=4 score=600 ^
  -sprt elo0=0 elo1=5 alpha=0.05 beta=0.05 model=normalized ^
  -pgnout file=jogos.pgn -recover
```

Boas práticas:

1. **Livro de aberturas equilibrado** (ex.: UHO, 8moves). Sem livro, engines determinísticas repetem a mesma partida.
2. **Cada abertura é jogada duas vezes com as cores trocadas** (`-games 2 -repeat`). Cancela o viés da abertura.
3. **Uma thread por engine**, concorrência menor que o número de núcleos físicos, mesmo hash nas duas, nada rodando em paralelo no computador.
4. **Controle de tempo com incremento** (`10+0.1` para testes rápidos, `60+0.6` para longos).
5. **Registrar semente e PGN.** Todo resultado precisa ser reproduzível.
6. **SPRT em vez de número fixo de jogos.** Ver [03_MATEMATICA.md](03_MATEMATICA.md), seção 5.4.
7. **Conferir travadas, jogadas ilegais e perdas por tempo** no PGN. Um bug de UCI parece "engine fraca".

Ordens de grandeza de jogos (empates em cerca de 50%): ±15 Elo com 1.000 jogos, ±7 com 4.000, ±5 com 8.000 a 10.000. Estimativas, não garantias.

## 4. Força absoluta

Elo só existe em relação a outras engines. Procedimento:

1. Escolher 5 a 8 adversários com rating conhecido na lista CCRL, espaçados cerca de 100 a 150 Elo em torno do nível suposto da nossa engine.
2. Jogar um torneio todos-contra-nós (gauntlet), mesmo controle de tempo, mais de 1.000 jogos por par.
3. Calcular o Elo por máxima verossimilhança (`Ordo` ou `BayesElo`) e reportar **com intervalo**.
4. Reportar como "Elo estimado na escala CCRL, controle X, hardware Y". Mudar tempo ou máquina desloca a escala.

Régua auxiliar: Stockfish com `UCI_LimitStrength=true` e `UCI_Elo=N`. Só é confiável no controle de tempo em que foi calibrado.

Régua externa opcional: conta de **bot** no Lichess (`lichess-bot`). Dá um rating Glicko-2 contra jogadores e bots reais, mas **numa escala diferente da CCRL**, que pode diferir em centenas de pontos. Não converta diretamente. Atenção: a conversão da conta em BOT é irreversível, então use uma conta nova, nunca a pessoal.

## 5. Métricas de qualidade de lance

Para o diagnóstico (não para Elo):

- **Pontos esperados perdidos** por lance e por categoria (preferido).
- **ACPL**, a perda média em centipawns, útil para comparar partidas mas instável (100 cp perdidos em posição igual não são 100 cp perdidos em posição ganha).
- **Concordância top-1 e top-3** com o Stockfish.
- **Taxa de blunder**: lances com perda acima de 0,20.

Oráculo recomendado: Stockfish com número fixo de nós (não tempo), para ser determinístico, com cache de avaliações, e Syzygy nos finais de até 7 peças.

## 6. Roteiro de validação por marco

1. UCI mínimo passa em `fastchess --compliance`.
2. Perft das 6 posições até a profundidade 5 (ou 4 em Python puro).
3. WAC e STS acima do piso e sem queda entre commits.
4. SPRT contra a versão anterior para cada técnica de busca ou avaliação.
5. Gauntlet contra 5 a 8 referências, com Elo e intervalo, em cada marco do roadmap.
6. Opcional: bot no Lichess.
