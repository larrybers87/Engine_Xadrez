# Pedidos do chat para o Claude Code

Atualizado em 03/12/2026, 15h50. Itens marcados [feito] foram concluídos.

## Em aberto

### [feito] Pedido 1: medir o pvs contra o Stockfish 1800 e trocar o sensor da trava
Retomando o Engine_Xadrez. Leia o CLAUDE.md e as seções 10 a 10.2 do docs/retomada.

Tarefa 1: medir o campeão pvs (tools/bin/campeoes/pvs.exe) contra o Stockfish com UCI_Elo 1800, nas mesmas condições da medição da v1 (58,5% em 1800), usando o `referencia`. Antes e depois da medição, amostre o uso real de CPU (média de ~30 s com um contador confiável, por exemplo psutil.cpu_percent ou Get-Counter, não o LoadPercentage do WMI) e registre os dois valores no relatório e junto da linha acrescentada em historico_elo.jsonl. Não altere a trava, o limiar nem o código das ferramentas nesta tarefa. Relatório em docs/medicoes/ com data, comando exato, parâmetros, resultado e IC.

Tarefa 2, depois da 1, em commit separado: trocar o sensor da trava de carga do `testar` por uma média de várias amostras (sugestão: psutil.cpu_percent com janela de 1 s, 5 amostras), mantendo o limiar de 20%. Valide nos dois sentidos e registre: (a) máquina quieta, 10 execuções, todas abaixo do limiar com folga; (b) carga induzida (laço ocupado em alguns núcleos) que faz a trava abortar. Se (a) não ficar com folga clara, pare e me pergunte. Não faça o `referencia` chamar a checagem: apenas me diga o que mudaria para isso, que decido depois.

Não inicie a extensão de xeque nem mexa em D16 ou no botão de treinar. Regras de Git do CLAUDE.md. Ao encerrar, atualize docs/retomada, escreva o resumo em claude_prompts/para-chat.md e responda com conclusões, pendências e perguntas.

## Concluídos
- [feito] Diagnóstico da TT (tt_diag1 e tt_diag2 contra a fase2, 100 pares, 8+0.08).
- [feito] PVS: SPRT aceito com 1000 pares, na main (d1262d9).
- [feito] Auditoria do SPRT da PVS: sem duplicatas (7d8711e).
