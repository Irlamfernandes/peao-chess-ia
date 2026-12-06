# 0021. Duelo rápido com um núcleo por versão e 8 partidas ao mesmo tempo

- **Data:** 2026-12-05
- **Situação:** aceita

## Contexto

O duelo rápido (decisão 0019, REGUA R16) jogava 2 partidas ao mesmo tempo, com cada versão
pensando nos 4 núcleos. Em 9 minutos saíam cerca de 80 partidas, com margem de **±67 pontos
Elo**. A v22 e a v23 levaram a mesma busca a 86% e 88% do tempo da anterior, e os dois
duelos deram "pode ser sorte" (+57 ± 71 e +54 ± 68): não dava para saber se a velocidade
ajudava. Depois da v23, um experimento fora do projeto (a redução dos lances tardios calibrada
pela profundidade) também deu "pode ser sorte" (+18 ± 67), e a régua não dizia se a ideia era
ruim ou só pequena demais para aparecer.

Testado numa cópia do projeto: com cada versão pensando num núcleo só e 8 partidas ao mesmo
tempo (uma por linha de execução, já que em cada partida só um lado pensa de cada vez), os
mesmos 9 minutos jogam **cerca de 335 partidas**, com margem de **±33**. Essa régua mediu a v23
contra a v21 em **+78 ± 33, "A é mais forte"**: o ganho de velocidade era real. A redução
calibrada mediu **−0 ± 33**: a ideia não ajuda.

## Decisão

O duelo rápido (`peao rapido vA vB`) passa a jogar cada versão com **um núcleo só** e **8
partidas ao mesmo tempo** (REGUA R20). Os 100 ms por lance e a parada em 10 minutos não mudam.

## Consequências

- Diferenças de uns 35 pontos Elo passam a aparecer num ciclo de 10 minutos; antes, só as de
  uns 70.
- As versões jogam mais fraco do que no jogo, onde usam os 4 núcleos: o duelo mede a diferença
  entre as duas, não a força absoluta. A medição contra o Stockfish (`peao medir`) continua
  com os 4 núcleos.
- Os duelos rápidos anteriores (v15 a v23) foram medidos do jeito antigo e ficam como estão.
  Comparações novas usam a régua nova dos dois lados.
- A v14 e a v15 ganham a forma de um núcleo; da v16 em diante já existia a do autojogo; até a
  v13 as versões já pensavam com um núcleo.

## Alternativas consideradas

- **Duelos mais longos (várias rodadas de 10 minutos):** estoura o ciclo de 10 minutos
  (decisão 0019).
- **Menos tempo por lance:** mais partidas, mas as versões pensariam menos que no jogo, e os
  ganhos de busca pesariam menos.
- **Manter os 4 núcleos e jogar mais partidas ao mesmo tempo:** as partidas disputariam os
  núcleos e o tempo de cada lance deixaria de ser justo.
