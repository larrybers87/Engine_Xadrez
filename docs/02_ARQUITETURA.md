# Arquitetura

## Visão em camadas

```
                         ┌─────────────────────────────────────────┐
                         │               UI  (PySide6)             │
                         │ tabuleiro · MultiPV · barra de avaliação│
                         │ gráfico por lance · relatório de fraquezas│
                         └───────────────▲─────────────────────────┘
                                         │ consome
          ┌──────────────────────────────┴─────────────────────────────┐
          │                 ANÁLISE  (analysis/, diagnose/)            │
          │ win% · classificador de lances · heatmap · decomposição    │
          │ diagnóstico por categoria de posição                       │
          └───────▲─────────────────────────────────────────▲──────────┘
                  │ usa avaliações                          │ gera relatórios
 ┌────────────────┴───────────────┐            ┌────────────┴──────────────┐
 │        ENGINE  (core/ search/  │  fala UCI  │   VALIDAÇÃO  (validation/)│
 │        eval/ uci/)             │◄──────────►│ perft · suítes · SPRT     │
 │ tabuleiro · lances · busca ·   │            │ gauntlet · Elo com IC     │
 │ avaliação (PST → NNUE)         │            └────────────▲──────────────┘
 └────────────────▲───────────────┘                         │ promove/rejeita
                  │ carrega pesos                           │
 ┌────────────────┴────────────────────────────────────────┴──────────────┐
 │                   APRENDIZADO  (data/ nn/)                             │
 │ dados (Lichess evals, autojogo) → treino PyTorch → exporta → candidato │
 └────────────────────────────────────────────────────────────────────────┘
```

Regra de dependência: **cada camada só conhece as de baixo.** A engine não sabe que existe UI nem treino. A UI conversa com a engine por UCI, como qualquer programa de xadrez. Isso permite trocar a engine por Stockfish para comparar, ou rodar a nossa no Lichess sem mudar nada.

## Mapeamento da ideia original

| O que foi pedido | Onde vive | Como funciona |
|---|---|---|
| "IA que se adapta ao tabuleiro" | `eval/`, `nn/` | Rede neural que lê as peças e as casas da posição e devolve uma nota |
| "Lances bons e ruins" | `analysis/classify.py` | Compara a nota do melhor lance com a do jogado, em pontos esperados |
| "Pontos fortes e fracos" | `diagnose/` | Agrupa posições por tema e fase; mede a perda média por grupo; ranqueia por frequência × perda |
| "Vamos treinando" | `data/`, `nn/`, `validation/` | Ciclo que usa as fraquezas para escolher dados de treino e só aceita o modelo se passar o SPRT |
| "Tela do tabuleiro" | `ui/` | Tabuleiro com setas e mapa de calor |
| "Tela com lances fortes" | `ui/` + MultiPV | Painel com as N melhores linhas e nota de cada uma |
| "Validar o quão forte" | `validation/` | Perft, suítes táticas, partidas contra referências, Elo com intervalo |

## Módulos

> **Nota (D1):** `core/`, `search/`, `eval/` e `uci/` vivem em **Rust**, no crate `engine/`. As pastas Python de mesmo nome são só marcadores. O Python fala com a engine por UCI e por arquivos.

### `core/` — tabuleiro e lances (Rust: `engine/src/{types,attacks,zobrist,board,movegen,perft}.rs`)
Representa a posição (bitboards por cor e tipo, mais um mailbox de 64 casas), gera lances pseudo-legais, filtra os ilegais com fazer/desfazer, calcula o hash de Zobrist incremental. Validada por perft contra os valores canônicos. O `python-chess` fica como **oráculo de testes**, nunca como dependência da engine.

Interface mínima (contrato que o resto do código usa):

```python
class Position:
    def legal_moves(self) -> list[Move]: ...
    def push(self, move: Move) -> None: ...
    def pop(self) -> None: ...
    def is_check(self) -> bool: ...
    def zobrist(self) -> int: ...
    @classmethod
    def from_fen(cls, fen: str) -> "Position": ...
    def fen(self) -> str: ...
```

### `search/` — busca
Negamax com alpha-beta, aprofundamento iterativo, busca de quiescência, tabela de transposição (`engine/src/tt.rs`, promovida na Fase 4) e ordenação MVV-LVA com o lance da TT. Depois PVS, null-move, LMR, aspiration. Cada técnica entra **uma de cada vez**, confirmada por SPRT, porque o ganho de cada uma depende das demais.

### `eval/` — avaliação
Duas implementações atrás da mesma interface `evaluate(position) -> cp`:
1. `ClassicEval`: material + tabelas de peça-casa + interpolação meio-jogo/final.
2. `NNUEEval`: a rede treinada, com acumulador incremental.

### `uci/` — protocolo
Loop de leitura do stdin, execução da busca em thread separada para que `stop` funcione, saída de `info ... score ... pv ...` (o campo `multipv` ainda **não** existe: MultiPV é pendência da Fase 5). Opções: `Hash`, `Threads` (fixo em 1), `Move Overhead`. Verificado com `fastchess --compliance`.

### `analysis/` — o que explica (já existe parcialmente)
- `winprob.py`: cp → Win%, precisão, Elo.
- `classify.py`: best / excellent / good / inaccuracy / mistake / blunder.
- futuro: `heatmap.py` (atacantes por casa), `decompose.py` (termos da avaliação), `terms.py` (explicações em texto).

