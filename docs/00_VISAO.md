# Visão do projeto

## A ideia original

> Uma IA que se adapta ao tabuleiro, identifica pontos fortes e fracos, lances bons e ruins, e que vamos treinando. Com uma tela para ver o tabuleiro, outra mostrando os lances que ela acha fortes, e uma forma de validar o quão forte ela é.

Esta frase mistura quatro problemas diferentes. Separá-los é o primeiro passo, porque cada um tem solução, custo e dificuldade próprios.

| # | O que a frase pede | Como chamamos | Solução proposta |
|---|---|---|---|
| 1 | "Se adapta ao tabuleiro", "identifica o que é forte e o que é fraco" numa posição | **Avaliação** | Uma rede neural pequena (NNUE) que olha a posição e devolve um número: quem está melhor e por quanto |
| 2 | "Lances que ela acha fortes" | **Busca** | Um algoritmo (alpha-beta) que testa lances e respostas até certa profundidade, usando a avaliação nas pontas |
| 3 | "Vamos treinando" e "pontos fracos dela" | **Aprendizado dirigido** | Um ciclo: jogar → achar onde errou → treinar nesses casos → testar → só aceitar se ficou provadamente melhor |
| 4 | "Validar o quão forte ela é" | **Validação** | Partidas contra engines de referência e contra versões anteriores, com Elo e intervalo de confiança |

A tela do tabuleiro e a tela dos lances fortes são a **interface** que torna os quatro visíveis.

## O que a pesquisa disse (resumo honesto)

Seis frentes de pesquisa foram feitas (relatórios completos em `docs/pesquisa/`). As conclusões que mudam o plano:

1. **Treinar uma IA estilo AlphaZero do zero não é viável para uma pessoa só.** O AlphaZero usou milhares de TPUs. Estimativas independentes para uma GPU doméstica falam em anos. Projetos de hobby que tentaram (ChessCoach, cerca de 1,5 ano de trabalho) relatam resultado modesto. Descartamos esse caminho como plano principal.
2. **O caminho que funciona para quem tem um computador é busca clássica + rede de avaliação pequena (NNUE).** É o que o Stockfish faz desde 2020, o que ganhou cerca de 100 Elo sobre a avaliação feita à mão. Dezenas de engines amadoras chegaram ao nível dos mestres com essa receita.
3. **O "treino" realista é supervisionado**: usar posições com avaliações já calculadas (a base aberta do Lichess tem cerca de 418 milhões delas, licença CC0) e depois as nossas próprias partidas de autojogo. Não é reforço puro.
4. **Aprendizado contínuo sem regressão exige um portão estatístico.** Qualquer modelo novo só substitui o campeão se passar num teste SPRT. Sem isso, "treinar mais" frequentemente piora.
5. **Explicar o que a rede pensa é possível de forma parcial.** O que é confiável e barato: avaliação decomposta em termos (material, rei, estrutura de peões), teste de "e se esta peça sumisse?", e classificação de lances por queda de chance de vitória. Mapas de atribuição (saliency, SHAP) são ruidosos e só valem se validados por perturbação.
6. **Python puro faz cerca de 5 a 20 mil posições por segundo.** C++ e Rust fazem 1 a 5 milhões por núcleo. A diferença é de uns 400 a 500 Elo só em velocidade (estimativa comum, não medida aqui). Por isso a decisão de linguagem é central (ver [04_DECISOES.md](04_DECISOES.md), D1).

## O produto final

```
┌──────────────────────────────────────────────────────────────────┐
│  Engine_Xadrez  (app desktop)                                    │
│                                                                  │
│  ┌──────────────────────┐   ┌───────────────────────────────┐    │
│  │   TABULEIRO          │   │  LANCES QUE ELA CONSIDERA     │    │
│  │   peças, setas,      │   │  1. Cf3   +0,31  forte        │    │
│  │   mapa de calor de   │   │  2. e4    +0,24  forte        │    │
│  │   controle de casas  │   │  3. d4    +0,19  bom          │    │
│  │                      │   │  linha principal clicável     │    │
│  └──────────────────────┘   └───────────────────────────────┘    │
│  ┌──────────────────────┐   ┌───────────────────────────────┐    │
│  │ BARRA DE AVALIAÇÃO   │   │  RELATÓRIO DE FORÇAS/FRAQUEZAS│    │
│  │ gráfico por lance    │   │  táticas 82%  finais 61%      │    │
│  │ lances com erro      │   │  rei exposto 47%  ← fraqueza  │    │
│  └──────────────────────┘   └───────────────────────────────┘    │
└──────────────────────────────────────────────────────────────────┘
        │ fala UCI (protocolo padrão) com:
        ▼
  Cute Chess / Arena / fastchess (validação) / Lichess (bot online)
```

## O que NÃO vamos prometer

- Não vamos prometer um Elo final. A pesquisa não permite essa promessa: depende da linguagem, de quantos dados geramos e de quanto tempo investimos. O que prometemos é **medir** cada passo e só seguir se melhorou.
- Não vamos tentar "vencer o Stockfish". Vamos tentar ser a melhor versão possível de nós mesmos e entender cada pedaço.
- Não vamos usar RL puro como espinha dorsal. Pode entrar como experimento de estudo, nas últimas fases.

## Princípios de trabalho

1. **Meça antes de acreditar.** Todo ganho de Elo citado na pesquisa é estimativa de blog. Só vale o que o nosso SPRT confirma.
2. **Teste o que é fácil de errar.** O gerador de lances é validado contra números de referência (perft). Um bug ali invalida todo o resto.
3. **Um passo por vez, com critério de "pronto" mensurável.** Cada fase do [ROADMAP](../ROADMAP.md) termina com um teste que passa ou falha.
4. **Primeiro entender, depois otimizar.** Python legível para aprender; núcleo rápido só quando o gargalo estiver medido.
5. **Rastreabilidade.** Cada rede treinada guarda a versão do código, dos dados e da configuração que a gerou.
