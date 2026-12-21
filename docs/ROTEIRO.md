# Roteiro

Cada fase tem um **critério de pronto** verificável. Só se avança quando ele é cumprido.
Marque `[x]` ao concluir e atualize a seção "Agora".

## Agora

- **Fase atual:** 5+. Conhecimento incremental, com a Fase 3 parcial (a régua mede, mas marcos, PGN e relatório foram adiados pelo usuário).
- **Feito até aqui:** Fases 1 e 2 concluídas. Versões v0 a v44 implementadas e medidas (a v39 não entrou). Nível vencido: 3 pela regra nova (v10, v12 e v13, todas com 9 ou 7 vitórias no nível 4; a v14 parou no 2 por um empate); 9 pela antiga (v7).
- **Ciclo de 10 minutos (decisão 0019):** toda espera cabe em 10 minutos e 4 GB de memória. A régua do dia a dia é o **duelo rápido** (`peao rapido vA vB`, REGUA R16, com um núcleo por versão e 8 partidas ao mesmo tempo desde a decisão 0021, REGUA R20); a medição longa contra o Stockfish só roda quando o usuário pedir (a da v15 está guardada no nível 3, partida 2, e retoma de onde parou).
- **Próximo passo, em ciclos de até 10 minutos cada:**
  1. ~~duelo rápido v15 × v14~~: 75 partidas em 9 min 08 s, 36 MB, −14 ± 73 (pode ser sorte);
  2. ~~**qualidade das jogadas**~~: `peao conferir vA vB` (REGUA R18), 1 min 31 s para 65 partidas; v15 perde 37,9 centipeões por lance e a v14, 37,1, com 1 erro grave por partida cada;
  3. ~~**ajuste dos pesos por autojogo**~~: v16 (características × pesos, igual à v15), `peao autojogo` e `peao ajustar` prontos; v17 (material solto) −280 ± 101; v18 (material do livro) +5 ± 75; o sinal de 594 partidas é fraco;
  4. ~~**caçar os erros graves**~~: `peao erros vA vB` (REGUA R19); 73 erros graves da v18 em 70 partidas, a maioria por falta de profundidade, e a nota consumia dois terços do tempo da busca;
  5. ~~**a nota rápida (v19)**~~: 3,6 vezes mais rápida, +129 ± 76 contra a v18, erro grave de 1,0 para 0,8 por partida;
  6. ~~**a geração rápida (v20)**~~: lances legais 3,2 vezes mais rápidos, +75 ± 71 contra a v19, 36,1 centipeões perdidos por lance;
  7. ~~**a nota em bloco (v21)**~~: a nota na metade do tempo, +136 ± 74 contra a v20, 35,0 centipeões perdidos por lance e 0,6 erro grave por partida;
  8. ~~**a chave rápida e as notas guardadas (v22)**~~: a busca em 86% do tempo (pedia 85%), +57 ± 71 contra a v21 (pode ser sorte), 35,2 centipeões perdidos por lance;
  9. ~~**os lances conferidos sem jogar e ordenados de uma vez (v23)**~~: a busca em 88% do tempo da v22, +54 ± 68 (pode ser sorte), 32,4 centipeões perdidos por lance; a cobertura passou a caber em 10 minutos (decisão 0020);
  10. ~~**régua mais fina (decisão 0021, REGUA R20)**~~: o duelo rápido com um núcleo por versão e 8 partidas ao mesmo tempo joga umas 335 partidas em 9 minutos, com margem de ±33 (antes ±67); mediu a v23 contra a v21 em +78 ± 33 ("A é mais forte"). A redução dos lances tardios calibrada pela profundidade, testada fora do projeto, deu −0 ± 33 e foi descartada;
  11. ~~**a nota numa passada (v24)**~~: as mesmas características em 39% do tempo da nota da v21; a busca vai de cerca de 315 mil para 410 mil posições por segundo com um núcleo; **+50 ± 33 contra a v23** ("A é mais forte"), 33,1 centipeões perdidos por lance (a v23, 35,2);
  12. ~~**os pesos aprendidos da v24 (v25)**~~: 3 ciclos de autojogo, 2.055 partidas; +17 ± 32 contra a v24 no duelo oficial, cerca de +27 ± 19 somando três duelos; experimentos de busca descartados (lances calmos tardios −136, poda a 2 meios-lances −16, passe mais curto +12 ± 23) e números mágicos só +3% de velocidade;
  13. ~~**a rede pequena (v26)**~~ e o autojogo contínuo na nuvem (decisões 0023 e 0024): a rede, o treino e o `peao treinar` prontos; com 240 mil posições ela decorou, −68 ± 34 contra a v25; com 1,7 milhão (primeira rodada da nuvem, 15.991 partidas), −44 ± 33 num experimento;
  14. ~~**a rede com freio (v27)**~~: a rede treinada com 3,7 milhões de posições (notebook e duas rodadas da nuvem) e a correção limitada a ±50: **+100 ± 35 contra a v26** e cerca de +45 ± 23 contra a v25; o site com a evolução de cada versão (decisão 0025), com o bot em laranja e a IA em azul;
  15. ~~**o freio mais curto (v28)**~~: ±30 em vez de ±50, −3 ± 34 contra a v27 (cerca de +18 ± 19 em três duelos): entre 30 e 50 o freio quase não muda a força;
  16. ~~**a sequência guardada (v29)**~~: a busca guarda a linha principal enquanto pensa; o teste do programa de verdade parou de falhar (issue #50); −5 ± 32 contra a v28, joga igual;
  17. ~~**a torre atrás do peão passado (v30)**~~: primeiro ensinamento do livro de finais, depois do diagnóstico que achou 47% dos erros graves nos finais; +4 ± 33 contra a v29 (pode ser sorte), erros graves nos finais com torres de 50 para 40;
  18. ~~**pacote dos finais (v31)**~~: o mate básico, o rei e o peão, a regra do quadrado; −8 ± 32 contra a v30, joga igual: as situações do pacote quase não aparecem nos erros;
  19. ~~**o rei vai buscar o peão passado dele (v32)**~~: +7 ± 33 contra a v31; a soma da nuvem deu v30 × v29 +3 ± 16 e v31 × v30 +6 ± 15;
  20. ~~**com material a mais, não trocar peões (v33)**~~: −51 ± 33 contra a v32, mais fraca: o termo agia em toda posição sem damas e dava ao peão quase o dobro do valor;
  21. ~~**não trocar peões, só no final de verdade (v34)**~~: a v33 corrigida, +6 ± 33 contra a v32;
  22. ~~**o bispo cresce quando os peões saem (v35)**~~: −29 ± 33 contra a v34, pende para pior; a melhor continua a v34;
  23. ~~**com material a mais, trocar peças (v36)**~~: −0 ± 32 contra a v34, joga igual;
  24. ~~**o resto do livro de finais, em pacote (v37)**~~: −14 ± 32 contra a v36, pode ser sorte; o livro está todo usado;
  25. ~~**a rede treinada de novo, com freio de 75 (v38)**~~: 4,95 milhões de posições da nuvem; +65 ± 34 contra a v36;
  26. ~~**a rede treinada de novo outra vez (v39)**~~: o treino passou a ler só as 5 milhões de posições mais novas; nenhuma rede nova, nem o peão passado mais valioso, superou a v38 (de −42 a +8); a nota é 36% do tempo da busca, e a rede incremental daria uns 12%: **não entrou**;
  27. ~~**o Peão no Lichess**~~ (decisão 0028): conta de bot Peao_IA e ponte nossa em Python; 21 vitórias em 21 partidas contra bots de 1300 a 1600 na estreia;
  28. ~~**o livro de combinações em pacote (v40)**~~: cinco termos; **−35 ± 34 contra a v38**, mais fraca: a primeira fileira fraca e o ataque a f7 apontam para o lado que perde, e o presente de grego nunca aparece;
  29. ~~**as combinações que os dados confirmaram (v41)**~~: só o cavalo perto do rei e a torre na fileira aberta; **+9 ± 34 contra a v38**, cerca de +13 ± 24 com o experimento: joga pelo menos como a v38;
  30. ~~**a nuvem mede a v41**~~: v41 × v40 **+7 ± 8** em 5.911 partidas: as combinações valem pouco. Lição da v40: antes de medir um termo, contar nas posições de autojogo quantas vezes ele aparece e se aponta para quem ganhou;
  31. ~~**a rodada incompleta aproveitada (v42)**~~: em 100 ms, a última rodada era jogada fora inteira (uns 20% do tempo); agora os lances que ela terminou valem. **+84 ± 34 contra a v41**, cerca de +50 ± 20 com o experimento; 34,0 centipeões por lance. Reduzir mais os lances tardios, o histórico que rebaixa, a tabela guardada entre lances e a raiz com janela fechada não ganharam no experimento;
  32. ~~**o percurso das casas direto**~~ (regras, sem versão): perfil por amostragem com o gdb; a busca ficou uns 12% mais rápida para todas as versões;
  33. ~~**quatro ajustes da busca (v43, pacote)**~~: tabela entre lances, sem repetir a conta, passe maior e capturas sem afogamento; **+23 ± 14 contra a v42** em 2.001 partidas;
  34. ~~**a ordem escolhida aos poucos (v44)**~~: o mesmo jogo da v43, 4% mais rápido; +2 ± 33. Uma tabela de posições 4 vezes maior empatou (+1 ± 33);
  35. a seguir: a nuvem mede a v44 contra a v43; o Lichess joga com a v44 quando o usuário disser "joga". A nota é a maior fatia do tempo (a v25 e a rede); gerar os lances, a seguinte.
- **O grande salto (decisões 0016 a 0018):** v8 a v13 feitas; etapa 1 pronta (PGN, duelo, relatório), etapas 2 e 3 em parte (v11, v12 e v14, os quatro núcleos), etapa 4 começada (v13, segurança do rei). O plano, até o limite do notebook:
  1. **Medir melhor:** partidas salvas em PGN, duelo entre versões com centenas de partidas, relatório com gráficos.
  2. **Velocidade:** tabuleiro de 64 bits por tipo de peça, nota atualizada a cada lance, os 4 núcleos numa busca, controle do relógio.
  3. **Busca:** avaliação das trocas (SEE), janelas de aspiração, lances de contra-ataque, podas calibradas, xeques nas capturas.
  4. **Nota:** abertura e final separados, segurança do rei, mobilidade, finais, o resto dos livros.
  5. **Aprendizado:** pesos ajustados por partidas (autojogo e as fornecidas) e rede pequena com embeddings, feita do zero e treinada por autojogo.
  6. **Finais perfeitos:** tabelas Syzygy, só se o usuário fornecer.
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
