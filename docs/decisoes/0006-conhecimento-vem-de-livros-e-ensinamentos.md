# 0006. O conhecimento vem de livros e ensinamentos de xadrez

- **Data:** 2026-10-29
- **Situação:** aceita (detalha a 0003)

## Contexto

A decisão 0003 diz que a IA só aprende com dados fornecidos. O usuário definiu qual é a
fonte: **livros e ensinamentos de como jogar xadrez**, entregues aos poucos.

## Decisão

- Cada versão de conhecimento vem de **um ensinamento** identificado: livro (título e autor), capítulo ou trecho, e a regra ou princípio ensinado.
- O ensinamento é transcrito pelo usuário (ou aprovado por ele) num arquivo em `dados/`. O manifesto guarda o hash desse arquivo e a referência ao livro.
- O ensinamento vira código em `motor/src/conhecimento/`: um termo de avaliação, um padrão, uma regra de plano. Sempre com teste que mostra o ensinamento aplicado numa posição.
- **Nada de informação de fora:** a IA não consulta bases, motores ou a internet. Ela sabe só o que os ensinamentos registrados disseram.

## Consequências

- Os relatórios podem dizer "depois de aprender X (livro Y, capítulo Z), ela passou do nível A para o B".
- A guarda da fronteira do conhecimento (decisão 0009) garante que nada entre sem versão.

## Alternativas consideradas

- **Aprender direto de partidas (PGN):** continua possível como um ensinamento a mais, mas não é a fonte principal.
