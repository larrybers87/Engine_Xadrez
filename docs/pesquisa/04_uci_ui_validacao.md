# 04 — UCI, validação de força e interface para uma engine de xadrez (Python/Windows)

> Nota de método: fetchei diretamente chessprogramming.org (Match Statistics, Perft Results), README e man.md do fastchess e wiki do lichess-bot. O restante (spec UCI, cutechess, OpenBench, CCRL/CEGT, Lichess API, python-chess) está escrito a partir de conhecimento consolidado e marcado com a URL de referência; confirme opções exatas na versão que instalar. Itens que não verifiquei nesta sessão estão marcados com **[não verificado agora]**.

---

## 1. Protocolo UCI

**Por que implementar:** UCI (Universal Chess Interface, Stefan Meyer-Kahlen, 2000) é o padrão de fato. Uma engine que fala UCI roda sem alteração em Arena, Cute Chess (GUI e CLI), fastchess, OpenBench, SCID, Lucas Chess, ChessBase/Fritz e, via `lichess-bot`, no Lichess. Separa engine (stdin/stdout, texto) de GUI, permite matches automatizados e é o pré-requisito para qualquer validação de força (itens 3–5). Alternativa: XBoard/CECP (menos usada hoje; cutechess suporta ambos).

Spec: https://backscattering.de/chess/uci/ (espelho: https://gist.github.com/DOBRO/2592c6dad754ba67e6dcaec8c90165bf) · https://www.chessprogramming.org/UCI

### Comandos essenciais

GUI → engine:
| Comando | Função |
|---|---|
| `uci` | Handshake; engine responde `id name/author`, lista `option ...` e `uciok` |
| `isready` | Sincronização; engine responde `readyok` (só quando terminou de inicializar/alocar hash) |
| `setoption name <id> [value <x>]` | Ex.: `Hash`, `Threads`, `MultiPV`, `UCI_LimitStrength`, `UCI_Elo`, `Move Overhead` |
| `ucinewgame` | Novo jogo (limpar hash/histórico); GUI deve enviar `isready` depois |
| `position [startpos \| fen <FEN>] [moves m1 m2 ...]` | Define a posição (lances em notação de coordenadas, ex. `e2e4`, `e7e8q`; roque como `e1g1`; em Chess960 `UCI_Chess960` usa rei-captura-torre) |
| `go ...` | `wtime btime winc binc movestogo`, `depth N`, `nodes N`, `movetime ms`, `mate N`, `infinite`, `searchmoves ...`, `ponder` |
| `stop` | Para a busca e **deve** responder `bestmove` |
| `ponderhit` | O lance previsto foi jogado; vira busca normal |
| `quit` | Sai |

Engine → GUI:
- `id name X` / `id author Y`; `option name <id> type <check|spin|combo|button|string> [default] [min] [max] [var]`; `uciok`, `readyok`
- `info depth D seldepth S multipv K score cp X | mate M [lowerbound|upperbound] nodes N nps N hashfull H tbhits N time ms pv m1 m2 ...` (+ `currmove`, `string`)
- `bestmove <m> [ponder <m2>]`

Regras práticas: ler stdin em loop sem bloquear (a busca roda em thread separada para `stop` funcionar); sempre flush do stdout; score em centipawns **do ponto de vista do lado a jogar**; `mate N` em lances (não plies), negativo se estiver levando mate; nunca imprimir lixo não-UCI em stdout (logs vão para stderr ou `info string`); tratar `go` sem parâmetros e `go infinite` até `stop`.

### Exemplo de sessão completa

