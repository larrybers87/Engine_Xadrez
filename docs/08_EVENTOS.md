# Esquema de eventos (`runs/<id>/events.jsonl`)

Contrato entre quem **produz** dados (engine, autojogo, treino, SPRT) e quem **mostra** (o Observatório, D14, implementado em `src/engine_xadrez/ui/observatorio.py`). Status: **v1**, em uso pelo `xadrez selfplay` e por `tools/match.py` (D14 adotada). Compatível para a frente: campos novos só se acrescentam.

## Regras

1. Um arquivo por corrida: `runs/<id>/events.jsonl`. `runs/` está no `.gitignore`.
2. **Uma linha = um objeto JSON**, em UTF-8, terminada em `\n`. Só se acrescenta no fim; nunca se reescreve linha antiga. Quem lê ignora linha incompleta no final (escrita em andamento).
3. Todo evento tem os campos comuns abaixo. Campos desconhecidos são ignorados por quem lê, então o esquema pode crescer sem quebrar leitores antigos. Mudança incompatível aumenta `v`.
4. Avaliações (`cp`) em centipawns do ponto de vista de quem joga (regra do projeto). Onde o ponto de vista for das brancas, o campo se chama `cp_white`.
5. Toda corrida começa com `run_start`, que registra o necessário para reproduzir (regra 7 do CLAUDE.md).

## Campos comuns

| Campo | Tipo | Descrição |
|---|---|---|
| `v` | int | Versão do esquema (hoje `1`) |
| `type` | string | Tipo do evento (tabela abaixo) |
| `run` | string | Identificador da corrida (igual ao nome da pasta) |
| `seq` | int | Contador crescente a partir de 0, para detectar linha perdida |
| `ts` | string | Instante em UTC, ISO 8601 (`2026-12-02T20:15:03Z`) |

## Tipos

### `run_start`
`commit` (hash do git), `data_hash` (ou `null`), `config` (objeto livre), `seed` (int), `engine` (nome e versão), `purpose` (`"selfplay"`, `"train"`, `"sprt"`, `"gauntlet"`).

### `game_start`
`game` (id da partida), `white`, `black` (nomes/versões), `start_fen`, `tc` (objeto: `nodes` ou `movetime_ms` ou `base_ms`+`inc_ms`), `opening` (opcional).

### `move`
`game`, `ply` (1 = primeiro lance das brancas), `uci` (ex.: `e2e4`), `san` (ex.: `Nf3`, `exd5`, `O-O`, `Qh5+`; campo acrescentado depois da v1 inicial, leitores devem tolerar a ausência em corridas antigas), `fen_after`, `source` (`"engine"` ou `"random"`: lances sorteados da abertura não têm busca), `time_ms`. Só quando `source` é `engine`: `cp` (do ponto de vista de quem jogou; ausente se o valor é mate), `mate` (opcional: lances até o mate, positivo se quem joga dá o mate, negativo se sofre), `depth`, `nodes`, `pv` (lista de lances UCI). Opcionais: `class` (`best`, `excellent`, `good`, `inaccuracy`, `mistake`, `blunder`), `multipv` (lista de `{uci, cp}`).

### `game_end`
`game`, `result` (`"1-0"`, `"0-1"`, `"1/2-1/2"`), `reason` (`"mate"`, `"stalemate"`, `"repetition"`, `"fifty"`, `"material"`, `"max_plies"`, `"adjudication"`, `"timeout"`, `"illegal"`), `plies`.

### `train_metric`
`epoch` (int), `step` (int, opcional), `split` (`"train"` ou `"val"`), `loss` (float), `lr` (opcional), `samples` (int, opcional).

### `category_error`
Erro da rede por categoria (dado da H1). `cycle` (int), `category` (ex.: `"final:torre"`, `"tatica:garfo"`, `"fase:abertura"`), `n` (amostras), `mean_loss`, `ci_low`, `ci_high` (IC por bootstrap).

