# 06 — Skills (skills.sh) e ferramentas para a engine de xadrez (Python + PyTorch)

Pesquisa feita em 2026-12-02. Versões de bibliotecas vieram direto da API JSON do PyPI (`https://pypi.org/pypi/<pacote>/json`). Onde algo não pôde ser confirmado, isso está dito.

## 1. skills.sh

### 1.1 O que é
- "The Agent Skills Directory", parte do "Open Agent Skills Ecosystem". Skills são "capacidades reutilizáveis para agentes de IA" (conhecimento procedural). O site tem um ranking por número de instalações e cita suporte a Claude Code, Cursor, Codex e GitHub Copilot. Fonte: https://www.skills.sh/
- O CLI é mantido em https://github.com/vercel-labs/skills (docs: https://www.skills.sh/docs/cli). Há telemetria anônima; desligue com `DISABLE_TELEMETRY=1`.

### 1.2 Como instalar (CLI, requer Node/npx)
Comandos documentados (README do CLI e docs):
```
npx skills add <owner/repo>                       # instala skills de um repositório
npx skills add <url-github> --skill <nome>        # instala só uma skill
npx skills add <owner/repo> -a claude-code        # escolhe o agente
npx skills add <owner/repo> -g                    # global (padrão: projeto atual)
npx skills add https://skills.sh/p/<pack-id>      # pacote (pack) de skills
npx skills find [consulta]    npx skills list    npx skills update    npx skills remove
npx skills init [nome]        # cria template de skill
```
Não confirmado: o caminho exato de instalação (a página remete a um doc "agents"; não verifiquei se é `.claude/skills`). A flag `--list` não aparece na documentação consultada.
Observação: o site não mostra descrição na listagem principal; as descrições abaixo vêm das páginas individuais quando indicado.

### 1.3 Skills relevantes encontradas
Todas instaláveis com `npx skills add <URL GitHub> --skill <nome>`, padrão confirmado nas páginas marcadas com (comando visto). Nas demais, o comando é inferido do mesmo padrão (não visto na página).

