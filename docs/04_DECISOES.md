# Decisões de projeto

Registro curto de cada decisão, o que foi considerado e por quê. Status: **proposta** (precisa da sua confirmação), **adotada** ou **adiada**.

## D1. Linguagem do núcleo da engine — adotada: Rust desde o início

Você delegou a escolha ("podemos começar em python e ir pra rust, ou rust completo, ou meio a meio, você decide"). Decisão: **meio a meio, com a fronteira no UCI**.

| Parte | Linguagem | Motivo |
|---|---|---|
| Tabuleiro, lances, busca, avaliação (`engine/`) | **Rust** | Velocidade é o que converte rede neural em Elo; Rust dá segurança de memória sem GC e é a língua do `bullet` e de várias engines fortes |
| Treino, dados, diagnóstico, análise, UI, validação | **Python** | Seu domínio, PyTorch, pandas, PySide6; velocidade não é gargalo aqui |
| Contrato entre os dois | Protocolo **UCI** + arquivos | Cada lado pode ser trocado sem tocar no outro |

Por que não "Python primeiro, Rust depois": reescrever o núcleo na fase 4 duplicaria o trabalho, e o perft em Python (~poucos mil nós/s) tornaria a validação lenta demais. Por que não Rust em tudo: perderia as bibliotecas de ML e de UI, sem ganho.

Medido na Fase 1: perft em Rust a **22,8 milhões de nós/s** (release, ray-walking ingênuo, sem magic bitboards). O oráculo Python continua existindo para conferir o Rust (`tools/crosscheck_perft.py`).

Alternativas descartadas: Python puro (5 a 20 mil nós/s, rede inviável), Python + numba (estilo "C em Python", difícil de depurar), C++ (equivalente ao Rust, mas memória manual).

## D2. Tabuleiro: python-chess ou próprio — adotada

`python-chess` como **oráculo** (testes, leitura de PGN, Syzygy, comparação de perft). Gerador de lances **próprio** para a engine, validado contra o oráculo. Motivo: para aprender, precisamos escrever; para confiar, precisamos de uma referência independente.

## D3. Avaliação: clássica primeiro, NNUE depois — adotada

1. Material + PST + interpolação (fase 2). Dá um adversário e uma linha de base.
2. NNUE `(768 → H) × 2 → 1` (fase 7). Conselho do próprio autor do `bullet` para iniciantes: começar com 768 → N → 1, só depois aumentar. Arquiteturas completas do Stockfish "frequentemente custam Elo a quem está começando".
3. Extras só com SPRT a favor: baldes por posição do rei, baldes de saída por quantidade de peças, SCReLU, pareamento.

## D4. Treino: PyTorch próprio ou bullet — proposta

- **PyTorch próprio:** você entende cada linha; combina com sua trilha em IA Aplicada. Gargalo: carregar dados esparsos em Python.
- **bullet (Rust):** muito mais rápido, padrão do campo. Menos didático.

**Proposta:** escrever o treino em PyTorch primeiro (fase 7, para aprender), e comparar com o bullet na fase 8 usando os mesmos dados. Se o bullet for 5× mais rápido, adota.

## D5. Aprendizado: supervisionado + autojogo, não RL puro — adotada

A pesquisa conclui que RL do zero estilo AlphaZero é inviável numa GPU doméstica (anos de compute estimados). O plano usa:
1. Posições do Lichess com avaliação do Stockfish já calculada (418 milhões, CC0).
2. Autojogo da própria engine com busca de nós fixos, para dados novos e específicos.
3. Experimentos curtos de RL só como estudo, nas últimas fases.

## D6. UI: PySide6 — adotada (escopo reduzido pela D14)

> **Nota (D14):** o PySide6 passa a cobrir só a tela de **jogar e analisar** (Fase 6). O monitor de corridas (autojogo, treino, SPRT, Elo) é o Observatório web da D14.

PySide6 (licença LGPL) + `chess.svg` + `pyqtgraph`, empacotável com PyInstaller. Alternativa FastAPI + chessground (a biblioteca de tabuleiro do Lichess) fica registrada caso queira acesso por navegador. Tkinter e Streamlit descartados para o produto final.

## D7. Validação: fastchess e SPRT — adotada

`fastchess` (ou `cutechess-cli`) com aberturas de um livro equilibrado, jogos em pares com cores invertidas e SPRT pentanomial. Todo ganho de Elo citado em blogs é tratado como hipótese até ser medido aqui.

## D8. "Aprendizado contínuo" = ciclos discretos — adotada