### `diagnose/` — pontos fortes e fracos
1. Pega um conjunto de posições (de partidas da engine e de puzzles do Lichess).
2. Rotula cada uma com **categorias**: fase (abertura/meio/final), tema tático (garfo, cravada, mate...), tipo de final, estrutura de peões, segurança do rei.
3. Usa um oráculo forte (Stockfish a nós fixos, mais Syzygy nos finais) para dar o lance e a nota de referência.
4. Calcula por categoria: perda média de pontos esperados, taxa de blunder, acerto do melhor lance, com intervalo de confiança por bootstrap.
5. **Ranqueia as fraquezas por impacto = frequência × perda média.** Esse ranking é o relatório mostrado na UI e a entrada do ciclo de treino.

### `store/` — arquivo de posições (D11)
Guarda toda posição encontrada (partidas, autojogo, UI, Lichess) com origem, resultado, avaliação do oráculo e categoria. É a memória de longo prazo que o ciclo adaptativo consulta.

### `data/` — dados
Leitura em streaming da base do Lichess (`.pgn.zst`, `lichess_db_eval.jsonl.zst`, puzzles), filtros (sem xeque, sem posição tática, ply mínimo), geração de autojogo, gravação em formato compacto, embaralhamento global.

### `nn/` — treino
Modelo PyTorch `(768 → H) × 2 → 1`, perda com λ, treino, exportação quantizada para o formato que a engine lê. Opcional: usar o `bullet` (treinador em Rust usado pela maioria das engines novas) em vez do treino próprio, se a velocidade do PyTorch for gargalo.

### `validation/` — provar
Perft, suítes (WAC, STS) como teste de regressão, wrapper de fastchess/cutechess, cálculo de Elo e SPRT (`stats.py`, pronto), gauntlet contra referências.

### `ui/` — interface
PySide6 + `chess.svg` para o tabuleiro + `pyqtgraph` para o gráfico. Fala UCI com a engine por `chess.engine`, em thread separada.

## O ciclo de aprendizado adaptativo

```
        ┌───────────────────────────────────────────────────────────┐
        │                                                           ▼
  [campeão atual] ──joga──► [partidas] ──►[diagnóstico: onde erra?]──►[seleção de dados]
        ▲                                                           │  (mais exemplos das
        │                                                           │   categorias fracas
        │                                                           │   + amostra geral
   promove só se                                                    │   para não esquecer)
   H1 aceita                                                        ▼
        │                                                    [treino do candidato]
        │                                                           │
        └────────── [SPRT: candidato vs campeão] ◄── exporta ───────┘
```

Três travas contra regressão:

1. **Mistura de dados.** Treinar só nas fraquezas faz a rede esquecer o resto (esquecimento catastrófico). Cada lote mistura exemplos difíceis com uma amostra geral.
2. **Portão estatístico.** O candidato só vira campeão se passar o SPRT. Caso contrário, é descartado, sem exceção.
3. **Rastreabilidade.** Cada modelo guarda hash do código, dos dados e da configuração, para poder voltar atrás.

"Adaptação" aqui significa **ciclos discretos e verificados**. Não é aprendizado online durante a partida: esse é frágil, difícil de validar e fica fora do escopo.

## Estrutura de pastas

```
Engine_Xadrez/
├── README.md  ROADMAP.md  CLAUDE.md
├── Cargo.toml  pyproject.toml  environment.yml
├── engine/                  núcleo em Rust (crate xadrez)
│   ├── src/                 types, attacks, zobrist, board, movegen, perft, eval, search, tt,
│   │                        game, play, san, selfplay, uci, main
│   └── tests/               perft e regras especiais
├── docs/                    documentação (esta pasta)
│   └── pesquisa/            relatórios brutos com fontes
├── src/engine_xadrez/
│   ├── core/                tabuleiro, lances, zobrist
│   ├── search/              alpha-beta e técnicas
│   ├── eval/                clássica e NNUE
│   ├── uci/                 protocolo
│   ├── analysis/            win%, classificador, heatmap      (parcial)
│   ├── diagnose/            fortes e fracos por categoria
│   ├── data/                Lichess, autojogo, formatos
│   ├── nn/                  treino e exportação
│   ├── validation/          estatística, matches, experimentos (SPRT)
│   └── ui/                  Observatório (painel web); PySide6 ainda não
├── tests/                   pytest (perft, matemática, ...)
├── tools/                   scripts: baixar dados, rodar SPRT
└── models/                  campeão e histórico (via DVC ou releases)
```

## Riscos de arquitetura

| Risco | Efeito | Mitigação |
|---|---|---|
| Engine em Python lenta demais para a rede ser útil | A rede custa mais tempo do que ganha em precisão | Decisão D1: núcleo em Rust desde o início; treino e análise em Python |
| Bug sutil no gerador de lances | Todas as medidas ficam inválidas | Perft nas 6 posições canônicas a cada commit |
| Vazamento entre treino e teste | Elo inflado | Separar por partida e por jogador; avaliar sempre em partidas novas |
| Explicações que parecem boas e não são fiéis | Conclusões erradas sobre a rede | Validar toda explicação por perturbação (remover a peça e medir a mudança) |
| Dependência de licenças copyleft | Obrigação de abrir o código | Decidir licença antes de copiar qualquer código ou rede de terceiros |
