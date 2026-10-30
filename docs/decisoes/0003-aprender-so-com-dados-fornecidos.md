# 0003. A IA aprende só com dados fornecidos, um pedaço por vez

- **Data:** 2026-10-29
- **Situação:** aceita

## Contexto

O interesse do projeto é **ver o progresso**: quanto cada informação nova faz a IA
melhorar. Se ela aprendesse sozinha, ou se recebesse tudo de uma vez, não daria para
atribuir a melhora a nenhuma informação específica.

## Decisão

- A IA começa sabendo **só as regras**.
- Todo conhecimento vem de **dados que o usuário fornece**. Não há autojogo (*self-play*) para aprender.
- Cada informação nova vira uma **versão de conhecimento** (v0, v1, ...) com manifesto (o que entrou, fontes e hashes), seguida de **avaliação**.
- A **busca** ("pensar lances à frente") faz parte do motor, não do conhecimento: ela é igual em todas as versões, para a comparação ser justa.

## Consequências

- O Claude nunca adiciona conhecimento por conta própria. Só o usuário decide o que entra.
- Versões e avaliações registradas são imutáveis (o hook bloqueia a alteração).
- Os relatórios mostram o ganho de cada versão com margem de erro.

## Alternativas consideradas

- **Autojogo (estilo AlphaZero):** contraria a visão do projeto.
- **Todo o conhecimento de uma vez:** não mostra a evolução.