| Área | Nome | Origem | Descrição / instalações | Comando | URL |
|---|---|---|---|---|---|
| Testes | python-testing | affaan-m/ecc | pytest, TDD (red/green/refactor), fixtures, mocking, parametrização, cobertura. 7,6K installs. Citada como passando auditorias Gen Agent Trust Hub, Socket e Snyk. | `npx skills add https://github.com/affaan-m/ecc --skill python-testing` (visto) | https://www.skills.sh/affaan-m/ecc/python-testing |
| Testes | python-testing | mindrally/skills | pytest, testes unitários, TDD, Arrange-Act-Assert. 972 installs. | `npx skills add https://github.com/mindrally/skills --skill python-testing` (visto) | https://www.skills.sh/mindrally/skills/python-testing |
| Testes | python-testing-patterns | sickn33/agentic-awesome-skills | (só título visto na busca) | inferido | https://www.skills.sh/sickn33/agentic-awesome-skills/python-testing-patterns |
| Testes | pytest-patterns | manutej/luxor-claude-marketplace | (só título visto) | inferido | https://www.skills.sh/manutej/luxor-claude-marketplace/pytest-patterns |
| Testes | pytest-test-generator | jeremylongshore/tons-of-skills-marketplace | (só título visto) | inferido | https://www.skills.sh/jeremylongshore/tons-of-skills-marketplace/pytest-test-generator |
| Python geral | python-pro | jeffallan/claude-skills | (só título visto) | inferido | https://www.skills.sh/jeffallan/claude-skills/python-pro |
| ML / PyTorch | deep-learning-pytorch | mindrally/skills | (só título visto) | inferido | https://www.skills.sh/mindrally/skills/deep-learning-pytorch |
| ML / PyTorch | pytorch | mindrally/skills | (só título visto) | inferido | https://www.skills.sh/mindrally/skills/pytorch |
| ML / PyTorch | deep-learning-python | mindrally/skills | (só título visto) | inferido | https://www.skills.sh/mindrally/skills/deep-learning-python |
| ML / treino | ml-training-recipes | orchestra-research/ai-research-skills | (só título visto) | inferido | https://www.skills.sh/orchestra-research/ai-research-skills/ml-training-recipes |
| ML / treino | pytorch-lightning | k-dense-ai/scientific-agent-skills (também em orchestra-research/ai-research-skills) | (só título visto) | inferido | https://www.skills.sh/k-dense-ai/scientific-agent-skills/pytorch-lightning |
| ML / RL | stable-baselines3 | k-dense-ai/scientific-agent-skills | (só título visto; RL, talvez útil p/ self-play) | inferido | https://www.skills.sh/k-dense-ai/scientific-agent-skills/stable-baselines3 |
| ML / PyTorch (repo oficial) | 18 skills do repo pytorch/pytorch (ex.: docstring, document-public-apis, pr-review, skill-writer). São voltadas a contribuir no próprio PyTorch, provavelmente pouco úteis aqui. | pytorch/pytorch | 29,8K installs no repo | `npx skills add pytorch/pytorch` (visto) | https://www.skills.sh/pytorch/pytorch |
| Git | git-workflow | mindrally/skills | Conventional Commits, estratégia de branches, boas práticas. 890 installs. | `npx skills add https://github.com/mindrally/skills --skill git-workflow` (visto) | https://www.skills.sh/mindrally/skills/git-workflow |
| Git | commit | sebkay/skills | (só título visto) | inferido | https://www.skills.sh/sebkay/skills/commit |
| Git | git-workflow | netresearch/git-workflow-skill | (só título visto) | inferido | https://www.skills.sh/netresearch/git-workflow-skill/git-workflow |
| Backend/API | fastapi-python | mindrally/skills | (só título visto) | inferido | https://www.skills.sh/mindrally/skills/fastapi-python |
| Backend/API | fastapi-expert | jeffallan/claude-skills | (só título visto) | inferido | https://www.skills.sh/jeffallan/claude-skills/fastapi-expert |
| Backend/API | fastapi | jezweb/claude-skills | (só título visto) | inferido | https://www.skills.sh/jezweb/claude-skills/fastapi |
| Frontend | frontend-design | anthropics/skills | Design de UI distinto: direção estética, tipografia, cor, motion, composição; gera HTML/CSS/JS, React ou Vue. 1,2M installs. | `npx skills add https://github.com/anthropics/skills --skill frontend-design` (visto) | https://www.skills.sh/anthropics/skills/frontend-design |
| Frontend | web-design-guidelines | vercel-labs/agent-skills | (visto no ranking, posição 59) | `npx skills add vercel-labs/agent-skills --skill web-design-guidelines` (flag citada no README) | https://www.skills.sh/vercel-labs/agent-skills/web-design-guidelines |
| Meta | find-skills | vercel-labs/skills | #1 do ranking; ajuda a descobrir skills | `npx skills add vercel-labs/skills` | https://www.skills.sh/vercel-labs/skills/find-skills |
| Meta / planejamento | grill-me, grill-with-docs, prototype, triage | mattpocock/skills | (só nomes vistos no ranking; sem descrição verificada) | `npx skills add mattpocock/skills` | https://www.skills.sh/mattpocock/skills/grill-me |
| Game AI (genérico) | game-ai | gamedev-skills/awesome-gamedev-agent-skills | apareceu na busca "chess engine"; conteúdo não verificado | inferido | https://www.skills.sh/gamedev-skills/awesome-gamedev-agent-skills/game-ai |

Lacunas: não encontrei skill específica para engine de xadrez/python-chess/UCI, nem para PySide6/Qt, nem skill dedicada a documentação (README/Sphinx) que eu tenha verificado. Não avaliei a qualidade/segurança do conteúdo de nenhuma skill (leia o SKILL.md antes de instalar; skills de terceiros podem conter instruções que o agente seguirá). Para o frontend de um engine, um tabuleiro web (FastAPI + JS) casa com `frontend-design`; para GUI desktop em PySide6 não há skill verificada.

