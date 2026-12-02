# Assinatura do projeto: o que é "seu" e o que já existe

Você perguntou: "AlphaZero já existe, não? A ideia era fazer algo novo, algo meu, algo diferente do que já existe, algo que consiga competir com eles."

## Resposta direta

Sim, AlphaZero existe, e a sua versão de código aberto, o Leela Chess Zero (Lc0), também. Além deles, o Stockfish com NNUE domina o topo. Duas consequências, ditas sem rodeio:

1. **Um paradigma inédito que compita com Stockfish e Lc0 é muito improvável** numa RTX 3060 e sem equipe. Essas engines acumulam anos de compute e milhares de contribuidores. Isso é uma avaliação minha, não um fato medido.
2. **"Competir" tem escalas.** Engines feitas por uma pessoa chegaram a 3200+ de Elo CCRL em 1 a 3 anos (Leorik, Caissa, Obsidian; ver [pesquisa/07_prior_art.md](pesquisa/07_prior_art.md)). Isso vence quase todo humano e muitas engines amadoras. Vencer o Stockfish completo não é a meta honesta; vencê-lo limitado a um Elo definido, ou vencer engines solo conhecidas, é.

O que torna o projeto **seu** não é inventar um novo tipo de engine. É escolher perguntas que ninguém respondeu com rigor e respondê-las com medição. Abaixo, três hipóteses.

## O que NÃO afirmamos

"Não encontrei" não é "não existe". A pesquisa fez cerca de 35 buscas e leituras; pode haver trabalho em Discords de engines, no OpenBench ou no fundo do TalkChess que não foi achado. Por isso o projeto se apresenta como **aplicação e avaliação sistemática**, nunca como invenção.

## As três hipóteses

Cada uma é uma pergunta com resultado mensurável. Se o experimento der negativo, publicamos o negativo.

### H1. Treino dirigido por fraquezas

**Ideia.** Medir o erro da rede por categoria nomeada (tema tático, fase do jogo, tipo de final, estrutura de peões) contra um oráculo (Stockfish em profundidade alta, tablebases Syzygy). Dar mais peso, no próximo ciclo de treino, às categorias onde a rede mais erra. O candidato passa por SPRT contra o campeão.

**O que já existe.** KataGo sobreamostra posições "surpreendentes" (Wu, doc `KataGoMethods`); filtros estáticos de posição para NNUE existem (nnue-pytorch, bullet; um artigo de Xiangqi no arXiv 2412.17948); no TalkChess circulam ideias de "treinar nos erros", sem resultados.

**O que não achei.** O pacote completo: categorias interpretáveis + oráculo + portão SPRT em ciclo fechado + ablação contra treino uniforme em NNUE de engine amadora.

**Risco real.** Há relatos de que a loss de teste não prevê Elo e de que dados "precisos demais" pioram a força. Reponderar pelo erro pode reduzir a loss e piorar o jogo. Por isso a ablação é obrigatória: mesma quantidade de dados, uniforme contra ponderado, medida em milhares de jogos.

### H2. Cabeças auxiliares explicáveis

**Ideia.** Treinar a rede com saídas extras que prevejam termos nomeados (material, segurança do rei, estrutura de peões, mobilidade, ameaças). Em inferência elas custam zero (existem só no treino e na UI) e alimentam a explicação "por que este lance é forte".

**O que já existe.** Probing pós-hoc de conceitos humanos no AlphaZero (McGrath et al., PNAS 2022) e no Lc0; explicação por SHAP sobre engines prontas (arXiv 2510.25775); alvos auxiliares como regularização em Go (KataGo, aceleração de 1,65x).

**O que não achei.** NNUE treinada **com** cabeças de conceitos nomeados, usadas na UI, com medição de Elo e de fidelidade.

**Riscos.** (a) Cabeças podem custar capacidade de uma rede pequena e reduzir Elo; (b) prever um termo não prova que a avaliação o **usa** (correlação, não causalidade), então a UI não pode vender isso como explicação causal; (c) os termos clássicos do Stockfish 8 foram removidos, e precisaremos de rótulos próprios.

### H3. Aprendizado por experiência contra outras engines

**Ideia.** Um arquivo persistente de posições e resultados de partidas contra outras engines, com **perfil por adversário** (aberturas que funcionam, onde o adversário erra), e as posições dessas partidas entrando no treino, com portão SPRT.

**O que já existe, e é antigo.** Aprendizado de livro por resultado (Hyatt, Crafty, 1999), árvore profunda persistente (Cerebellum, 2016), arquivo de experiência em BrainLearn e ShashChess, modelagem de oponente acadêmica (Carmel e Markovitch, 1994).

**O que não achei.** Medição independente de ganho de Elo desses arquivos (as evidências são anedóticas); perfil por adversário que muda abertura e risco automaticamente com avaliação estatística; pipeline que injeta essas partidas no treino NNUE.

**Risco real.** O trabalho de Carmel e Markovitch mostra que um modelo de oponente impreciso **piora** o jogo. Em controles rápidos o ganho esperado é pequeno. O diferencial aqui seria o rigor: medir o ganho contra um pool fixo, com N grande, e reportar o intervalo de confiança.

## Resumo

| Hipótese | Peças existentes | Combinação não encontrada | Maior risco |
|---|---|---|---|
| H1 | KataGo, filtros NNUE | categorias + oráculo + SPRT + ablação | loss ≠ Elo |
| H2 | Probing em AlphaZero/Lc0, SHAP | NNUE multi-tarefa com UI | custo de capacidade, fidelidade |
| H3 | Hyatt, Cerebellum, BrainLearn, M* | perfil por adversário + treino + medição rigorosa | modelo impreciso piora o jogo |

## Como isso entra no roadmap

- H1 e H3 dependem do arquivo de posições (D11) e do ciclo da Fase 8.
- H2 depende da rede da Fase 7 e da UI da Fase 6.
- Cada hipótese vira um experimento com braço de controle em `docs/medicoes/`, antes de ser incorporada.

Fonte detalhada, com marcação de confiança por afirmação: [pesquisa/07_prior_art.md](pesquisa/07_prior_art.md).