```
GUI: uci
ENG: id name MinhaEngine 0.1
ENG: id author Larry
ENG: option name Hash type spin default 16 min 1 max 4096
ENG: option name Threads type spin default 1 min 1 max 64
ENG: option name MultiPV type spin default 1 min 1 max 256
ENG: option name UCI_LimitStrength type check default false
ENG: option name UCI_Elo type spin default 1500 min 1320 max 3190
ENG: uciok
GUI: setoption name Hash value 64
GUI: setoption name MultiPV value 3
GUI: isready
ENG: readyok
GUI: ucinewgame
GUI: position startpos moves e2e4 e7e5 g1f3
GUI: isready
ENG: readyok
GUI: go wtime 60000 btime 60000 winc 1000 binc 1000
ENG: info depth 1 seldepth 1 multipv 1 score cp 25 nodes 30 nps 30000 time 1 pv b8c6
ENG: info depth 1 seldepth 1 multipv 2 score cp 18 nodes 30 nps 30000 time 1 pv g8f6
ENG: info depth 12 seldepth 18 multipv 1 score cp 31 nodes 184233 nps 1230000 hashfull 21 time 150 pv b8c6 f1b5 g8f6 e1g1
ENG: info depth 12 seldepth 17 multipv 2 score cp 24 nodes 184233 nps 1230000 time 150 pv g8f6 f3e5 d7d6
ENG: bestmove b8c6 ponder f1b5
GUI: position fen r1bqkbnr/pppp1ppp/2n5/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq - 2 3
GUI: go movetime 2000
ENG: ... bestmove f1b5
GUI: go infinite
GUI: stop
ENG: bestmove ...
GUI: quit
```

**Verificador de conformidade:** `fastchess --compliance` (README do fastchess, verificado) roda checagem UCI embutida: https://github.com/Disservin/fastchess

**UCI_LimitStrength / UCI_Elo:** opções padrão da spec; `UCI_Elo` só vale se `UCI_LimitStrength=true`. Implementar na sua engine (via limite de nós/profundidade + ruído/seleção sub-ótima) permite oferecer níveis no Lichess/Arena.

---

## 2. Perft (validação do gerador de lances)

`perft(d)` = número de nós-folha da árvore de lances legais a profundidade `d`, sem poda. Qualquer diferença contra valores canônicos indica bug (roque, en passant, promoção, xeque/pins). Use também **perft divide** (contagem por lance raiz) e compare com Stockfish (`go perft N`) para localizar o lance culpado. Ref.: https://www.chessprogramming.org/Perft · https://www.chessprogramming.org/Perft_Results (valores abaixo verificados nessa página).

| Posição | FEN | d1 | d2 | d3 | d4 | d5 | d6 |
|---|---|---|---|---|---|---|---|
| Inicial | `rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1` | 20 | 400 | 8.902 | 197.281 | 4.865.609 | 119.060.324 (d7: 3.195.901.860) |
| Kiwipete (2) | `r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -` | 48 | 2.039 | 97.862 | 4.085.603 | 193.690.690 | 8.031.647.685 |
| 3 | `8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1` | 14 | 191 | 2.812 | 43.238 | 674.624 | 11.030.083 |
| 4 | `r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1` | 6 | 264 | 9.467 | 422.333 | 15.833.292 | 706.045.033 |
| 5 | `rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8` | 44 | 1.486 | 62.379 | 2.103.487 | 89.941.194 | — |
| 6 | `r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10` | 46 | 2.079 | 89.890 | 3.894.594 | 164.075.551 | 6.923.051.137 |

Dicas: em Python puro, perft ≥ d5 é lento — use `python-chess` só como oráculo para depth baixo, e valide a engine real (C/C++/Rust ou Python+numba/bitboards) com d5–d6. Suites maiores (perftsuite.epd, ~126 posições): https://github.com/AndyGrant/Ethereal/blob/master/src/perft/perftsuite.epd **[não verificado agora]**. Também testar Chess960 se for suportar.

---

## 3. Matches engine vs engine (cutechess-cli / fastchess)

