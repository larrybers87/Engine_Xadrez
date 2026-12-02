# 07 — Estado da arte / checagem de originalidade (H1, H2, H3) + réguas de Elo

Data da pesquisa: 2026-12-02. Legenda: **[V]** verificada em fonte lida nesta sessão; **[M]** memória (não reverificada); **[I]** inferência minha.
Aviso de método: "não encontrei" significa apenas que as buscas feitas (WebSearch/WebFetch, ~35 consultas/páginas) não retornaram nada; NÃO é prova de ineditismo. Não consegui ler: wiki oficial do Stockfish "UCI & Commands" (página de edição retornada), nenhum PDF completo de Lc0. Rate-limit em 1 fetch.
Injeção/instruções a agentes: **nenhuma página lida continha instruções dirigidas a agentes de IA** (checado em cada fetch; todos reportaram "none").

---
## H1 — Treino dirigido por fraquezas (erro por categoria vs oráculo → reponderar dados → portão SPRT)

### O que existe (peças isoladas)
| Peça | Quem / onde | Resultado | Fonte |
|---|---|---|---|
| Sobreamostragem de posições "surpreendentes" (KL entre prior da política e alvo da busca) | KataGo, David Wu (a partir do run g170, jan–jun 2020) | Texto do autor: "um dos maiores ganhos entre g170 e runs anteriores"; sem Elo quantificado no doc [V]. Sem importance-sampling (peso cheio no gradiente) [V] | KataGoMethods.md |
| Alvos auxiliares (ownership, score) em Go | KataGo, arXiv 1902.10565 | Ablação: remover reduz eficiência; fator de aceleração 1,65x; total das técnicas ≈9,1x [V] | arXiv |
| Filtragem estática de posições "ruidosas" (check, captura, |eval−qsearch|>60cp, |eval−negamax|>70cp) para NNUE | Tan & Medina, UC Riverside, arXiv 2412.17948 (**Xiangqi**, não xadrez) | NNUE ≈ +100 Elo sobre PST; 65% de vitórias; os próprios autores dizem "não provado matematicamente"; poucos detalhes [V] | arXiv |
| Dados com 40k nós/lance melhores que 80k ("dados precisos demais"); amostragem ~10% por jogo, qsearch no fim da PV | AndrewGrant (Ethereal), John Stanback (Wasp) em TalkChess | Relato anedótico, sem tabelas [V] | TalkChess p=941426 |
| Filtrar in-check/captura piora a loss mas melhora Elo; loss ≠ força | dkappe, TalkChess p=952266 | Opinião/experiência, sem números [V] | TalkChess |
| IDEIAS (sem resultados): treinar em posições onde a eval muda muito entre prof. 15 e 20 (dangi12012); remover posições mal avaliadas e retreinar em estágios (towforce) | TalkChess | Nenhum resultado reportado [V] | TalkChess |
| Filtros de posição em trainers (nnue-pytorch: pular check/captura/ posições com melhor lance de captura; bullet: filtros de dado) | Stockfish nnue-pytorch, bullet (jw1912) | Existe como filtro estático, não como ranking de fraquezas por categoria [M] | — |
| Lc0 "diff focus" (reponderar amostras pela diferença política) | lczero-training [M] — **tentei verificar e NÃO consegui** (2 fetches sem menção) | não verificado | — |
| Hard-example mining / curriculum / active learning como técnicas gerais de ML | literatura geral (ex.: Curriculum Learning survey arXiv 2101.10382 apareceu na busca) | não achei aplicação específica a NNUE | arXiv 2101.10382 (só título lido nos resultados) |

