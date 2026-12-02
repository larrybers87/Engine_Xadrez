# Perfil da busca: onde o tempo vai (2026-12-02)

Nenhum código de velocidade foi alterado. Medição feita numa **cópia** do crate em pasta temporária,
com contadores de ciclos (`rdtsc`) por categoria; harness em `tools/perfil/`.

- Máquina: Windows 11, Intel i5-10400F (TSC 2904 MHz), release (opt 3, LTO), 1 thread.
- Busca: `search_iterative` (aprofundamento iterativo, quiescência, MVV-LVA), profundidade fixa.
- 5 posições: inicial (prof. 7), kiwipete (5), final de torres (9), tática "posição 4" (5),
  meio-jogo (6). 5 repetições cada; 100,2 M de nós no total.
- Velocidade sem instrumentação: **1,75 M nós/s** no agregado (11,48 s para 20,04 M nós por
  rodada, ≈1664 ciclos/nó). Com instrumentação: 1,29 M nós/s (+35% de tempo).

## Metodologia e erro

Cada função "folha" (geração, make/unmake, is_attacked, avaliação, ordenação, empate) abre um escopo
que cronometra de forma **exclusiva** (o tempo de uma função aninhada não entra na de fora); o que
sobra é "resto" (laços da busca, `Game`, cópia de listas). Um escopo vazio custa 38 ciclos e há
≈17,5 escopos por nó, então o bruto distorce as funções pequenas. Correção aplicada: subtrair 19
ciclos por chamada de cada categoria (metade do custo do escopo cai dentro dela) e o restante do
"resto".

| Categoria | Bruto | **Corrigido** | Chamadas/nó |
|---|---|---|---|
| Ordenação (MovePicker, filtro e ordenação MVV-LVA da quiescência) | 22,1% | **≈30%** | 1,1 |
| `is_attacked` (legalidade e xeque) | 18,6% | **≈20%** | 5,1 |
| make/unmake | 20,2% | **≈17%** | 9,4 |
| Resto (laços da busca, `Game`, listas) | 24,0% | **≈13%** | n/a |
| Geração pseudo-legal | 7,3% | **≈10%** | 0,4 |
| Avaliação | 6,9% | **≈9%** | 0,9 |
| Checagem de empate | 0,8% | **<1%** | 0,6 |

**Erro esperado.** Entre repetições o desvio é < 0,5 ponto percentual (precisão). A exatidão é
pior: a divisão 50/50 do custo do escopo é uma suposição, e o total corrigido (≈1580 ciclos/nó)
fica 5% abaixo do medido sem instrumentação (1664). Estimo **±4 pontos percentuais** por
categoria, suficiente para ordenar os três primeiros, não para separar o 4º do 5º com certeza.
Por posição, a ordem se mantém, exceto "resto" no final de torres (mais alto, 27% bruto).

## Top 5

1. **Ordenação ≈30%.** O `MovePicker::new` calcula `is_tactical` e MVV-LVA de todos os lances em
   cada nó, e a quiescência filtra e ordena por seleção O(n²) a cada nó.
2. **`is_attacked` ≈20%.** ≈5 chamadas por nó: uma por lance pseudo-legal testado em
   `legal_moves`, mais `in_check`.
3. **make/unmake ≈17%.** ≈9 chamadas por nó, a maioria só para testar legalidade em `legal_moves`.
4. **Resto ≈13%** (incerto, categoria residual).
5. **Geração pseudo-legal ≈10%**, empatada em precisão com a avaliação (≈9%).

Itens 2 e 3 vêm do mesmo desenho: `legal_moves` faz make, `is_attacked` e unmake em **cada** lance
pseudo-legal. **Hipóteses** (não testadas, cada uma exigiria SPRT/nós-por-segundo antes de entrar):
ordenar só quando há captura, evitar make/unmake na legalidade (máscaras de cravada/xeque),
avaliação incremental. A avaliação (≈9%) não é o gargalo hoje; com NNUE isso muda.
