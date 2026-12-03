# Engine_Xadrez

Uma engine de xadrez construída do zero, com três objetivos:

1. **Jogar bem**, com busca clássica (alpha-beta) e uma avaliação aprendida por rede neural (NNUE).
2. **Explicar o que pensa**: mostrar os lances que considera fortes, classificar lances bons e ruins, e apontar onde ela mesma é forte ou fraca.
3. **Provar a própria força** com estatística de verdade (Elo com intervalo de confiança, SPRT), não com impressão.

Projeto de estudo e aprendizado. Ninguém aqui começou sabendo como se faz uma engine, então a documentação explica tudo desde o começo.

## Por onde começar a ler

| Se você quer... | Leia |
|---|---|
| Entender a ideia inteira em 15 minutos | [docs/00_VISAO.md](docs/00_VISAO.md) |
| Ver as peças e como elas se encaixam | [docs/02_ARQUITETURA.md](docs/02_ARQUITETURA.md) |
| Entender a matemática (com exemplos numéricos) | [docs/03_MATEMATICA.md](docs/03_MATEMATICA.md) |
| Saber o que fazer e em que ordem | [ROADMAP.md](ROADMAP.md) |
| Saber por que escolhemos cada caminho | [docs/04_DECISOES.md](docs/04_DECISOES.md) |
| Saber como medir se a engine melhorou | [docs/05_VALIDACAO.md](docs/05_VALIDACAO.md) |
| Aprender os termos do xadrez computacional | [docs/01_GLOSSARIO.md](docs/01_GLOSSARIO.md) |
| Ferramentas, skills e agentes para o Claude Code | [docs/06_FERRAMENTAS.md](docs/06_FERRAMENTAS.md) |
| Saber o que é "nosso" e o que já existe (AlphaZero etc.) | [docs/07_ASSINATURA.md](docs/07_ASSINATURA.md) |
| Ler a pesquisa bruta, com fontes | [docs/pesquisa/](docs/pesquisa/) |

## Estado atual

Fases 0 e 1 prontas. O núcleo em **Rust** (`engine/`) gera lances legais e passa no perft das 6 posições canônicas, a 22,8 milhões de nós/s (baseline). Já existe e está testado:

- Tabuleiro, FEN, lances legais, fazer/desfazer e Zobrist em Rust; CLI `xadrez perft|divide|perft-batch`.
- Conversão centipawns → chance de vitória, Elo, precisão de lance (`analysis/winprob.py`).
- Classificador de lances por pontos esperados perdidos (`analysis/classify.py`).
- Estatística de matches: Elo com IC, LOS, SPRT (`validation/stats.py`).
- Testes que conferem os valores de perft de referência com python-chess.

Fase 2 quase pronta: avaliação clássica, alpha-beta com quiescência, aprofundamento iterativo e partida no terminal (`cargo run --release -- play-random 100 20000`: 100 vitórias de 100 contra um jogador aleatório). O UCI, a UI e o treino da rede ainda **não existem**, e a força em Elo não foi medida. Ver [ROADMAP.md](ROADMAP.md).

## Observatório (painel local)

Painel web de **somente leitura** que mostra o que está nas pastas `runs/<id>/events.jsonl` (esquema em [docs/08_EVENTOS.md](docs/08_EVENTOS.md)): partida ao vivo ou em reprodução, SPRT, placar com Elo e IC, contadores e Elo por versão. Funciona sem internet e sem bibliotecas externas.

```powershell
# 1) gere dados (qualquer um dos dois; cada um cria runs/<id>/)
.	argetelease­rez.exe selfplay 20 4000 7 --run-id meu-selfplay
python tools/match.py --a .	argetelease­rez.exe --b .	argetelease­rez.exe `
  --nodes-a 6000 --nodes-b 3000 --openings toolsinooks\8moves_v3.pgn --plies 16 `
  --no-shuffle --pairs 60 --sprt 0 20 --run-id meu-match

# 2) abra o painel (só escuta em 127.0.0.1)
python -m engine_xadrez.ui.observatorio            # http://127.0.0.1:8765/
python -m engine_xadrez.ui.observatorio --port 9000 --runs runs
```

Escolha a corrida no topo. **Ao vivo** acompanha o fim do arquivo (rode o match em outro terminal e veja crescer); **Reprodução** toca o que já foi gravado, de 0,5× a 10×. Atalhos: ← → Home End, espaço (tocar/pausar), F (girar). Capturas: [selfplay](docs/img/observatorio_selfplay.png), [match com SPRT](docs/img/observatorio_match_sprt.png), [ao vivo](docs/img/observatorio_ao_vivo.png).

Segurança: só `127.0.0.1`, recusa `Host` que não seja `127.0.0.1`/`localhost` (DNS rebinding), sem CORS, só GET, só lê `runs/*/events.jsonl`.

## Instalação (Windows + Anaconda)

```powershell
cd C:\Users\Usuário\Pessoal\Engine_Xadrez
conda env create -f environment.yml
conda activate engine-xadrez
pytest
```

Para a UI e o treino, instale também os extras: `pip install -e .[ui,ml]`. O PyTorch precisa do comando
gerado no seletor de https://pytorch.org/get-started/locally/ (CPU, ou CUDA se você tem placa NVIDIA).

## Rust (núcleo da engine)

Instale o Rust em https://rustup.rs (no Windows, use também as "Build Tools" do Visual Studio se o instalador pedir).

```powershell
cargo test                              # testes rápidos
cargo test --release -- --ignored       # perft profundo (alguns minutos)
cargo run --release -- perft 5          # perft da posição inicial
cargo run --release -- divide 4         # contagem por lance
python tools/crosscheck_perft.py --binary target\release\xadrez.exe --positions 500 --depth 3
```

## Ligando esta pasta ao repositório do GitHub

A pasta foi criada sem `.git`. Rode uma vez:

```powershell
cd C:\Users\Usuário\Pessoal\Engine_Xadrez
git init -b main
git remote add origin https://github.com/larrybers87/Engine_Xadrez.git
git add .
git commit -m "docs: adiciona pesquisa, arquitetura, matemática e núcleo Rust com perft"
git pull origin main --allow-unrelated-histories   # só se o repositório já tiver README/LICENSE
git push -u origin main
```

## Licença

A definir. Se o projeto for reaproveitar código ou redes de outras engines, a licença delas (GPL, AGPL, MIT) pode obrigar uma escolha compatível. Ver [docs/04_DECISOES.md](docs/04_DECISOES.md).
