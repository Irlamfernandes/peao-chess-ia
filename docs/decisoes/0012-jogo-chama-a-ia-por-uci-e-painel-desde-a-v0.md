# 0012. O jogo chama a IA por UCI, e o painel existe desde a v0

- **Data:** 2026-10-30
- **Situação:** aceita

## Contexto

O usuário quer "uma tela para mostrar o que a nossa IA vai jogar, falar etc. e do lado a tela
do jogo" que ele vai baixar, com "a IA perceber que o jogo está rolando e aí realizar os
movimentos sozinha". Havia dois caminhos para a IA perceber o jogo: o jogo chamar a IA pelo
protocolo UCI, ou a IA ler a tela e mexer o mouse.

## Decisão

- **A IA conversa com o jogo pelo protocolo UCI.** O jogo cadastra a IA como motor externo, avisa a posição a cada lance e move a peça que a IA responder.
- Com isso, o adversário de medição (decisão 0010) **precisa** aceitar motor externo UCI.
- **O painel nasce já na Fase 2**, mesmo antes de a IA pensar: ele mostra o lance do adversário e o lance dela, em português. Nas palavras do usuário: "mesmo que ela não pensa o que fazer, pelo menos informe a jogada do adversário e a jogada nossa".
- O motor publica os acontecimentos da partida (padrão Observer). O painel é um programa à parte, aberto em outra janela, que acompanha o que o motor publica. O painel nunca influencia o lance.

## Consequências

- Tudo é do zero e sem dependências: o UCI é texto na entrada e na saída padrão, e o painel é um terminal que acompanha um arquivo onde o motor escreve.
- O painel cresce junto com a IA: na Fase 4 ganha o plano suposto, o motivo, a resposta prevista e a conferência.
- Jogos que não aceitam motor externo ficam de fora (por enquanto).
- O `main.rs` só liga a entrada, a saída, os arquivos e o relógio reais às peças testadas. Como a guarda do TDD já o isenta, a cobertura do Rust também o ignora. Toda lógica fica fora dele.

## Alternativas consideradas

- **Ler a tela e mexer o mouse:** funciona com qualquer jogo, mas exigiria reconhecimento de imagem feito do zero (quase um projeto à parte), é frágil a temas e tamanhos de janela, e o Wayland costuma bloquear o controle do mouse.
- **Deixar o painel para a última fase:** o usuário quer ver a IA jogando e narrando desde já.
