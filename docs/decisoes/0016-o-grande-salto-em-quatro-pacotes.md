# 0016. O grande salto, em quatro pacotes medidos

- **Data:** 2026-11-07
- **Situação:** aceita (substitui a 0003 só no ponto da busca)

## Contexto

Depois de ver a v7 vencer uma partida e perder para o Stockfish nível 20, o usuário pediu a
lista de tudo o que falta para a IA, sugeriu embeddings para ela achar padrões e decidiu:
"acho que podemos fazer tudo, podemos dar um salto grande".

A decisão 0003 dizia que a busca é igual em todas as versões. Na prática isso deixou de valer
na v2 e na v5: a busca mora em `motor/src/conhecimento/` e muda de uma versão para outra.

## Decisão

- **Toda a lista será feita, em quatro pacotes**, cada um com ficha aprovada, manifesto e
  medição (o pedido do usuário vale como o pedido de pacote da decisão 0015):
  1. **v8, pensar melhor:** busca mais rápida e mais funda, sem teoria nova.
  2. **v9, o resto dos livros e o painel:** a teoria que ficou de fora da v7 e os defeitos do painel.
  3. **v10, ajustar os pesos:** os pesos da nota aprendidos de partidas fornecidas pelo usuário.
  4. **v11, rede pequena:** avaliação com embeddings de peça e casa, feita do zero (decisão 0005),
     treinada com as mesmas partidas.
- **A busca é técnica, não vem de livro, e pertence à versão.** Cada versão guarda a sua busca,
  então as versões antigas não mudam e não precisam ser medidas de novo. Substitui o ponto da
  0003 que dizia que a busca é igual em todas as versões.
- **Os dados de treino são partidas que o usuário fornece**, como a visão já previa ("o usuário
  vai baixar partidas de xadrez") e a 0006 já permitia ("um ensinamento a mais").
- **Continua proibido:** autojogo para aprender (0003 e visão) e usar um motor para dar nota às
  posições de treino (0006). Mudar isso exige uma decisão nova, pedida de forma explícita.
- A v7 é medida antes da v8 ser medida, para haver base de comparação.

## Consequências

- A comparação v7 × v8 mostra quanto vale pensar melhor, sem teoria nova misturada.
- Dentro de cada pacote não dá para saber qual parte fez diferença (como na 0015).
- A v10 e a v11 dependem de o usuário fornecer as partidas. Sem elas, o plano para na v9.
- Partidas de treino ficam em `dados/`, fora do git, com o hash no manifesto.

## Alternativas consideradas

- **Autojogo:** foi sugerido pelo Claude na conversa, sem lembrar que a visão e a 0003 o proíbem.
  Fica de fora até o usuário pedir, sabendo disso.
- **Stockfish dando nota às posições de treino:** a IA copiaria o adversário da régua, e a
  medição perderia valor.
- **Tudo numa versão só:** não mostraria se o ganho veio da busca, da teoria ou do treino.