Sem atualização online. Ciclo: diagnosticar → selecionar dados → treinar candidato → SPRT contra o campeão → promover ou descartar. Ver [02_ARQUITETURA.md](02_ARQUITETURA.md).

## D9. Licença — adiada

Código e redes de outras engines têm licenças diferentes: Leorik (MIT), bullet (MIT), Stockfish e nnue-pytorch (GPL-3.0), Reckless e Viridithas (AGPL-3.0). **Estudar** código de qualquer licença é livre. **Copiar** trechos obriga a respeitar a licença de origem. Decidir a licença do projeto antes de copiar qualquer coisa.

## D10. Perguntas respondidas pelo Larry

1. **GPU:** NVIDIA RTX 3060, 12 GB de VRAM (driver 621.24, CUDA 13.5). Comporta redes NNUE pequenas e médias e treino em lotes grandes. O gargalo passa a ser **gerar dados** (CPU), não treinar.
2. **Linguagem:** delegada; ver D1.
3. **Meta:** colocar a engine para jogar contra outras engines e tentar vencê-las. Vira a "escada de adversários" do [ROADMAP.md](../ROADMAP.md) e [05_VALIDACAO.md](05_VALIDACAO.md).
4. **Nível no xadrez:** joga, nível amador. A UI precisa explicar lances em linguagem simples.
5. **Aprendizado:** "sempre que der pra pegar as posições, pegue, e a engine deve aprender com o tempo" → decisão D11.
6. **Originalidade:** "algo meu, diferente do que já existe" → ver [07_ASSINATURA.md](07_ASSINATURA.md) e D12.

## D11. Arquivo de posições (data flywheel) — adotada

Toda posição que a engine encontra é guardada: partidas contra outras engines, autojogo, análises na UI e as posições do Lichess. Cada registro: FEN, hash de Zobrist, origem, resultado da partida, avaliação do oráculo (quando houver) e categoria. O arquivo alimenta o ciclo de D8. Formato: Parquet/Arrow em Python; binário compacto para treino. Dados não vão para o git.

## D12. Posicionamento de originalidade — adotada

AlphaZero e Leela Chess Zero existem, e uma engine radicalmente nova que compita com elas não é um objetivo realista numa GPU doméstica. O "algo seu" é um conjunto de **hipóteses testáveis** (H1 a H3 em [07_ASSINATURA.md](07_ASSINATURA.md)), cada uma medida por ablação com SPRT. Resultado negativo também é resultado. Não afirmamos ineditismo: a pesquisa não encontrou as combinações, o que não prova que não existam.

## D13. Ambiente Python: conda-forge com Python 3.12 — adotada

O canal `defaults` do conda não oferece mais Python 3.12 (só versões novas) e falhou ao resolver `pip`. Decisão: `environment.yml` usa `channels: [conda-forge]` e `python=3.12`. Motivo da versão: o PyTorch costuma demorar a publicar builds para Pythons novos, e o treino na GPU (Fase 7) depende dele; o Python 3.14 do sistema ficou de fora por esse risco, **não verificado**. Se o conda-forge falhar, o plano B é `uv` com 3.12. Verificado em 02/12/2026: o env cria, `pytest` (16 testes) e `ruff` passam.

## D14. Observatório: painel web local — adotada (Larry, 02/12/2026)

**Ideia.** Um painel para ver a engine melhorando: partida ao vivo (tabuleiro, barra de avaliação, lances classificados), curvas de treino e erro por categoria (dado da H1), gráfico do SPRT candidato contra campeão, Elo por ciclo com intervalo de confiança e contadores (nós/s, posições, W/D/L).

**Desenho.** A engine e os scripts de treino só **escrevem** `runs/<id>/events.jsonl` (uma linha JSON por evento, esquema em [08_EVENTOS.md](08_EVENTOS.md)). O painel só **lê** esse arquivo. Assim ele funciona com qualquer versão da engine e permite rever uma corrida antiga. Curvas de treino: TensorBoard pode complementar a partir da Fase 7.

**Formato.** Web local (FastAPI e uma página, com chessground do Lichess), acessível também do celular na mesma rede. O PySide6 da D6 fica para jogar e analisar (Fase 6).

**Status.** Adotada. Muda a D6: o PySide6 fica só para jogar e analisar. Nada do painel é implementado ainda; só o esquema de eventos ([08_EVENTOS.md](08_EVENTOS.md)) está definido, e o painel entra na Fase 3, junto do autojogo. Não há o que mostrar antes de existir uma busca que jogue (Fase 3: primeiro autojogo; Fase 7 em diante: treino e SPRT).

