# NNUE em engines de xadrez: guia técnico e prático (pesquisa de 2026-12-02)

> Legenda de confiança: **[F]** = confirmado em fonte primária lida nesta pesquisa; **[E]** = estimativa/conhecimento geral do autor, não confirmado numa fonte lida (verificar antes de depender). As páginas dos repositórios de Pawnocchio, Weiss e Alexandria não detalham a arquitetura; só o que está escrito nelas foi citado.

---

## 1. O que é NNUE

- **NNUE** = "Efficiently Updatable Neural Network". Inventada por **Yu Nasu (2018)** para shogi, integrada ao YaneuraOu em maio/2018; portada para o Stockfish por **Nodchip** (proof of concept no "Stockfish 10" modificado, 2019/2020) e incorporada ao Stockfish oficial no **SF 12 (ago/2020)**. [F: chessprogramming.org/NNUE; nnue-pytorch docs/nnue.md]
- Impacto: fishtest mostrou em ago/2020 que NNUE era ≥80 Elo melhor que a avaliação clássica; ganho total da transição ≈ +100 Elo. [F: chessprogramming.org/Stockfish_NNUE]
- Três princípios de projeto [F]: (1) poucas entradas não nulas, (2) entradas mudam pouco entre avaliações consecutivas, (3) simples o bastante para inferência inteira de baixa precisão. Esparsidade típica de entrada ~0,1%. Meta: milhões de avaliações/s/thread em CPU.
- Por que funciona: a 1ª camada (o "feature transformer", FT) é linear sobre entradas esparsas e é o **único** trecho que pode ser atualizado incrementalmente (a não linearidade vem depois). O resto da rede é minúsculo e roda por avaliação em SIMD inteiro. [F]

## 2. Arquitetura

### 2.1 Forma geral
`FeatureSet[N] -> M*2 -> K -> 1` [F]:
- L0 (FT): linear N→M (esparsa), uma vez por perspectiva (branco e preto). Produz dois **acumuladores** de tamanho M.
- Concatena as perspectivas (lado a jogar primeiro, permitindo ao modelo aprender tempo/tempo-de-lance) → 2M.
- Ativação (ClippedReLU etc.) → L1 densa 2M→K → ativação → L2 K→1.
- Redes rasas de propósito: a maior parte do conhecimento está na 1ª camada.

Redes "simples" de engines pequenas: `(768 -> H)x2 -> 1`, sem camadas ocultas extras (ex. exemplo `simple.rs` do bullet com H=128; Leorik com `(768x5 -> 640)x2 -> 1x8`).

### 2.2 Conjuntos de features (entradas)
| Nome | Definição | Nº de entradas | Observações |
|---|---|---|---|
| **768 / "A"** | (cor, tipo, casa) = 2×6×64 | 768 | Máx. 32 ativas; lance muda ≤4 (média <3). Base de engines pequenas; sem dependência do rei. Recomendação oficial do bullet para iniciantes. |
| **HalfKP** | (casa do *nosso* rei, casa da peça, tipo≠rei, cor) | 64×64×5×2 = 40.960 (SF usa 41.024 por convenção herdada do shogi) | `p_idx = tipo*2+cor; idx = casa + (p_idx + rei*10)*64`. Mexer o rei força **refresh** completo do acumulador daquela perspectiva. FT ≈ 10,5 M pesos (~20 MB quantizado). Usada no SF 12 e 13. |
| **HalfKA** | como HalfKP, mas incluindo reis | 64×12 por casa de rei = 768 por casa | |
| **HalfKAv2** | funde os dois "baldes" de rei em um (os reis nunca coincidem) | 64×11 = 704 por casa de rei (~8% menor) | Fatorização precisa do subconjunto A de 768. |
| **HalfKAv2_hm** | espelhamento horizontal: rei sempre nas colunas e–h | metade das casas de rei → FT pela metade | Em uso no SF desde ago/2021; perda de força "dificilmente mensurável". |
| **Full_Threats** (SF 18) | features de **ameaça** (peça atacante × peça atacada), em cima de HalfKAv2_hm, espelhadas | + muitas | Remove redundantes (atacante cujo conjunto de ataque é subconjunto do alvo, rei-rei, pares de mesmo tipo duplicados). Pesos do FT em i8 → menos banda de memória (bom em ARM). |
| **PP_3Wide** (SF 19 / SFNNv16) | pares de peões em colunas iguais/adjacentes | índice de par: `hi*(hi-1)/2 + lo`, 48 ids de peão por cor | Pesos i8. Remove ataques peão-peão de Full_Threats. |
| **K32Q2 / K32H3** (dev, out–nov/2026) | substituem HalfKAv2_hm; 32 baldes de rei, etc. | – | Ver histórico de arquiteturas (§7). |

