# Matemática do projeto

Cada fórmula abaixo tem um exemplo numérico. Os exemplos são conferidos por `tests/test_math.py`, então se um número aqui estiver errado, o teste quebra.

Convenção: toda avaliação em centipawns (cp) é do **ponto de vista de quem joga**. Positivo é bom para quem tem a vez.

## 1. Da avaliação à chance de vitória

Centipawns não são lineares. Uma vantagem de 100 cp muda muito um jogo equilibrado e quase nada um jogo já decidido. A conversão usada pelo Lichess é uma logística:

```
Win%(cp) = 50 + 50 * ( 2 / (1 + exp(-K * cp)) - 1 ),   K = 0,00368208
```

| cp | 0 | 50 | 100 | 150 | 300 | 600 | 1000 |
|---|---|---|---|---|---|---|---|
| Win% | 50,00 | 54,59 | 59,10 | 63,47 | 75,11 | 90,11 | 97,54 |

Pontos esperados são `Win% / 100` (vitória 1, empate 0,5, derrota 0).

**Por que importa.** Perder 100 cp saindo de +1000 custa pouco (97,5% para 96%). Perder 100 cp saindo de 0 custa mais. Classificar lances por cp bruto ignora isso.

## 2. Classificação de lances

Perda de pontos esperados do lance jogado:

```
perda = PE(melhor lance) - PE(lance jogado)         (nunca negativa)
```

| Classe | Perda de pontos esperados |
|---|---|
| Best | 0,00 |
| Excellent | até 0,02 |
| Good | até 0,05 |
| Inaccuracy | até 0,10 |
| Mistake | até 0,20 |
| Blunder | acima de 0,20 |

Os limiares são os do Chess.com. O modelo de pontos esperados deles depende do rating do jogador e não é público, então usamos a logística do Lichess como aproximação e tratamos os limiares como ponto de partida a recalibrar.

**Exemplo.** Antes do lance o jogador estava em +150 cp (Win% 63,47). Depois, em −50 cp (Win% 45,41). Perda: 0,6347 − 0,4541 = **0,1806**, logo **Mistake**.

**Precisão (Lichess).** `Accuracy% = 103,1668 * exp(-0,04354 * d) - 3,1669`, onde `d` é a queda de Win% em pontos percentuais (d = 0 se o lance melhorou). Queda de 10 pontos dá 63,6%. Queda de 30 pontos dá 24,8%.

## 3. Busca: por que alpha-beta funciona

Seja `b` o número médio de lances legais (cerca de 35 no xadrez) e `d` a profundidade.

- **Minimax puro** visita `b^d` folhas. Para b = 35, d = 6: 35⁶ = **1.838.265.625**.
- **Alpha-beta com ordenação perfeita** visita cerca de `2·b^(d/2) − 1` folhas. Para d = 6: 2·35³ − 1 = **85.749**. Uma redução de cerca de 21.400 vezes.
- **Alpha-beta com ordem aleatória** só chega perto de `b^(3d/4)`.

Conclusão prática: **a ordem dos lances é o que decide.** Por isso a ordem é: lance da tabela de transposição, capturas boas (MVV-LVA), killers, histórico.

**Negamax com alpha-beta** em pseudocódigo (é o coração da engine, ~15 linhas):

```
def busca(pos, profundidade, alpha, beta):
    if profundidade == 0:
        return quiescencia(pos, alpha, beta)
    for lance in ordenar(pos.lances_legais()):
        pos.fazer(lance)
        nota = -busca(pos, profundidade - 1, -beta, -alpha)
        pos.desfazer(lance)
        if nota >= beta:  return beta     # corte: o adversário não permite
        if nota > alpha:  alpha = nota
    return alpha
```

**Velocidade e Elo.** Regra de bolso da comunidade: dobrar a velocidade rende 50 a 70 Elo. Essa regra é estimativa, não medida por nós. Entre 10 mil nps (Python) e 1 milhão nps (Rust) há cerca de 7 dobros, ou 350 a 500 Elo.

## 4. Avaliação

### 4.1 Material e tabelas de peça-casa