### `sprt_update`
`test` (id), `candidate`, `champion`, `games` (int), `wins`, `draws`, `losses` (ou pentanômio em `penta`: lista de 5 contagens), `llr` (float), `lower`, `upper` (limites), `elo0`, `elo1`, `alpha`, `beta`.

### `sprt_result`
`test`, `decision` (`"H1"`, `"H0"` ou `"inconclusive"`), `games`, `elo` e `elo_ci` (`[baixo, alto]`) estimados, `llr`.

### `elo`
Elo medido de uma versão. `version`, `opponent` (ou `"pool"`), `elo`, `ci_low`, `ci_high`, `games`, `anchor` (de onde vem a escala, ex.: `"Stockfish UCI_Elo 1800"`). Lembrete: só vale o que o nosso gauntlet mediu.

### `counters`
Amostra periódica. `nps` (nós/s), `positions` (no arquivo de posições, D11; no autojogo, lances registrados até aqui), `games` (total), `wins`, `draws`, `losses`. No autojogo (engine contra ela mesma) os três são do ponto de vista das **brancas**. No `tools/match.py` são do ponto de vista da engine **A** (candidata), e o evento sai após **cada partida**; `nps` é a soma dos nós sobre a soma do tempo dos lances das duas engines.

## Exemplo

```jsonl
{"v":1,"type":"run_start","run":"2026-12-02-a","seq":0,"ts":"2026-12-02T20:00:00Z","commit":"daa4f85","data_hash":null,"config":{},"seed":1,"engine":"xadrez 0.0.1","purpose":"selfplay"}
{"v":1,"type":"game_start","run":"2026-12-02-a","seq":1,"ts":"2026-12-02T20:00:01Z","game":"g1","white":"v1","black":"v1","start_fen":"rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1","tc":{"nodes":100000}}
{"v":1,"type":"move","run":"2026-12-02-a","seq":2,"ts":"2026-12-02T20:00:02Z","game":"g1","ply":1,"uci":"e2e4","cp":25,"depth":9,"nodes":100000,"time_ms":41}
```

## Histórico de Elo (`docs/medicoes/historico_elo.jsonl`)

Alimenta o painel "Elo por versão" do Observatório. **Fica no git** (é registro de medição, não dado volumoso). Uma linha JSON por medição, só se acrescenta.

| Campo | Tipo | Descrição |
|---|---|---|
| `v` | int | Versão do formato (hoje `1`) |
| `date` | string | Data da medição, `AAAA-MM-DD` |
| `commit` | string | Commit da engine medida (o binário foi compilado dele) |
| `version` | string | Rótulo legível da versão (o que ela tem) |
| `reference` | string | Adversário de referência, **fixo**, ex.: `"Stockfish 19 UCI_Elo 1800"` |
| `kind` | string | `"reference"`: a série do gráfico da evolução. `"ladder"`: outros degraus, só calibração |
| `tc` | string | Controle de tempo, ex.: `"10+0.1"`, ou `"nodes=20000"` |
| `opening_book` | string | Livro e profundidade usados |
| `elo_diff` | float | **Diferença** de Elo contra o adversário (não é o Elo da engine) |
| `ci_low`, `ci_high` | float | IC95 da diferença, pelo modelo pentanomial (`validation/stats.py`) |
| `games` | int | Número de jogos |
| `penta` | lista de 5 int | Contagens `[LL, LD, DD+WL, WD, WW]`, do ponto de vista da engine medida |
| `score` | float | Score médio por jogo (0 a 1) |
| `note` | string | Ressalvas (opcional) |

**Regras.** (1) A série `kind: "reference"` usa **sempre a mesma** `reference`; trocar de adversário abre outra série, porque réguas diferentes não se misturam. A referência é o degrau mais próximo de 50% de score (perto de 0% ou 100% o `elo_diff` é pouco informativo). (2) `elo_diff` contra o Stockfish limitado é relativo à régua `UCI_Elo`, calibrada em outro controle de tempo; não é Elo absoluto. (3) Só entra em `reference` uma versão **aceita** (SPRT aprovou); medições de calibração entram como `ladder`.
