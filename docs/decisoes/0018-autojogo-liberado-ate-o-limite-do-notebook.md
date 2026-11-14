# 0018. O autojogo está liberado, até o limite do notebook

- **Data:** 2026-11-14
- **Situação:** aceita (substitui a proibição de autojogo das decisões 0003 e 0016)

## Contexto

O usuário pediu a lista do que falta para a IA ser a melhor jogadora do mundo e decidiu: "vamos
implementar tudo isso". Na lista, o autojogo é o único caminho conhecido até o topo, e ele contraria
a visão ("Não aprende sozinha jogando contra si mesma"). Perguntado, o usuário respondeu: "vamos
mudar a regra, mas vamos fazer o que podemos fazer usando o meu notebook, vamos chegar no limite
que podemos chegar".

## Decisão

- **A IA pode aprender jogando contra si mesma.** As partidas de autojogo podem ajustar os pesos da
  nota e treinar a rede (embeddings), como as partidas fornecidas pelo usuário.
- **O limite é o notebook do usuário** (4 núcleos, 7 GB de memória): nada de computação na nuvem
  ou em outras máquinas. Os treinos rodam em etapas que podem ser pausadas e retomadas, como a régua.
- **Continua proibido:** usar o Stockfish (ou outro motor) para dar nota às posições de treino ou
  escolher lances. Ele é a régua; se ensinasse, a medição perderia valor.
- **As tabelas de finais** (Syzygy) só entram se o usuário as fornecer, como dado, com o leitor
  feito do zero.
- Todo o resto continua: tudo do zero, TDD, ficha, manifesto e medição de cada versão. O manifesto
  de uma versão treinada registra quantas partidas de autojogo e quais partidas fornecidas a treinaram.

## Consequências

- O plano da lista entra no roteiro como as próximas fases: medir melhor, velocidade, busca, nota,
  aprendizado (pesos e rede) e, se houver tabelas, finais perfeitos.
- O treino passa a depender de horas de notebook ligado: cada etapa precisa ser retomável.
- A visão ganha uma nota com esta mudança, sem apagar a frase original (a história não se reescreve).

## Alternativas consideradas

- **Manter a proibição:** teto provável de forte mestre a grande mestre, e o usuário quer ir além.
- **Liberar também a nota dada pelo Stockfish:** mais rápido, mas a IA copiaria a régua.
