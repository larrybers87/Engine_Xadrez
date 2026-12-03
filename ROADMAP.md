# Roadmap

Fases em ordem. Cada uma tem **entrega**, **critério de pronto** (um teste que passa ou falha) e **o que se aprende**. Não há prazos em semanas: a pesquisa não dá base para prometê-los. Esforço relativo: P (uma ou duas sessões), M (algumas sessões), G (muitas sessões).

Legenda: ☑ feito · ☐ a fazer

## Fase 0. Fundação e pesquisa ☑

- ☑ Pesquisa em sete relatórios (`docs/pesquisa/`).
- ☑ Documentação de visão, arquitetura, matemática, decisões, validação.
- ☑ Módulos de matemática e estatística testados (`analysis/`, `validation/`).
- ☑ Perguntas em aberto respondidas e decisões registradas (D1, D10 a D12).
- ☑ Pasta ligada ao repositório do GitHub, com commits e push na `main`.

**Pronto quando:** `pytest` passa e o primeiro commit está no GitHub. (Cumprido.)

## Fase 1. Tabuleiro e gerador de lances (esforço M) ☑ (em Rust)

**Status:** feita em Rust (`engine/`). Perft bate nas 6 posições canônicas (até profundidade 5 ou 6 nos testes profundos) e `tools/crosscheck_perft.py` concordou com o python-chess em 6.400 posições aleatórias. Baseline: 22,8 M nós/s. Pendente: magic bitboards (só se a medição pedir).

**Entrega original:** posição, FEN, lances legais, fazer e desfazer, hash de Zobrist.
**Pronto quando:** perft bate com os valores de referência nas 6 posições até a profundidade 4 (inicial até 5), e uma comparação aleatória de 10 mil posições contra o python-chess não acha diferença.
**Aprende:** representação de tabuleiro, roque, en passant, promoção, cravadas.
**Dica:** escreva o perft **divide** desde o início. Ele aponta o lance que quebra.

## Fase 2. Busca e avaliação clássica (esforço M) ☑ (em Rust)

**Status (02/12/2026): fechada.** Feito em `engine/src/{eval,search,game,play}.rs`: avaliação material + PST com interpolação, negamax com alpha-beta, quiescência, ordenação MVV-LVA, aprofundamento iterativo com limite de nós, repetição, regra dos 50 lances e material insuficiente na busca, e partida completa no terminal (`xadrez play-random`).

**Medido (critério de pronto):**
- **Mate em 1, 2 e 3 achados.** Mate em 3: 12 posições verificadas pelo python-chess (`tools/gera_mates_em_3.py`), todas com primeiro lance único, achadas com 12.779 a 50.702 nós (limite do teste: 100.000).
- **100 de 100 vitórias e 0 lances ilegais** contra jogador aleatório, em três conjuntos de sementes (20.000 nós por lance, e 2.000 num deles).
- **Busca:** Kiwipete a profundidade 5 em 0,5 s e 724 mil nós; 1,4 a 2,8 M nós/s (ver `docs/medicoes/`).

**Não medido:** a força em Elo (precisa de UCI e fastchess, Fase 3). Os 100/100 provam que joga legal e converte vantagem, não que é forte.

**Entrega:** negamax com alpha-beta, aprofundamento iterativo, quiescência, avaliação por material + PST + interpolação. Joga uma partida inteira sozinha, no terminal.
**Pronto quando:** resolve mate em 2 e em 3 de problemas padrão e vence um jogador aleatório em 100 de 100 partidas.
**Aprende:** por que a ordem dos lances importa, efeito horizonte.

## Fase 3. UCI e infraestrutura de partidas (esforço M) ☑

**Status (02/12/2026): fechada, com uma ressalva.** UCI (`position`, `go`, `stop`, `info`, `Hash`, `Move Overhead`), autojogo com PGN e eventos, `tools/match.py` com estatística pentanomial, `fastchess --compliance` passando nos 40 passos e 80 jogos idênticos entre o fastchess e o nosso runner (`docs/medicoes/2026-12-02_fastchess_vs_runner.md`). **MultiPV não foi implementado** (a Fase 5 e a UI precisam dele); ver pendências em `docs/retomada/`.