Técnicas comuns em engines não-Stockfish [F: chessprogramming.org/NNUE]: **king input buckets** (pesos escolhidos pela região do rei; cruzar fronteira = refresh), **espelhamento horizontal**, **factorizer** (feature virtual sempre ativa, fundida nos pesos ao exportar; ajuda baldes esparsos), **output buckets** (peso de saída escolhido por nº de peças; ex. Leorik 8, Berserk 16 baldes de rei), **pairwise multiplication** (metade da largura; permite acumuladores maiores), **LayerStacks** (Stockfish: 8 subredes escolhidas por `(nº_peças-1)/4`, ver §2.4).

### 2.3 Ativações [F]
- **ClippedReLU (CReLU)**: `min(max(x,0),1)`. Em int: saturação em 0..127 (SF; saída int8) ou 0..QA (255 nas engines).
- **SCReLU** (squared CReLU): `clamp(x,0,1)²`. Descrita como a mais prevalente/forte nas engines não-Stockfish, mas exige SIMD feito à mão (esquema de Lizard: multiplica o peso *depois* do clip e *antes* de elevar ao quadrado, mantendo tudo em mults de 16 bit; entradas <256, pesos clipados ~127).
- **Product pooling / pairwise** (introduzido no Stockfish): recebe 2 entradas e multiplica; aumenta capacidade em vez de só reduzir dimensão.
- **Quantmoid4**: aproxima `sigmoid(4x)` por quadráticas por partes (só add/mul/shift), saída em [0,126].

### 2.4 Camadas densas / "layer stacks" no Stockfish
- Selecionadas por contagem de peças: 8 subredes, `bucket=(piece_count-1)/4`. Dimensões documentadas no wiki: L1=256, L2=32, L3=32 (exemplo didático; as redes reais têm L1 do FT muito maior, ver §7) [F]. Na GPU, todas as pilhas são computadas como uma linear grande (32×8=256 saídas) e depois se faz *gather* por posição.
- Em dev (SFNNv18–v20, out–nov/2026): pilhas expandidas de 8 para 32, seleção também por layout de peões e contagem de peças não-peão. [F: nnue_architecture_history]

### 2.5 Quantização [F: nnue-pytorch docs/nnue.md]
**Stockfish:**
- FT: acumulador **int16**, saída int8 após ClippedReLU (0..127). Pesos/bias × 127 (a partir do SFNNv10: escala 255 no FT).
- Camadas lineares: entradas int8, pesos int8, acumulação **int32**, bias int32. Escala de peso `s_W = 64` (potência de 2: divisão vira shift) → peso float máx. 127/64 ≈ 1,98; passo 1/64.
- Regras: bias × (s_A·s_W); pesos × s_W; saída ÷ s_W. Última camada ainda × s_O (SF produz ≈ ±10000).
- Overflow: escolher esquema em que nenhuma combinação válida de features ativas estoure o tipo. Pesos devem ser *clampados durante o treino* ao intervalo representável.
- Inferência AVX2: `maddubs`+`madd` (ou VNNI `dpbusd`), 4 linhas de saída por iteração; entrada esparsa pós-CReLU (~15% densa) usa `cmpgt+movemask+lsb`.

**Engines não-SF (bullet):** padrão `QA=255` (FT e bias do FT, int16), `QB=64` (pesos de saída), bias de saída com `QA*QB`; saída final dividida e multiplicada por `SCALE` (~400). Tudo em i16 com acumulação i32. [F: examples/simple.rs]

## 3. Atualização incremental do acumulador [F]

