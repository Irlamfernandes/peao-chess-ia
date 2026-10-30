# 0007. Medição: até que nível ela vence num jogo de 100 níveis

- **Data:** 2026-10-29
- **Situação:** aceita

## Contexto

O usuário quer saber, a cada versão, **até onde a IA consegue chegar** com o que sabe. Ele
tem um jogo de xadrez com 100 níveis de dificuldade e quer usá-lo como régua.

## Decisão

- O **adversário de medição** é esse jogo externo. Ele só joga contra a IA: nunca ensina nada a ela.
- A métrica principal é o **nível alcançado**: o maior nível em que a IA faz pelo menos 50% dos pontos em N partidas (vitória = 1, empate = ½), alternando as cores.
- Registra-se também a **curva de pontuação por nível**, que mostra onde ela começa a sofrer.
- **Experimento controlado:** toda medição registra o commit do motor, a versão do jogo, o tempo por lance e N. Só se comparam versões medidas nas mesmas condições.

## Consequências

- Os gráficos mostram "nível alcançado por versão de conhecimento".
- O valor de N e o tempo por lance serão definidos na Fase 3, com o jogo em mãos.
- É preciso descobrir como automatizar as partidas (ver "Perguntas em aberto" no roteiro).

## Alternativas consideradas

- **Elo contra o Stockfish:** padrão da área, mas o usuário prefere a régua do jogo de níveis.
- **Só jogar contra versões anteriores:** mostra o progresso relativo, mas não "até onde ela chega". Pode servir como medida complementar.