```
avaliação = Σ (valor da peça + PST[peça][casa])      brancas − pretas
valores:  P = 100,  N = 320,  B = 330,  R = 500,  Q = 900
```

### 4.2 Interpolação entre meio-jogo e final (tapered eval)

```
fase  = min(24, 1·(N+B) + 2·R + 4·D)         24 = meio-jogo pleno, 0 = final
nota  = ( nota_mg · fase + nota_eg · (24 − fase) ) / 24
```

### 4.3 Ajuste automático dos pesos (Texel tuning)

Dado um conjunto de N posições de partidas com resultado `R_i ∈ {0, 0,5, 1}` (visão das brancas) e nossa avaliação `q_i`:

```
σ(q) = 1 / (1 + 10^(−K·q/400))
Erro(pesos) = (1/N) Σ ( R_i − σ(q_i) )²
```

Primeiro acha-se o `K` que minimiza o erro, depois ajustam-se os pesos por descida de coordenadas ou gradiente. É a ponte natural entre a avaliação clássica e a rede neural.

### 4.4 NNUE: a rede neural de avaliação

Forma mais simples, a que vamos implementar primeiro: **(768 → H) × 2 → 1**.

- **Entrada.** 768 = 2 cores × 6 tipos de peça × 64 casas. Cada posição tem no máximo 32 entradas ligadas (uma por peça). Nunca montamos o vetor denso: guardamos só os índices das peças.
- **Duas perspectivas.** Calculamos a camada de entrada duas vezes, uma do ponto de vista de quem joga e outra do adversário (tabuleiro espelhado), e concatenamos.
- **Ativação.** SCReLU: `clamp(x, 0, 1)²`.

```
acc_us   = b + Σ_{i ∈ peças ativas, nossa perspectiva}  W[i]      (vetor de tamanho H)
acc_them = b + Σ_{i ∈ peças ativas, perspectiva deles}  W[i]
saida    = w_out · [ SCReLU(acc_us) , SCReLU(acc_them) ] + b_out
```

**Atualização incremental (o "E" de NNUE).** Quando um cavalo vai de g1 para f3, só duas entradas mudam. Em vez de recomputar, fazemos `acc = acc − W[cavalo em g1] + W[cavalo em f3]`. Custo: duas somas de vetores de tamanho H. Captura: um `+` e dois `−`. Em inteiro a conta é exata, sem acumular erro. Nos números do Stockfish, desligar isso custou cerca de 46% da velocidade e 67 Elo.

**Quantização.** Para rodar rápido, os pesos viram inteiros: acumulador em int16, escala `QA = 255` na primeira camada, `QB = 64` na camada de saída, acumulação em int32. Detalhes em `docs/pesquisa/02_nnue_stockfish.md`, seção 2.5.

**Função de perda.** Cada amostra de treino tem a nota da busca (`score` em cp) e o resultado do jogo (`R`):

```
alvo   = λ · σ(score / K) + (1 − λ) · R          K ≈ 400,  σ = sigmoide
perda  = ( σ(saida / K) − alvo )²                média sobre o lote
```

λ ≈ 0,75 em torno do score é um ponto de partida comum. **Cuidado:** o bullet e o nnue-pytorch definem λ em lados opostos (um pesa o resultado, o outro pesa o score). Sempre conferir a convenção da ferramenta.

Otimizador AdamW, taxa de aprendizado inicial 1e-3 com decaimento, lotes de 16.384 posições.

## 5. Estatística de força

### 5.1 Elo a partir de resultados

```
s   = (V + E/2) / N                 N = V + E + D   (vitórias, empates, derrotas)
Elo = 400 · log10( s / (1 − s) )
```

**Exemplo.** V = 400, E = 300, D = 300, N = 1000: s = 0,55, **Elo = +34,86**.

### 5.2 Intervalo de confiança (aproximação normal)

```
var_jogo = (V/N + E/(4N)) − s²          = 0,475 − 0,3025 = 0,1725
EP       = sqrt( var_jogo / N )         = 0,01313
IC95(s)  = s ± 1,96 · EP    →  converte-se cada ponta em Elo
```

