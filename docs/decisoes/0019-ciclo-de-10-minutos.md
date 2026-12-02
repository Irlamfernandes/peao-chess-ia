# 0019. Ciclo de 10 minutos: resultado rápido, até 4 GB de memória

- **Data:** 2026-12-02
- **Situação:** aceita

## Contexto

A medição contra o Stockfish (10 partidas por nível, 200 mil posições por lance) leva horas, e o
duelo de 40 partidas também. O usuário quer ver a evolução logo: "eu gosto de ver resultados
rápido então vamos focar em coisas que podemos fazer com resultado rápido com tempo de espera de
no máximo 10 minutos [...] e ver a evolução em jogadas etc. porém 10 minutos de processamento
usando 4 de ram do meu pc".

## Decisão

Toda espera do dia a dia cabe em **10 minutos de processamento** e **4 GB de memória**:
medir, gerar partidas de autojogo e treinar. A régua principal passa a ser o **duelo rápido**
contra a versão anterior, com tempo fixo por lance e parada garantida em 10 minutos. A medição
longa contra o Stockfish continua existindo, mas só roda quando o usuário pedir (por exemplo, à
noite), e retoma de onde parou.

## Consequências

- Cada melhoria mostra o resultado em até 10 minutos: placar, diferença de força com margem de
  erro e, depois, a qualidade das jogadas.
- Com menos partidas e menos tempo por lance, a margem de erro é maior; o relatório continua
  honesto ("pode ser sorte" quando o acaso explica).
- O aprendizado por autojogo (etapa 5) é feito em ciclos curtos: gerar posições, ajustar e medir,
  cada passo em até 10 minutos.
- O "nível vencido" contra o Stockfish deixa de ser atualizado a cada versão.

## Alternativas consideradas

- **Manter a medição de horas a cada versão:** mais precisa, mas o usuário quer resultado rápido.
- **Diminuir as partidas por nível contra o Stockfish:** a regra de vencer todas (decisão 0017)
  com poucas partidas vira sorte, e ainda passaria de 10 minutos nos níveis altos.