- **Refresh**: copia o bias e soma a coluna de pesos de cada feature ativa (custo ~ nº de peças).
- **Update**: copia o acumulador do ply anterior, **subtrai** colunas das features removidas, **soma** as das adicionadas. Lance quieto: 1 add + 1 sub; captura: 1 add + 2 sub; roque: 2 add + 2 sub (chessprogramming).
- Em float o erro acumula, então guarda-se o acumulador na pilha de busca (copy-make, sem "desfazer"); em inteiro a atualização é **exata**.
- Medida do SF17dev: desligar update incremental derruba ~46% de nps ≈ −67 Elo no LTC. [F: Stockfish wiki Useful-data]
- Otimizações de engine (Cosmo Bobak, "NNUE Performance Improvements"): **lazy updates** (só aplica quando `evaluate()` é chamada), **fused updates** (um passe para todos os add/sub), **Finny tables / refresh tables** (cache de acumulador por balde de rei; ao trocar de balde, atualiza o cache pela diferença em vez de reconstruir), registradores SIMD mantidos ao longo das somas, SCReLU SIMD estilo Lizard. [F]

## 4. Como se treina

### 4.1 Dados rotulados
Cada amostra: posição (FEN/estrutura compacta), **score** da busca (cp, visão das brancas ou do lado a jogar) e **resultado do jogo** (1/0,5/0). Fontes:
- **Autojogo da própria engine** com busca fixa (nodes/depth rasos), com aberturas de livro ou, mais recente, sem livro (Viridithas 8+). Esquema comum nos engines-hobby: "treina zero-knowledge a partir de pesos aleatórios", gera dados, treina, repete (Stormphrax, Pawnocchio, Leorik, Viridithas).
- **Rescoring** de posições (ex. Lichess Elite) com a própria engine em profundidade baixa (Viridithas).
- **Dados de Lc0** (licença ODbL): Alexandria declara usar; o Stockfish recomeçou a treinar com **mais de 100 bilhões de posições com avaliação do Lc0** (SF 18) e **centenas de bilhões re-pontuadas por rede Leela forte** (SF 19). [F]
- Dados de partidas do fishtest (PGNs LTC) estão em Hugging Face: huggingface.co/datasets/official-stockfish/fishtest_pgns (usados em análises, não descritos como dado de treino).

Filtros usuais (exemplo do bullet para binpack do SF): descartar `ply < 16`, posições em xeque, `|score| > 10000`; idealmente também descartar capturas/lances táticos ("quiet" filter) porque o score da busca estática de uma posição tática é ruidoso.

### 4.2 Função de perda [F: docs/nnue.md; bullet examples]
- Score cp é mapeado a "espaço WDL" por `sigmoid(cp / K)`; **K ≈ 400** no Stockfish (código de exemplo 410); bullet usa `SCALE=400`. (Ajustar K aos seus dados: K pequeno = rede mais "decisiva".)
- Alvo = `λ · sigmoid(score/K) + (1-λ) · resultado`. Bullet `simple.rs`: **λ constante 0,75** no WDL do *resultado* (parametrização do bullet: "wdl" = peso do resultado). Convenção do nnue-pytorch: `lambda_` pesa o **score** e `(1-lambda_)` o resultado; cuidado ao comparar receitas, as convenções são invertidas.
- Interpolação pode ser feita antes ou depois do sigmoid.
- **MSE** no espaço WDL (`(p - alvo)²`) ou **cross-entropy** (eps=1e-12). O SF usou expoente **2,6** na perda (`|p-alvo|^2.6`); expoente maior favorece precisão sobre acurácia. Bullet: `output.sigmoid().squared_error(target)`.
- Otimizador: **AdamW** (bullet; pesos clipados a [-1,98, 1,98] por padrão para casar com QB=64). LR inicial 1e-3 com decaimento escalonado (StepLR ×0,1 a cada 18 superbatches em `simple.rs`; cosseno/ruído também comuns).
- **Factorizer** (só no treino): pesos virtuais compartilhados entre casas de rei, fundidos na exportação; acelera a convergência inicial e pode ser removido depois.
- **QAT** (Quantization-Aware Training): usado no SF 19 para treinar já considerando os arredondamentos. [F: blog SF19]

