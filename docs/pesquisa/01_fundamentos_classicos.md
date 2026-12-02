# Fundamentos clássicos de engines de xadrez

Público: matemático/programador Python, iniciante em xadrez computacional.

**Nota de honestidade sobre as fontes.** Os números de perft, as fórmulas do magic bitboard, o texto do LMR/NMP/TT e os tamanhos do Syzygy foram verificados nas páginas citadas ao final (chessprogramming.org). Os ganhos de Elo quase nunca aparecem nessas páginas. Os valores de Elo abaixo são ordens de grandeza de conhecimento geral da comunidade e de blogs de desenvolvedores, e dependem muito do estado da engine (o ganho de um recurso encolhe quando outros já existem). Os poucos valores com fonte vêm do blog do kevlu8 (ver Fontes). Eles são marcados com [fonte]. Os demais são marcados com [estim.] e devem ser medidos por você com SPRT/cutechess-cli.

Escala de dificuldade: 1 (trivial) a 5 (difícil).

---

## 1. Representação do tabuleiro

| Esquema | Ideia | Prós | Contras | Dif. |
|---|---|---|---|---|
| **Mailbox 8x8** | Array de 64 casas. Lances percorrem deslocamentos (±1, ±7, ±8, ±9 etc.) e testam se saíram do tabuleiro. | Simples e legível. | Testes de borda são lentos. | 1 |
| **Mailbox 10x12** | Array 120 com sentinelas "fora" ao redor. | Tira o teste de borda dos lances de cavalo. | Mais memória, ainda lento. | 1 |
| **0x88** | Array de 128 posições. Casa `sq = rank*16 + file`. `sq & 0x88 != 0` significa fora do tabuleiro. | Teste de borda em 1 AND. `diferença = sq1 - sq2` indexa tabelas de direção/ataque. | Ainda é "lance a lance". | 2 |
| **Bitboards** | Um inteiro de 64 bits por (cor, tipo de peça). Bit *i* = casa *i*. | Operações paralelas: ataques de peões e cavalos por shift/lookup, `popcount`, `lsb`. É o padrão dos motores fortes. | Peças deslizantes (torre, bispo, dama) exigem técnica extra. | 3 |
| **Magic bitboards** | Hash perfeito para ataques de peças deslizantes. | Ataque de torre/bispo em O(1) com 1 multiplicação e 1 lookup. | Precisa achar os "magics" (ou usar PEXT em CPUs com BMI2). | 4 |

### Bitboards em Python
Inteiros arbitrários de Python servem como bitboards (máscara `& 0xFFFFFFFFFFFFFFFF`). Os shifts de peões são:

- Peões brancos avançam: `(pawns << 8) & ~occ`.
- Capturas: `((pawns << 7) & ~FILE_H) | ((pawns << 9) & ~FILE_A)`.
- Cavalo/rei: tabela pré-computada `KNIGHT[sq]`.

O mapeamento padrão (little-endian rank-file) é a1=0, h8=63.

### Magic bitboards (verificado em CPW)
Para uma casa com `n` bits relevantes:

```
index = ((occ & mask[sq]) * magic[sq]) >> (64 - n)
attacks = table[sq][index]
```

- `mask` contém as casas do raio, excluindo as casas de borda (que não mudam o ataque).
- O magic é achado por tentativa e erro: gerar candidatos esparsos aleatórios e testar se todas as ocupações relevantes mapeiam sem colisão destrutiva. Colisões são aceitas se produzem o mesmo conjunto de ataque.
- Tabelas "plain" ocupam 32 KiB por casa de torre e 4 KiB por casa de bispo. "Fancy" ocupam cerca de 840 KiB no total.
- Alternativa moderna: `PEXT` (BMI2) substitui a multiplicação. Em Python/numba, prefira ray-lookup ou magic em numpy.

