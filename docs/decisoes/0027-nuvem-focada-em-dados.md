# 0027. Nuvem focada em dados: autojogo em paralelo, duelos só com versão nova

- **Data:** 2026-12-10
- **Situação:** aceita. Muda a decisão 0026 (os duelos deixam de rodar em toda rodada) e tira
  da nuvem o treino da rede (v26 R7) e o ajuste dos pesos.

## Contexto

A v38 ganhou de verdade (+27 ± 9 na nuvem) porque a rede foi treinada com mais partidas: os
oito ensinamentos de final, antes dela, somaram perto de zero. O que limita o Peão agora são os
dados de autojogo. Só que cada rodada da nuvem gastava metade do tempo em duelos, e as rodadas
agendadas repetiam os duelos de um par já medido (a v37 contra a v36 jogou 30 duelos, com o
mesmo resultado). A rodada gerava perto de 1 milhão de posições.

O treino da rede na nuvem também não servia: ele usa só as posições da própria rodada e decora
(o erro cai 15% no treino e 3% na validação). A rede que vale é a treinada no notebook com
todos os dados. O ajuste dos pesos repete o mesmo sinal a cada rodada.

O usuário aprovou em 2026-12-10: "vamos implementar tudo isso que propôs".

## Decisão

No `autojogo.yml`:

- **Autojogo em 4 jobs paralelos**, cada um com a rodada inteira (4h30) de ciclos de autojogo
  e o seu próprio arquivo de dados. O repositório é público: os runners não custam nada.
- **Duelos só quando a versão é nova** (push ou disparo manual), num job próprio ao lado do
  autojogo, com o mesmo laço e a mesma soma da decisão 0026. As rodadas agendadas só jogam.
- **Sem treino da rede e sem ajuste dos pesos na nuvem**: os dois ficam no notebook.

## Consequências

- Uma rodada agendada passa de 1 milhão para uns **8 milhões de posições**.
- Cada versão nova continua com uns 15 duelos somados, uma vez só.
- Os dados de uma rodada chegam em 4 arquivos (`autojogo-vN-ID-1` a `-4`), e não em 1.
- O treino no notebook precisa escolher as posições, porque todas juntas passam dos 4 GB.

## Alternativas consideradas

- **Manter a rodada como estava:** 8 vezes menos dados para a mesma espera.
- **Treinar a rede na nuvem com todos os dados:** exige guardar os dados entre rodadas (cache
  ou baixar os arquivos das rodadas anteriores). Mais trabalho, para o mesmo treino que o
  notebook já faz em 6 minutos.
