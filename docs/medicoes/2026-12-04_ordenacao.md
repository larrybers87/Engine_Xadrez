# Killers e history: SPRT contra o campeão nullmove

Data: 2026-12-04. Branch `exp/ordenacao`. Código em `bd6a3fa` (`feat(search)`); ferramentas em `bf8d352` e `b500f97`.

## O que é

Antes: lance da TT/iteração anterior, capturas por MVV-LVA, quietos na ordem do gerador (nota 0).
Agora, entre as capturas e o resto dos quietos:
- **Killers**: 2 lances quietos por ply que causaram corte beta (notas 90.000 e 89.999).
- **History**: tabela por cor/de/para. Bônus `min(depth², 1600)` no lance quieto que corta; malus igual nos quietos tentados antes dele; atualização com "gravidade" (`h += b − h·|b|/16384`), saturada em 16.384.
- Tudo abaixo do lance da TT e das capturas (sem SEE: capturas ruins ainda vêm antes dos killers). A tabela vale por busca (`go`), não entre jogadas. `Control::no_ordering` desliga, só para testes.

## Testes

- `engine/tests/ordenacao.rs`: mesmo valor de raiz com e sem a ordenação em 66 posições, profundidades 1 a 4, sem TT e com TT estrita (null-move ativo nas duas pontas): 0 divergências. Nós nesse conjunto: 3.982.644 → 3.469.731 (−13%).
- `pre_push` limpo (fmt, clippy, `cargo test --no-fail-fast`, ruff, pytest); `mates.rs` passa.

## Custo em nós (`tools/medir_nos.py`, 30 posições aleatórias, seed 5)

O medidor reproduz exatamente os números anteriores (xeque 55.004.415 e 5,53; nullmove 22.166.635 e 6,17).

| | `nullmove` | `ordenacao` | razão |
|---|---|---|---|
| Nós somados em `go depth 7` | 22.166.635 | 17.208.683 | **0,78x** |
| Profundidade média com `go nodes 300000` | 6,17 (min 5, máx 8) | 6,37 (min 5, máx 8) | +0,20 |

## SPRT

Por tempo, 8+0.08, [elo0=0, elo1=5], α=β=0,05 (limites ±2,944), candidato contra `nullmove`, `8moves_v3` em ordem (16 plies), concorrência 5, fastchess v1.8.3-alpha, i5-10400F. Lotes de 200 pares somados (`tools/sprt_lotes.py`, `start=N`, sem `-sprt` interno; pentanomial lida do PGN; regra de parada avaliada ao fim de cada lote), limite de 1200 pares. Comando:

```
python tools/sprt_lotes.py --nome ordenacao --campeao tools/bin/campeoes/nullmove.exe \
  --candidato tools/bin/campeoes/candidatos/ordenacao.exe --elo0 0 --elo1 5 --tc 8+0.08 \
  --lote 200 --max-pares 1200 --concurrency 5 --log docs/medicoes/2026-12-04_ordenacao_lotes.jsonl
```

| Lote | Pentanomial do lote | Acumulada | Pares | LLR | Elo | IC95 | CPU antes | Duração |
|---|---|---|---|---|---|---|---|---|
| 1 (aberturas 1–200) | [12, 21, 63, 52, 52] | [12, 21, 63, 52, 52] | 200 | 1,859 | +99,0 | [+69,5, +130,0] | 11,1% | 29,3 min |
| 2 (aberturas 201–400) | [11, 25, 61, 54, 49] | [23, 46, 124, 106, 101] | 400 | **3,693** | **+96,2** | **[+75,3, +117,7]** | 4,2% | 29,3 min |

**H1 aceita com 400 pares.** Sem abortos da trava. Dados brutos por lote: `2026-12-04_ordenacao_lotes.jsonl`.

## Binários e dados

- Commit do candidato: `bf8d352` (código de busca idêntico ao de `bd6a3fa`; o que mudou depois são ferramentas).
- `cand.exe` (ordenacao) SHA-256 `0ffb4719240fd8dab04f05dcb6a554fbc73fe97ea6d75967f76622c2246df6b3`.
- `camp.exe` (nullmove) SHA-256 `30793279de2851e489b4dc29e0c9d415d35047e55ebe44495a37f3b7d69c3e01`.
- fastchess `a7aa6762058e1f699809e9f3d1a35b609e90dbb2c3dde32d99099d641780eb9b`.
- PGNs (fora do git): `C:\xadrez_bin\exp\ordenacao\`; comprimidos em `C:\xadrez_bin\backup_artigo\ordenacao.zip`, com SHA-256 em `docs/artigo/manifesto_pgns.txt`.
- Conferência de duplicação (800 jogos): 800 partidas inteiras distintas e 400 aberturas (16 plies) distintas.

## Leitura

- +96 Elo em self-play é muito, para uma ordenação que reduziu 22% dos nós e ganhou 0,2 ply. **Self-play infla** (a TT deu +205 em self-play e bem menos contra o Stockfish), e a PVS/xeque/null-move deixaram a busca mais sensível à ordenação. Não separei causas, e não há prova de que killers e history sozinhos valham tanto contra um adversário externo [hipótese]. Falta medir o campeão novo contra o Stockfish.
- Dois lotes parecem estáveis (+99 e +93 por lote), mas a decisão foi tomada ao fim de cada lote, não a cada par; poderia ter cruzado o limite antes.
- Não testei variações (tamanho do bônus, 1 ou 3 killers, history entre jogadas, countermove, SEE).
