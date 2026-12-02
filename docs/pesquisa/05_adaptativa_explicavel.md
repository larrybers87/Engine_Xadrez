# 05 — IA de xadrez adaptativa e explicável

Legenda: **[V]** = verificado em fonte aberta nesta pesquisa; **[M]** = conhecimento de memória, conferir antes de usar.

## 0. Ideia central e recomendação
"Adaptar-se ao tabuleiro e identificar pontos fortes/fracos" separa-se em quatro problemas independentes:
1. **Explicar** uma avaliação (por que a posição é boa/ruim).
2. **Classificar** lances (qualidade relativa a um oráculo).
3. **Diagnosticar a própria engine** (em quais categorias de posição ela erra).
4. **Adaptar** (ao oponente, ou aprendendo continuamente) sem regredir.

Recomendação pragmática: engine clássica (alpha-beta + NNUE ou avaliação com termos) + camada de análise offline. Aprendizado "contínuo" = ciclo discreto (coletar erros, retreinar, validar por SPRT, promover), nunca atualização online no pesado.

## 1. Explicabilidade em xadrez
### 1.1 AlphaZero (McGrath et al. 2022, PNAS)
- Método [V]: sondagem (probing) da rede para uma grande lista de conceitos humanos (material, ameaças, segurança do rei etc.), medindo **quando** (ao longo do treino) e **onde** (camada/bloco) cada conceito é decodificável; análise de aberturas ao longo do treino; análise qualitativa com Vladimir Kramnik.
- Achado [V]: conhecimento humano é adquirido durante o treino e conceitos humanos são localizáveis na rede.
- [M] Probes são regressões lineares das ativações para o valor do conceito; conceitos "simples" (material) emergem cedo, mais complexos depois; o valor de peças da AZ é recuperado por regressão.
- arXiv: https://arxiv.org/abs/2111.09259 — PNAS/PMC: https://pmc.ncbi.nlm.nih.gov/articles/PMC9704706 — ChessBase: https://en.chessbase.com/post/acquisition-of-chess-knowledge-in-alphazero
- Seguimento: Schut et al., "Bridging the human–AI knowledge gap: concept discovery and transfer in AlphaZero" (PNAS 2025). [V] extrai conceitos novos; 4 grandmasters melhoraram em posições-protótipo após aprender os conceitos. https://arxiv.org/abs/2310.16410 / https://pmc.ncbi.nlm.nih.gov/articles/PMC12002201
- Look-ahead em Leela [V]: ativações em casas ligadas a lances futuros têm efeito causal grande; probe simples prevê o melhor lance 2 plies à frente com 92% (só onde há linha única). https://arxiv.org/abs/2406.00877
- Alinhamento conceitual humano-IA: https://arxiv.org/html/2510.26025v1

### 1.2 Técnicas aplicáveis a um hobbista
| Técnica | Como aplicar | Observação |
|---|---|---|
| **Probing linear** | Treinar regressão/logística nas ativações de uma camada para prever conceitos computados por regras (par de bispos, peão passado, rei exposto, peça pendurada) | Barato; valida se a rede "sabe" o conceito. Use controle (probe em rede com pesos aleatórios) |
| **CAV / TCAV** (Kim et al. 2018) [M] | Vetor normal ao hiperplano que separa ativações com/sem conceito; derivada direcional do output dá sensibilidade | Em prática, quase igual a probe linear + gradiente |
| **Saliency / Integrated Gradients / SHAP** [M] | Atribuição sobre entradas (planos 8x8xC; casa x peça) → heatmap no tabuleiro | IG com baseline = tabuleiro vazio (ou posição neutra) é razoável; SHAP sobre *features nomeadas* (não casas) é mais legível. Atribuições são ruidosas: validar por perturbação (remover peça e ver Δeval) |
| **Ablação/perturbação contrafactual** | Remover/mover peça, medir Δeval | O mais confiável e simples; "esta peça vale +1.3 aqui" |
| **Avaliação decomposta** | Termos nomeados somados (material, estrutura de peões, segurança do rei, mobilidade, atividade, peças pendentes, controle de centro) | Stockfish clássico (até SF11) expunha `eval` por termo; chessprogramming.org "Evaluation" https://www.chessprogramming.org/Evaluation. Hoje: NNUE é caixa-preta |
| **Híbrido** | Cabeça auxiliar da rede que prevê os termos explicáveis (multi-task) + valor | Dá explicação "de graça" na inferência e regulariza o treino |
| **Resíduo explicável** | eval_NN − eval_termos_clássicos; narrar o resíduo como "compensação dinâmica/ não explicada" | Honesto sobre limite da explicação |

