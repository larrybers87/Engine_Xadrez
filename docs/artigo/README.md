# Material para o artigo (LaTeX) sobre o projeto

Decidido pelo Larry em 03/12/2026. **Ainda não iniciado**: não há texto do artigo nem configuração de
LaTeX aqui. Esta pasta só lista o que precisa ser guardado desde já, porque dado que não foi
guardado na hora (binário, versão, máquina) não se recupera depois.

## O que guardar

1. **Dados brutos das medições**: pentanomiais (por lote, quando houver), `docs/medicoes/historico_elo.jsonl`
   e os PGNs de cada SPRT, comprimidos e com checksum SHA-256 (PGNs não vão para o git; o manifesto sim,
   ver `manifesto_pgns.txt` e `C:\xadrez_bin\backup_artigo\`).
2. **SHA do commit e do binário** de cada medição (campeão e candidato). O SHA-256 do binário pode mudar
   com o caminho de build; registrar também o `go depth N` de conferência, como na retomada 10.5.
3. **Versões das ferramentas**: fastchess (hoje v1.8.3-alpha), Stockfish (19) e livro de aberturas
   (`8moves_v3`), com os hashes de `tools/bin/HASHES.txt`.
4. **Máquina**: modelo da CPU (i5-10400F, 6 núcleos físicos; 5 usados nos testes) e da GPU (RTX 3060 12 GB,
   driver e CUDA), memória, sistema operacional e versão. Registrar a carga de CPU antes de cada
   medição por tempo (`cpu_antes_pct`).
5. **Controle de tempo e parâmetros** de cada teste (por exemplo 8+0.08, concorrência, limites do SPRT,
   `Hash`, aberturas e `start`).
6. **Figuras geradas por script** a partir dos dados acima (nunca à mão), com o script versionado e a
   semente fixa quando houver sorteio. Saída em pasta própria; o script deve ser reexecutável.
7. **Lista de fontes** (artigos, wikis, repositórios, relatórios de `docs/pesquisa/`), com URL, data de
   acesso e licença quando houver cópia ou adaptação (ver D9 e D15).

## Regras

- Elo de blog ou literatura é estimativa e entra no artigo como tal; só o que o nosso SPRT mediu é medição.
- Resultados negativos e inconclusivos também entram (rejeições têm log em `docs/medicoes/`).