### 4.3 Ferramentas
| Ferramenta | Linguagem | Nota |
|---|---|---|
| **nnue-pytorch** (official-stockfish) | PyTorch + loader C++ | Trainer oficial do SF; GPL-3.0; 685 commits. Docker (`run_docker.sh`) CUDA 12.x ou ROCm 6.4.3; CPU só para teste; Apple Silicon via conda + MPS. Scripts: `train.py`, `easy_train.py`, `serialize.py` (.ckpt→.nnue), `run_games.py` (c-chess-cli + ordo). |
| **bullet** (jw1912) | Rust, backends CUDA/ROCm(HIP)/Metal | Mais adotado em 2025 segundo chessprogramming. MIT. Quase todas as engines novas (Viridithas ≥11, Leorik, Alexandria atual, Stormphrax, Reckless, Pawnocchio). Exemplos em `examples/` (`simple.rs`, `progression/`), docs em `docs/`. |
| **Marlinflow** (dsekercioglu) | PyTorch | Antecessor; usado nas primeiras redes de Viridithas e Stormphrax. |
| **Grapheus** (Luecx) | CUDA/C++ | Usado em Berserk. Sucessor de CudAD/trainers do Koivisto (CudAD ainda aparece nas redes antigas do Alexandria). |
| Outros citados | | NNTrainer, Starway (chessprogramming). |

Conselho oficial do bullet para iniciantes [F]: começar com 768 → N → 1; só depois aumentar o 1º layer (≥1024 antes de adicionar camadas); "cautela com arquiteturas do Stockfish — frequentemente custam Elo a quem está começando"; adicionar complexidade incrementalmente, medindo Elo a cada passo.

### 4.4 Formatos de dados
- **.binpack** (Stockfish, Rust/C++ `sfbinpack`): armazena partidas inteiras (cadeias de lances + scores) com compressão forte; é o formato de treino do nnue-pytorch. Exige filtro por ply/xeque/score pois o dado vem "bruto".
- **.bin / .plain** (formatos legados do nodchip/nnue-pytorch; `.plain` = texto; `.bin` = registro de 40 bytes "PackedSfen" (no nodchip) [E]).
- **Viriformat** (`.vf`, Viridithas): binpack próprio, recomendado pelas docs do bullet por ser amplamente implementado em várias linguagens. Há loaders `SfBinpackLoader`, `MontyBinpackLoader`, `ViriBinpackLoader`. [F]
- **bulletformat / ChessBoard**: registro compacto relativo ao lado a jogar (descarta halfmove e direitos de roque); carregamento rápido (`DirectSequentialDataLoader`), bom para redes pequenas. Doc do bullet recomenda guardar em formato binpack-like e converter só se o carregamento virar gargalo. (Tamanho do registro, 32 bytes, **[E]**; a página não confirmou.)
- **Texto**: `FEN | score | resultado` (score cp na visão das brancas; resultado 1.0/0.5/0.0 visão das brancas).
- `bullet-utils`: converter, **shuffle**, interleave e validar (não exige CUDA).
- Fluxo recomendado: guardar em binpack-like → converter → embaralhar cada arquivo → *interleave*. Shuffle global é crítico: dados vêm correlacionados por partida.

### 4.5 Tamanho de dados e compute
Âncoras verificadas [F]:
- Leorik: v3.0 treinada com **622 M** posições, v3.1 com **5,2 B**, v3.2 com **>6 B** (engine pequena, rede 768x5→640 ×2 → 1x8).
- Stockfish 18: **>100 B** posições Lc0; SF19: **centenas de B** re-pontuadas; a receita Full_Threats do nnue-pytorch exige **800+ GB** de armazenamento.
- nnue-pytorch GPU: **≥16 GB RAM de sistema e ≥8 GB VRAM** (8 GB é apertado).
- bullet `simple.rs`: batch 16.384, 6.104 batches por superbatch (≈100 M posições/superbatch), 40 superbatches ≈ **4 B de posições vistas** (ou 40 "epochs" sobre ~100 M); lr 1e-3 → decai ×0,1 a cada 18 superbatches.
- Viridithas: dados 100% próprios de autojogo; v8 gera dados sem livro.

Estimativas minhas para hobbista **[E]**: uma 768→128/256 com bullet numa GPU doméstica (GTX 1660/RTX 3060) treina ~100–500 M posições por hora, de modo que um run de 1–2 B posições leva horas, não dias; a geração de dados domina o tempo (milhões de posições/hora por núcleo com nodes ~5k–10k). Para forças ~3000+ CCRL, esperar centenas de milhões a poucos bilhões de posições auto-geradas.