**Entrega:** `uci/` completo (position, go, stop, MultiPV, info), scripts em `tools/` que rodam fastchess e calculam Elo e SPRT.
**Pronto quando:** `fastchess --compliance` passa e um match de 200 jogos contra uma versão anterior roda sem travar nem jogada ilegal.
**Aprende:** protocolo de texto, threads, controle de tempo, estatística de matches.
**Painel (D14):** o Observatório web local (lê `runs/<id>/events.jsonl`, esquema em [docs/08_EVENTOS.md](docs/08_EVENTOS.md)) entra aqui, junto do autojogo: partida ao vivo e contadores primeiro; curvas de treino e SPRT em tempo real quando existirem (Fases 7 e 8).
**Observação:** a partir daqui toda mudança passa por SPRT.

## Fase 4. Técnicas de busca, uma por vez (esforço G) (em andamento)

**Status (03/12/2026):** tabela de transposição **aceita e promovida** (SPRT por tempo 8+0.08, [0,10], 115 pares: +205 Elo contra a `fase2`, IC95 [+164, +253]; contra o Stockfish `UCI_Elo` 1800 a engine foi de 49,0% para 58,5%). Em curso: diagnóstico de onde vem o ganho da TT. Próxima: PVS (`exp/pvs`).

**Entrega:** tabela de transposição, ordenação (hash, MVV-LVA, killers, histórico), PVS, check extension, null-move, LMR, aspiration. Cada uma só entra se o SPRT aceitar H1 contra a versão anterior.
**Pronto quando:** o log de SPRT de cada técnica está em `docs/medicoes/`, e a engine ganha pelo menos 300 Elo sobre a versão da fase 2 em teste de 1.000 jogos.
**Aprende:** a técnica por trás de cada ganho e a diferença entre estimativa de blog e medição própria.
**Nota:** D1 já foi decidida (Rust). Medir nós por segundo a cada técnica e comparar com a linha de base de 22,8 M nós/s do perft.
**Método (Larry, 02/12/2026):** cada técnica em uma branch `exp/`, só entra na `main` com SPRT aceito (rejeição também é registrada). Técnicas que mudam a velocidade (TT, poda, ordenação) são testadas **por tempo**; nós fixos só verificam a lógica. A infraestrutura é `tools/experimento.py`. Limites do SPRT: [0, 10] no começo e depois [0, 5], estimativas do Larry e não medições.

## Treinador v0 (depois da Fase 4; proposta, D16)

**Entrega:** CLI `python -m engine_xadrez.treinador` com o ciclo gerar dados → ajustar candidato → SPRT contra o campeão → promover ou descartar. Antes da rede, ajusta parâmetros: Texel tuning da avaliação e SPSA da busca. Campeão em `models/` com manifesto. Desenho em [docs/09_TREINADOR.md](docs/09_TREINADOR.md).
**Pronto quando:** um ciclo completo roda sem intervenção, um candidato é rejeitado pelo SPRT e outro é promovido com ganho medido.
**Depois:** o **botão "treinar" no Observatório** chama o mesmo CLI (depende da aprovação da parte de controle da D16). A NNUE da Fase 7 usa o mesmo ciclo.

## Fase 5. Camada de análise (esforço M)

**Entrega:** `analysis/` completo: classificação de lances com MultiPV, Win%, mapa de calor de controle de casas, decomposição da avaliação por termos (material, estrutura, rei, mobilidade).
**Pronto quando:** dada uma partida em PGN, gera a lista de lances com classe e perda de pontos esperados, e a classe bate com a do Lichess em pelo menos 80% dos lances numa amostra de 5 partidas analisadas por ele.
**Aprende:** como as plataformas classificam lances, e os limites dessas classificações.

## Fase 6. Interface (esforço M)

