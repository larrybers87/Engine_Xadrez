# AlphaZero / Lc0 para xadrez: método, custo de compute e alternativas viáveis para uma pessoa só

Legenda: **[V]** = verificado em fonte aberta nesta pesquisa; **[M]** = de memória/conhecimento prévio, NÃO verificado agora (conferir antes de citar); **[I]** = inferência/estimativa minha.

## 1. Receita AlphaZero (Silver et al., arXiv 1712.01815)

**Entrada.** Pilha N×N×(M·T+L); para xadrez, T=8 passos de histórico, 8×8×**119** planos: planos de peças por jogador (x8 passos), contadores de repetição, e planos constantes (direitos de roque de cada lado, contador de 50 lances/no-progress, cor, nº total de lances) [V]. Lc0 usa 112 planos (8 posições × 13 planos + 8 constantes) [M].

**Saída de lances.** 8×8×**73** planos = **4672** ações possíveis: 56 "queen moves" (7 distâncias × 8 direções), 8 lances de cavalo, 9 subpromoções (3 peças × 3 direções); a casa de origem é a posição no tabuleiro, o plano indica o tipo do lance; ilegais são mascarados antes do softmax [V para 8×8×73 / 4672; decomposição dos 73 planos é [M]]. Lc0 usa um vetor plano de **1858** lances [M].

**Rede.** Corpo ResNet (AGZ: 20 blocos × 256 filtros; AZ xadrez ~20 blocos, ~27,6M params segundo o paper DeepMind de searchless chess [V para 27,6M]) com cabeça de policy (distribuição sobre ações) e cabeça de value (escalar em [-1,1]). Lc0 adicionou Squeeze-and-Excitation e cabeças WDL e moves-left [V para SE e tamanhos 64x6, 128x10, 192x15, 256x20; WDL/MLH [M]].

**Loss (Eq. 1)**: `l = (z − v)² − πᵀ log p + c‖θ‖²` (MSE do resultado + cross-entropy da policy contra as visitas do MCTS + L2) [V]. Variantes: value como classificação W/D/L com cross-entropy (Lc0) [M].

**MCTS com PUCT.** Seleção: `a = argmax_a [ Q(s,a) + U(s,a) ]`, `U = c_puct · P(s,a) · √(Σ_b N(s,b)) / (1 + N(s,a))`. No AlphaZero a c_puct varia lentamente com o nº de visitas (`c(s) = log((1+N(s)+c_base)/c_base) + c_init`, c_init≈1.25, c_base≈19652, do pseudocódigo do paper Science 2018 [M]). O paper arXiv NÃO fornece c_puct [V]; a reimplementação ELF OpenGo usou **c_puct = 1,5**, virtual loss 1 [V]; Lc0 usa valores em torno de 1,7-2,5 conforme versão, com FPU reduction [M].
- **Ruído de Dirichlet** na raiz: α = **0,3** para xadrez (0,15 shogi, 0,03 Go), escalado ~ 10/nº médio de lances legais; mistura típica ε=0,25 [V para α; ε [M]].
- **Simulações:** 800 por lance em treino [V].
- **Temperatura:** lances amostrados proporcionalmente às visitas de raiz (τ=1) nos primeiros lances (AGZ: 30 primeiros), depois greedy (τ→0) [V no paper: "proporcional às visitas"; a regra dos 30 lances vem do ELF OpenGo/AGZ [V]]. Em avaliação, greedy.
- **Resign:** AlphaZero usou threshold de win-rate 5% [V]; ELF recalibra dinamicamente para 5% de falsos positivos [V]. Para xadrez, resign é arriscado (muitos empates); considerar desligar [I].

**Hiperparâmetros de treino AZ [V]:** 700 mil steps, batch 4096, ~44M partidas de self-play (xadrez), LR 0,2 → 0,02 → 0,002 → 0,0002 em 3 quedas; 5000 TPUs v1 para self-play + 64 TPUs v2 para treino. Superou Stockfish em ~4 h (300k steps) segundo o paper.