## D15. Avaliação clássica inicial: Simplified Evaluation Function — adotada (provisória)

Material (P 100, N 320, B 330, R 500, Q 900) mais tabelas de peça-casa da "Simplified Evaluation Function" de Tomasz Michniewski, Chess Programming Wiki (https://www.chessprogramming.org/Simplified_Evaluation_Function). Em vez da troca binária de tabela do rei, usamos interpolação meio-jogo/final pela fase de material (N=1, B=1, R=2, Q=4; 24 = posição inicial). Implementação em `engine/src/eval.rs`.

**Origem e confiança (regra 5 do CLAUDE.md).** Os números foram digitados de memória e **conferidos por código contra a página em 02/12/2026** (um agente leu a página, e a comparação número a número das 7 tabelas e dos valores de material não achou divergência). Diferenças deliberadas: a página usa rei = 20000 e troca a tabela do rei por regra binária; aqui o rei vale 0 e há interpolação. Licença declarada pelo wiki: CC BY-SA 3.0. São tabelas numéricas curtas, usadas como ponto de partida didático, com a origem registrada aqui e em `eval.rs`; se um dia o projeto for publicado, revisar a compatibilidade com a licença escolhida (D9). Elo desta avaliação: **não medido**; a estimativa da escada (E1) é só hipótese até o SPRT. Serão substituídos por valores ajustados por medição.

## D16. Treinador e controle pelo Observatório — proposta (aguarda aprovação do Larry para a parte de controle)

**Ideia.** Abrir o painel, clicar em "treinar" e o sistema rodar um ciclo contínuo (autojogo, partidas contra o Stockfish e contra outras engines, alternando), mostrar a melhora no fim e manter salvo o "melhor modelo" até então. Desenho detalhado em [09_TREINADOR.md](09_TREINADOR.md). **Nada disto está implementado.**

**Ciclo (antecipa a Fase 8).** gerar dados → treinar/ajustar candidato → SPRT contra o campeão → promover ou descartar, com eventos em `events.jsonl`. Os dados vêm de uma mistura configurável de autojogo, Stockfish em degrau de `UCI_Elo` próximo de 50% de score e outras engines **aprovadas por Larry**. As posições são rotuladas pelo resultado da partida e por avaliação de busca/oráculo, e todas vão para o arquivo de posições (D11).

**Antes e depois da rede.** Antes da Fase 7 não há modelo para treinar: a avaliação é clássica. O ciclo então **ajusta parâmetros**: Texel tuning da avaliação (regressão logística do material e das tabelas contra resultados) e SPSA dos parâmetros da busca. Depois da Fase 7 o mesmo ciclo treina a NNUE. O botão e o painel não mudam.

**Campeão.** Fica em `models/` com manifesto (commit, hash dos dados, configuração, seed, Elo medido e IC), versões antigas preservadas e um ponteiro `champion`. **Nunca se promove sem SPRT aceito.** Perdeu, é descartado, e a rejeição também aparece no painel. Sem esse portão, treinar continuamente costuma piorar a engine sem ninguém notar, e a loss caindo não garante mais Elo.

**Orquestrador.** CLI primeiro (`python -m engine_xadrez.treinador ...`), testável sem navegador. O botão do painel chama o mesmo comando. Etapa de reaproveitamento: o `tools/experimento.py` da Fase 4 é o esqueleto do portão.

**Fases serializadas.** Gerar dados, treinar e medir rodam em sequência, **nunca juntas**: medir força por tempo exige a máquina quieta (D7, docs/05_VALIDACAO.md), e o treino usa CPU e GPU.

**Segurança do botão.** Hoje o Observatório só lê (D14). Um botão que dispara processos abre um risco novo: uma página maliciosa aberta no navegador poderia mandar o servidor local rodar coisas. Salvaguardas obrigatórias:
- só tarefas de uma **lista fixa**, com parâmetros validados (números em faixa, nomes em lista); nada de comando livre, nada de shell;
- POST com **token aleatório por sessão** (gerado ao subir o servidor, entregue só à página servida) em cada requisição que muda estado;
- checagem de `Host` mantida **e** de `Origin`/`Sec-Fetch-Site` nos POST; sem CORS;
- botão de **parar** que encerra a árvore de processos;
- limite de duração e de partidas por execução;
- registro de cada disparo (quem, quando, tarefa, parâmetros).

**Status.** Proposta. A parte de **controle** muda a D14 de "só leitura" para "leitura e controle" e **depende da aprovação do Larry**. O Treinador em linha de comando não depende disso e vem antes.