**Recomendação para você:** em Python puro, use bitboards via `int` apenas se for o gargalo. Para uma primeira engine, 0x88 ou mailbox 8x8 é mais fácil de depurar. Para uma engine rápida (numba/C++/Rust), use bitboards + magics.

---

## 2. Geração de lances

- **Pseudo-legal**: gera todos os lances de movimento de peça, depois descarta os que deixam o próprio rei em xeque (make → testa xeque → unmake). Simples, é o caminho mais comum.
- **Legal**: calcula peças cravadas (pins) e casas atacadas. Mais rápido, mais complexo.
- **Casos especiais** (principal fonte de bugs): roque (rei e torre sem ter movido, casas vazias, rei não passa por casa atacada nem está em xeque), en passant (inclusive o caso de cravada horizontal que exibe o rei), promoção (4 peças), xeque duplo (só o rei se move), cravadas.
- **Make/Unmake**: salve numa pilha o lance, a peça capturada, direitos de roque, casa en passant, contador de 50 lances e hash.
- **Gerar capturas separadamente** da geração de lances quietos serve à quiescence search (seção 5).
- Dificuldade: 3 (a geração é fácil, a correção total é trabalhosa). Valide sempre com perft.

---

## 3. Perft (a ferramenta de validação)

`perft(d)` conta as folhas de profundidade `d` da árvore de lances legais. Qualquer divergência dos números de referência indica bug no gerador. Use `perft divide` (contagem por lance raiz) e compare com o Stockfish (`go perft N`) para localizar o lance culpado.

```python
def perft(pos, depth):
    if depth == 0: return 1
    n = 0
    for m in pos.legal_moves():
        pos.make(m); n += perft(pos, depth-1); pos.unmake(m)
    return n
```

### Contagens de referência (verificadas em chessprogramming.org/Perft_Results)

**Posição inicial** `rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1`

| Prof. | Nós |
|---|---|
| 1 | 20 |
| 2 | 400 |
| 3 | 8.902 |
| 4 | 197.281 |
| 5 | 4.865.609 |
| 6 | 119.060.324 |
| 7 | 3.195.901.860 |
| 8 | 84.998.978.956 |

**Posição 2 "Kiwipete"** `r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -`: 48 / 2.039 / 97.862 / 4.085.603 / 193.690.690 / 8.031.647.685 (prof. 1 a 6). Cobre roque, en passant e promoção.

**Posição 3** `8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1`: 14 / 191 / 2.812 / 43.238 / 674.624 / 11.030.083 / 178.633.661 / 3.009.794.393 (prof. 1 a 8). Testa en passant e cravadas em finais.

**Posição 4** `r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1`: 6 / 264 / 9.467 / 422.333 / 15.833.292 / 706.045.033 (prof. 1 a 6). Testa promoções e roque com xeque.

**Posição 5** `rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8`: 44 / 1.486 / 62.379 / 2.103.487 / 89.941.194 (prof. 1 a 5).

**Posição 6** `r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10`: 46 / 2.079 / 89.890 / 3.894.594 / 164.075.551 / 6.923.051.137 (prof. 1 a 6).

**Dica prática para Python:** rode as posições 1 a 6 até profundidade 3 a 4 como teste unitário. A profundidade 5 da posição inicial (4,87 M nós) leva alguns minutos em Python puro. O perft também mede velocidade de geração (nps de perft), que é diferente do nps de busca.

Dificuldade: 1 (escrever), 3 (depurar até bater tudo).

---

## 4. Zobrist hashing

Cada combinação (peça, casa) recebe um inteiro aleatório de 64 bits. Há também chaves para o lado a jogar, os 16 estados de roque e as 8 colunas de en passant.

```
h = XOR de Z[peça][casa] para todas as peças
    ^ Z_side (se pretas) ^ Z_castle[direitos] ^ Z_ep[coluna]
```