## 2. Bibliotecas Python (versões atuais no PyPI em 2026-12-02)

| Pacote | Versão | Python exigido | Data do upload | Observações |
|---|---|---|---|---|
| python-chess (`pip install chess`) | 1.11.2 | >=3.8 | 2025-02-25 | Pure Python, sem dependências nativas, funciona bem no Windows. Último release há quase 2 anos (estável, mas pouco ativo). Gerador de lances é lento (~dezenas de milhares de nós/s), motivo para considerar numba ou código nativo no núcleo de busca. |
| PyTorch (`torch`) | 2.15.0 | >=3.11 | 2026-10-28 | Wheels Windows amd64 no PyPI para cp311 a cp315. |
| numpy | 2.5.5 | >=3.12 | 2026-11-15 | Exige Python 3.12+; com Python 3.11 o pip instalaria uma versão anterior. |
| numba | 0.68.1 | >=3.10 | 2026-10-27 | Fixa um intervalo de numpy; confira a compatibilidade com o numpy 2.5 no momento da instalação (não verifiquei). |
| FastAPI | 0.165.0 | >=3.11 | 2026-11-18 | Usar com uvicorn. |
| PySide6 | 6.12.1 | >=3.10,<3.16 | 2026-12-01 | Wheels oficiais para Windows via pip. |
| pytest | 9.2.0 | >=3.10 | 2026-10-27 | |
| ruff | 0.17.6 | >=3.7 | 2026-11-19 | Lint e formatação num só binário. |
| uv | 0.13.12 | >=3.8 | 2026-12-01 | Gerenciador de pacotes/ambientes; `pip install uv` ou instalador standalone. |
| fastchess (wrapper PyPI) | 0.1.2 | >=3.9 | 2026-07-17 | Atenção: não confirmei que este pacote seja do projeto Disservin/fastchess; o binário vem do GitHub. |
| onnxruntime-directml | 1.24.4 | >=3.11 | 2026-03-17 | Alternativa de inferência em GPU no Windows (exportando o modelo para ONNX). |
| torch-directml | 0.2.5.dev240914 | >=3.7 | 2024-09-15 | Último release de setembro de 2024, versão dev. Ver seção 4. |

Sugestão de versão de Python: 3.12 ou 3.13 satisfaz todos os requisitos acima (numpy 2.5 pede >=3.12). Python 3.11 funciona para torch/FastAPI mas obrigaria numpy mais antigo.

## 3. Ferramentas de match (binários Windows)