**Self-play / replay / gating.** AGZ: gating (nova rede entra se vencer ≥55% de 400 jogos). AlphaZero (e ELF OpenGo, e Lc0) **removem gating**: auto-jogo sempre com a rede mais recente, evita idle compute (ELF: >5× de throughput) [V]. Replay buffer ELF: 500 mil jogos, 50 filas [V]; Lc0 usa janela de dados recente [M]. Razão self-play:treino ≳10 partidas por minibatch evita overfitting (<10:1 prejudicou) [V]. Truques úteis do ELF: recalcular estatísticas de batch-norm, amostragem balanceada de vitórias de cada cor [V].

## 2. Lc0 hoje: transformers

- Desde 2022, migração de CNN para **transformer** (Monroe & Chalmers; "Mastering Chess with a Transformer Model", arXiv 2409.12272; renomeado Chessformer, ICLR 2026) [V].
- 64 tokens (1 por casa), embedding one-hot de 12 peças × posição atual + 7 anteriores, direitos de roque, regra dos 50, repetições; embedding posicional aprendido; encoder Post-LN, DeepNet init, FFN com Mish [V].
- **Smolgen**: gera logits de atenção por cabeça dependentes da posição; ~+50% de "strength efetiva" por ~10% de custo [V].
- Modelos: BT1 92M, BT2 82M, BT3 105M, **BT4 191M params / 7,6 GFLOPS: +270 Elo de policy vs T78 (CNN 194M, 12,5 GFLOPS)** [V]. Ou seja, transformer é mais eficiente em Elo por FLOP, mas todos esses modelos são enormes para hobbista.
- Escala de Lc0: >2,5 bilhões de partidas de self-play, ~1 milhão/dia (jun/2025) [V]; perdeu quase todas as superfinais TCEC recentes para Stockfish NNUE [V]. Treinos recentes são em boa parte **supervisionados sobre dados de runs RL anteriores** [V].

## 3. Quanto compute? (honestamente)

| Sistema | Compute | Fonte |
|---|---|---|
| AlphaZero xadrez | 5000 TPU v1 (self-play) + 64 TPU v2, 44M jogos, ~9 h de relógio | [V] |
| ELF OpenGo (Go, reimpl. aberta) | 2000 V100 + 8 V100 treino, ~16 dias, ~20M jogos | [V] |
| Lc0 | milhões de jogos/dia de voluntários, anos | [V] |
| Searchless chess (DeepMind) | 128 TPU v5, 10M steps batch 4096; rótulos = ~8.700 dias-CPU de Stockfish | [V] |
| Brokefish (hobby) | 1× RTX 4060 laptop, 24 h: 430k jogos self-play, 10.303 steps, Gumbel MuZero 128 sims | [V] |
| ChessCoach (hobby, ~1,5 ano de dev) | GPUs de consumo; autor: "nem 1/4 do treino completo" | [V] |

**Estimativa [I]:** 44M jogos × ~100 lances × 800 sims ≈ 3,5·10¹² avaliações de rede. Uma RTX 4090 com rede ResNet 20×256 faz ~10–20k pos/s com batching otimizado em fp16, ou seja ~2–4·10⁸ s ≈ **6 a 12 anos de GPU única** para replicar o volume do AZ, sem contar overhead de CPU. Mesmo reduzindo 10× (rede menor, 200 sims) fica em ~1 ano. Portanto: **replicar AZ do zero até nível Stockfish é inviável para uma GPU doméstica.** Um RL do zero em 1 GPU/dias chega, no melhor caso, a algo como jogador de clube/fraco (Brokefish não reporta Elo absoluto e empatou 141/200 contra AlphaGateau com −58 Elo) [V parcial].

## 4. Projetos open source didáticos/pequenos

