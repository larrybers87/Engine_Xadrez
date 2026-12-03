# Treinador: ciclo de melhoria contínua (proposta, não implementado)

Status: **desenho**. Nada aqui existe em código. Itens marcados *(estimativa)* são palpites meus a verificar. Decisão associada: [D16](04_DECISOES.md). Esquema de eventos: [08_EVENTOS.md](08_EVENTOS.md).

## 1. O que o botão faz

Abrir o Observatório, clicar em "treinar", e o sistema repete o ciclo abaixo até o tempo ou o número de partidas acabar (ou até Larry clicar em parar). No fim o painel mostra **antes e depois** e o campeão fica salvo.

## 2. As etapas do ciclo

```
 ┌─ 1. GERAR DADOS ─ 2. TREINAR/AJUSTAR CANDIDATO ─ 3. MEDIR (SPRT vs campeão) ─ 4. PROMOVER ou DESCARTAR ─┐
 └────────────────────────────────────────────────── próxima rodada ◄──────────────────────────────────────┘
```

1. **Gerar dados.** Partidas segundo a política de mistura (seção 4). Cada posição vai para o arquivo de posições (D11) com FEN, hash, origem, resultado da partida, avaliação de busca/oráculo e categoria. Eventos: `game_start`, `move`, `game_end`, `counters`.
2. **Treinar/ajustar um candidato.**
   - **Antes da Fase 7 (sem rede):** *Texel tuning* dos parâmetros da avaliação (material e tabelas de casas): regressão logística que minimiza o erro entre `σ(cp/K)` e o resultado da partida; e **SPSA** (aproximação estocástica de gradiente) nos parâmetros da busca, que usa partidas como função objetivo. É melhoria real e medida.
   - **Depois da Fase 7:** treina a NNUE (D3/D4), no mesmo ciclo. Eventos: `train_metric`, `category_error`.
3. **Medir.** SPRT pentanomial do candidato contra o **campeão** (`tools/experimento.py` da Fase 4 é o esqueleto), por tempo se o candidato muda velocidade, por nós fixos só como verificação de lógica. Eventos: `sprt_update`, `sprt_result`.
4. **Promover ou descartar.** Só H1 aceito promove. H0, ou inconclusivo no limite de partidas, **descarta**. A rejeição também é evento e aparece no painel.

**Fases serializadas.** As quatro etapas nunca rodam juntas: gerar dados e treinar usam CPU/GPU, e medir por tempo exige a máquina quieta (não confio em medida por tempo feita com outro processo pesado rodando).

## 3. Campeão e manifesto

```
models/
  champion            # arquivo de texto com o id da versão campeã
  v0007/
    manifest.json
    eval_params.json  # (pré-rede) parâmetros ajustados; (Fase 7) rede .nnue
```

`manifest.json` (regra 7 do CLAUDE.md):

| Campo | Conteúdo |
|---|---|
| `id` | `v0007` |
| `commit` | hash do git do código que gerou o candidato |
| `data_hash` | hash do conjunto de posições usado |
| `config` | hiperparâmetros, mistura de oponentes, limites |
| `seed` | semente |
| `parent` | id do campeão anterior |
| `sprt` | `{elo0, elo1, alpha, beta, decision, games, penta, llr}` |
| `elo_diff`, `ci_low`, `ci_high`, `reference` | medição contra a referência fixa (Stockfish `UCI_Elo` 1800), formato de `historico_elo.jsonl` |
| `created` | data/hora UTC |

Versões antigas **nunca são sobrescritas**; trocar o ponteiro `champion` é a única escrita permitida em arquivo existente. `models/` não vai para o git (CLAUDE.md, regra 6), só o manifesto resumido em `historico_elo.jsonl`.

## 4. Política de mistura de oponentes *(estimativa; ajustar por medição)*

| Fonte | Para quê | Fração inicial |
|---|---|---|
| Autojogo | volume barato, posições do próprio estilo | ~60% |
| Stockfish em `UCI_Elo` próximo de 50% de score (hoje 1800) | posições onde a engine perde ou luta; rótulo mais forte | ~30% |
| Outras engines **aprovadas por Larry** | variedade de estilo, evita overfitting a um adversário | ~10% |

Alternância por rodada, não por partida, para manter cada rodada interpretável. Binários de terceiros só dos releases oficiais, com hash em `tools/bin/HASHES.txt`.

## 5. Critérios de parada

- Limite de **tempo** e de **partidas** por execução (obrigatórios, vêm da lista fixa de parâmetros).
- Botão **parar** (encerra a árvore de processos).
- **N rodadas seguidas descartadas** *(estimativa: 5)*: o ciclo para e avisa, porque provavelmente o espaço de ajuste esgotou ou há regressão.
- Disco/dados acima de um teto configurável.

## 6. O que o painel mostra

- **Antes e depois:** Elo do campeão no início da execução contra o do fim, com IC, contra a referência fixa.
- **Elo por versão:** linha do tempo de `historico_elo.jsonl` (já existe), uma versão por promoção.
- **Rejeições:** candidatos descartados aparecem no gráfico (ponto vazio ou marcado), com o LLR final. Rejeição é resultado.
- **Rodada atual:** etapa em andamento (gerar, ajustar, medir), contadores, SPRT em tempo real (já existem).
- **Treino (Fase 7):** `train_metric` e `category_error`.

## 7. Riscos

| Risco | Efeito | Contramedida |
|---|---|---|
| **Loss que não prevê Elo** | a perda de treino cai e a engine não melhora (ou piora) | o SPRT é o único juiz; a loss é só diagnóstico |
| **Regressão silenciosa** | treino contínuo piora a engine sem ninguém ver | portão SPRT obrigatório; campeão preservado; reavaliar o campeão contra a referência fixa periodicamente |
| **Esquecimento catastrófico** | o candidato perde o que o campeão sabia | mistura com dados antigos, teste contra o campeão (não só contra um adversário novo) |
| **Overfitting a um adversário** | ganha do Stockfish 1800 e perde do resto | mistura de adversários, e medir também contra outro adversário no fim |
| **Ruído do SPRT** | falso positivo (α) promove candidato ruim | α=β=0,05 dá ~1 falso positivo a cada 20 rejeições esperadas *(conta aproximada)*; confirmar promoções importantes com um segundo SPRT |
| **Medida por tempo com a máquina ocupada** | resultado enviesado | fases serializadas |
| **Botão como vetor de ataque** | página maliciosa dispara processos | lista fixa de tarefas, token por sessão, Host e Origin, parar, limites, registro (D16) |

## 8. Ordem de implementação *(proposta)*

1. Fase 4 (em andamento): `tools/experimento.py` e técnicas de busca com SPRT.
2. **Treinador v0** (CLI, sem rede): Texel tuning da avaliação e SPSA da busca, usando o mesmo portão.
3. **Botão no painel** (depende da aprovação da parte de controle da D16), chamando o mesmo CLI.
4. Fase 7: a NNUE entra no mesmo ciclo; botão e painel não mudam.