- **Atualização incremental**: XOR é sua própria inversa. Para mover uma peça, `h ^= Z[p][de] ^ Z[p][para]`, e na captura `h ^= Z[capt][para]`. Custo O(1) por lance.
- Usos: chave da tabela de transposição, detecção de repetição (compare hashes no histórico), chave de tabelas de peões e de livros Polyglot.
- Probabilidade de colisão com 64 bits e ~10^7 posições na TT é desprezível na prática (CPW cita Hyatt/Cozzie: 64 bits bastam).
- Dificuldade: 2. Bug típico: esquecer de atualizar direitos de roque ou en passant no hash.

---

## 5. Busca

### 5.1 Minimax → Negamax
Como `score(lado) = -score(oponente)`, escreve-se uma só função:

```python
def negamax(pos, depth):
    if depth == 0: return evaluate(pos)       # relativo ao lado a jogar
    best = -INF
    for m in pos.legal_moves():
        pos.make(m); best = max(best, -negamax(pos, depth-1)); pos.unmake(m)
    return best
```
Sem moves legais: xeque-mate = `-MATE + ply` (preferir mates mais curtos), afogamento = 0.
Dificuldade: 1.

### 5.2 Alpha-beta
Mantém janela (α, β). Se `score >= β`, corte (o oponente não permitiria esta linha).

```python
def ab(pos, depth, alpha, beta):
    if depth == 0: return qsearch(pos, alpha, beta)
    for m in ordered_moves(pos):
        pos.make(m); s = -ab(pos, depth-1, -beta, -alpha); pos.unmake(m)
        if s >= beta: return beta         # fail-hard (fail-soft devolve s)
        if s > alpha: alpha = s
    return alpha
```

**Matemática central**: com ordenação perfeita, o número de folhas cai de `b^d` para cerca de `b^(d/2)` (aprox. `2·b^(d/2)`, resultado de Knuth–Moore). Isso dobra a profundidade alcançável no mesmo tempo. Com ordenação aleatória o ganho é só cerca de `b^(3d/4)`. Por isso a ordenação de lances (5.7) é decisiva.
Ganho: de "impossível" a viável. Dificuldade: 2.

### 5.3 Iterative deepening (ID)
Busca profundidade 1, 2, 3, ... até esgotar o tempo. Parece desperdício, mas como a árvore cresce exponencialmente, as iterações anteriores custam pouco (~1/b do total). Em troca: (a) controle de tempo, (b) o melhor lance da iteração anterior e a TT ordenam a próxima (a PV vai primeiro), (c) resposta sempre disponível. Dificuldade: 1.

### 5.4 Aspiration windows
Na iteração `d`, busca com janela estreita `[s-δ, s+δ]` em volta do score da iteração `d-1` (δ ≈ 15–50 cp). Se falhar (score fora da janela), alargue (δ dobra) e refaça. Janela estreita gera mais cortes. Ganho [fonte: kevlu8] ~17 Elo no blog dele; [estim.] 5–20 Elo em geral. Dificuldade: 2.

### 5.5 Principal Variation Search (PVS / NegaScout)
Busque o primeiro lance com janela cheia e os demais com janela nula `(-α-1, -α)`. Se algum "falha alto", refaça com janela cheia. Rende [estim.] ~10–20 Elo sobre alpha-beta puro quando a ordenação é boa. Dificuldade: 2.

### 5.6 Quiescence search (qsearch)
Corrige o **efeito horizonte**: a busca não pode terminar no meio de uma troca (ex.: depois de DxP sem ver PxD).

```python
def qsearch(pos, alpha, beta):
    stand = evaluate(pos)               # "stand-pat": a opção de não capturar
    if stand >= beta: return beta
    alpha = max(alpha, stand)
    for m in captures_ordered(pos):     # só capturas (+ promoções; xeques opcionais)
        pos.make(m); s = -qsearch(pos, -beta, -alpha); pos.unmake(m)
        if s >= beta: return beta
        alpha = max(alpha, s)
    return alpha
```
Melhorias: delta pruning (cortar capturas que não recuperam a diferença até α) e SEE (Static Exchange Evaluation) para pular capturas perdedoras. Ganho: [estim.] centenas de Elo (é essencial; sem ela a engine joga muito mal). Dificuldade: 2.