- **alpha-zero-general** (suragnair): framework genérico (Othello, TicTacToe, Connect4...), ótimo para entender o ciclo; não é focado em xadrez e não chega a nível relevante [M; não fetchado].
- **chess-alpha-zero** (Zeta36 / vzubin fork): AZ para xadrez em Keras, com opção de treinar com SL de PGN; resultados modestos [M].
- **minimal_lczero** (Rocketknight1): reimplementação legível do treino Lc0 em TF e PyTorch (ResNet+SE, 3 cabeças), treina sobre o dataset test60 no Hugging Face (~250 GB, 50k pos/s no pipeline); rede 128x10 como benchmark (policy loss 1,888 / value 0,677) [V]. **Melhor ponto de partida didático para SL com dados Lc0.**
- **ChessCoach** (chrisbutner): RL estilo AZ de um hobbista, jogou contra Stockfish 13; relatório honesto de lições [V].
- **Brokefish / AlphaGateau**: experimentos mínimos de 24 h em GPU única (Gumbel MuZero + transformer) [V].
- **Lc0 training** (github.com/LeelaChessZero/lczero-training) [M]; **Maia** reutiliza essa pipeline [V].
- **ELF OpenGo** (Go) documenta toda a engenharia de reimplementar AZ [V].
- **KataGo** (Wu 2019, arXiv 1902.10565): demonstra ganhos de ~50× em eficiência sobre AZ/ELF para Go via playout cap randomization, targets auxiliares, forced playouts e policy target pruning, treino de superhumano com ~1 GPU-ano-equivalente de poucas dezenas de GPUs [M; ideias úteis também para xadrez].
- **Gumbel AlphaZero/MuZero** (Danihelka et al., ICLR 2022): garante melhoria de policy com poucas simulações (ex. 16–32), crucial em orçamento pequeno [M; usado por Brokefish [V]].

## 5. Alternativas mais baratas

**a) Aprendizado supervisionado em bancos de partidas.** Lichess open database (CC0, bilhões de partidas, PGN mensais em database.lichess.org) [M]; CCRL (partidas de engines, boa qualidade de lance, resultados) [M]. Alvo: policy = lance jogado, value = resultado (ou eval do Stockfish quando disponível nas partidas anotadas). Barato: um dia de GPU em dezenas de milhões de posições produz uma rede utilizável. Limite: imita a qualidade da fonte; partidas humanas de ~1500-1900 geram policy de ~1500-1900 se for usada sem busca, mas **com busca (MCTS/alpha-beta) em cima, o nível sobe muito acima**.

**b) Distilação de Stockfish (a rota mais promissora).** DeepMind "Amortized Planning with Large-Scale Transformers" (arXiv 2402.04494, NeurIPS 2024): 10M partidas Lichess → 530M estados, 15,3B action-values anotados por Stockfish 16 (50 ms); transformer 270M, classificação em 128 bins (HL-Gauss), **sem busca**: Elo de torneio 2299 (Lichess blitz 2299 vs bots, ~2895 vs humanos) vs Stockfish 16 50 ms = 2711; AZ policy-only 1777, value-only 1992, AZ com 400 sims 2470 [V]. Custo: 128 TPU v5, e ~8.700 dias-CPU de rotulagem [V]. Modelo de 9M também reportado (mais fraco) [V]. Para um hobbista: reduzir drasticamente (rede 10–30M, 20–50M posições rotuladas com Stockfish depth baixo, ~poucos dias de GPU e algumas centenas de horas-núcleo de CPU [I]) e **usar a rede como avaliação/ordenação dentro de uma busca própria**. A distilação do "value" do Stockfish é essencialmente o que o NNUE faz (rede pequena treinada com evals de busca) [M], e roda em CPU a milhões de nós/s: **arquitetura NNUE + alpha-beta é o caminho de melhor custo-benefício** (Stockfish/Lc0 também treinam SL sobre dados RL [V]).

**c) TD / RL clássico.** **TDLeaf(λ)** (Baxter, Tridgell, Weaver, KnightCap): aplica TD(λ) aos valores nas folhas da variação principal da busca; KnightCap subiu de ~1650 a ~2150 Elo em ~300 partidas na ICC com avaliação linear de features [M; página do chessprogramming falhou ao baixar, não verificado]. **Giraffe** (Lai, 2015): rede neural treinada por TDLeaf em auto-jogo, ~nível IM em poucos dias de treino em 1 máquina [M]. Vantagens: sem MCTS massivo, dados online, funciona com busca alpha-beta barata. Limites: avaliações por rede lenta em CPU; teto abaixo de Stockfish; instabilidade do TD.