## 5. Caminho para um hobbista: NNUE pequena em PyTorch

### 5.1 Receita mínima (768 → H)×2 → 1, sem baldes
1. **Engine com UCI e busca decente** (alpha-beta + PVS/TT/LMR) com eval inicial (PeSTO ou outra). NNUE só rende com busca boa.
2. **Gerar dados**: autojogo com `nodes` fixos (p.ex. 5k–20k "soft nodes"), aleatorizar as primeiras ~8–10 plies de abertura, adjudicar por score/tablebase, gravar `(FEN, score, resultado)`. Formato texto ou viriformat. Algumas centenas de milhões de posições é um bom começo.
3. **Treinar**: bullet (recomendado, mais rápido, pronto) ou PyTorch próprio (ver 5.2).
4. **Quantizar** (QA=255, QB=64) e embutir os pesos (`include_bytes!`/`incbin`).
5. **Inferir**: acumuladores i16 incrementais + produto interno i32 com SIMD (AVX2) ou autovetorização.
6. **Testar** com fastchess/cutechess ou OpenBench (SPRT) antes e depois; iterar (mais dados → rede maior → baldes de rei/saída → SCReLU → pairwise).

### 5.2 Trainer PyTorch caseiro (esboço)
```python
import torch, torch.nn as nn
class NNUE(nn.Module):
    def __init__(s, H=256, F=768):
        super().__init__()
        s.ft = nn.Linear(F, H)             # compartilhado entre perspectivas
        s.out = nn.Linear(2*H, 1)
    def forward(s, us_idx, them_idx, stm_first=True):
        # entradas esparsas: use torch.nn.EmbeddingBag(F, H, mode='sum') com offsets
        a_us = torch.clamp(s.ft(us_idx), 0, 1)**2     # SCReLU
        a_them = torch.clamp(s.ft(them_idx), 0, 1)**2
        return s.out(torch.cat([a_us, a_them], dim=1))
# loss: p=sigmoid(out); alvo = lam*sigmoid(score/400)+(1-lam)*result ; mse(p, alvo)
```
Pontos de atenção:
- **Entrada esparsa**: nunca materialize o vetor denso de 768 (ou 40k+) por posição. Use `nn.EmbeddingBag` (mode='sum') ou tensores COO esparsos `(posição, feature)` em int64, como o nnue-pytorch. O nnue-pytorch usa um loader C++ para montar batches rápido; em Python puro o *data loader* vira o gargalo, então pré-processe para `.npy` memmap de índices.
- Clampe pesos para caber na quantização (FT ~[-1,98,1,98] se QB=64 via escala; ou treine com clamp = 127/QA etc.).
- Batch 16k; AdamW; LR 1e-3 com decaimento; 5–40 "superbatches" de ~100 M.
- Perspectiva: gere dois conjuntos de índices (do ponto de vista de quem joga e do adversário) com a posição espelhada verticalmente; cores trocadas.
- Exporte pesos como int16 com `round(w*QA)`; saída com `QA*QB` e divida pelo SCALE na inferência.
- **CPU**: viável só para redes muito pequenas (H≤64) e centenas de milhares–milhões de posições (para aprender/depurar). Para bilhões, GPU (mesmo 6–8 GB VRAM) ou, mais simples, **bullet**, que em CUDA/ROCm/Metal já é muito otimizado. nnue-pytorch tem `--accelerator cpu` mas é para teste.
- Não reinvente: mesmo quem programa em Python/C++ usa o bullet como trainer e a engine só precisa ler o `.bin` exportado.

### 5.3 Para engine do Larry (contexto de projeto "Engine_xadrez")
Ordem de ataque sugerida **[E]**: (a) engine+UCI+busca; (b) pipeline de dados; (c) bullet com 768→128 (`simple.rs`) → medir; (d) ampliar H (256→512→1024), 5 baldes de rei + mirror, 8 baldes de saída, SCReLU; (e) só então considerar Threats/pairwise.

## 6. Estado atual (dez/2026)

