# Esquema de eventos (`runs/<id>/events.jsonl`)

Contrato entre quem **produz** dados (engine, autojogo, treino, SPRT) e quem **mostra** (o Observatório, D14, ainda não implementado). Status: **rascunho**, vira definitivo junto com a D14.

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
`game`, `ply` (1 = primeiro lance das brancas), `uci` (ex.: `e2e4`), `fen_after`, `cp` (do ponto de vista de quem jogou), `depth`, `nodes`, `time_ms`, `pv` (lista de lances UCI, opcional), `class` (opcional: `best`, `excellent`, `good`, `inaccuracy`, `mistake`, `blunder`), `multipv` (opcional: lista de `{uci, cp}`).

### `game_end`
`game`, `result` (`"1-0"`, `"0-1"`, `"1/2-1/2"`), `reason` (`"mate"`, `"stalemate"`, `"repetition"`, `"fifty"`, `"material"`, `"adjudication"`, `"timeout"`, `"illegal"`), `plies`.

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
Amostra periódica. `nps` (nós/s), `positions` (no arquivo de posições, D11), `games` (total), `wins`, `draws`, `losses`.

## Exemplo

```jsonl
{"v":1,"type":"run_start","run":"2026-12-02-a","seq":0,"ts":"2026-12-02T20:00:00Z","commit":"daa4f85","data_hash":null,"config":{},"seed":1,"engine":"xadrez 0.0.1","purpose":"selfplay"}
{"v":1,"type":"game_start","run":"2026-12-02-a","seq":1,"ts":"2026-12-02T20:00:01Z","game":"g1","white":"v1","black":"v1","start_fen":"rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1","tc":{"nodes":100000}}
{"v":1,"type":"move","run":"2026-12-02-a","seq":2,"ts":"2026-12-02T20:00:02Z","game":"g1","ply":1,"uci":"e2e4","cp":25,"depth":9,"nodes":100000,"time_ms":41}
```