**Entrega:** app PySide6: tabuleiro, jogar contra a engine, painel de lances fortes (MultiPV, setas), barra e gráfico de avaliação, importar PGN e analisar partida.
**Pronto quando:** dá para jogar uma partida completa contra a engine e analisar uma partida do Lichess com a barra, o gráfico e a lista de lances.
**Aprende:** threads com UI, renderização, comunicação por UCI.

## Fase 7. Dados e primeira rede NNUE (esforço G)

**Entrega:** `data/` (leitura em streaming do Lichess, filtros, formato compacto) e `nn/` (modelo `(768 → H) × 2 → 1` em PyTorch, perda com λ, exportação quantizada), `NNUEEval` na engine com acumulador incremental.
**Pronto quando:** a engine com a rede vence a mesma engine com avaliação clássica no SPRT (H1 aceito).
**Aprende:** esparsidade, quantização, atualização incremental, treino com milhões de amostras.
**Riscos:** o carregamento de dados em Python é o gargalo; o plano é pré-processar para `.npy` com memmap, e comparar com o `bullet`.

## Fase 8. Diagnóstico e ciclo adaptativo (esforço G)

**Entrega:** `diagnose/` (categorias, métricas com IC por bootstrap, ranking de fraquezas), geração de autojogo, ciclo diagnosticar → selecionar → treinar → SPRT → promover, rastreamento de experimentos.
**Pronto quando:** pelo menos dois ciclos completos rodam sem intervenção, um candidato é rejeitado pelo SPRT (prova de que o portão funciona) e outro é promovido com ganho medido.
**Aprende:** esquecimento catastrófico, mineração de exemplos difíceis, por que "treinar mais" nem sempre melhora.

## Fase 9. Força e vitrine (esforço aberto)

- Medição absoluta com gauntlet e relatório com Elo e IC.
- Bot no Lichess (conta nova, só para o bot).
- Livro de aberturas e Syzygy.
- Refinamentos da rede: baldes de rei, baldes de saída, SCReLU.
- Experimento opcional de RL curto para estudo.

## Escada de adversários (meta: jogar contra outras engines e tentar vencer)

Elos abaixo são **estimativas** da trajetória do Leorik (CCRL Blitz) em [docs/pesquisa/07_prior_art.md](docs/pesquisa/07_prior_art.md), não promessas. Só vale o que o nosso gauntlet medir.

| Degrau | Adversário (a medir) | Estimativa de Elo da nossa engine |
|---|---|---|
| E1 | Stockfish com `UCI_Elo` baixo (régua relativa) | 1800 a 2200 (busca + PST) |
| E2 | Versões antigas do Leorik e engines amadoras de Elo CCRL conhecido | 2500 a 2700 (técnicas de busca) |
| E3 | Engines solo com NNUE simples | 3200 a 3300 (NNUE 768→256→1, ~1 bilhão de posições) |
| E4 | Stockfish com `UCI_Elo` alto | difícil; depende de dados e de meses de iteração |

## Mapa de dependências

```
F0 ─► F1 ─► F2 ─► F3 ─► F4 ─┬─► F5 ─► F6
                             │
                             └─► F7 ─► F8 ─► F9
```

F5 e F6 (análise e UI) podem andar em paralelo com F7 (dados e rede) depois da F4.

## Marcos de força (a medir, não prometer)

| Marco | Como se mede |
|---|---|
| M0. Perft correto (Rust) | Fase 1, feito |
| M1. Joga partida legal completa | Fase 2, 0 jogadas ilegais em 100 partidas |
| M2. Supera a versão clássica simples em 300+ Elo | Fase 4, SPRT |
| M3. Elo calibrado em escala conhecida | Fase 9, gauntlet com IC |
| M4. Rede supera avaliação clássica | Fase 7, SPRT |
| M5. Ciclo adaptativo melhora o campeão sem regressão | Fase 8 |

Os números de Elo dos marcos serão preenchidos com medições reais, em `docs/medicoes/`.
