# 0004. Complexidade ciclomática: meta 1, sem teto

- **Data:** 2026-10-29
- **Situação:** aceita

## Contexto

O usuário quer a menor complexidade possível, idealmente 1 por função. Mas há casos em
que um `if` é inevitável, e um teto fixo levaria a contorcionismos piores que o próprio `if`.

## Decisão

- A **meta é 1** em toda função.
- **Não há teto que bloqueie.** O hook pós-edição mede cada função Python e avisa o que passar de 1, com sugestões de como reduzir.
- Quem escreve deve tentar reduzir primeiro (tabela de despacho, polimorfismo, Null Object, extração de funções) e só aceitar acima de 1 quando a alternativa for pior.

## Consequências

- Preferência por estruturas de dados e polimorfismo no lugar de cadeias de `if`.
- No Rust, a medição virá do clippy (`cognitive_complexity`) quando o motor existir.

## Alternativas consideradas

- **Teto de 3 ou 5, com bloqueio:** rejeitado pelo usuário.
