# Roteiro

Cada fase tem um **critério de pronto** verificável. Só se avança quando ele é cumprido.
Marque `[x]` ao concluir e atualize a seção "Agora".

## Agora

- **Fase atual:** 2. Protocolo UCI e v0
- **Feito até aqui:** Fase 1 concluída. Na Fase 2: protocolo UCI, v0 sorteando lances legais e o painel contando o lance do adversário e o nosso (decisão 0012). Três partidas inteiras v0 contra v0 nos testes, sem nenhum lance ilegal.
- **Próximo passo:** o usuário instalar um jogo com motor externo UCI, cadastrar o Peão (`docs/COMO-JOGAR.md`) e jogar uma partida completa, para fechar a Fase 2
- **Pendência pequena:** o FEN aceita casa de en passant em qualquer fileira (o certo é só na 3ª ou na 6ª)
- **Bloqueios:** nenhum

## Fases

- [x] **0. Harness**: regras, skills, hooks, subagente revisor, docs de memória.
  - Pronto quando: os hooks bloqueiam código sem teste, protegem arquivos imutáveis, medem a complexidade e exigem testes verdes ao parar e ao commitar, tudo com testes.
- [x] **1. Regras do xadrez** (Rust): tabuleiro, leitura e escrita de FEN, geração de lances legais (roque, en passant, promoção), xeque, mate, afogamento e empates.
  - Pronto quando: o *perft* da posição inicial bate com os valores conhecidos até a profundidade 5 (20, 400, 8.902, 197.281, 4.865.609) e as posições de teste clássicas também batem.
- [ ] **2. Protocolo UCI e v0**: o motor conversa com interfaces de xadrez e joga lances legais aleatórios.
  - Pronto quando: joga uma partida completa numa interface gráfica sem lance ilegal.
- [ ] **3. Laboratório de medição**: versões de conhecimento com manifesto, partidas automáticas contra um adversário externo com níveis (decisão 0010), nível alcançado, curva por nível, histórico e relatórios com gráficos.
  - Pronto quando: medir a v0 gera um relatório com o nível alcançado e a curva por nível.
- [ ] **4. O "pensar"**: busca de lances à frente, pensamento comentado (plano suposto, lance, motivo, resposta prevista) e conferência (acertou / melhor / pior).
  - Pronto quando: cada lance de uma partida gera um comentário conferido.
- [ ] **5+. Conhecimento incremental**: um ensinamento de livro por versão (decisão 0006), cada um medido.
  - Pronto quando: cada versão tem manifesto, medição e o ganho de nível registrado no relatório.
- [ ] **N. Painel de pensamento**: segunda tela mostrando ao vivo o raciocínio enquanto ela joga contra a máquina. Já existe desde a Fase 2, contando os lances (decisão 0012); cresce a cada fase.

## Perguntas em aberto

- **Qual será o adversário de medição?** Um programa de xadrez com níveis de dificuldade (decisão 0010), que **precisa** aceitar motor externo UCI (decisão 0012). De preferência com muitos níveis.
- **Quantas partidas por nível (N)** e **quanto tempo por lance?** Definir na Fase 3, com o jogo em mãos.
- **Primeiros livros:** quais livros ou ensinamentos entram primeiro (Fase 5)?