No exemplo: **+34,9 Elo, IC95 de +16,8 a +53,0** (cerca de ±18). Com 4.000 jogos o intervalo cai para cerca de ±9, porque o erro cresce com 1/√N.

Com aberturas espelhadas (cada abertura jogada nas duas cores), os dois jogos do par não são independentes, e esta conta erra a variância (ver 5.5). O fastchess usa o modelo pentanomial. Nosso `validation/stats.py` implementa os dois: o trinomial para entender a conta, o pentanomial para os testes de verdade.

### 5.3 LOS

Probabilidade de A ser de fato mais forte que B, ignorando empates:

```
LOS = Φ( (V − D) / sqrt(V + D) )
```

### 5.4 SPRT: parar assim que a evidência basta

Em vez de fixar 10.000 jogos, o SPRT decide jogo a jogo. Hipóteses: H0: o ganho é `elo0` (por exemplo 0) e H1: o ganho é `elo1` (por exemplo +5). Com erros α (falso positivo) e β (falso negativo):

```
A = ln( β / (1 − α) )         B = ln( (1 − β) / α )         α = β = 0,05  →  A = −2,944,  B = +2,944

LLR = N · (s1 − s0) · (2s − s0 − s1) / (2 · var_jogo)       s0 = σ_elo(elo0),  s1 = σ_elo(elo1)

LLR > B   → aceita H1 (melhorou)
LLR < A   → aceita H0 (não melhorou)
senão     → continua jogando
```

**Exemplo.** V = 400, E = 300, D = 300, H0: 0 Elo, H1: +5 Elo. s0 = 0,5; s1 = 0,50719; s = 0,55; var_jogo = 0,1725: LLR = 0,00719 · 0,09281 / (2 · 0,0001725) = **1,935**. Está entre −2,944 e +2,944, então **continua**. Com o mesmo perfil de resultados, o LLR cresce proporcional ao número de jogos e cruza 2,944 perto de 1.520 jogos.

**Regra de ouro:** não olhe o intervalo a cada 100 jogos e pare quando gostar. O SPRT é o único procedimento que permite acompanhar durante o teste sem inflar o erro.

### 5.5 Modelo pentanomial (pares de jogos com cores trocadas)

Cada abertura é jogada duas vezes, trocando as cores. O **par** é a amostra, não o jogo, porque os dois jogos compartilham a abertura. Se a abertura favorece as brancas, o par tende a se compensar (A ganha com brancas e perde com pretas), e a variância por par fica menor do que a trinomial supõe. Pontos de A no par: 0, 0,5, 1, 1,5 ou 2, normalizados para x = 0, 0,25, 0,5, 0,75, 1:

```
categoria   LL    LD     DD ou WL   WD     WW
x           0     0,25   0,5        0,75   1
```

```
s    = Σ p_i · x_i                  p_i = contagem_i / N_pares
var  = Σ p_i · x_i² − s²            variância de UM par
EP   = sqrt( var / N_pares )
LLR ≈ N_pares · (s1 − s0) · (2s − s0 − s1) / (2 · var)     (aproximação normal; ver 5.6 antes de usar para decidir)
```

**Exemplo.** 100 pares: LL = 5, LD = 15, DD/WL = 40, WD = 25, WW = 15 (200 jogos).

```
s     = (0·5 + 0,25·15 + 0,5·40 + 0,75·25 + 1·15) / 100 = 0,575
E[x²] = (0,0625·15 + 0,25·40 + 0,5625·25 + 1·15) / 100  = 0,40
var   = 0,40 − 0,575² = 0,069375        EP = sqrt(0,069375 / 100) = 0,02634
Elo   = 400 · log10(0,575 / 0,425) = +52,5      IC95: +16,3 a +89,9
LLR   (H0: 0, H1: +5; s0 = 0,5, s1 = 0,50719) = 100 · 0,00719 · 0,14281 / (2 · 0,069375) = 0,7405  → continua
```