- **fastchess** (https://github.com/Disservin/fastchess): CLI para partidas entre engines UCI, com exemplo de uso: `fastchess.exe -engine cmd=Engine1.exe name=Engine1 -engine cmd=Engine2.exe name=Engine2 -each tc=10+0.1 -rounds 200 -repeat -concurrency 4`, e recomenda usar livro de aberturas. O README fala em binários pré-compilados na página de releases, mas não consegui consultar a lista de assets nem o número da versão atual (o acesso à API do GitHub foi bloqueado nesta sessão). Compilar exige GCC >=7.3 ou Clang >=8 (no Windows, MSYS2/MinGW). Suporte a SPRT: não confirmei no README consultado (o doc de opções está em `man.md`); verificar lá.
- **Cute Chess** (https://github.com/cutechess/cutechess/releases): versão 1.5.1, lançada em 2026-06-14, inclui a GUI e o cutechess-cli ("GUI, CLI e biblioteca"). Não consegui ver os nomes dos assets Windows, nem confirmar que o cutechess-cli vem no pacote da 1.5.1. Verifique manualmente na página de releases.
- Como a engine do projeto é Python, é preciso um wrapper UCI (por exemplo, um `.bat` que chama `python uci.py`, ou um executável via PyInstaller) para ser usada por essas ferramentas. Isso é uma observação minha, não vinda das fontes.

## 4. Compatibilidade Windows + Anaconda e GPU

Não sabemos se o usuário tem GPU. Opções:

**A) CPU-only (sempre funciona)**
- `pip install torch --index-url https://download.pytorch.org/whl/cpu` (padrão documentado em https://pytorch.org/get-started/locally/; a página consultada estava desatualizada, mostrando 2.7.0 como stable, enquanto o PyPI mostra 2.15.0. Gere o comando atual no seletor do site).
- Para uma engine de xadrez com rede pequena (estilo NNUE/MLP ou CNN leve), a CPU é viável para inferência; o treino de redes maiores fica lento.

**B) NVIDIA + CUDA (melhor suporte no Windows)**
- Wheels CUDA oficiais para Windows via `--index-url https://download.pytorch.org/whl/cuXXX`. A página consultada listava CUDA 11.8, 12.6, 12.8, CPU e ROCm como opções, mas é provavelmente uma versão em cache antiga. O índice atual (cu12x/cu13x) não consegui listar; use o seletor do site.
- Requer driver NVIDIA recente; não precisa instalar o CUDA Toolkit separado (as wheels trazem o runtime).
- Verificação: `torch.cuda.is_available()`.

**C) GPU AMD/Intel no Windows**
- DirectML: o doc da Microsoft (atualizado em 2026-09-08) descreve PyTorch com DirectML como "public preview": `pip install torch-directml`, exige Windows 10 1709+, GPU DirectX 12, e o exemplo usa Python 3.10. Mas o pacote `torch-directml` no PyPI tem último release em 2024-09-15 (dev), preso a uma versão antiga do PyTorch (não verifiquei qual). Portanto, não é compatível na prática com o torch 2.15 atual; seria um ambiente separado com Python 3.10 e torch antigo. Não recomendo como caminho principal.
- Alternativa para inferência: exportar para ONNX e usar `onnxruntime-directml`.
- AMD ROCm no Windows: a AMD publica release notes de PyTorch para Windows (https://www.amd.com/en/resources/support-articles/release-notes/RN-AMDGPU-WINDOWS-PYTORCH-7-2.html) e a página do PyTorch listava ROCm. Suporte depende da GPU Radeon específica; não verifiquei a matriz de compatibilidade em detalhe (https://rocm.docs.amd.com/projects/radeon-ryzen/en/latest/docs/compatibility/compatibilityryz/windows/windows_compatibility.html).

**Anaconda**
- A página de instalação do PyTorch só listava pip para Windows (conda não mencionado). Prática segura: criar o ambiente com conda (`conda create -n chess python=3.12`) e instalar torch, numpy etc. com pip dentro dele. O canal conda do PyTorch foi descontinuado pelo projeto (é o que eu lembro; não verifiquei nesta pesquisa), então não conte com ele.
- Alternativa: usar `uv` (`uv venv`, `uv pip install ...`) em vez de conda; ambos funcionam no Windows.
- Evite misturar conda-forge numpy com pip numpy no mesmo ambiente.

Recomendação: começar com CPU-only e fazer o código escolher o dispositivo (`cuda` se disponível, senão `cpu`). Perguntar ao usuário qual GPU tem (`nvidia-smi` ou Gerenciador de Tarefas) antes de decidir o plano de treino.

## Fontes
- https://www.skills.sh/ , https://www.skills.sh/docs/cli , https://github.com/vercel-labs/skills
- Páginas de skills listadas na tabela acima (skills.sh)
- https://pypi.org/pypi/{chess,torch,numpy,numba,fastapi,PySide6,pytest,ruff,uv,fastchess,onnxruntime-directml,torch-directml}/json
- https://pytorch.org/get-started/locally/
- https://learn.microsoft.com/en-us/windows/ai/directml/gpu-pytorch-windows
- https://github.com/Disservin/fastchess , https://github.com/cutechess/cutechess/releases
- https://www.amd.com/en/resources/support-articles/release-notes/RN-AMDGPU-WINDOWS-PYTORCH-7-2.html