### Veredito H1
- **Já existe em partes:** reponderação por "surpresa/erro" existe em self-play de Go (KataGo) [V] e, provavelmente, em Lc0 (diff focus) [M, não verificado]; filtragem estática de posições para NNUE existe [V/M]; ideias informais de "treinar nos erros" circulam no TalkChess [V] sem resultados.
- **Não encontrei:** (i) ranking de fraquezas **por categoria nomeada** (tema tático/fase/tipo de final/estrutura) contra oráculo Stockfish/Syzygy usado para escolher/reponderar dados do próximo ciclo de NNUE; (ii) ligação disso com portão SPRT em ciclo fechado; (iii) ablação publicada (Elo vs treino uniforme) em NNUE de engine amadora. [I] Isso sugere que o *pacote* (categorias interpretáveis + oráculo + SPRT + ablação) pode ser pouco explorado, mas ausência de busca ≠ ineditismo; pode haver trabalho não indexado (Discord de engines, OpenBench, TalkChess profundo).
- **Em aberto / risco:** [I] o ganho esperado é incerto: o sinal "loss ≠ Elo" (dkappe) e "dados mais precisos pioram" (Grant) alertam que reponderar por erro pode piorar a força de jogo mesmo reduzindo a loss de teste. Com RTX 3060 12GB a janela de experimentos é pequena; é preciso ablação controlada (mesma qtd de dados, uniforme vs ponderado) com SPRT ou ≥ alguns milhares de jogos para detectar +5–10 Elo.
- **Posicionamento honesto sugerido:** apresentar H1 como "aplicação/avaliação sistemática de hard-example mining por categorias em NNUE de engine solo", não como invenção; citar KataGo como antecedente.

---
## H2 — Cabeças auxiliares explicáveis (material, segurança do rei, estrutura de peões, mobilidade, ameaças)

### O que existe
- **Probing de conceitos humanos em redes de xadrez (pós-hoc, não multi-task):** McGrath, Kapishnikov, Tomašev, Pearce, Hassabis, Kim, Paquet, Kramnik — "Acquisition of Chess Knowledge in AlphaZero" (PNAS 2022, arXiv 2111.09259). Sondas lineares com penalidade L1 sobre ativações por bloco/checkpoint; conceitos = termos de avaliação do **Stockfish 8** (material, imbalance, king safety, mobility, space, threats, mate/check) + 116 conceitos próprios. Material/espaço emergem ~2k passos; king safety/threats/mobility após ~8k e sobem ~32k; sondas = correlação, não causalidade [V].
- **Probing em engine "mundo-classe" vs avaliação clássica:** Pálsson & Björnsson, IJCAI 2023 (Reykjavik Univ.), "Unveiling Concepts Learned by a World-Class Chess-Playing Agent"; compara a rede com a avaliação manual; sem números no resumo lido [V].
- **Look-ahead em Leela:** Jenner et al. (UC Berkeley), arXiv 2406.00877; patching/atenção/sonda bilinear (92% de acerto no alvo do 3º lance, camada 12) [V]. Sparse autoencoders contrastivos em agentes de xadrez (arXiv 2406.04028, só título visto) [V-título].
- **Explicação por SHAP sobre engine pronta:** Spinnato (Pisa), arXiv 2510.25775 — contribuição por peça com Stockfish 17.1/Leela; resultados qualitativos; **sem cabeças auxiliares** [V].
- **Cabeças auxiliares como regularização (outros domínios/jogos):** KataGo (ownership/score) 1,65x de aceleração [V]. Lc0 tem cabeças de WDL, moves-left [M] — mas não "termos nomeados de avaliação".
- NNUE padrão (Stockfish/bullet/Leorik/Caissa) tem **uma** saída escalar com buckets de saída por contagem de peças [V p/ Leorik/Caissa]; não encontrei NNUE com cabeças de conceitos nomeados.

### Veredito H2
- **Existe:** probing pós-hoc de conceitos nomeados (inclusive exatamente os termos clássicos do Stockfish) [V]; auxiliares multi-task como regularização em Go [V]; explicação por atribuição em engines [V].
- **Não encontrei:** NNUE (ou rede de xadrez) treinada **com** cabeças auxiliares que predizem termos nomeados (material, king safety, mobilidade, ameaças) *e* uso delas na UI como explicação, com medição de Elo (ganho ou perda) e fidelidade. Também não encontrei "concept bottleneck model" aplicado a xadrez de engine (a busca retornou probing e SHAP, não CBM).
- **Em aberto [I]:** (a) efeito no Elo (cabeças podem custar capacidade da rede pequena do NNUE; precisa ablação); (b) fidelidade: a cabeça "prevê o termo" ≠ a eval "usa" o termo (McGrath: correlação, não causalidade) — evitar vender como "explicação causal"; (c) alvos: termos do Stockfish 8 eram HCE removida; hoje precisaria de rótulos derivados (p.ex. de uma HCE própria ou do Stockfish clássico antigo); (d) custo zero em inferência se as cabeças só existem no treino/UI.

---
## H3 — Aprendizado por experiência contra outras engines (arquivo persistente + perfil por adversário + posições no treino)