### 5.7 Tabela de transposição (TT)
Hash `Zobrist % N → entrada`. A mesma posição surge por ordens de lances diferentes.

Conteúdo (CPW): chave/assinatura, melhor lance, profundidade (draft), score, tipo de nó (exato, limite inferior = nó de corte, limite superior = nó "all") e idade.

Uso: se a entrada tem `depth >= depth_atual` e o limite é utilizável (exato; ou inferior com score ≥ β; ou superior com score ≤ α), retorne o score. Mesmo sem corte, o melhor lance armazenado vai primeiro na ordenação. CPW cita que no Stockfish ~75% dos cortes em posições com hash move vêm do próprio hash move.
Cuidados: ajuste scores de mate pelo ply ao guardar e ao ler; a TT em PV nodes pode distorcer a PV; use esquema de substituição (depth-preferred + always-replace, ou buckets e idade).
Ganho: [estim.] +50 a +100 Elo em engines amadoras, mais em finais. Dificuldade: 3.

### 5.8 Ordenação de lances
Ordem típica: (1) hash move; (2) capturas boas ordenadas por **MVV-LVA**; (3) killers; (4) lances quietos por history; (5) capturas ruins (SEE < 0).

- **MVV-LVA** (Most Valuable Victim – Least Valuable Attacker): `score = 10*valor(vítima) - valor(atacante)`. PxD vai antes de DxP.
- **Killer heuristic**: guarda por ply 1–2 lances quietos que causaram corte β em outros ramos do mesmo nível e os tenta cedo.
- **History heuristic**: `history[peça][casa_destino] += depth²` quando um lance quieto causa corte. Usa como pontuação de lances quietos (com "gravity" para evitar saturação).
- Ganho: [fonte: kevlu8] ~50 Elo para o conjunto MVV-LVA + killers + history + counter-move em engine já existente. Em engine sem nenhuma ordenação o ganho é muito maior (alpha-beta quase não corta). Dificuldade: 2.

### 5.9 Null-move pruning (NMP)
Se for sua vez, "passe" (lance nulo) e busque a profundidade reduzida `d-1-R` com janela nula em β. Se mesmo assim o score ≥ β, corte (devolva β), pois passar é quase sempre pior que o melhor lance real.

```
if depth >= 3 and not in_check and static_eval >= beta and tem_peças_não_peões(lado):
    make_null(); s = -ab(pos, depth-1-R, -beta, -beta+1); unmake_null()
    if s >= beta: return s   # R = 2 ou 3 (comum: 3 + depth/3)
```
Perigo: **zugzwang** (finais de reis e peões) em que passar seria o melhor lance, pois ali a hipótese falha. Por isso desativa-se NMP sem peças maiores, e há a "verification search" como remédio. Ganho: [estim.] +50–100 Elo em engines de médio porte. [fonte: kevlu8] só ~8 Elo no caso dele, já que reverse futility e LMR ocupavam parte do ganho. O ganho de NMP depende bastante do resto. Dificuldade: 2.

### 5.10 Late Move Reductions (LMR)
Lances tardios na ordenação raramente são o melhor. Busque-os com profundidade reduzida e refaça com profundidade cheia só se falharem alto. Fórmula comum (exemplo de CPW, Obsidian): `R = 0.99 + ln(depth)·ln(nº_lance)/3.14`. Reduz menos em xeque, killers, capturas, PV. Torna o fator de ramificação efetivo < 2. Ganho: [estim.] +100 a +150 Elo (uma das maiores melhorias desde 2005, popularizada por Fruit/Glaurung). Dificuldade: 3 (afinar parâmetros é a parte difícil).

