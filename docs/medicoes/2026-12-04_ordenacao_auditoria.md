# Auditoria por hash do SPRT da ordenação (killers e history)

Data: 2026-12-04. Pergunta: o binário que jogou os lotes é o que virou campeão, e o commit do squash `680b161` reproduz a lógica testada?

## Binários (SHA-256)

| Arquivo | SHA-256 |
|---|---|
| `C:\xadrez_bin\exp\ordenacao\cand.exe` (usado nos 2 lotes) | `0ffb4719240fd8dab04f05dcb6a554fbc73fe97ea6d75967f76622c2246df6b3` |
| `tools/bin/campeoes/candidatos/ordenacao.exe` (build de `bf8d352`, origem do `cand.exe`) | `0ffb4719240fd8dab04f05dcb6a554fbc73fe97ea6d75967f76622c2246df6b3` |
| `tools/bin/campeoes/ordenacao.exe` (campeão, build de `680b161` na `main`) | `efa01b5d6dc074141cf3292e6146d97f2ed66da940bc5b5b8913620858295030` |

- O binário do SPRT é **byte a byte** o `candidatos/ordenacao.exe` (hashes iguais), mas **não** é byte a byte o campeão: o hash difere, como já ocorreu com o `xeque` e o null-move (o caminho de build entra no binário; o build não é reproduzível). Divergência esperada, não a prova de lógica diferente.

## Código

- `git diff bf8d352 680b161 -- engine`: **vazio** (o diretório `engine/` do squash é idêntico ao do commit testado). As diferenças entre os dois commits são só docs, `tools/` e relatórios.

## Comportamento (`tools/medir_nos.py`, 30 posições, seed 5; determinístico)

| Binário | Nós somados em `go depth 7` | Prof. média com `go nodes 300000` |
|---|---|---|
| `cand.exe` do SPRT | 17.208.683 | 6,37 (min 5, máx 8) |
| `ordenacao.exe` campeão (`680b161`) | 17.208.683 | 6,37 (min 5, máx 8) |
| Relatório do SPRT | 17.208.683 | 6,37 |

Idênticos. **Conclusão:** o campeão tem a mesma lógica de busca que foi testada no SPRT. Limite da prova: 60 buscas em 30 posições, não igualdade de bytes.
