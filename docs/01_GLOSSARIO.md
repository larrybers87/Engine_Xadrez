# Glossário

Termos de xadrez computacional, em ordem alfabética, explicados para quem nunca programou uma engine.

**Acumulador (NNUE).** Vetor de números que guarda a saída da primeira camada da rede. Em vez de recalcular tudo a cada posição, soma-se e subtrai-se algumas colunas de pesos quando uma peça se move. Ver [03_MATEMATICA.md](03_MATEMATICA.md), seção 4.

**Alpha-beta.** Algoritmo que acelera o minimax. Guarda duas cotas (alpha: o melhor que eu já garanti; beta: o pior que o adversário aceita deixar) e corta ramos que não podem mudar o resultado. Com boa ordenação de lances, olha a raiz quadrada do número de posições que o minimax puro olharia.

**Bitboard.** Representação do tabuleiro em que cada tipo de peça é um inteiro de 64 bits, um bit por casa. Permite calcular ataques com operações de bits, muito rápidas.

**Centipawn (cp).** Centésimo de peão. Unidade da avaliação: +100 cp significa vantagem equivalente a um peão. Não é linear em chance de vitória: +100 cp quando está equilibrado vale muito mais que +100 cp quando já está +900.

**Efeito horizonte.** Falha da busca de profundidade fixa: ela para no meio de uma troca de peças e avalia mal. Corrigido com a busca de quiescência.

**Elo.** Escala de força relativa. Diferença de 100 Elo corresponde a cerca de 64% de pontuação para o mais forte. Elo absoluto de engine só existe em relação a uma lista de referência (CCRL, por exemplo).

**EPD / FEN / PGN.** Formatos de texto. FEN descreve uma posição, PGN descreve uma partida, EPD é uma posição com anotações (usado em suítes de teste e livros de abertura).

**Hash de Zobrist.** Número de 64 bits que identifica uma posição, calculado com XOR de números aleatórios fixos. Atualiza-se em O(1) a cada lance. É a chave da tabela de transposição.

**MultiPV.** Opção UCI que pede à engine as N melhores linhas, não só a melhor. É o que alimenta o painel "lances que ela considera fortes".

**Negamax.** Versão compacta do minimax: como o que é bom para um é ruim para o outro, usa-se uma única função e inverte-se o sinal.

**NNUE.** "Efficiently Updatable Neural Network". Rede neural pequena e esparsa para avaliar posições, desenhada para rodar rápido em CPU. É a avaliação do Stockfish desde 2020.

**Nós por segundo (nps).** Quantas posições a busca visita por segundo. Medida de velocidade, não de força.

**Perft.** Contagem de todas as posições alcançáveis em N lances legais. Os valores corretos são conhecidos; se o seu gerador de lances não bate, tem bug. Ver [05_VALIDACAO.md](05_VALIDACAO.md).

**PGN.** Ver EPD.

**Piece-square table (PST).** Tabela de 64 números por tipo de peça que dá bônus ou penalidade conforme a casa. É a avaliação "feita à mão" mais simples e útil.

**Poda (pruning).** Descartar ramos da busca que provavelmente não importam. Null-move, LMR e futility são podas.

**PUCT / MCTS.** Algoritmo de busca do AlphaZero e do Lc0. Escolhe quais lances explorar combinando o que já foi visto e a opinião de uma rede. Não usaremos como espinha dorsal.

**Quiescência.** Busca extra, só com capturas, no fim da busca principal, para não avaliar posições no meio de uma troca.

**SPRT.** Teste sequencial de razão de verossimilhança. Decide, jogo a jogo, se uma mudança melhorou a engine, parando assim que a evidência é suficiente. Ver [03_MATEMATICA.md](03_MATEMATICA.md), seção 5.

**Syzygy.** Bases de finais prontas (tablebases) que dizem o resultado exato de qualquer posição com até 7 peças. Servem de oráculo perfeito para finais.

**Tabela de transposição (TT).** Cache de posições já pesquisadas, indexado pelo hash de Zobrist.

**UCI.** Protocolo de texto pelo qual interfaces e torneios conversam com engines. Implementá-lo faz a engine funcionar em qualquer programa de xadrez.

**Win% / pontos esperados.** Chance de vitória (0 a 100%) ou pontuação esperada (0 a 1, com empate valendo 0,5). Mais estável que centipawns para classificar lances.