### 5.11 Extensões (check extension)
Se o lance dá xeque, estenda `+1` ply: `if in_check: depth += 1`. Evita perder táticas de xeque no horizonte. Ganho: [estim.] +10 a +30 Elo. Cuidado com explosões da árvore (limitar a extensão por ply total). Dificuldade: 1. Outras: extensão singular (Stockfish), recaptura, peão na 7ª.

### 5.12 Outras podas simples (para saber que existem)
Reverse futility / static null move (~15 Elo [fonte]); futility pruning (~10 Elo [fonte]); razoring; late move pruning; SEE pruning; internal iterative reduction. Cada uma dá de poucos a ~20 Elo e todas se medem com SPRT.

### Ordem sugerida de implementação (Elo cumulativo aproximado, [estim.])
negamax+alpha-beta+ID → qsearch → TT+ordenação por hash move → MVV-LVA/killers/history → PVS → check extension → NMP → LMR → aspiration → podas de futilidade.
Um conjunto completo no estilo "Fruit/TSCP avançado" chega a ~2500–2800 Elo CCRL em C/C++. Engines top (Stockfish) passam de 3600 com NNUE.

---

## 6. Avaliação clássica

Retorna centipeões (cp, 100 cp ≈ 1 peão) do ponto de vista do lado a jogar.

### 6.1 Material
Valores clássicos: P=100, N=320, B=330, R=500, Q=900 (tradução comum; Kaufman refina). O material sozinho já dá uma engine fraca porém funcional. Par de bispos: +30 a +50 cp. Dificuldade: 1.

### 6.2 Piece-Square Tables (PST)
Tabela 64 valores por tipo de peça, bônus/penalidade por casa. Exemplo: cavalo central +, cavalo na borda −, peão avançado +. Rei tem PST de meio-jogo (abrigado) e de final (centralizado). Essa é a primeira grande melhoria sobre material puro. Ganho [estim.] +200 Elo sobre material puro. Tabelas conhecidas: "Simplified Evaluation Function" (Tomasz Michniewski), disponível na CPW. Dificuldade: 1.

### 6.3 Estrutura de peões
- Peões dobrados (−), isolados (−), atrasados (−).
- Peões passados (+ crescente com a casa avançada, e + se o rei adversário está longe).
- Cadeias e peões protegidos (+).
- Normalmente cacheados numa **tabela de peões** (hash só dos peões), pois mudam pouco. Ganho [estim.] +30 a +80 Elo. Dificuldade: 2.

### 6.4 Segurança do rei
Escudo de peões à frente do rei, tempestade de peões adversários, número e peso de peças atacantes na zona do rei (tabela de "attack units" não linear), colunas abertas ao lado do rei. Ganho [estim.] +30 a +60 Elo, mas é fácil superavaliar. Dificuldade: 3.

### 6.5 Mobilidade
Número de casas pseudo-legais (ou seguras) por peça, ponderado: `bônus = peso[tipo] * (mob - mob_média)`. Bispo/torre/dama se beneficiam mais. Ganho [estim.] +30 a +60 Elo. Bonus: torre em coluna aberta/semiaberta, torre na 7ª, cavalo em posto avançado. Dificuldade: 2.

### 6.6 Tapered eval (interpolação meio-jogo/final)
Calcule `fase` pelo material restante (Pesos do Fruit/CPW: N=1, B=1, R=2, Q=4; total 24).

```
phase = min(24, 1*(N+B) + 2*R + 4*Q)          # 24 = meio-jogo pleno, 0 = final
score = (mg_score * phase + eg_score * (24 - phase)) / 24
```
Evita saltos bruscos de avaliação na transição de fase e permite duas tabelas (PST de rei, peões passados) com pesos diferentes. Ganho [estim.] +30 a +60 Elo. Dificuldade: 2.

