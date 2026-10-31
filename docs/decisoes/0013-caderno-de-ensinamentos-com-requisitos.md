# 0013. Caderno de ensinamentos, passo a passo e com requisitos

- **Data:** 2026-10-31
- **Situação:** aceita

## Contexto

O usuário vai ensinar a IA com vários livros (começando pela série *Xadrez Vitorioso*, de
Yasser Seirawan) e vai precisar reler trechos ao longo do tempo. Nas palavras dele: "vamos
pegar vários livros e ter que reler eles também, então não vamos nos perder ou ter que
analisar o código sempre para vermos em que pé estamos". E também: "o legal é ver evolução,
então vamos fazer passo a passo, bem devagar, documentando tudo, colocando requisitos em
tudo, vamos definir isso no harness para nunca esquecermos disso".

## Decisão

- Existe um **caderno de ensinamentos** (`docs/ENSINAMENTOS.md`) com:
  - "Onde estamos": a versão em jogo, o próximo ensinamento e o livro em estudo;
  - uma **ficha por versão** (`### vN · nome`), com fonte (livro, capítulo, página), o ensinamento em uma frase, **requisitos numerados e verificáveis** (R1, R2...), os testes de cada requisito, a medição e a situação (*proposta → aprovada → medida*);
  - o mapa de cada livro: que capítulos foram lidos e que ensinamentos saíram deles.
- **O ritmo é passo a passo:** ficha proposta → o usuário aprova os requisitos → código com TDD (um teste por requisito, pelo menos) → medição → só então a próxima versão.
- **O harness garante:**
  - um hook só libera `motor/src/conhecimento/` quando cada versão nova tem ficha no caderno com requisitos (`guarda_caderno`);
  - o início de toda sessão mostra o "Onde estamos" do caderno.

## Consequências

- Dá para saber até onde a IA aprendeu sem ler o código, e reler o livro a partir da página certa.
- Cada ensinamento vira código só depois de documentado e aprovado: mais lento, mas a evolução fica rastreável, que é o objetivo.
- O caderno passa a ser parte de toda versão nova (skill `/nova-versao-conhecimento`).

## Alternativas consideradas

- **Só o manifesto JSON de cada versão:** guarda a fonte, mas não é legível de relance e não mostra os livros nem o que falta ler.
- **Documentar depois do código:** costuma ficar para trás, e foi justamente o que o usuário pediu para evitar.
