# 0010. Medição por níveis contra um adversário externo, ainda a escolher

- **Data:** 2026-10-30
- **Situação:** aceita. Substitui a 0007.

## Contexto

A decisão 0007 citou "um jogo com 100 níveis" como se fosse o adversário escolhido. O usuário
esclareceu que aquilo foi **só um exemplo**. A ideia continua a mesma: medir até onde a IA
chega contra um adversário com níveis de dificuldade. Mas o adversário ainda não foi escolhido.

## Decisão

- O **adversário de medição** é um programa de xadrez externo **com níveis de dificuldade**, a escolher na Fase 3. Ele só joga contra a IA: nunca ensina nada a ela.
- A métrica principal é o **nível alcançado**: o maior nível em que a IA faz pelo menos 50% dos pontos em N partidas (vitória = 1, empate = ½), alternando as cores.
- Registra-se também a **curva de pontuação por nível**.
- **Experimento controlado:** toda medição registra o commit do motor, o adversário e sua versão, o tempo por lance e N. Só se comparam versões medidas nas mesmas condições.
- Um bom adversário: tem muitos níveis (para a curva ter resolução), aceita conectar um motor externo (UCI) para as partidas serem automáticas e é estável entre versões.

## Consequências

- A escolha do adversário vira uma decisão própria, na Fase 3.
- Até lá, o resto do projeto não depende de qual será o adversário.

## Alternativas consideradas

- **Manter a 0007 como estava:** registraria como escolha algo que era só um exemplo.