### 6.1 Stockfish
- **SF 17.x** (2024–25): arquiteturas SFNNv9 (L1=3072) reinantes de 2024-04-01 a 2025-11-12. [F]
- **SF 18** (lançado **31/jan/2026**): arquitetura **SFNNv10** (L1 = 1024, FT com escala 255), entradas **Full Threats**; treino em framework automatizado/reprodutível encadeando estágios sobre **>100 B posições Lc0**; memória compartilhada de pesos entre processos; **até +46 Elo** sobre o SF 17. [F: stockfishchess.org/blog/2026/stockfish-18]
- **SF 19** (lançado **5/set/2026**): **SFNNv16** (remove ameaças redundantes, adiciona pares de peões PP_3Wide); rede secundária ("small net", do SF 16.1) **aposentada**; **QAT** e ajustes em centenas de B posições re-pontuadas por Leela forte; **até +44 Elo** sobre o SF 18. [F: stockfishchess.org/blog/2026/stockfish-19]
- Dev em curso (out–nov/2026): SFNNv17 (remove PSQT-like), v18 (K32Q2, 32 pilhas, pesos i8), v19 (K32H3, bloco extra para posições sem torres/damas), v20 (seleção de pilha por layout de peões e contagem). [F: nnue_architecture_history]
- Linha do tempo (L1): v6 1536 (mai/2023), v7 2048, v8 2560, v9 3072 (abr/2024), v10 1024 (nov/2025, com threats). [F]
- Observação crítica: no TalkChess (thread "Threat inputs and engine eval stability") alguém relatou que threat inputs não ajudaram numa derivada do SF e perderam estabilidade de avaliação; contra-argumento: exigem otimização e treino mais longo e o custo fixo relativo diminui em redes grandes. Sem validação independente. [F, fonte contenciosa]

