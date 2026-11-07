# Roteiro

Cada fase tem um **critério de pronto** verificável. Só se avança quando ele é cumprido.
Marque `[x]` ao concluir e atualize a seção "Agora".

## Agora

- **Fase atual:** 5+. Conhecimento incremental, com a Fase 3 parcial (a régua mede, mas marcos, PGN e relatório foram adiados pelo usuário).
- **Feito até aqui:** Fases 1 e 2 concluídas. Versões v0 a v7 implementadas, v0 a v6 medidas. Nível vencido: 4 (v6).
- **Próximo passo:** v9, não jogar fora a vitória (repetição, 50 lances e painel).
- **O grande salto (decisão 0016):** v8, pensar melhor (medida); v9, não jogar fora a vitória; v10, o resto dos livros; v11, ajustar os pesos com partidas fornecidas pelo usuário; v12, rede pequena com embeddings, feita do zero.
- **Régua:** só sobe de nível quem vence todas as partidas (decisão 0017).
- **Pendências pequenas:**
  - o FEN aceita casa de en passant em qualquer fileira (o certo é só na 3ª ou na 6ª);
  - o painel não mostra o lance final do adversário nem o resultado, porque o UCI não avisa o motor do fim da partida.
- **Caderno de ensinamentos:** `docs/ENSINAMENTOS.md` (onde estamos, ficha de cada versão, o que foi lido de cada livro)
- **Bloqueios:** nenhum

## Fases

- [x] **0. Harness**: regras, skills, hooks, subagente revisor, docs de memória.
  - Pronto quando: os hooks bloqueiam código sem teste, protegem arquivos imutáveis, medem a complexidade e exigem testes verdes ao parar e ao commitar, tudo com testes.
- [x] **1. Regras do xadrez** (Rust): tabuleiro, leitura e escrita de FEN, geração de lances legais (roque, en passant, promoção), xeque, mate, afogamento e empates.
  - Pronto quando: o *perft* da posição inicial bate com os valores conhecidos até a profundidade 5 (20, 400, 8.902, 197.281, 4.865.609) e as posições de teste clássicas também batem.
- [x] **2. Protocolo UCI e v0**: o motor conversa com interfaces de xadrez e joga lances legais aleatórios.
  - Pronto quando: joga uma partida completa numa interface gráfica sem lance ilegal.
- [ ] **3. Laboratório de medição**: versões de conhecimento com manifesto, partidas automáticas contra um adversário externo com níveis (decisão 0010), nível alcançado, curva por nível, histórico e relatórios com gráficos.
  - Pronto quando: `peao medir v0` joga contra o Stockfish nos níveis 1 a 20 (decisão 0014) e gera o histórico, as partidas em PGN e o relatório com o nível vencido e os marcos.
- [ ] **4. O "pensar"**: busca de lances à frente, pensamento comentado (plano suposto, lance, motivo, resposta prevista) e conferência (acertou / melhor / pior).
  - Pronto quando: cada lance de uma partida gera um comentário conferido.
- [ ] **5+. Conhecimento incremental**: um ensinamento de livro por versão (decisão 0006), cada um medido.
  - Pronto quando: cada versão tem manifesto, medição e o ganho de nível registrado no relatório.
- [ ] **N. Painel de pensamento**: segunda tela mostrando ao vivo o raciocínio enquanto ela joga contra a máquina. Já existe desde a Fase 2, contando os lances (decisão 0012); cresce a cada fase.

## Perguntas em aberto

- **Livros escolhidos pelo usuário (2026-10-31):** a série *Xadrez Vitorioso*, de Yasser Seirawan: *Estratégias*, *Táticas* e *Aberturas*. Ordem sugerida: Estratégias → Táticas → Aberturas (a decidir pelo usuário).