### O que existe
- **Book learning clássico:** Hyatt/Crafty (result learning + trend learning, ICCA Journal 1999), MChess (Byrne 1996; Hirsch 2001), RomiChess (Sherwin, mimicry) [V, chessprogramming.org/Book_Learning]. Sem números de Elo na página.
- **Árvore persistente analisada profundamente (Cerebellum / Brainfish):** Thomas Zipproth, Brainfish (jul/2016), ~4,4M posições iniciais, minimax sobre posições analisadas, guarda 1–2 melhores lances por nó; cita Buro 1999 [V]. Sem Elo na página.
- **Arquivo de experiência em Stockfish-derivados:** BrainLearn e ShashChess (A. Chessoft/amchess): `experience.exp` com lance, hash, profundidade, score, "performance"; Q-learning "Self"; "Experience Book"; merge de arquivos; só recomendado para controles mais lentos que bullet (>5 min/jogo) por causa de I/O [V]. **Elo medido: nenhum número no README**; autor diz que um algoritmo privado (BrainLearnPro) é "muito mais forte", com gráfico não reproduzido no texto [V]; no TalkChess (dez/2020) amchess afirma que NNUE com learning pode dispensar livro, resultado só em imagem; usuário "Leo" relata nunca ter visto melhora [V].
- **"Kelly's learning":** não encontrei fonte primária descrevendo isso como feature de engine (a busca só trouxe repositórios de Kellykinyama12 — forks MCTS/BrainLearn — e o README do BrainLearn/ShashChess **não menciona Kelly**) [V]. Não confirmo a existência/semântica do termo.
- **Houdini "learn", Lc0 "learning":** não encontrei fonte; Houdini [M] tinha livro/aprendizado próprio, não verificado.
- **Modelagem de oponente:** Carmel & Markovitch (1994, Technion), algoritmo M* com modelo recursivo do oponente (profundidade + função de avaliação); resultados no resumo: ajuda se o modelo for bom, **pode prejudicar se impreciso**; poucos exemplos bastam se o aprendiz tem superset de features [V]; testes específicos em xadrez não aparecem no resumo lido. Contempt: existe em Stockfish/outras [M], ganho de Elo contra oponentes específicos é pequeno/dependente [M, não verificado].
- **Treino em partidas de torneio:** prática comum de usar self-play; posições de jogos contra outras engines no treino — não encontrei como técnica documentada [I].

### Veredito H3
- **Existe, com décadas:** aprendizado de livro por resultado/tendência (Hyatt) [V]; arquivo de experiência persistente em engines abertas (BrainLearn/ShashChess) [V]; árvore de livro profunda (Cerebellum) [V]; modelagem de oponente acadêmica (M*) [V].
- **Resultados em Elo:** não encontrei medições rigorosas e independentes de ganho de Elo dos arquivos de experiência; as evidências são anedóticas/imagens do autor [V]. [I] Em controles rápidos o ganho tende a ser pequeno; o valor vem de repetição contra o mesmo adversário/aberturas (correspondência, torneios longos).
- **Não encontrei:** perfis **por adversário** que alteram escolha de abertura/risco de forma automática com avaliação estatística; nem pipeline que injeta as posições dessas partidas no treino NNUE com portão SPRT. [I] Parte "perfil por adversário" parece menos explorada, mas M* mostra que modelos imprecisos podem piorar — risco real. Desde 2016 existe a infraestrutura (BrainLearn); diferencial seria rigor de avaliação (ex.: ganho medido contra pool fixo com N jogos).