### 6.7 Tuning
Tuning automático dos pesos: **Texel tuning** (minimiza erro logístico `Σ (resultado − sigmoid(K·eval))²` sobre milhões de posições de partidas) ou SPSA/CLOP via jogos. O blog de referência [fonte] cita ~30 Elo do SPSA. Dificuldade: 3 a 4. Boa conexão com seu background matemático.

### 6.8 NNUE
Fora do escopo "clássico" e coberto em outro relatório. Basta saber que Stockfish 12+ substituiu a avaliação manual por uma rede neural pequena e eficientemente atualizável, ganhando cerca de +80 Elo ou mais na época (o blog [fonte] cita +80 Elo só para "king input buckets" numa rede própria).

---

## 7. Livros de abertura e tablebases

### Livros de abertura
- **Polyglot (.bin)**: formato binário com entradas (chave Zobrist-Polyglot 64 bits, lance 16 bits, peso, learn). Busca por bissecção. Biblioteca `chess.polyglot` do python-chess lê e escreve.
- Fontes de livros: coleções gratuitas (Cerebellum, Titans, Gm2001 etc.). O livro economiza tempo e evita aberturas fracas. Ganho [estim.] +30 a +60 Elo em torneios contra engines sem livro, menos contra um humano. Dificuldade: 1 (usar), 2 (gerar do PGN por frequência/resultados).
- Alternativa: tabela de aberturas EPD aleatórias para testes (fundamental para SPRT, para variar as partidas).

### Tablebases Syzygy (Ronald de Man) [verificado em CPW]
- **WDL** (.rtbw: ganha/empata/perde, sob a regra dos 50 lances), usado **dentro da busca**; **DTZ** (.rtbz: distância até zerar contador de 50 lances/captura/lance de peão), usado **na raiz** para convertê-lo em vitória.
- Tamanhos: 3-5 peças ≈ 939 MiB, 6 peças ≈ 149 GiB, 7 peças ≈ 16,7 TiB (WDL 8,5 TiB + DTZ 8,3 TiB).
- Não se sonda dentro da qsearch. Em SSD o custo na busca é baixo.
- python-chess traz `chess.syzygy` (Python puro, `Tablebase.probe_wdl/probe_dtz`). Para engine em C++/Rust há a biblioteca Fathom.
- Ganho: [estim.] poucos Elo no geral (+5 a +20 em engine forte), mas faz diferença em finais. Útil para quem tem 5 peças (1 GB) sem custo. Dificuldade: 2.

---

## 8. Avaliação honesta de linguagem

### Ordem de grandeza de nós/segundo (1 núcleo)

| Opção | Perft / geração de lances | Busca completa (nps) | Observação |
|---|---|---|---|
| **Python puro** (0x88 ou mailbox) | ~5–50 k nps | ~2–20 k nps [uma engine em Python relata ~6.000 nps; black_numba lista 7.300 nps para a versão pura] | Profundidade 4–5 em segundos. Elo provável 1200–1700. |
| **python-chess como gerador** | ~20–100 k nps (estimativa; não achei medição publicada) | ~10–30 k nps (estimativa) | Boa para validar, prototipar, ler PGN/Syzygy/Polyglot, mas é lenta para uma busca competitiva. Usa bitboards de `int` Python e objetos `Move`. O custo do `push/pop` e `legal_moves` domina. |
| **Python + numba (njit, arrays NumPy)** | ~1,5 M nps de perft [black_numba, medido pelo autor] | ~0,3–1,5 M nps | Ganho de ~100–200× sobre Python puro. Exige estilo "C em Python": arrays tipados, sem objetos, sem recursão complicada. Compilação JIT custa segundos no início. Elo possível ~2000–2400. |
| **C++ / Rust** (bitboards + magics) | 50–200 M nps de perft (bulk counting, multi-thread muito mais) | 1–5 M nps por núcleo em engine de avaliação manual; Stockfish ~1–2 M nps/núcleo com NNUE (varia com a CPU) | Padrão da indústria. Elo > 3000 com o conjunto completo. |