Ferramentas:
- **cutechess-cli**: https://github.com/cutechess/cutechess (binários Windows em Releases). 
- **fastchess** (sucessor focado em velocidade, usado no Stockfish/OpenBench; verificado): https://github.com/Disservin/fastchess · man: https://github.com/Disservin/fastchess/blob/master/man.md
- **OpenBench** (framework distribuído com SPRT, usado por muitas engines): https://github.com/AndyGrant/OpenBench
- Alternativas: SPRT em Fishtest (https://github.com/official-stockfish/fishtest), `python-chess` + script próprio (menos eficiente, mas útil para o início).

### Exemplo fastchess (Windows, PowerShell)
```
fastchess.exe -engine cmd=.\novo.exe name=novo -engine cmd=.\base.exe name=base ^
  -each proto=uci tc=10+0.1 option.Hash=16 option.Threads=1 ^
  -openings file=UHO_Lichess_4852_v1.epd format=epd order=random ^
  -rounds 1000 -games 2 -repeat -concurrency 4 ^
  -draw movenumber=40 movecount=8 score=10 -resign movecount=4 score=600 ^
  -sprt elo0=0 elo1=5 alpha=0.05 beta=0.05 model=normalized ^
  -pgnout file=jogos.pgn -recover -ratinginterval 10
```
Opções verificadas no man.md: `-openings file= format=(epd|pgn) order=(sequential|random) plies= start=`, `-sprt elo0 elo1 alpha beta model=(normalized|logistic|bayesian)`, `-games` (2 por round; >2 sem sentido), `-rounds`, `-repeat` (=games 2), `-concurrency`, `-each tc=moves/min:sec+inc`, `-draw movenumber movecount score`, `-resign movecount score [twosided]`, `-recover`, `-pgnout`, `-ratinginterval`, `-srand`.
Equivalente cutechess-cli: `-engine cmd=... name=... proto=uci -each tc=10+0.1 -openings file=book.epd format=epd order=random -games 2 -rounds 1000 -repeat -concurrency 4 -sprt elo0=0 elo1=5 alpha=0.05 beta=0.05 -draw movenumber=40 movecount=8 score=10 -resign movecount=4 score=600 -pgnout out.pgn` (+ `-ratinginterval`).

### Boas práticas
- **Controle de tempo:** incremental (ex.: `10+0.1`, `8+0.08`, `60+0.6`) é padrão em testes rápidos (STC) / longos (LTC `60+0.6`). Evite tempo fixo por lance para comparar versões (distorce quando o tempo de gerência muda). Para engines fracas/novas, `tc=5+0.05` ou `nodes=` fixo (determinístico, bom para regressão, mas não mede gestão de tempo).
- **Hardware:** `Threads=1` por engine; `concurrency` ≤ núcleos físicos − 1 (HT/boost térmico distorce); mesmo Hash em ambas; fechar outros programas; usar `Move Overhead` realista.
- **Book de aberturas:** *obrigatório* — sem book, engines determinísticas repetem o mesmo jogo. Use EPD/PGN balanceados (avaliação ≈ 0): UHO (Unbalanced Human Openings, ex. `UHO_Lichess_4852_v1.epd`, https://github.com/official-stockfish/books), `8moves_v3.pgn`, `Pohl`, `noob_3moves`. Cada posição é jogada **duas vezes com cores trocadas** (par de jogos = `-games 2 -repeat`), cancelando o viés de abertura. Sempre `order=random` com seed registrado para reprodutibilidade.
- **Número de jogos:** o erro do Elo ≈ ∝ 1/√N. Referência prática (draws ~50%): ±~15 Elo 95% com ~1.000 jogos; ±~7 com ~4.000; ±~5 com ~8.000–10.000. Para detectar +5 Elo, use SPRT em vez de N fixo (item 4). Para checar "não regrediu", ≥ 2.000 jogos STC.
- **Adjudicação:** draw (movenumber 40, 8 lances, |score| ≤ 10 cp) e resign (4 lances, ≥ 600 cp) economizam tempo; tablebases (Syzygy) opcional.
- **Pareamento:** round-robin/gauntlet (novo vs vários adversários) dá uma escala de rating; head-to-head dá só diferença relativa. Para calibrar contra rating absoluto use gauntlet vs 5–8 engines de nível conhecido (item 5).
- Logar PGN com `nodes/nps/pv` e conferir ilegais, travadas e perdas por tempo (`-recover` ajuda mas investigue).

---

## 4. Estatística

Fonte principal (verificada): https://www.chessprogramming.org/Match_Statistics · Elo/SPRT: https://www.chessprogramming.org/Sequential_Probability_Ratio_Test · https://www.chessprogramming.org/Match_Statistics#SPRT · Fishtest: https://github.com/official-stockfish/fishtest/wiki/Fishtest-mathematics (**[não verificado agora]**).

### 4.1 Elo a partir de W/D/L
- N = W + D + L; score `s = (W + D/2) / N`.
- Elo logístico: `Δ = 400·log10( s / (1 − s) )`; inversa: `s = 1 / (1 + 10^(−Δ/400))`.
- Exemplo: W=400, D=300, L=300 (N=1000): s=0,55 → Δ = 400·log10(0,55/0,45) ≈ **+34,9 Elo**.

### 4.2 Intervalo de confiança (trinomial, aproximação normal)
- Frações `w=W/N, d=D/N`; `s = w + d/2`; `m2 = w + d/4`; variância por jogo `σ² = m2 − s²`; erro-padrão do score `SE = σ/√N` (verificado: `var = m2 − s²`, `var_s = var/N`).
- IC 95% do score: `s ± 1,96·SE`; converter limites para Elo pela fórmula 4.1. Aproximação linear: `σ_Elo ≈ (400/ln10)/(s(1−s)) · SE`.
- Exemplo com w=0,40, d=0,30: `s=0,55; m2=0,475; σ²=0,475−0,3025=0,1725; SE=√(0,1725/1000)=0,01313`; IC95 do Elo ≈ 34,9 ± 18,1 → **[~16,8; ~53,0]**.
- Mais draws → menor variância por jogo (σ² cai) → IC mais estreito para o mesmo N, porém a diferença de Elo é "comprimida".
- **LOS** (likelihood of superiority; empates não contam): `LOS = Φ( (W − L)/√(W + L) ) = ½[1 + erf((W−L)/√(2W+2L))]`. No exemplo W=L → 50%.

### 4.3 Pentanomial (pares de jogos)
Com abertura espelhada (duas cores), os dois jogos de um par são correlacionados; o modelo trinomial **superestima** a variância. Use as frequências do par: resultados {0, ½, 1, 3/2, 2} com probabilidades `(p0, p½, p1, p3/2, p2)` (Match Statistics, "5-nomial", verificado). Estimativa: com `xᵢ ∈ {0, 0,25, 0,5, 0,75, 1}` = score médio do par (pontos do par / 2), `μ = Σ pᵢ·xᵢ`, `σ²_par = Σ pᵢ (xᵢ − μ)²` e `SE(score) = σ_par / √N_pares`. Depois aplique a mesma conversão para Elo da seção 4.2. fastchess/cutechess recentes, OpenBench e Fishtest reportam isso (e `nElo` normalizado). Resultado típico: ICs 10–30% mais estreitos que o trinomial em testes com book e pares.

### 4.4 SPRT (teste sequencial da razão de verossimilhança)
Testar **H0: Elo = elo0** contra **H1: Elo = elo1** (ex.: 0 vs +5, ou bounds [0,2] no Fishtest em nElo). Erros: α = P(aceitar H1 | H0 verdadeira) (falso positivo), β = P(aceitar H0 | H1 verdadeira) (falso negativo). Parar quando o LLR sai de (A, B):
- `A = ln( β / (1 − α) )` → LLR < A: aceita H0 (sem ganho).
- `B = ln( (1 − β) / α )` → LLR > B: aceita H1 (ganho).
- α = β = 0,05: **A = −2,944; B = +2,944**.
- LLR (aproximação GSPRT, trinomial, verificada na Match Statistics): com `L(x)=1/(1+10^(−x/400))`:
  `LLR = ( L(elo1) − L(elo0) ) · ( 2s − L(elo0) − L(elo1) ) / ( 2·σ²/N )`, onde `σ² = m2 − s²`. (LLR=0 se W, D ou L = 0.)
  Equivalente: `LLR = N·(s1 − s0)·(2s − s0 − s1) / (2σ²)`.
- **Exemplo numérico:** H0 elo0=0, H1 elo1=5; W=400, D=300, L=300. `L(0)=0,5`; `L(5)=0,50719`; `s=0,55`; `σ²=0,1725`; `var_s=0,1725/1000=1,725e-4`.
  `LLR = (0,50719−0,5)·(1,10 − 0,5 − 0,50719)/(2·1,725e-4) = 0,00719·0,09281/3,45e-4 ≈ 1,935`.
  Como −2,944 < 1,935 < 2,944 → **continuar jogando**. Se continuar com o mesmo perfil de resultados, LLR cresce ∝ N e cruza 2,944 em ~N≈1.520 (aceita H1).
- Modelos: `logistic` (acima), `normalized` (nElo, independe da taxa de empates, padrão do fastchess) e `bayesian` (BayesElo). A versão pentanomial usa a mesma forma com `σ²` do par. Se `elo1 − elo0` for pequeno, os testes levam dezenas de milhares de jogos; bounds usuais: [0, 2] (nElo, STC) para patches, [−1, 3] para "não regrediu/simplificação" (convenção do Fishtest).
- Regra: **não** pare "olhando" o IC a cada passo; o SPRT é o procedimento que permite checagem contínua com α/β controlados.

---

## 5. Calibração absoluta e suites de posições

### 5.1 Engines de referência
- **Stockfish com `UCI_LimitStrength=true` e `UCI_Elo=<1320–3190>`**: https://stockfishchess.org · https://official-stockfish.github.io/docs/stockfish-wiki/UCI-&-Commands.html (**[não verificado agora]**). O Elo é calibrado contra o CCRL 40/4 em condições específicas (TC ~ 120s+1s) e **só vale nesse TC** — use o mesmo controle de tempo para a calibração e interprete com cautela. Para skill levels baixos (<1320), usar `Skill Level 0–20`.
- **Engines de nível conhecido:** escolha 5–8 adversários espaçados ~100–150 Elo em torno do suposto nível da sua engine, da lista CCRL: https://computerchess.org.uk/ccrl/4040/ (40/15 4CPU) e https://computerchess.org.uk/ccrl/404/ (40/4); CEGT: http://www.cegt.net/ ; SPCC: https://www.sp-cc.de/ . Para engines fracas (<2000), há as listas do "CCRL Blitz" e engines didáticas (Sunfish ~1900-2000 em Python, TSCP ~1700-1800, Stockfish limitado, Fruit/Crafty antigos). Pegue o rating de cada adversário (pontos de âncora) e rode gauntlet; calcule o Elo via maximum likelihood (BayesElo / Ordo: https://github.com/michiguel/Ordo ; `bayeselo` do Rémi Coulom).
- Cuidado: ratings CCRL são relativos à lista e ao hardware; diferenças de TC/hardware/book deslocam a escala. Reporte "Elo CCRL-like em TC X" e sempre com IC.

### 5.2 Suites de posições (qualitativa/diagnóstico, **não** medem Elo diretamente)
- **WAC (Win At Chess, 300 posições táticas)**: https://www.chessprogramming.org/Win_at_Chess — sanity check tático; engines modernas resolvem >290/300 a 1s; uma engine em desenvolvimento deve subir ao longo do tempo.
- **STS (Strategic Test Suite, 1.500 posições em 15 temas: bom para posicional; resultado STS-score ≈ rating** com fórmula empírica**)**: https://www.chessprogramming.org/Strategic_Test_Suite · https://sites.google.com/site/strategictestsuite/ (**[não verificado agora]**). Cada posição tem pontuação por lance (0–10). Útil para detectar regressões posicionais.
- **Bratko-Kopec (24 posições)**: https://www.chessprogramming.org/Bratko-Kopec_Test — nota de rating estimada por Kopec (tabela: ex. 24/24 acertos...). Obsoleto para engines fortes mas clássico para engines didáticas.
- Outras: ECM, Kaufman, LCT II, Eigenmann Rapid (https://www.chessprogramming.org/Test-Positions). Formato EPD: `bm`/`am`/`id`; rodar via script UCI com `go movetime 1000` e comparar `bestmove` com `bm`. Limitação: acertar suite ≠ ganhar partidas; sempre confirme com matches (item 3).

### 5.3 Acurácia vs Stockfish / ACPL
- **Centipawn loss (CPL)** de um lance = `eval_SF(melhor lance) − eval_SF(lance jogado)` (ponto de vista de quem jogou, SF a profundidade/tempo fixos, ex. depth 18–20 ou 100k nós, MultiPV≥1; truncar mate/avaliações extremas em ±1000 cp). **ACPL** = média do CPL sobre os lances da partida. Lichess usa uma fórmula de "precisão" derivada de win% (accuracy% = 103,1668·exp(−0,04354·ΔWin%) − 3,1669) com `Win% = 50 + 50·(2/(1+exp(−0,00368208·cp)) − 1)`: https://lichess.org/page/accuracy (**[não verificado agora]**); https://github.com/lichess-org/lila/blob/master/modules/analyse/src/main/AccuracyPercent.scala.
- **Métricas complementares:** taxa de concordância top-1/top-3 com Stockfish; distribuição de erros (imprecisão/erro/blunder: loss >50/100/300 cp ou ΔWin% > 10/20/30 em escala Lichess); correlação entre ACPL e Elo (ACPL ~ 100 → ~1200; ~30 → ~2000; ~10 → ~2600 aproximado, depende do método).
- Implementação: `python-chess` + `chess.engine.SimpleEngine.popen_uci('stockfish.exe')`, `engine.analyse(board, chess.engine.Limit(depth=18), multipv=...)` para cada posição da partida (https://python-chess.readthedocs.io/en/latest/engine.html).

---

## 6. Integração no Lichess (lichess-bot)

Projeto: https://github.com/lichess-bot-devs/lichess-bot (ponte Python entre a API de Bots do Lichess e uma engine UCI/XBoard; Python ≥ 3.10; verificado) · Wiki: https://github.com/lichess-bot-devs/lichess-bot/wiki · API: https://lichess.org/api#tag/Bot

Passo a passo (README/wiki; detalhes de token/BOT vêm de conhecimento — confirmar na wiki):
1. **Criar conta nova no Lichess que nunca jogou partida** (condição para upgrade; não funciona em contas com partidas jogadas) — **não use sua conta pessoal**. A conversão é **irreversível**.
2. **Token OAuth** (https://lichess.org/account/oauth/token/create): scope `bot:play` (+ `challenge:read/write` para desafios). Guarde o token (nunca commitar).
3. **Upgrade para BOT:** `curl -d "" https://lichess.org/api/bot/account/upgrade -H "Authorization: Bearer <TOKEN>"` (retorna `{"ok":true}`).
4. **Instalar (Windows, verificado):** Python 3.10+ com PATH; `py -m pip install --upgrade pip`; baixar repo; `py -m venv venv`; `venv\Scripts\activate`; `pip install -r requirements.txt` (se PowerShell bloquear: `Set-ExecutionPolicy RemoteSigned` e depois reverter); `copy config.yml.default config.yml`.
5. **Configurar `config.yml`:**
```yaml
token: "SEU_TOKEN"
engine:
  dir: "C:/engines/"        # pasta do executável
  name: "minha_engine.exe"  # no Windows; ou script (python main.py via .bat)
  protocol: "uci"
  uci_options:
    Threads: 1
    Hash: 128
  ponder: false
  polyglot:                  # livro opcional
    enabled: false
challenge:
  concurrency: 1
  variants: [standard]
  time_controls: [bullet, blitz, rapid]
  modes: [casual, rated]
  accept_bot: true
matchmaking:                 # opcional: o bot desafia outros bots
  allow_matchmaking: false
```
6. **Rodar:** `python lichess-bot.py -v` (pode usar `--config`). Se a engine for um script Python, crie um `.bat` que chama `python engine.py` e aponte o `name` para ele. Opções de interesse: `move_overhead` (latência de rede), `online_moves` (livros/EGTB online), `draw_or_resign`, `greeting`, filtros de desafio (rating mín./máx., aceitar só bots).
7. **Regras Lichess para bots:** só contas BOT jogam via API; sem ajuda externa humana; respeitar rate-limit (HTTP 429 → esperar ~1 min); o rating inicia provisório. Ver ToS (https://lichess.org/terms-of-service).
8. Hospedagem: PC local, VPS (Linux é mais estável) ou Docker (o repo traz Dockerfile). Se a engine for lenta (Python), prefira controles bullet/blitz/rapid com incremento e `move_overhead` ≥ 500 ms.

Valor para validação: partidas reais contra bots/humanos geram rating Lichess (Glicko-2) – útil como segunda âncora, mas **com escala diferente da CCRL** (a diferença pode ser de centenas de pontos; não converta diretamente). Lista de bots por rating: https://lichess.org/player/bots.

---

## 7. UI em Python

### 7.1 Opções
| Opção | Prós | Contras |
|---|---|---|
| **PySide6 (Qt for Python, LGPL) / PyQt6 (GPL/comercial)** | Desktop nativo, `QSvgWidget` renderiza SVG do python-chess, `QThread`/`QProcess` para engine, gráficos com `pyqtgraph`/Qt Charts, instalador (PyInstaller/Briefcase) simples no Windows, UI profissional | Curva maior; build do .exe pesa (~50–100 MB) |
| **pygame** | Controle total de desenho (heatmap, animações), simples para tabuleiro | Sem widgets (listas, gráficos, painéis exigem tudo manual), acessibilidade ruim |
| **Tkinter** | Já vem com Python, zero dependência | Visual datado; SVG não nativo (precisa `cairosvg`/PIL → problemático no Windows); gráficos via matplotlib embutido |
| **Web: chessboard.js/chessground + React/Vue + FastAPI/WebSocket** | Mesma base do Lichess (chessground é a lib do Lichess: https://github.com/lichess-org/chessground), UI moderna, fácil de compartilhar/hospedar, gráficos ricos (Chart.js/ECharts/Recharts) | Duas stacks (Python + JS), build do front, empacotamento |
| **Streamlit / NiceGUI / Gradio** | Prototipação muito rápida; Streamlit reexecuta o script em cada interação (ruim para tabuleiro interativo e engine em streaming); NiceGUI (FastAPI + Vue + WebSocket) é melhor para tempo real | Interatividade de arrastar-peças limitada; Streamlit não é apropriado para jogo ao vivo |
| **Dash/Plotly** | Ótimo para os gráficos de análise | Tabuleiro interativo exige componente (ex.: `dash-chessboard`) |

### 7.2 Renderização
- **`python-chess`** (https://python-chess.readthedocs.io/): `chess.svg.board(board, lastmove=..., arrows=[chess.svg.Arrow(...)], fill={sq:"#ff000088"}, check=..., coordinates=True, size=...)` gera SVG (setas para melhores lances, preenchimento de casas para heatmap). Também `chess.pgn`, `chess.engine` (assíncrono, `analysis()` streaming com `multipv`), `chess.polyglot`, `chess.syzygy`.
- Peças alternativas: cburnett (padrão), conjuntos Lichess (https://github.com/lichess-org/lila/tree/master/public/piece), `chessground` no browser.
- Em Qt: `QSvgRenderer`/`QSvgWidget` + re-render a cada lance (rápido o suficiente); para drag & drop usar `QGraphicsScene` com `QGraphicsSvgItem` por peça e tabuleiro desenhado em Python; ou `QWebEngineView` com chessground.

### 7.3 O que mostrar (e como obter)
1. **Barra de avaliação:** converter `score` UCI em win% (`Win% = 50 + 50·(2/(1+e^(−0,00368208·cp)) − 1)`, fórmula Lichess) para a altura; mate → barra cheia com "M3"; normalizar para ponto de vista das brancas.
2. **Top-N lances (MultiPV):** `setoption name MultiPV value N`; parse das linhas `info ... multipv k score cp X pv ...` guardando a última por `k`; exibir lance em SAN (`board.san(move)`), score (+0,31 / M5) e PV convertida em SAN (limitar ~8 plies); desenhar setas coloridas pelo score. Com `python-chess`: `engine.analysis(board, limit, multipv=N)` e iterar `info`.
3. **Linha principal (PV) clicável** que reproduz no tabuleiro (cópia de `board` + push).
4. **Heatmap de ataque/controle de casas:** para cada casa `sq`: `len(board.attackers(chess.WHITE, sq)) − len(board.attackers(chess.BLACK, sq))` → escala divergente (azul/vermelho) via `fill` do `chess.svg.board` ou camada de alpha no Qt. Variações: mobilidade por peça, casas fracas/seguras, atacantes ponderados por valor da peça (SEE simplificado), pinos (`board.pin`), "king zone". É uma ferramenta explicativa e barata (não depende do motor).
5. **Gráfico de avaliação por lance:** série `eval(ply)` (cp ou win%) da partida, linha zero, marcadores de erros (ΔWin% grandes), clique volta para o lance; Qt (`pyqtgraph`), web (ECharts/Chart.js), ou `matplotlib` (embutido em Qt via `FigureCanvasQTAgg`). Lichess usa o mesmo conceito ("advantage chart").
6. Extras úteis: nós/s, profundidade, `hashfull`, tempo de cada lado, lista de lances com cores de erro (ACPL por lado), botão "engine vs humano", importar/exportar PGN/FEN, escolher controle de tempo/Elo (`UCI_Elo`) e abertura.

### 7.4 Recomendação (dev Python no Windows)
**Stack recomendada: PySide6 (Qt 6) + python-chess + `QThread`/`asyncio` para a engine + `pyqtgraph` (gráfico de avaliação) + `chess.svg` (tabuleiro, setas e heatmap)**, empacotado com **PyInstaller**.
Motivos: (a) um único runtime Python, sem build de front; (b) licença LGPL do PySide6 (PyQt6 é GPL/comercial); (c) `QSvgWidget` consome diretamente o SVG do python-chess; (d) a UCI roda como subprocesso (`QProcess` ou `chess.engine`) em thread própria, sem travar a UI e com MultiPV em streaming; (e) distribuição para Windows como .exe único e boa DPI/performance; (f) fácil separar `core/` (engine, UCI) de `ui/`.
**Arquitetura:** `engine/` (UCI, independente) · `analysis/` (CPL, ACPL, heatmap, win%) · `ui/` (tabuleiro, painel MultiPV, gráfico) · `tools/` (scripts de perft, matches fastchess e SPRT). Isso permite, no futuro, trocar para web sem reescrever a lógica.
**Alternativa se quiser acesso por navegador/Lichess-like:** **FastAPI + WebSocket + chessground (ou chessboard.js) + ECharts**, com o backend rodando a engine; melhor aparência e compartilhamento, mas dobra a stack.
**Evitar** para o produto final: Tkinter (visual e SVG ruins), Streamlit (modelo de rerun inadequado para jogo/análise em streaming) — úteis apenas para dashboards de resultados de testes (ex.: Elo/IC/SPRT de matches) e protótipos. pygame só se o objetivo for visual/lúdico (heatmap animado).

---

## 8. Roteiro de validação sugerido
1. UCI mínimo + `fastchess --compliance` → 2. Perft (6 posições) = valores canônicos → 3. Suites WAC/STS como regressão rápida → 4. Matches STC contra versão anterior (book UHO, pares, SPRT [0,5] ou nElo [0,2]) a cada mudança → 5. Gauntlet vs 5–8 engines CCRL-calibradas, TC fixo, 1.000+ jogos/par, calcular Elo com IC (Ordo/BayesElo) → 6. Opcional: Stockfish `UCI_Elo` como régua e Lichess BOT para validação externa → 7. Análise ACPL vs Stockfish nas partidas para encontrar fraquezas.

## Fontes principais (URLs)
- UCI spec: https://backscattering.de/chess/uci/ · https://www.chessprogramming.org/UCI
- Perft: https://www.chessprogramming.org/Perft_Results (verificado) · https://www.chessprogramming.org/Perft
- Estatística: https://www.chessprogramming.org/Match_Statistics (verificado) · https://www.chessprogramming.org/Sequential_Probability_Ratio_Test
- fastchess: https://github.com/Disservin/fastchess · https://github.com/Disservin/fastchess/blob/master/man.md (verificados) · cutechess: https://github.com/cutechess/cutechess · OpenBench: https://github.com/AndyGrant/OpenBench · Fishtest: https://github.com/official-stockfish/fishtest · Books: https://github.com/official-stockfish/books
- CCRL: https://computerchess.org.uk/ccrl/ · CEGT: http://www.cegt.net/ · SPCC: https://www.sp-cc.de/ · Ordo: https://github.com/michiguel/Ordo
- Suites: https://www.chessprogramming.org/Win_at_Chess · https://www.chessprogramming.org/Strategic_Test_Suite · https://www.chessprogramming.org/Bratko-Kopec_Test · https://www.chessprogramming.org/Test-Positions
- lichess-bot: https://github.com/lichess-bot-devs/lichess-bot · https://github.com/lichess-bot-devs/lichess-bot/wiki (Windows install verificado) · API Bot: https://lichess.org/api#tag/Bot · Accuracy: https://lichess.org/page/accuracy
- UI: https://python-chess.readthedocs.io/ · https://github.com/lichess-org/chessground · https://doc.qt.io/qtforpython-6/
