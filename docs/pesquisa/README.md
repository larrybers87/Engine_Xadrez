# Pesquisa bruta

Sete relatórios produzidos em 02/12/2026 por pesquisas independentes na web. São a base dos documentos em `docs/`.

| # | Arquivo | Tema |
|---|---|---|
| 1 | [01_fundamentos_classicos.md](01_fundamentos_classicos.md) | Bitboards, busca, avaliação clássica, perft, linguagens |
| 2 | [02_nnue_stockfish.md](02_nnue_stockfish.md) | NNUE: arquitetura, treino, quantização, engines para estudar |
| 3 | [03_alphazero_rl.md](03_alphazero_rl.md) | AlphaZero, Lc0, custo de compute, alternativas viáveis |
| 4 | [04_uci_ui_validacao.md](04_uci_ui_validacao.md) | UCI, perft, matches, SPRT, calibração, Lichess bot, UI |
| 5 | [05_adaptativa_explicavel.md](05_adaptativa_explicavel.md) | Explicabilidade, classificação de lances, fraquezas, adaptação |
| 6 | [06_skills_ferramentas.md](06_skills_ferramentas.md) | skills.sh, versões de bibliotecas, GPU no Windows |
| 7 | [07_prior_art.md](07_prior_art.md) | Originalidade (H1 a H3), engines solo, escada de Elo, Stockfish UCI_Elo |

## Como ler a confiança

Cada relatório marca suas afirmações. As marcas variam um pouco entre os arquivos:

- **[V]** ou **[F]**: verificado em fonte lida na pesquisa.
- **[M]**: de memória do pesquisador, não verificado. Conferir antes de citar.
- **[E]** ou **[estim.]** ou **[I]**: estimativa ou inferência.
- **[não verificado agora]**: conhecimento prévio, sem checagem nesta rodada.

## Lacunas conhecidas

- Ganhos de Elo por técnica de busca quase não têm fonte; vêm de estimativas e de um blog. Medir com SPRT.
- Velocidades de C++, Rust e python-chess são ordens de grandeza, sem medição própria.
- Limiares exatos de "inaccuracy/mistake/blunder" do Lichess não foram lidos no código-fonte.
- Versão atual do fastchess e arquivos do release do Cute Chess 1.5.1 não foram confirmados.
- Páginas de Alexandria, Weiss, Pawnocchio e Stormphrax não detalham a arquitetura da rede.
- O relatório 2 cita discussão no TalkChess sem validação independente sobre estabilidade de avaliação com "threat inputs" (fonte contenciosa).
- O relatório 3 traz o custo de replicar o AlphaZero numa GPU doméstica como inferência do pesquisador, sem medição.
