---
name: nova-versao-conhecimento
description: Procedimento para ensinar algo novo à IA do projeto Peão a partir de um livro ou ensinamento de xadrez fornecido pelo usuário (nova versão vN com manifesto e medição). Use quando o usuário trouxer um ensinamento novo.
argument-hint: "[ensinamento: livro, capítulo, o que ensina]"
disable-model-invocation: true
---

# Nova versão de conhecimento

Ensinamento a adicionar: $ARGUMENTS

> As ferramentas de manifesto, medição e relatório nascem na **Fase 3** do roteiro.
> Até lá, este procedimento serve de especificação do que elas precisam fazer.

1. **Confirme com o usuário** o ensinamento exato: **livro** (título e autor), **capítulo ou trecho** e **o que ele ensina**, em uma ou duas frases. É **um** ensinamento só. Nunca acrescente nada por conta própria (decisão 0006).
2. **Ficha no caderno** (`docs/ENSINAMENTOS.md`, decisão 0013): `### vN · nome`, com **Fonte** (livro, capítulo, página), **Ensinamento**, **Requisitos** numerados (`R1:`, `R2:` ...) e verificáveis, **Limite conhecido**, **Medição** e **Situação: proposta**. Atualize "Onde estamos" e a tabela do livro (o que foi lido).
3. **Aprovação:** mostre a ficha ao usuário e espere ele aprovar ou mudar os requisitos. Depois, mude a situação para *aprovada*. Sem aprovação, não há código.
4. **Fonte:** a transcrição ou o resumo aprovado pelo usuário fica em `dados/` (fora do git). Confira se existe.
5. **Manifesto:** crie `versoes/vN/manifesto.json` com a versão, a anterior, a data, o livro, o capítulo, o ensinamento e o nome, o SHA-256 e o tamanho de cada arquivo de fonte. Só com esse manifesto novo o hook libera mexer em `motor/src/conhecimento/` (decisão 0009).
6. **Implementação com `/tdd`:** pelo menos um teste por requisito, citando-o (ex.: `// v1 R2`). Primeiro um teste com uma posição em que o ensinamento se aplica (ex.: "com o ensinamento de controlar o centro, e4 vale mais que a3"), depois o código em `motor/src/conhecimento/`. Use os nomes do glossário.
7. **Medição** (experimento controlado, decisão 0010): mesmo commit da busca, mesmo adversário, mesmo tempo por lance e mesmo N que a versão anterior. Registre o nível alcançado e a curva por nível (só acréscimo).
8. **Relatório:** gere-o e informe ao usuário o nível alcançado antes e depois, deixando claro se a diferença é **confirmada** ou se **pode ser sorte**.
9. **Caderno e diário:** na ficha, cite os testes de cada requisito, registre a medição e mude a situação para *medida*. Atualize "Onde estamos". No `docs/DIARIO.md`, registre o ensinamento e o que mudou no nível.
10. **Site** (decisão 0025): criar a vN faz a versão anterior **fechar**, e o site passa a mostrá-la. No mesmo commit, confira que `relatorios/duelos.jsonl` tem a linha final da anterior (duelo oficial contra a dela, com a conferência). Quando a vN for medida, acrescente a linha dela. Depois do push, espere o workflow `site` e confira em https://irlamfernandes.github.io/peao-chess-ia/ que a anterior aparece. Pedido do usuário: "sempre que criar uma versão nova atualiza a que foi finalizada no nosso sitezinho".