### 6.2 Outras engines no topo (CCRL/SPCC)
- **Reckless** (Rust, AGPL-3.0, treina com bullet): v0.9.0 (1/mar/2026) #2 em SPCC 3833, CCRL Blitz 3767, CCRL 40/15 3612; #1 na lista FRC 40/2 do CCRL (4101) em set/2026. [F]
- **Torch** (Chess.com; v4 no top-3 FRC 4081) e **Lc0** (BT4, 4080 FRC) ao lado do Stockfish 18 (4093 FRC). **PlentyChess 8.0.0** top-3 em Chess324. [F: CCRL set/2026]
- **Pawnocchio** (Zig, GPLv3; bullet; self-play + partidas da Vine/MCTS): v2.0.1 CCRL 40/15 3615 (#4), Blitz 3752 (#5), SPCC 3795. [F]
- **Stormphrax** (Ciekce; GPL-3.0; bullet): v8.0.0 SP-CC UHO-Top15 3741, CCRL 40/15 3605 (#8), Blitz 3747. [F]
- **Berserk** (jhonnold, C, GPL-3.0): `2x(12288→512)→1` com espelhamento e 16 baldes de rei, Grapheus; CCRL 40/15 3514 (4 CPU). [F]
- **Viridithas** (Rust, AGPL; redes CC0), **Caissa**, **Obsidian**, **Integral**, **Alexandria**, **Ethereal**, **Koivisto**, **Seer**, **Halogen** e **Monty** (MCTS) são outras de referência (as últimas não foram verificadas aqui).

## 7. Engines pequenas/open source para estudar

| Engine | Lang | Licença | NNUE / trainer | Por que ler |
|---|---|---|---|---|
| **Leorik** (lithander) | C# | MIT | `(768x5 -> 640)x2 -> 1x8`, SCReLU (desde 3.1), espelhamento, 5 baldes de rei, 8 de saída; bullet; 6 B de posições (v3.2); CCRL Blitz 3496 | Melhor ponto de partida didático: C#, MIT, README detalha a evolução das redes. |
| **Viridithas** (cosmobobak) | Rust | AGPL-3.0 (redes CC0) | marlinflow → bullet (v11+); viriformat; autojogo sem livro (v8+) | Pipeline de dados completo e formato viriformat; redes em repo próprio (`viridithas-networks`). |
| **Alexandria** (PGG106) | (C++) | ver repo | bullet (antes CudAD); dados Lc0 (ODbL) | Código claro, comunidade ativa, bom exemplo de rede + dados Lc0. |
| **Berserk** (jhonnold) | C | GPL-3.0 | Grapheus; `2x(12288→512)→1`; 16 baldes | Código em C limpo; rede maior; TCEC. |
| **Stormphrax** (Ciekce) | C++ | GPL-3.0 | bullet (ant. marlinflow) | Pesquisa de Chess960; muitas opções de rede. |
| **Pawnocchio** (JonathanHallstrom) | Zig | GPLv3 | bullet; `src/nnue/arch.zig` | Arquitetura em um só arquivo; Zig. |
| **Weiss** (TerjeKir) | C | GPL-3.0 | (README não detalha NNUE) | Clássico enxuto, usa OpenBench. |
| **Reckless** (codedeliveryservice) | Rust | AGPL-3.0 | bullet | Hoje topo da cena não-SF. |
| Outras que existem (não verificadas a fundo) | | | Stockfish (nnue-pytorch), Koivisto, Ethereal, Seer, Halogen, Minic, Igel, RubiChess, Black Marlin, Svart, Carp, Nemorino, Smallbrain, Lizard, Rice, Sapling | |

## 8. Fontes (URLs)
- NNUE guide oficial (nnue-pytorch): https://github.com/official-stockfish/nnue-pytorch/blob/master/docs/nnue.md e https://official-stockfish.github.io/docs/nnue-pytorch-wiki/docs/nnue.html
- nnue-pytorch repo: https://github.com/official-stockfish/nnue-pytorch
- nnue-pytorch wiki (índice): https://official-stockfish.github.io/docs/nnue-pytorch-wiki/README.html
- Histórico de arquiteturas SFNN: https://official-stockfish.github.io/docs/nnue-pytorch-wiki/docs/nnue_architecture_history.html
- Procedimento básico `train.py`: https://github.com/official-stockfish/nnue-pytorch/wiki/Basic-training-procedure-(train.py)
- Stockfish 18: https://stockfishchess.org/blog/2026/stockfish-18/
- Stockfish 19: https://stockfishchess.org/blog/2026/stockfish-19/
- Stockfish wiki, Useful data: https://github.com/official-stockfish/Stockfish/wiki/Useful-data
- Introducing NNUE evaluation (SF 12): https://stockfishchess.org/blog/2020/introducing-nnue-evaluation/
- chessprogramming NNUE: https://www.chessprogramming.org/NNUE
- chessprogramming Stockfish NNUE: https://www.chessprogramming.org/Stockfish_NNUE
- bullet: https://github.com/jw1912/bullet (docs: .../docs/0-contents.md, 1-basics.md, 2-getting-started.md, 3-data.md, 4-saved-networks.md; exemplo: .../examples/simple.rs)
- Nasu, paper original (JP): https://github.com/ynasu87/nnue/blob/master/docs/nnue.pdf; tradução EN: https://github.com/asdfjkl/nnue
- Cosmo Bobak, NNUE Performance Improvements: https://asteri.sm/files/2024-06-01-nnue.html
- Klein, Neural Networks for Chess: https://arxiv.org/pdf/2209.01506
- Marlinflow: https://github.com/dsekercioglu/marlinflow ; Grapheus (Luecx): https://github.com/Luecx/Grapheus
- Leorik: https://github.com/lithander/Leorik
- Viridithas: https://github.com/cosmobobak/viridithas
- Alexandria: https://github.com/PGG106/Alexandria
- Berserk: https://github.com/jhonnold/berserk
- Stormphrax: https://github.com/Ciekce/Stormphrax
- Pawnocchio: https://github.com/JonathanHallstrom/pawnocchio
- Weiss: https://github.com/TerjeKir/weiss
- Reckless: https://github.com/codedeliveryservice/Reckless
- CCRL (set/2026): https://talkchess.com/viewtopic.php?p=997161 ; CCRL 40/15: https://computerchess.org.uk/ccrl/4040 ; Blitz: https://computerchess.org.uk/ccrl/404
- Threat inputs (discussão): https://talkchess.com/viewtopic.php?p=988632
- Dados fishtest LTC: https://huggingface.co/datasets/official-stockfish/fishtest_pgns
- OpenBench: https://github.com/AndyGrant/OpenBench
