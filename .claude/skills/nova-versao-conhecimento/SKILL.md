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
2. **Fonte:** a transcrição ou o resumo aprovado pelo usuário fica em `dados/` (fora do git). Confira se existe.
3. **Manifesto:** crie `versoes/vN/manifesto.json` com a versão, a anterior, a data, o livro, o capítulo, o ensinamento e o nome, o SHA-256 e o tamanho de cada arquivo de fonte. Só com esse manifesto novo o hook libera mexer em `motor/src/conhecimento/` (decisão 0009).
4. **Implementação com `/tdd`:** primeiro um teste com uma posição em que o ensinamento se aplica (ex.: "com o ensinamento de controlar o centro, e4 vale mais que a3"), depois o código em `motor/src/conhecimento/`. Use os nomes do glossário.
5. **Medição** (experimento controlado, decisão 0010): mesmo commit da busca, mesmo adversário, mesmo tempo por lance e mesmo N que a versão anterior. Registre o nível alcançado e a curva por nível (só acréscimo).
6. **Relatório:** gere-o e informe ao usuário o nível alcançado antes e depois, deixando claro se a diferença é **confirmada** ou se **pode ser sorte**.
7. **Diário:** registre em `docs/DIARIO.md` o ensinamento aprendido e o que mudou no nível.