As faixas de C++/Rust e de python-chess são estimativas de ordem de grandeza (não verificadas aqui em fonte primária). As de Python puro e numba têm fonte (README do black_numba; um artigo com ~6.000 nps).

### Regra de bolso de Elo × nps
Dobrar a velocidade rende ~+50 a +70 Elo em engines clássicas (ordem de grandeza comum da comunidade [estim.]). Ou seja, Python puro (~10 k nps) perde cerca de 7 "dobros" para C++ (~1 M nps), isto é ~350–500 Elo só de velocidade, além da profundidade menor que atrapalha a eficácia de LMR/NMP/TT.

### Recomendação (aluno de matemática, Python)
1. **Aprender o conceito**: Python puro, em uma engine de ~500 linhas (mailbox ou 0x88 + negamax + alpha-beta + qsearch + PST). Use `python-chess` como oráculo para testar a geração de lances (compare perft e `legal_moves`).
2. **Engine séria dentro do ecossistema Python**: numba (ou Cython). Mantém sua sintaxe, ganha ~100×, e permite iterar com Texel tuning em numpy/pandas.
3. **Engine competitiva**: Rust (ou C++). Menos "friction" do que parece para quem já programa. Sugiro Rust pela segurança de memória e pelo ecossistema (`cargo`, crates de movegen como `cozy-chess`/`shakmaty` para fazer comparação). Mantenha as ferramentas de análise (SPRT, tuning, PGN) em Python.
4. Em qualquer opção: faça integração via **UCI**, rode **cutechess-cli** ou **fastchess** com SPRT e abertura variada, e meça cada recurso. Sem teste estatístico, as estimativas de Elo acima não valem para a sua engine.

---

## 9. Plano de estudo sugerido
1. Perft (0x88 ou bitboards) → bater todas as 6 posições até prof. 4–5.
2. Negamax + alpha-beta + ID + qsearch + material/PST.
3. Zobrist + TT + ordenação (hash, MVV-LVA, killers, history).
4. PVS, check extension, NMP, LMR, aspiration.
5. Avaliação: peões, mobilidade, segurança do rei, tapered.
6. UCI + SPRT + livro Polyglot + Syzygy.
7. Tuning (Texel/SPSA).

---

## Fontes (URLs)
- Perft Results (verificado): https://www.chessprogramming.org/Perft_Results
- Magic Bitboards (verificado): https://www.chessprogramming.org/Magic_Bitboards
- Late Move Reductions (verificado): https://www.chessprogramming.org/Late_Move_Reductions
- Null Move Pruning (verificado): https://www.chessprogramming.org/Null_Move_Pruning
- Transposition Table (verificado): https://www.chessprogramming.org/Transposition_Table
- Syzygy Bases (verificado): https://www.chessprogramming.org/Syzygy_Bases
- Blog "The gruelling road to 2800 Elo" (Elo por recurso): https://lichess.org/@/kevlu8/blog/the-gruelling-road-to-2800-elo/7xyxsA3T
- black_numba (numba, nps): https://github.com/avo-k/black_numba
- Artigo Python vs C++ (~6.000 nps): https://devgem.vercel.app/posts/optimizing-your-chess-engine-python-vs-c-and-tuning-for-speed
- python-chess (issue de desempenho, sem números): https://github.com/niklasf/python-chess/issues/722
- Para aprofundar (não consultados em texto integral nesta rodada; páginas padrão da CPW): https://www.chessprogramming.org/Main_Page, https://www.chessprogramming.org/Alpha-Beta, https://www.chessprogramming.org/Zobrist_Hashing, https://www.chessprogramming.org/Quiescence_Search, https://www.chessprogramming.org/Tapered_Eval, https://www.chessprogramming.org/0x88, https://www.chessprogramming.org/Texel%27s_Tuning_Method, https://github.com/official-stockfish/Stockfish
