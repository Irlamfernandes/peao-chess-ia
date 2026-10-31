# 0015. A v7 é um pacote com os três livros

- **Data:** 2026-10-31
- **Situação:** aceita

## Contexto

Até a v6, cada versão trouxe um ensinamento só (decisão 0013), para que o ganho de cada um
aparecesse na medição. Depois de ver a v6 vencer nos níveis 2 e 3, o usuário pediu para
acelerar: "vamos pular uma boa parte, vamos pegar todas as informações dos pdfs e colocar uma
inteligência maior em nossa IA". Perguntado se queria pacotes por tema, tudo numa versão ou
os mais fortes primeiro, respondeu: "coloca tudo na próxima versão".

## Decisão

- A **v7 é um pacote**: reúne, numa versão só, os ensinamentos dos três livros da série
  *Xadrez Vitorioso* (*Estratégias*, *Táticas* e *Aberturas*) que puderem virar requisitos
  verificáveis.
- Todo o resto da decisão 0013 continua valendo para a v7: ficha no caderno com fonte e
  página de cada ensinamento, requisitos numerados aprovados pelo usuário **antes** do código,
  um teste por requisito, manifesto e medição na régua.
- Depois da v7, volta o ritmo de um ensinamento por versão, a menos que o usuário peça outro
  pacote. Um pacote é sempre decisão do usuário.

## Consequências

- A IA ganha muito conhecimento de uma vez, e a medição da v7 mostra o salto do pacote inteiro.
- **Perde-se a atribuição:** a medição não diz qual ensinamento do pacote fez diferença. Se for
  preciso saber, dá para medir depois versões que desligam partes do pacote.
- A ficha da v7 fica grande: os requisitos são agrupados por tema (R1, R2... continuam
  numerados em sequência), para continuar legível.

## Alternativas consideradas

- **Pacotes por tema (4 a 6 versões):** mais rápido que um por versão e ainda mostra qual tema
  ajudou, mas o usuário preferiu tudo de uma vez.
- **Os mais fortes primeiro, um por versão:** mantém a atribuição, mas é mais lento que o pedido.