Com o mesmo perfil e 6x mais pares (600 pares), o LLR vira 4,44 pela aproximação (4,13 pela conta exata do 5.6) e cruza +2,944: H1. Se o par fosse uma conta de dois jogos independentes, o IC sairia diferente: a diferença entre as duas contas é a correlação dentro do par, que pode ir nos dois sentidos (com LL e WW em excesso, o trinomial subestima o erro). Por isso a regra do projeto é usar o pentanomial sempre que houver pares.

### 5.6 LLR exato (máxima verossimilhança) e por que a aproximação normal não decide

**O problema.** No teste da tabela de transposição (pentanomial [3, 3, 27, 33, 49], limites [0, 10]) o fastchess parou em H1 com LLR 2,97 e a nossa fórmula do 5.5 deu 6,86. No teste de referência (pentanomial [0, 0, 12, 3, 85]) a diferença seria de 2,8 contra 22,4. Não é erro de código: é a fórmula.

**A conta exata.** O LLR é `N · Σ f_i · ln(p1_i / p0_i)`, onde `f_i` é a distribuição observada e `p_k` é a distribuição **mais próxima de `f`** (menor entropia relativa) cuja média é o score de `elo_k`. A solução tem forma fechada a menos de um número θ:

```
p_i = f_i / (1 + θ · (x_i − s))        θ é a raiz de  Σ f_i (x_i − s) / (1 + θ (x_i − s)) = 0
```

A função de θ é monótona no intervalo permitido (−1/(x_max − s), −1/(x_min − s)), então bissecção resolve. É o que o fastchess calcula no modelo logístico (Van den Bergh, "Comparing the approximations for the generalized log likelihood ratio of a multinomial distribution"). Contagem zero vira 1e-3 para evitar log(0); WL e DD já estão juntos na mesma categoria.

**Por que a aproximação normal falha.** Ela troca a log-verossimilhança por uma parábola com a variância fixa da amostra. A parábola é boa perto de s0 e s1 e **cresce sem limite** quando o score observado está longe deles, enquanto a verossimilhança real satura (probabilidades não passam de 1; e para mudar a média, o MLE tem de mover massa entre categorias). Medido:

| pentanomial | exato (fastchess) | normal | razão |
|---|---|---|---|
| [3, 3, 27, 33, 49], [0, 10] | 2,966 (fastchess: 2,97) | 6,86 | 2,3 |
| [1, 1, 17, 10, 11], [0, 10] | 0,993 (fastchess: 0,99) | 0,86 | 0,9 |
| [5, 15, 40, 25, 15], [0, 5] | 0,689 | 0,741 | 1,1 |
| [30, 90, 240, 150, 90], [0, 5] | 4,13 | 4,44 | 1,1 |

**Limite de validade da aproximação.** Só serve com efeito pequeno (score a poucos pontos de s0 e s1, na prática dentro de algumas dezenas de Elo; limite não medido com precisão): aí erra ~5 a 10% nos casos acima, e foi o que vimos nos testes anteriores (~6%). Com efeito grande ela superestima por fatores de 2 ou mais, e aceitaria H1 cedo demais. Os 6% que vimos antes eram o regime pequeno; não eram a regra.

**Decisão do projeto.** `validation/stats.py::sprt_llr_penta` passa a ser a conta exata, a mesma do fastchess. A aproximação fica como `sprt_llr_penta_normal`, só para estudo. Os testes comparam com valores impressos pelo fastchess (2,97 e 0,99). A decisão do teste da TT não muda (o fastchess já usava a conta exata).

## 6. Referência: PUCT (só para entender o AlphaZero)

Não vamos usá-lo como busca principal. Registrado para leitura da literatura:

```
escolhe  a = argmax [ Q(s,a) + c_puct · P(s,a) · sqrt( Σ_b N(s,b) ) / (1 + N(s,a)) ]
perda    = (z − v)² − π · log p + c‖θ‖²        valor + política + regularização
```

onde `P` é a probabilidade que a rede dá ao lance, `Q` é a média dos resultados das simulações, `N` as visitas. A pesquisa estima que replicar o volume de treino do AlphaZero numa GPU doméstica levaria da ordem de anos (estimativa, não medida).