Interface: mostrar (a) barra de win%, (b) gráfico de Δ por termo antes/depois do lance, (c) heatmap de atribuição, (d) PV principal, (e) rótulo textual gerado de templates ("perdeu a qualidade", "enfraqueceu o rei").
Armadilha: explicações pós-hoc não são necessariamente fiéis; testar fidelidade por intervenção.

## 2. Classificação de lances
### 2.1 Conversão cp → win%
- **Lichess** [V] (https://lichess.org/page/accuracy):
  `Win% = 50 + 50 * (2 / (1 + exp(-0.00368208 * cp)) - 1)`
  `Accuracy% = 103.1668 * exp(-0.04354 * (Win%_antes - Win%_depois)) - 3.1669` (Lichess pode atualizá-las).
  Os limites de inaccuracy/mistake/blunder não estão nessa página; no código lila (modules/analyse) [M] usam queda de "winning chances" em escala [-1,1] de ~0.1 / 0.2 / 0.3 (equivale a ~5/10/15 pontos de win%). Conferir no repositório https://github.com/lichess-org/lila (a busca raw falhou nesta sessão).
- **Stockfish WDL model** [M]: win/draw/loss como logística em função de eval e *material/ply* (`UCI_ShowWDL`), calibrada em jogos reais; Leela também emite WDL. Melhor que fórmula fixa. https://github.com/official-stockfish/WDL_model
- **Chess.com** [V] (https://support.chess.com/en/articles/8572705): "expected points" (1 = vitória certa, 0,5 equilíbrio, 0 derrota), dependente do **rating** do jogador e da avaliação. Pontos esperados perdidos:
  | Classe | Expected points perdidos |
  |---|---|
  | Best | 0,00 |
  | Excellent | 0,00–0,02 |
  | Good | 0,02–0,05 |
  | Inaccuracy | 0,05–0,10 |
  | Mistake | 0,10–0,20 |
  | Blunder | 0,20–1,00 |
  Regras extras [V]: **Great** = lance crítico (vira derrota em equilíbrio, equilíbrio em vantagem, ou único lance bom); **Brilliant** = sacrifício de peça bom, não deixa posição ruim e não estava já totalmente ganho; **Miss** = deixar de aproveitar erro do oponente. Limiares numéricos de Great/Brilliant/Miss não são públicos.

### 2.2 Implementação sugerida
```
wp(cp)        = 1/(1+exp(-k*cp))   # k≈0.00368 (Lichess) ou ajustar aos seus dados
loss          = wp(best_cp_do_ponto_de_vista) - wp(cp_apos_lance_jogado)   # expected points lost
classe        = limiares sobre loss  (ajustar por rating do usuário)
great/brilliant = loss≈0 AND (lance único: gap p/ 2º melhor > X) OR (sacrifício: material_depois < material_antes − 2 AND wp ≥ 0.5)
```
- Use MultiPV≥2 para detectar "único lance" (gap entre 1º e 2º).
- Centipawn loss (ACPL) é menos estável que win%: 100 cp perdidos em +0 ≠ em +900. Por isso win%/expected points.
- Calibre k por rating ajustando logística a resultados reais (Lichess DB com evals) — o draw-rate muda a curva.
- Cuidado: profundidade/ruído do oráculo; use nós fixos e cache de avaliações.

## 3. Pontos fortes/fracos
### 3.1 Tipos de fraqueza detectáveis
- **Táticas perdidas** (garfo, cravada, espeto, ataque descoberto, peça pendurada, mate): usar tags do Lichess Puzzle (campo `Themes`) como taxonomia; medir taxa de acerto da engine por tema em tempo fixo/nós fixos.
- **Fim de jogo**: finais teóricos (KPK, KRK, torre vs peões), usar tablebases Syzygy como oráculo exato para ≤7 peças (https://syzygy-tables.info/). Erro = lance que muda o WDL.
- **Estrutura/posicional**: peões isolados/dobrados/atrasados, casas fracas, atividade de peças; medido por Δ de win% entre sua avaliação e a de um oráculo forte profundo (eval gap).
- **Rei/segurança**, **fase de abertura** (divergência da teoria do livro), **gestão de tempo**.
- **Estilo do oponente**: ataque vs posicional (ver §4).

### 3.2 Medir a própria engine por categoria
1. Gerar posições de teste de self-play/partidas contra pool; rotular cada posição com **categorias** (fase por material, tema tático, tipo de final, estrutura de peões, rei roque/não, desequilíbrio de material).
2. Oráculo: engine forte (Stockfish depth/nodes altos) + Syzygy. Métrica por categoria: expected points lost médio, taxa de blunder, acerto do melhor lance (top-1/top-3), erro de avaliação (MAE em win%).
3. Intervalos de confiança (bootstrap) por categoria; ranquear fraquezas por *impacto* = frequência × perda média.
4. Fechar o ciclo:
   - **Hard-example mining**: reamostrar posições com maior perda/erro de avaliação (prioritized replay).
   - **Currículo**: iniciar com finais/posições simples e subir; ou ponderar categorias fracas.
   - **Active learning**: priorizar posições onde modelos/ensembles discordam ou onde incerteza é alta, e só então gastar tempo de engine forte para rotular.
   - Rotinas do AlphaZero/Leela: sinais de treino vêm de self-play; Leela usa lance de busca como alvo [M].
5. Medir também a *força relativa por categoria* com testes SPRT em suítes temáticas (posições de partida forçadas por tema).

## 4. Adaptação ao oponente e aprendizado contínuo
### 4.1 Modelagem do oponente
- **Maia** (McIlroy-Young et al., KDD 2020): rede estilo AlphaZero treinada para prever o lance **humano** por faixa de rating; versões personalizadas por fine-tuning em jogos de um jogador, capazes até de *stylometry* (identificar o jogador). [V] https://arxiv.org/abs/2008.10086 — https://www.microsoft.com/en-us/research/project/project-maia/ — https://maiachess.com
  Uso: prever onde o oponente erra e escolher linhas que "têm armadilha" (lance um pouco pior objetivamente mas com alta probabilidade de erro do humano).
- **Contempt** [M]: parâmetro que desloca avaliação de empate (evita simplificar contra mais fraco). Stockfish moderno deprecou contempt em favor de `UCI_AnalyseMode`/WDL; Lc0 tem `Contempt` e WDL rescale.
- **Busca com modelo de oponente** (expectimax / "swindle" search) [M]: substituir minimizador por distribuição de lances do modelo; risco de exploração errada se o modelo estiver errado; mitigar com mistura (ε) e limite de perda objetiva.
- Dados mínimos: 50–200 partidas do oponente bastam para estimar perfil grosseiro (aberturas, taxa de blunder em tempo curto); fine-tuning completo exige mais.

### 4.2 Aprendizado contínuo e riscos
- **Catastrophic forgetting**: ajustar só nas fraquezas degrada o resto. Mitigação: replay buffer misto (dados antigos + hard examples), baixa LR, regularização (EWC [M]) ou checkpoints congelados; avaliar sempre em suíte *completa*.
- **Regressão de força / deriva**: gating obrigatório por **SPRT** (https://www.chessprogramming.org/Match_Statistics [V]):
  - H0: Elo = elo0, H1: Elo = elo1; alpha, beta = taxas de erro; limites `LA = log(beta/(1-alpha))`, `LB = log((1-beta)/alpha)`; LLR>LB aceita H1, LLR<LA aceita H0, senão joga mais.
  - Pares de partidas com cores invertidas e aberturas balanceadas violam independência: usar modelo **pentanomial** (Van den Bergh) — implementado em fastchess/cutechess + OpenBench/fishtest.
  - Configuração típica [M]: bounds [0, 2] (ganho) ou [-1.75, 0.25] (não-regressão), alpha=beta=0.05, TC curto (ex. 10+0.1), book de aberturas (UHO/8moves).
- **Overfitting ao oponente**: não deixar o modelo adaptado substituir o geral; manter "perfis" como módulos/pesos separados (LoRA/cabeça leve) ativados por contexto.
- **Fluxo contínuo seguro**: candidato → SPRT vs campeão → promove só se H1 → versiona (DVC/tag) → rollback trivial.
- Reprodutibilidade: seeds, nós fixos (não tempo) para determinismo.

## 5. Datasets públicos
| Dataset | Conteúdo | Tamanho / licença | URL |
|---|---|---|---|
| **Lichess games DB** | PGN mensal (`.pgn.zst`), parte com `[%eval]` embutido | CC0 [V]; tamanhos por mês de dezenas de GB descomprimidos, centenas de milhões de partidas no total (valores exatos na página; variantes: antichess 38,3M partidas/7,86 GB, atomic 29,8M/3,82 GB [V]) | https://database.lichess.org/ |
| **Lichess evaluations** | `lichess_db_eval.jsonl.zst`: FEN + lista de evals Stockfish (knodes, depth, PVs com cp/mate) | **418.731.891 posições** [V]; CC0 | https://database.lichess.org/#evals |
| **Lichess puzzles** | `lichess_db_puzzle.csv.zst`: PuzzleId, FEN, Moves (UCI), Rating, RatingDeviation, Popularity, NbPlays, **Themes**, GameUrl, OpeningTags | **6.217.718 puzzles** [V]; CC0 | https://database.lichess.org/#puzzles |
| **Lichess no Hugging Face** | Espelhos Parquet (standard-chess-games etc.) | Mesma licença CC0 [M] | https://huggingface.co/Lichess |
| **CCRL** | Partidas engine-vs-engine PGN (40/15, 40/2 blitz), listas de Elo | Uso livre p/ pesquisa; sem licença formal clara [M] | https://computerchess.org.uk/ccrl/ |
| **Syzygy tablebases** | WDL/DTZ até 7 peças | 3-6 peças ≈ 1 GB WDL; 7 peças ≈ 8–9 TB total [M] | https://syzygy-tables.info/ |
| **Leela training data** | Posições de self-play do Lc0 | Grande; [M] termos variam | https://storage.lczero.org/files/ |
| Books de abertura de teste | UHO, 8moves, Noob | Livre | repos de Stockfish/OpenBench |
Dicas: use `zstd -d --stream` e leitura streaming (python-chess); filtre por rating e `[%eval]` presente; evite vazamento separando por jogador/partida entre treino e validação; para Maia-like use partidas por faixa de rating (Lichess DB filtrado).

## 6. MLOps enxuto para hobbista
- **Tracking**: TensorBoard (local, zero conta) ou Weights & Biases (grátis para uso pessoal; gráficos comparativos, artefatos). MLflow é alternativa 100% local. Logar: loss por categoria, Elo estimado, LLR do SPRT, expected points lost por categoria.
- **Dados/modelos**: DVC (https://dvc.org) com remoto em disco/S3/Backblaze para versionar datasets e checkpoints ligados ao commit git; ou Git LFS para pesos pequenos.
- **Estrutura sugerida**:
```
engine/            # código da engine (C++/Rust/Python)
nn/                # treino (PyTorch), configs/*.yaml
analysis/          # classificador de lances, categorização de posições, relatórios
data/ (DVC)        # raw/ processed/ eval_cache/
experiments/       # um dir por run: config.yaml, métricas, seed, hash do git
tests/             # perft, suíte tática, regressão
ci/                # script SPRT (fastchess/cutechess-cli) candidato vs campeão
models/            # champion.nnue, history/
```
- **Pipeline**: `make data → train → export → sprt → promote`. Registrar cada candidato com hash de dados + config. Hidra/OmegaConf para configs.
- **Testes de regressão**: perft para movegen; suíte tática (WAC/ECM/puzzles Lichess por tema) a cada commit; SPRT apenas em candidatos.
- **Infra de teste**: OpenBench (https://github.com/AndyGrant/OpenBench) ou fishtest-like local; fastchess (https://github.com/Disservin/fastchess) para pentanomial + SPRT.
- Orçamento: um desktop com GPU de consumo basta para NNUE pequena; self-play pesado estilo Lc0 não.

## 7. Arquitetura-resumo (proposta)
1. Engine base + NNUE/avaliação com **cabeça auxiliar de termos explicáveis**.
2. Módulo `MoveClassifier` (win%, expected points, great/brilliant por regras).
3. Módulo `Diagnoser`: categoriza posições (tema, fase, estrutura), mede erro por categoria, gera ranking de fraquezas.
4. Módulo `Trainer`: replay misto + hard examples; saída = candidato.
5. Módulo `Gate`: SPRT pentanomial; promove/rollback.
6. Módulo `OpponentModel` opcional (Maia-like fine-tuned) para escolha de linhas.
7. UI: barra win%, classificação por lance, heatmap, decomposição por termo, relatório de pontos fortes/fracos.

## 8. Lacunas / a verificar
- Limiares exatos de inaccuracy/mistake/blunder do Lichess (ler `lila`).
- Limiares de Great/Brilliant do Chess.com (não públicos).
- Tamanho total atual do Lichess standard DB e fração com eval (consultar a página; só trecho carregado).
- Detalhes de probes/CAV do artigo da AZ (só abstract lido; ler PDF).
- Itens marcados [M] acima.
