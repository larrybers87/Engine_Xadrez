# Medição: nós por segundo da busca (linha de base, sem ordenação)

- **Data:** 02/12/2026
- **Commit medido:** `16abc0a` mais o comando `xadrez search` (ainda não commitado na hora da medição)
- **Máquina:** Intel Core i5-10400F @ 2,90 GHz (6 núcleos, 12 threads), Windows 11 Pro. Um único thread. Outros programas abertos; não houve isolamento da máquina.
- **Build:** `cargo build --release` (opt-level 3, LTO)
- **O que roda:** negamax com alpha-beta + quiescência (MVV-LVA só na quiescência), profundidade **fixa 5**, avaliação clássica (material + PST), sem tabela de transposição, **sem ordenação de lances na busca principal**, sem repetição nem 50 lances.
- **Comando:** `xadrez search 5 "<FEN>"`, três repetições por posição.

| # | Posição (canônica) | Nós | Tempo | M nós/s |
|---|---|---:|---:|---:|
| 1 | Kiwipete | 147.183.926 | 110,5 a 111,4 s | 1,32 a 1,33 |
| 2 | Posição 3 (final de torres) | 60.361 | 0,031 s | 1,95 a 1,98 |
| 3 | Posição 4 (promoções) | 103.593.333 | 69,4 a 71,1 s | 1,46 a 1,49 |
| 4 | Posição 5 | 12.999.257 | 7,7 a 8,1 s | 1,60 a 1,69 |
| 5 | Posição 6 | 31.186.463 | 18,6 s (1 repetição) | 1,68 |

Os nós são idênticos entre repetições (busca determinística); só o tempo varia, cerca de 1% a 5%.

## Leitura

- A busca roda a **1,3 a 2,0 M nós/s**, contra 16,6 M nós/s do perft nesta máquina. É esperado: a busca gera todos os lances legais em cada nó (faz e desfaz cada pseudo-legal), recalcula a avaliação do zero e a quiescência gera pseudo-legais. **Não otimizar ainda** (regra 4 do CLAUDE.md): o primeiro ganho vem de ordenar lances, que reduz nós, não de acelerar cada nó.
- **Profundidade 5 em Kiwipete leva 110 s.** É o motivo da prioridade de ordenação de lances e do aprofundamento iterativo com limite de nós.
- Estes números são a **linha de base**; qualquer mudança de busca (Fase 4) compara contra eles em nós para a mesma profundidade e em nós/s.
- A comparação com os 22,8 M nós/s do perft de referência não é entre iguais: perft não avalia nem poda.

## Depois da ordenação de lances (MVV-LVA na busca principal)

Mesma máquina e mesmo comando (`xadrez search 5`), commit com `MovePicker` (capturas em ordem MVV-LVA antes dos lances quietos; melhor lance da iteração anterior primeiro na raiz). **Os valores são idênticos** aos da linha de base (a ordem não muda o resultado da poda): 40, 46, -483, 568 e 35 cp.

| # | Posição | Nós antes | Nós depois | Redução | Tempo antes | Tempo depois | M nós/s depois |
|---|---|---:|---:|---:|---:|---:|---:|
| 1 | Kiwipete | 147.183.926 | 724.404 | 203x | 111 s | 0,52 s | 1,40 |
| 2 | Posição 3 | 60.361 | 15.139 | 4x | 0,031 s | 0,008 s | 1,98 |
| 3 | Posição 4 | 103.593.333 | 110.072 | 941x | 70 s | 0,057 s | 1,94 |
| 4 | Posição 5 | 12.999.257 | 87.635 | 148x | 7,9 s | 0,032 s | 2,78 |
| 5 | Posição 6 | 31.186.463 | 235.763 | 132x | 18,6 s | 0,122 s | 1,93 |

- Uma repetição por posição aqui (os nós são determinísticos; o tempo varia ~1 a 5%, como na tabela acima). A velocidade em nós/s não mudou (ainda 1,4 a 2,8 M): o ganho é todo de **menos nós**, como previsto.
- Isto confirma, com número nosso, a regra de que a ordenação de lances domina nesta fase. **Killers e histórico**: não entram agora. Com Kiwipete a profundidade 5 em meio segundo, o gargalo deixou de ser a ordenação; revisar só se a medição em profundidades maiores pedir (regra 4 do CLAUDE.md).
- Elo: **não medido**. Esta tabela é de nós e tempo, não de força.