**d) Maia chess (McIlroy-Young et al., KDD 2020, arXiv 2006.01855).** Customização de AZ/Lc0 treinada **por imitação** de partidas humanas do Lichess (jan/2017–nov/2019), 9 modelos para Elo 1100…1900 em passos de 100; pesos Lc0, usados com `go nodes 1` (sem busca) [V]. Prevê o lance humano com acurácia muito maior que Stockfish/Leela [V] (números exatos [M]: ~46–52% de top-1 match conforme faixa). Observação-chave: cada modelo joga "o lance médio" do nível, logo é mais forte que o Elo-alvo [V]. Maia-2 (NeurIPS 2024, unifica níveis) e Maia-3 (Chessformer) existem [V parcial]. "Human-aligned Chess with a Bit of Search" (arXiv 2410.03893) combina Maia + busca. **Valor para o projeto:** ótimo oponente "ajustável por Elo", barato (SL puro, ~10–100M posições, 1 GPU), e você pode baixar os pesos prontos em github.com/CSSLab/maia-chess.

## 6. Avaliação de viabilidade para uma pessoa (1 GPU doméstica)

| Objetivo | Viável? |
|---|---|
| Replicar AZ/Lc0 RL do zero até nível >2500 | **Não** (anos de GPU; ChessCoach levou ~1,5 ano de trabalho para um resultado modesto) |
| RL do zero, rede pequena + Gumbel, 1–7 dias | Sim como estudo; esperar força de iniciante a clube (<~1500, [I]) |
| SL Lichess/Lc0 data (policy+value), rede 128x10 a 256x20, 1–5 dias | **Sim**; policy puro ~1600–2000, com MCTS/alpha-beta nível de clube forte a mestre [I] |
| Maia-like por faixa de Elo | **Sim** (ou usar pesos prontos) |
| Distilar Stockfish (eval + best move) em rede pequena/NNUE | **Sim, melhor custo/benefício**; NNUE própria pode superar muito 2500 combinada com alpha-beta bem feita [I] |
| TDLeaf/RL fine-tuning por cima do SL | Sim, como refinamento, ganhos incertos |

**Recomendação [I]:** (1) começar com motor clássico (bitboards + alpha-beta) como baseline; (2) treinar rede supervisionada (policy+value ou NNUE) em Lichess + evals do Stockfish; (3) integrar como avaliador ou priors de busca; (4) só então experimentar RL/auto-jogo curto para ajuste fino e para estudar o ciclo AZ. Usar o Lc0/Maia prontos como oponentes de teste e calibradores de Elo (matches contra Stockfish com UCI_Elo ou niveis limitados). Avaliar via matches (SPRT) em vez de loss.

## Fontes (URLs)

- AlphaZero: https://arxiv.org/abs/1712.01815 (PDF https://arxiv.org/pdf/1712.01815)
- Lc0 Transformer Progress: https://draft.lczero.org/blog/2024/02/transformer-progress
- Mastering Chess with a Transformer Model: https://arxiv.org/abs/2409.12272
- Chessformer: https://arxiv.org/pdf/2605.19091
- Lc0 training blog: https://lczero.org/blog/2018/10/lc0-training
- Lc0 (Wikipedia): https://en.wikipedia.org/wiki/Leela_Chess_Zero
- Lc0 (chessprogramming): https://www.chessprogramming.org/Leela_Chess_Zero
- ELF OpenGo: https://arxiv.org/abs/1902.04522
- Amortized Planning / searchless chess: https://arxiv.org/abs/2402.04494 ; código https://github.com/google-deepmind/searchless_chess
- Maia (KDD 2020): https://arxiv.org/abs/2006.01855 ; https://github.com/CSSLab/maia-chess ; https://csslab.cs.toronto.edu/blog/2020/08/24/maia_chess_kdd/
- Human-aligned Chess with a Bit of Search: https://arxiv.org/abs/2410.03893
- minimal_lczero: https://github.com/Rocketknight1/minimal_lczero
- ChessCoach: https://chrisbutner.github.io/ChessCoach/development-process.html
- Brokefish: https://huggingface.co/Theob/Brokefish
- chess-alpha-zero: https://github.com/vzubin/chess-alpha-zero
- KataGo: https://arxiv.org/abs/1902.10565 [M]
- alpha-zero-general: https://github.com/suragnair/alpha-zero-general [M]
- Lichess database: https://database.lichess.org [M]
- TDLeaf(λ) / KnightCap: https://www.chessprogramming.org/TDLeaf(lambda) [não carregou]
