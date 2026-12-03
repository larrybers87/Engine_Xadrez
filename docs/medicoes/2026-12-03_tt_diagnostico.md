# Diagnóstico da TT: de onde vem o ganho

Data: 2026-12-03. **Diagnóstico, não é candidata**: as variantes (`exp/tt-diag`, opção UCI `TTDiag`) nunca entram na `main`.
Relatórios individuais: `2026-12-03_tt_diag1.md` e `2026-12-03_tt_diag2.md` (comandos exatos do fastchess, hashes dos binários, máquina).

## Variantes

- Completa (`tt`): corta pela TT e usa o lance da TT na ordenação.
- Variante 1 (`ttdiag1`): **só cortes**.
- Variante 2 (`ttdiag2`): **só lance da TT** na ordenação.

## Nós em profundidade 7 (30 posições aleatórias, seed 5, determinístico)

Valores copiados do resumo de retomada de 2026-12-03 (script não versionado; não foram remedidos hoje).

| Variante | Nós | Redução |
|---|---|---|
| Sem TT (`fase2`) | 155,2 M | – |
| TT completa | 40,1 M | −74% |
| Só cortes | 100,0 M | −36% |
| Só lance da TT | 56,4 M | −64% |

## Força: contra a `fase2`, 8+0.08

Comando (idem para `tt_diag2` com `ttdiag2.exe`):

```
conda run -n engine-xadrez python tools/experimento.py testar --nome tt_diag1 \
  --campeao fase2 --candidato tools/bin/trabalho/ttdiag1.exe --modo tempo --tc 8+0.08 \
  --elo0 0 --elo1 1 --max-pares 100 --concurrency 5 \
  --motivo "DIAGNÓSTICO (não é candidata): variante 1 (só cortes)"
```

Parâmetros: 100 pares fixos (200 jogos), concorrência 5, aberturas 8moves_v3 (16 plies), SPRT [0,1] só como formalidade (não era para decidir). A trava de carga não abortou. Máquina i5-10400F.

| Variante | V/E/D | Pentanomial | Elo | IC95 | Duração |
|---|---|---|---|---|---|
| 1 (só cortes) | 94/48/58 | [5, 14, 41, 20, 20] | +63,2 | [+25,1, +102,9] | 14,3 min |
| 2 (só lance da TT) | 101/54/45 | [4, 14, 29, 28, 25] | +100,0 | [+59,5, +143,2] | 14,1 min |
| Completa (de `2026-12-03_tt.md`, 115 pares) | 153/46/31 | [3, 3, 27, 33, 49] | +205 | [+164, +253] | – |

## Leitura

- Ordem das variantes igual à da redução de nós: lance da TT (+100) acima de só cortes (+63), e a soma das duas (+205) é maior que cada uma. Cada componente sozinho dá menos que a TT completa; **não** é possível dizer se o efeito é aditivo ou sinérgico: os ICs de 1 e 2 se sobrepõem (1: até +103; 2: a partir de +60) e a completa usou 115 pares, não 100.
- Os dois testes pararam inconclusivos pelo SPRT [0,1] (LLR 0,16 e 0,20 de ±2,94) porque o max-pares cortou; o IC é o que vale, não o SPRT.
- Self-play infla o Elo (ver 3.2 do resumo de retomada: contra o Stockfish o ganho da TT foi bem menor). Estes números só comparam as variantes entre si.
- A ordenação atual é só MVV-LVA; parte do valor do lance da TT deve vir daí e pode encolher quando houver killers/history (**hipótese**, não testada).
