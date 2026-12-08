# 0026. Duelos na nuvem, alternados com o autojogo e somados

- **Data:** 2026-12-08
- **Situação:** aceita

## Contexto

O usuário pediu uma melhoria contínua: "deixar no actions rodando versão atual contra a
versão antiga como um loop, entrou versão nova, a pipeline pega os dados que teve, guarda e
começa de novo", com testes mais rápidos, "umas 10 partidas, 5 como brancas e 5 como pretas".

Com 10 partidas, a margem do duelo fica em torno de ±220: só uma diferença enorme sairia do
"pode ser sorte". As versões de agora diferem em 0 a 100 pontos, então 10 partidas não
distinguem nada. O que encolhe a margem é somar muitos duelos.

## Decisão

Na rodada da nuvem (`autojogo.yml`), cada ciclo de 10 minutos alterna: os ímpares jogam um
**duelo rápido da versão atual contra a anterior** (R16 e R20, cerca de 340 partidas, com as
cores alternadas), e os pares jogam um ciclo de **autojogo**. Cada duelo e as partidas dele
são guardados em `dados/evolucao/`. No fim, `python3 -m ferramentas somar` **soma os
placares** e dá uma única diferença com margem (REGUA R22). Com motor novo na main, a rodada
para como na decisão 0024, guarda o que jogou, e a próxima começa com a versão nova.

## Consequências

- Em cerca de 4h30 cabem uns 13 duelos, umas 4 mil partidas, com margem perto de ±10.
- O autojogo cai para metade do tempo da rodada.
- O duelo da nuvem é uma medida extra. O duelo local de 10 minutos continua sendo o que fecha
  cada versão no caderno, para que as medidas da história sigam a mesma régua.

## Alternativas consideradas

- **Duelos de 10 partidas em laço:** cada um quase não diz nada sozinho. Somados, dão o mesmo
  que um duelo grande, só com mais trabalho de arquivo.
- **Só duelos, sem autojogo:** a rede deixaria de ganhar posições novas.
