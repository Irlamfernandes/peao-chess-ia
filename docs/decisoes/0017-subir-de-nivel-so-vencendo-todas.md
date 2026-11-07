# 0017. Só sobe de nível quem vence todas as partidas

- **Data:** 2026-11-07
- **Situação:** aceita (muda a regra de subida da decisão 0014 e os requisitos R6 e R7 da régua)

## Contexto

Até a v7, a régua subia de nível com pelo menos uma vitória. A v7 passou assim do nível 9,
perdendo a maior parte das partidas dos níveis altos. O usuário decidiu: "vamos fazer assim, só
passa para o próximo nível se ganhar as 10 partidas".

## Decisão

- A régua **só sobe de nível se a IA vencer todas as partidas do nível**. Empate não conta como
  vitória, e a medição para no primeiro nível com qualquer empate ou derrota.
- **Nível vencido** passa a ser o maior nível com todas as partidas vencidas.
- A primeira vitória em cada nível continua sendo um marco, mas não sobe mais de nível.

## Consequências

- O nível vencido passa a dizer que ela domina aquele nível, e não que ganhou uma vez.
- As medições ficam muito mais curtas, porque param no primeiro tropeço.
- **A medição fica mais sujeita ao acaso:** um único tropeço encerra a subida. Mesmo vencendo 9 em
  cada 10 partidas, ela passa de um nível só cerca de 1 vez em 3.
- A curva acima do nível onde ela parou não é mais medida.
- O histórico é imutável: até a v7, o campo `nivel_vencido` segue a regra antiga. Os placares de
  cada nível estão lá, então dá para recalcular as versões antigas pela regra nova.

## Alternativas consideradas

- **Manter "pelo menos uma vitória":** mede mais longe, mas o usuário prefere exigir domínio do nível.
- **Exigir a maioria das partidas:** menos sujeito ao acaso, mas não foi o pedido.