---
## (a) O que torna engines solo competitivas — números com fonte
| Engine | Autor/tempo | Elo | Fonte |
|---|---|---|---|
| **Leorik** (C#) | lithander, dev solo. 2022-02: v1.0 lançada (devlog TalkChess; 2112 CCRL Blitz [V]). Já v0.2.10 ≈ 2164 em blitz 2+1 [V] | Tabela do README (CCRL Blitz / 40/15): 1.0 2112; 2.0 2537/2529; 2.2 2690/2681; 2.4 2831/2799; 2.5 2921/2922; **3.0 (NNUE) 3276/3227**; 3.1 3430/3370; 3.2 3496/3400 [V] | GitHub lithander/Leorik |
| Leorik 3.0 | NNUE 768→256→1 treinada com **bullet** em 622M posições de self-play; "maior parte do ganho sobre 2.5"; 3.1: 640 neurônios, SCReLU, 5,2B posições; 3.2: (768x5→640)x2→1x8, buckets de rei, >6B posições [V] | idem |
| **Caissa** (C++) | M. Witanowski, início "início de 2021", reescrita do zero, trainer CUDA próprio, >20,5B posições de self-play; v0.6 usou net do Stockfish, v0.7 própria [V] | README: CCRL Blitz 3745 (v1.22, 8 CPU), 40/15 3628 (v1.26, 4 CPU); CCRL Chess324 1.25 3749; talkchess CCRL (nov/2025): Caissa 1.23 FRC 4022, Chess324 3770 [V] | GitHub Witek902/Caissa; talkchess p=985668 |
| **Obsidian** (C++) | gab8192 (Gabriele Lombardo, 16 anos na entrevista), repo "development started April 2023"; rede treinada em **dados do Lc0** (não gera dados por hardware limitado), com bullet; 3º em 10+1s em jul/2024 e 3º no SPCC em jan/2025 (afirmação do README) [V] | CCRL: Obsidian 16 = 3793 em Chess324 (lista de out/2025) [V] | GitHub; chessdom; talkchess |
| **Weiss** (C) | TerjeKir, base VICE, 782 commits, compete no TCEC/CCC [V] | CCRL: Weiss 2.0 = 3401 em 40/2 FRC [V] | GitHub; talkchess p=985668 |
**Aviso:** listas CCRL têm escalas/controles diferentes (40/15 "ajustado ao i7 4770k via benchmark do SF10"; sem engine âncora nomeada na página) — números **não** comparáveis entre listas [V].
**Padrão tirado [I]:** (1) NNUE é o salto (≈+350 Elo no Leorik 2.5→3.0); (2) dados de **self-play próprio em bilhões** (Leorik, Caissa) ou dados Lc0 reaproveitados (Obsidian, que cita o hardware limitado como motivo); (3) trainers existentes (bullet) aceleram muito; (4) busca madura (SPRT/OpenBench) — Caissa recebeu OpenBench de terceiros (Witek→Obsidian, créditos no README) [V]; (5) tempo: 1–3 anos de iteração, com a faixa 3000+ vindo com NNUE (Rustic: ~10 meses part-time até a 1ª versão estável, relato de Vanthoor no TalkChess [V]). Tempo total em horas: **não encontrei** número confiável.

## (b) Escada realista de metas de Elo (CCRL Blitz aproximado) — [I] baseada na trajetória do Leorik [V] e nos relatos acima
1. Movegen correto + alpha-beta + qsearch + PST: ~1800–2200 (Leorik 1.0 = 2112).
2. + TT, ordenação (MVV-LVA/killers/history), null-move, LMR, futility: ~2500–2700 (Leorik 2.0–2.2: 2537–2690).
3. + SEE, mobilidade/peões, tuning por Texel: ~2800–2900 (Leorik 2.4–2.5).
4. **NNUE simples (768→256→1, bullet, ~0,6B posições):** ~3200–3300 (Leorik 3.0: 3276 Blitz/3227 40/15).
5. NNUE maior + SCReLU + buckets + mais dados (5–6B): ~3400–3500 (Leorik 3.1–3.2).
6. >3600: dezenas de bilhões de posições, trainer próprio, tuning SPSA, semanas de CPU (Caissa 3.6–3.7k) — improvável com 1 GPU 12GB sem muito tempo [I].
Metas por marco para a engine do Larry: M1 ≈ 2500 (clássica), M2 ≈ 3000 (1ª NNUE), M3 ≈ 3200–3300 (NNUE pytorch/rust com ~1B posições). Convém medir sempre contra um pool com engines de Elo CCRL conhecido (ver (c)). Hardware: RTX 3060 12GB comporta redes pequenas/médias (ex.: 768×N→256–1024); gargalo é geração de dados (CPU) [I].

## (c) Stockfish UCI_Elo / UCI_LimitStrength como régua
- Opção: `UCI_LimitStrength` ativa e usa `UCI_Elo`; sobrepõe `Skill Level` [V — README copiado em forks (gmh5225/chess-Stockfish, e ShashChess citando a seção do Stockfish)].
- Calibração declarada: "calibrada a **60s + 0,6s** de controle e **ancorada ao CCRL 40/4**" [V, mesma fonte]. SF16 (30/06/2023) apenas diz que a opção "foi calibrada" [V, stockfishchess.org/blog/2023/stockfish-16/].
- Mecanismo: Skill ativa MultiPV mínimo 4 e escolhe lance pior com ruído aleatório (`weakness = 120 − 2*level` no código lido, cap = valor de um peão); semente pelo relógio [V — search.cpp lido; o mapeamento Elo→nível não estava no arquivo].
- Faixa: ~1320–3190 [M, não verificada; não consegui ler a wiki oficial/uci.cpp].
- **Limites como régua [I]:** (1) calibrado em um TC (60+0,6) e hardware/threads específicos; fora disso o Elo nominal deriva (TalkChess p=933106 mostra que vantagem do SF varia com threads/tempo/aberturas [V]); (2) ancorado em CCRL 40/4 (escala própria; listas diferem, sem âncora nomeada [V]); (3) o estilo de erro é artificial (lance aleatório entre MultiPV) ≠ erro humano nem de engine fraca → comparações têm viés; (4) incerteza de Elo por jogo grande: usar centenas/milhares de jogos, aberturas variadas, 1 thread, nós ou tempo fixo, e reportar IC. Use como **régua relativa** (curva Elo_nominal×score) e confirme com pool de engines com Elo CCRL conhecido (ex.: Leorik versões; as do CCRL) antes de reportar "Elo absoluto".

---
## Resumo de originalidade (honesto)
- H1: peças existem (KataGo, filtros NNUE, ideias de fórum); **pacote por categorias+oráculo+SPRT não encontrado**.
- H2: probing pós-hoc existe (AlphaZero/Leela); **NNUE com cabeças nomeadas multi-task + UI não encontrado**.
- H3: ideia central **já existe** (Hyatt 1999, Cerebellum, BrainLearn/ShashChess); partes "perfil por adversário + treino NNUE + medição rigorosa" **não encontradas**; ganho de Elo medido de arquivos de experiência: **não encontrei** evidência independente.

## Fontes
- https://arxiv.org/html/2412.17948v1 (Tan & Medina, NNUE dataset, Xiangqi)
- https://github.com/lightvector/KataGo/blob/master/docs/KataGoMethods.md (policy surprise weighting)
- https://arxiv.org/pdf/1902.10565v5 (KataGo, aux. targets 1,65x)
- https://www.talkchess.com/viewtopic.php?p=941426 ; https://talkchess.com/viewtopic.php?p=952266 (dados NNUE, ideias)
- https://arxiv.org/abs/2111.09259v3 ; https://pmc.ncbi.nlm.nih.gov/articles/PMC9704706 (McGrath et al.)
- https://www.ijcai.org/proceedings/2023/541 (Pálsson & Björnsson)
- https://arxiv.org/html/2406.00877v1 (Jenner et al.); https://arxiv.org/html/2406.04028v1 (só título)
- https://arxiv.org/html/2510.25775v1 (Spinnato, SHAP)
- https://www.chessprogramming.org/Book_Learning ; https://www.ChessProgramming.org/Brainfish
- https://github.com/amchess/BrainLearn ; https://github.com/amchess/ShashChess ; https://talkchess.com/viewtopic.php?p=866306
- https://csaws.cs.technion.ac.il/~shaulm/papers/abstracts/Carmel-1994-MAI.html (M*)
- https://github.com/lithander/Leorik ; https://talkchess.com/viewtopic.php?p=921255
- https://github.com/Witek902/Caissa ; https://github.com/TerjeKir/weiss ; https://github.com/gab8192/Obsidian
- https://www.chessdom.com/meet-gabriele-lombardo-author-of-the-chess-engine-obsidian/ ; https://talkchess.com/viewtopic.php?p=957895
- https://talkchess.com/viewtopic.php?p=985668 (CCRL update 22/11/2025) ; https://talkchess.com/viewtopic.php?p=933106
- https://stockfishchess.org/blog/2023/stockfish-16/ ; https://raw.githubusercontent.com/gmh5225/chess-Stockfish/master/README.md ; https://raw.githubusercontent.com/official-stockfish/Stockfish/master/src/search.cpp
- Não lidas (só no resultado de busca): https://arxiv.org/pdf/2101.10382 ; https://github.com/official-stockfish/Stockfish/wiki/UCI-&-Commands
