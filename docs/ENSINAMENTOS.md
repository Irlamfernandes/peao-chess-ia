# Caderno de ensinamentos

Até onde a IA já aprendeu, sem precisar ler o código. Cada ensinamento vem de um livro
fornecido pelo usuário e vira **uma versão**, com **requisitos** verificáveis, testes e
medição (decisões 0006 e 0013). O caminho é **passo a passo, devagar e documentado**:
a graça é ver a evolução.

Os PDFs ficam em `dados/livros/` (fora do git, por direitos autorais).
As páginas citadas são as **impressas no livro**.

## Onde estamos

- **Versão em jogo:** **v44 (a ordem escolhida aos poucos): joga como a v43** (+2 ± 33), uns 4% mais rápida. Antes: **v43 (quatro ajustes da busca, pacote): +23 ± 14 contra a v42** em 2.001 partidas; 34,1 centipeões perdidos por lance. Antes: **v42 (a rodada incompleta aproveitada): +84 ± 34 contra a v41**, cerca de +50 ± 20 somando o experimento; 34,0 centipeões perdidos por lance (a v41, 36,4). A v41 joga como a v40 na soma da nuvem (+7 ± 8 em 5.911 partidas). Antes: **v38 (a rede treinada de novo, com freio de 75): +65 ± 34 contra a v36**, cerca de +48 ± 20 somando três duelos; 29,8 centipeões perdidos por lance (a v36, 31,4). Antes: v36 (com material a mais, trocar peças), **−0 ± 32 contra a v34**: joga igual. A v37 (o resto do livro de finais, em pacote) deu **−14 ± 32 contra a v36** (pode ser sorte) e não a substitui. A v35 (o bispo cresce quando os peões saem) deu **−29 ± 33 contra a v34** (pode ser sorte, pende para pior) e não substitui a v34. A v34 (não trocar peões, só no final de verdade): **+6 ± 33 contra a v32**, joga pelo menos como ela; corrige a v33, que era **mais fraca que a v32: −51 ± 33**. O termo valia ±5 por peão no tabuleiro em qualquer posição sem damas, e um peão a mais virava +70: a v33 joga pelo peão. A melhor versão continua sendo a v32. A v32 (o rei vai buscar o peão passado dele): +7 ± 33 contra a v31 (pode ser sorte). Somando o notebook e a nuvem, v30 × v29 deu +3 ± 16 e v31 × v30, +6 ± 15: os ensinamentos de final valem pouco cada um. A v31 (pacote dos finais: o mate básico, o rei e o peão, a regra do quadrado): −8 ± 32 contra a v30, joga igual; os erros graves nos finais não caíram (103, eram 98), porque as situações do pacote quase não aparecem nas partidas. A v30 (a torre atrás do peão passado, primeiro ensinamento do livro de finais): +4 ± 33 contra a v29 (pode ser sorte), com os erros graves nos finais com torres de 50 para 40 (dentro do acaso). A v29 (a sequência guardada) joga como a v28 (−5 ± 32) e o painel não perde mais a sequência prevista. A v28 (o freio mais curto, ±30) **joga como a v27** (−3 ± 34 no duelo oficial; cerca de +18 ± 19 somando três duelos). **v27 (a rede com freio)**: **+100 ± 35 contra a v26** e cerca de +45 ± 23 contra a v25 nos experimentos. A rede, treinada com 3,7 milhões de posições de autojogo do notebook e da nuvem, corrige a nota da v25 em até meio peão. Antes: v26 (a rede pequena, treinada com 240 mil posições), −68 ± 34 contra a v25; v25 (os pesos aprendidos da v24), +17 ± 32 contra a v24, cerca de +27 ± 19 somando os três duelos do notebook. v24 (a nota numa passada, +50 ± 33 contra a v23). v23 (os lances conferidos sem jogar e ordenados de uma vez), 88% do tempo da v22 e +54 ± 68 contra ela (pode ser sorte); v22 (a chave rápida e as notas guardadas), 86% do tempo da v21 e +57 ± 71 contra ela; v21 (a nota em bloco), +136 ± 74 contra a v20; v20 (a geração rápida), +75 ± 71 contra a v19; v19 (a nota rápida), +129 ± 76 contra a v18.
- **v13:** 10 vitórias nos níveis 1, 2 e 3, 9 no nível 4, o mesmo placar da v12; no duelo, empate técnico com a v12 (+17 ± 105).
- **v12:** 10 vitórias nos níveis 1 a 3, 9 no nível 4.
- **v11:** 9 vitórias e 1 derrota no nível 1, pelo defeito do passe de vez. **v10:** 10 nos níveis 1 a 3, 7 no nível 4.
- **v9:** **10 vitórias nos níveis 1 e 2**, 9 vitórias e 1 derrota no nível 3.
- **v8, pela regra nova:** 9 vitórias e 1 empate no nível 1, e a medição parou aí.
- **v7, pela regra antiga:** vitórias do nível 1 ao 9 e 10 derrotas no nível 10.
- **Regra de subida:** desde 2026-11-07, só sobe de nível quem vence **todas** as partidas (decisão 0017). As versões até a v7 foram medidas pela regra antiga (pelo menos uma vitória).
- **Nível vencido (regra nova):** **3** (v10, v12 e v13; a v13 em 2026-11-15). A v14 parou no 2, por um empate (pode ser sorte). Antes: 2 (v9); 1 (v7, recalculado dos placares); a v8 e as anteriores, nenhum. O próximo marco são as 10 vitórias no nível 4.
- **Pela regra antiga:** 9 (v7).
- **v14 × v13 (duelo):** 24 vitórias, 10 empates, 6 derrotas, **+168 ± 105**: a v14 é mais forte.
- **v15 × v14 (duelo rápido, decisão 0019):** 30 vitórias, 12 empates, 33 derrotas, −14 ± 73: pode ser sorte.
- **v16 a v18 (aprendizado por autojogo):** a v16 é a v15 reescrita como características × pesos; a v17 (pesos aprendidos com o material solto) perdeu feio (−280 ± 101); a v18 (material do livro, o resto aprendido) empatou com a v16 (+5 ± 75).
- **v19 (a nota rápida):** a nota 3,6 vezes mais rápida, com as mesmas características e os pesos da v18: **+129 ± 76 contra a v18**, e o erro grave caiu de 1,0 para 0,8 por partida. É a versão em jogo.
- **v20 (a geração rápida):** os lances legais 3,2 vezes mais rápidos e as capturas 4,6 vezes: **+75 ± 71 contra a v19**, 36,1 centipeões perdidos por lance (a v19, 38,6). É a versão em jogo.
- **Régua mais fina (2026-12-05, decisão 0021):** o duelo rápido joga cada versão com um núcleo e 8 partidas ao mesmo tempo: umas 335 partidas em 9 minutos, margem de ±33. A v23 contra a v21 deu **+78 ± 33, "A é mais forte"**: a velocidade da v22 e da v23 ajudou. Um experimento fora do projeto, a redução dos lances tardios calibrada pela profundidade, deu −0 ± 33 e não virou versão.
- **Próximo passo:** a cada rodada da nuvem (umas 20 mil partidas, agora com a rede treinada junto), treinar de novo com tudo e medir; testar afrouxar o freio conforme os dados crescem (±50 hoje). Para a rede ficar mais barata: atualizar só o que o lance muda, em vez de calcular a rede inteira (hoje a busca fica uns 10% mais lenta). Os pesos ajustados na nuvem (peão passado na 7ª de 119 para 174) são candidatos a uma versão de pesos. Os finais pedem páginas de livro.
- **Livro em estudo:** os três da série *Xadrez Vitorioso*.

## Como um ensinamento entra (sempre nesta ordem)

1. **Leitura:** o trecho do livro é lido, e o que foi lido é marcado em "Livros" abaixo.
2. **Ficha proposta:** segue o modelo abaixo, com todos os campos. Situação: *proposta*.
3. **Aprovação:** o usuário aprova (ou muda) os requisitos. Situação: *aprovada*. Nada entra sem isso.
4. **Código com TDD:** cada requisito ganha pelo menos um teste, que cita o requisito (`// v1 R2`) e é citado na ficha. O hook só libera `motor/src/conhecimento/` com a ficha completa.
5. **Medição:** mesmas condições da versão anterior. O resultado entra na ficha, e a hipótese é conferida. Situação: *medida*.
6. **Uma versão por vez.** A próxima só começa depois da medição da anterior.

## Modelo de ficha

O hook confere se a ficha de cada versão nova tem todos estes campos.

```markdown
### vN · Nome curto do ensinamento

- **Fonte:** livro, capítulo e página(s) impressas
- **Citação:** o trecho do livro, entre aspas, com a página
- **Ensinamento:** a ideia em uma ou duas frases, com as nossas palavras
- **Por quê:** o que a IA ganha com isso; que erro da versão anterior isso corrige
- **Requisitos:**
  - R1: o que precisa ser verdade, de forma verificável
    - De onde vem: a página ou o trecho que justifica
    - Exemplo: uma posição (FEN) ou situação concreta
    - Como verificar: o teste (nome e arquivo) que prova o requisito
  - R2: ...
- **Limites:** o que a IA ainda NÃO faz com esta versão (para ninguém esperar demais)
- **Hipótese:** o que esperamos que aconteça na medição, antes de medir
- **Medição:** data, adversário, níveis, N partidas, tempo por lance, resultado e se a hipótese se confirmou
- **Situação:** proposta | aprovada | implementada | medida
```

## Versões

### v0 · Só as regras

- **Fonte:** nenhuma (só as regras do xadrez, Fase 1 do roteiro)
- **Citação:** nenhuma
- **Ensinamento:** nenhum. A IA conhece os lances legais e sorteia um deles.
- **Por quê:** é o ponto de partida. Mostra o nível de quem não sabe nada além de mover as peças, e toda versão é comparada com ele.
- **Requisitos:**
  - R1: joga sempre um lance legal
    - De onde vem: as regras do xadrez
    - Exemplo: na posição inicial, sorteia um dos 20 lances
    - Como verificar: `motor/src/jogador.rs` → `sempre_escolhe_um_lance_legal`; `motor/tests/partida_completa.rs` (3 partidas inteiras v0 × v0)
  - R2: sem lance legal (mate ou afogamento), não joga nada
    - De onde vem: as regras do xadrez
    - Exemplo: `7k/6Q1/6K1/8/8/8/8/8 b - - 0 1` (as pretas levaram mate)
    - Como verificar: `motor/src/jogador.rs` → `sem_lance_legal_nao_escolhe_nada`
  - R3: a mesma semente repete as mesmas escolhas (para as medições poderem ser repetidas)
    - De onde vem: decisão 0010 (experimento controlado)
    - Exemplo: duas IAs com a semente 42 escolhem os mesmos 20 lances
    - Como verificar: `motor/src/jogador.rs` → `a_mesma_semente_repete_as_mesmas_escolhas`
- **Limites:** não sabe o valor de nada: entrega a dama, ignora capturas, não protege o rei.
- **Hipótese:** perde para qualquer adversário que saiba capturar peças.
- **Medição:**
  - 2026-10-31, primeira medição na régua (`peao medir v0`, commit `079f0ff`, Stockfish 16, 10 partidas por nível, semente 10574221260170455901): **nível 1: 0 vitórias, 0 empates, 10 derrotas**, todas por xeque-mate, com média de **18,2 lances** por partida (a mais curta em 14, a mais longa em 26). **Nível vencido: nenhum ainda.**
  - **Hipótese confirmada:** perde para qualquer adversário que saiba capturar peças.
  - Antes da régua: em 2026-10-31 perdeu duas partidas para o Stockfish (nível 1 do PyChess), assistidas no painel. Na segunda, entregou a dama no lance 7 (Dd2-c3, capturada por um peão).
- **Situação:** medida (em jogo até a v1)

### v1 · Valor das peças e contar os pontos

- **Fonte:** *Xadrez Vitorioso: Estratégias*, Yasser Seirawan e Jeremy Silman, cap. 1 p. 12 e cap. 2 p. 15–16
- **Citação:**
  - p. 12: "M número 3: para jogar melhor, é preciso saber contar os pontos. [...] chega um momento em que ele tem duas Torres e quatro peões, o que soma 14 (5+5+4), e seu adversário tem uma Torre, um Bispo, um Cavalo e cinco peões, ou seja, 16 (5+3+3+5). O adversário, portanto, tem uma vantagem material de dois pontos. Simples, não é? É só usar a aritmética."
  - p. 15: "De todas as possíveis vantagens, a material é a mais poderosa e de mais fácil compreensão."
  - p. 15–16: "[...] os valores atribuídos às peças (peão – 1 ponto; Cavalo – 3 pontos; Bispo – 3 pontos; Torre – 5 pontos; e Dama – 9 pontos) e que seja capaz de deduzir quando está ganhando ou perdendo, de acordo com a soma dos valores das peças e a comparação da pontuação total dos jogadores."
- **Ensinamento:** cada peça vale pontos. Somando os pontos de cada lado e comparando, sabe-se quem está ganhando em material, e é melhor ficar com mais pontos que o adversário.
- **Por quê:** a v0 não distingue uma dama de um peão. Ela ignora capturas de graça e não tem motivo para preferir nada. Com os pontos, a IA passa a ter o primeiro critério para escolher um lance.
- **Requisitos:**
  - R1: os valores são peão 1, cavalo 3, bispo 3, torre 5 e dama 9
    - De onde vem: p. 15
    - Exemplo: na posição inicial, cada lado tem 8 + 3 + 3 + 3 + 3 + 5 + 5 + 9 = 39 pontos
    - Como verificar: `motor/src/conhecimento/material.rs` → `cada_peca_vale_os_pontos_do_livro`, `na_posicao_inicial_cada_lado_tem_39_pontos` ✅
  - R2: o rei não entra na conta
    - De onde vem: o livro só dá valor às outras cinco peças (p. 15). O rei nunca sai do tabuleiro e cada lado tem sempre um, então contá-lo não muda a comparação.
    - Exemplo: só os dois reis no tabuleiro → 0 pontos para cada lado
    - Como verificar: `motor/src/conhecimento/material.rs` → `o_rei_nao_entra_na_conta` ✅
  - R3: os pontos de um lado são a soma dos valores das peças dele
    - De onde vem: p. 12, o exemplo de 14 contra 16
    - Exemplo: `r1b3k1/ppppp3/2n5/8/8/8/PPPP4/R4R1K w - - 0 1` → brancas (2 torres e 4 peões) = 14; pretas (torre, bispo, cavalo e 5 peões) = 16
    - Como verificar: `motor/src/conhecimento/material.rs` → `soma_os_pontos_do_exemplo_do_livro` ✅
  - R4: o saldo de material é "meus pontos menos os do adversário"
    - De onde vem: p. 12 ("o adversário, portanto, tem uma vantagem material de dois pontos") e p. 16 ("comparação da pontuação total")
    - Exemplo: na posição do R3, o saldo das brancas é 14 − 16 = −2 e o das pretas é +2
    - Como verificar: `motor/src/conhecimento/material.rs` → `o_saldo_e_os_meus_pontos_menos_os_do_adversario` ✅
  - R5: entre os lances legais, a IA escolhe um dos que deixam o saldo maior **logo depois do próprio lance**. Se houver vários, sorteia entre eles.
    - De onde vem: p. 15 ("a material é a mais poderosa" das vantagens) e p. 12 (contar os pontos para jogar melhor)
    - Exemplo 1: `4k3/8/8/3r4/8/8/3Q4/4K3 w - - 0 1` → captura a torre (Dd2xd5): o saldo das brancas vai de +4 (dama 9 × torre 5) para +9. Qualquer outro lance deixa +4.
    - Exemplo 2: `4k3/8/8/1q1p4/2P5/8/8/4K3 w - - 0 1` → o saldo das brancas é −9 (peão 1 × dama e peão 10). O peão de c4 captura a dama (cxb5 → saldo 0), e não o peão (cxd5 → saldo −8).
    - Exemplo 3: na posição inicial, nenhum lance muda o saldo, então ela sorteia entre os 20, como a v0
    - Como verificar: `motor/src/conhecimento/contar_pontos.rs` → `captura_a_peca_que_esta_de_graca` (exemplo 1), `prefere_capturar_a_peca_que_vale_mais` (exemplo 2), `sem_nada_para_ganhar_sorteia_entre_todos` (exemplo 3), `promove_a_dama_porque_vale_mais`, `sem_lance_legal_nao_joga` ✅
  - R6: o painel mostra o saldo de material depois de cada lance da IA
    - De onde vem: o pedido do usuário de ver a evolução (decisão 0013)
    - Exemplo: `Material: eu 39 × 30 adversário (saldo +9)`
    - Como verificar: `motor/src/conhecimento/contar_pontos.rs` → `comenta_o_material_depois_do_lance`; `motor/src/uci.rs` → `conta_ao_painel_o_comentario_do_jogador`; `motor/tests/uci.rs` → `a_versao_mais_recente_joga_e_conta_ao_painel` ✅
- **Limites:**
  - Não olha a resposta do adversário. No exemplo `4k3/8/4p3/3p4/8/8/3Q4/4K3 w - - 0 1`, ela captura o peão de d5 com a dama (+1) sem ver que o peão de e6 recaptura a dama. Olhar à frente é a Fase 4 ("o pensar"), medida à parte. O limite está documentado num teste: `contar_pontos.rs` → `limite_conhecido_nao_ve_a_resposta_do_adversario`.
  - Não protege as próprias peças: só pensa no que ganha, não no que deixa atacado.
  - Não conhece nenhum outro princípio (desenvolvimento, centro, rei seguro).
- **Hipótese:** contra o Stockfish no nível mais baixo, ainda deve perder quase sempre, porque entrega peças defendidas. Mas deve aproveitar as peças que o adversário deixar de graça. Contra adversários bem fracos, que deixam peças soltas, deve ganhar mais que a v0.
- **Medição:**
  - 2026-10-31 (`peao medir v1`, commit `25e7edc`, Stockfish 16, 10 partidas por nível): **nível 1: 0 vitórias, 0 empates, 10 derrotas**, todas por xeque-mate, com média de **14,9 lances** (de 6 a 21). **Nível vencido: nenhum ainda.**
  - **Comparação com a v0:** durou **menos** (14,9 contra 18,2 lances). A diferença é de 3,3 lances, quase 2 vezes o erro padrão (1,9): **provavelmente real, mas ainda pode ser sorte** com só 10 partidas.
  - **Hipótese não confirmada:** esperávamos que ela durasse mais. A explicação mais provável aparece na partida assistida: ela vai atrás de peças sem ver a resposta (o limite conhecido), então troca peças maiores por menores e abre o próprio jogo, enquanto a v0 sorteava lances que muitas vezes não mexiam em nada.
  - Partida assistida no PyChess (2026-10-31, contra o Stockfish nível 1): recapturou certo (lance 5, Bxh3; lance 6, gxf4), mas pôs o bispo onde um peão capturava (lance 4, Bf4), trocou cavalo por peão (lance 9, Cxd4) e bloqueou um xeque com a dama, que foi capturada (lance 12, Dd2). O saldo foi de 0 a −20.
- **Situação:** medida em 2026-10-31. Implementada no mesmo dia (aprovada pelo usuário no mesmo dia: "vamos seguir"). Manifesto: `versoes/v1/manifesto.json`. Código: `motor/src/conhecimento/material.rs` (R1 a R4) e `contar_pontos.rs` (R5 e R6). É a versão que joga no PyChess (`peao` usa sempre a mais recente).

### v2 · Pensar na resposta do adversário

- **Fonte:** *Xadrez Vitorioso: Estratégias*, Yasser Seirawan e Jeremy Silman, cap. 1 p. 12 (mandamento nº 5)
- **Citação:** p. 12: "M número 5: o último M é também o mais importante. Suponhamos que a Dama seja atacada. Se não for movida, será capturada. Se recuar, será salva. Se avançar, poderá capturar um peão e, ainda assim, ficará em segurança. O enxadrista decide jogar pelo peão e, ao tomar essa decisão, exerce seu poder de raciocínio." E logo depois: "o essencial em qualquer processo educativo: o pensamento crítico".
- **Ensinamento:** antes de jogar, pense no que o adversário pode fazer em resposta. Uma peça atacada que não sai do lugar é capturada, e a melhor escolha é a que continua segura depois da resposta dele.
- **Por quê:** a v1 conta os pontos só do próprio lance. Na medição, ela durou menos que a v0, porque ia atrás de peças defendidas e deixava as próprias peças atacadas (o bispo no lance 4, o cavalo no 9 e a dama no 12 da partida assistida).
- **Requisitos:**
  - R1: para cada lance possível, a IA considera **todas as respostas legais** do adversário e supõe que ele escolhe a que for **pior para ela** em pontos (o adversário também sabe contar).
    - De onde vem: p. 12 ("se não for movida, será capturada": a resposta do adversário decide o valor do lance)
    - Exemplo: `4k3/8/4p3/3p4/8/8/3Q4/4K3 w - - 0 1` → o saldo das brancas é +7 (dama × dois peões). Capturar o peão de d5 com a dama leva a +8 na hora, mas a **−1** depois da resposta, porque o peão de e6 recaptura a dama. Já um lance tranquilo, como Dd3, continua em +7.
    - Como verificar: `motor/src/conhecimento/resposta.rs` → `o_pior_caso_considera_a_resposta_do_adversario` ✅
  - R2: ela joga um dos lances cujo pior caso é o melhor; se houver vários, sorteia entre eles
    - De onde vem: p. 12 (escolher a jogada que "ainda assim ficará em segurança")
    - Exemplo 1: na mesma posição, ela **não** captura o peão defendido
    - Exemplo 2 (a dama atacada, como no livro): `4k3/2p5/3p4/2p5/3Q4/8/8/4K3 w - - 0 1` → a dama em d4 está atacada pelo peão de c5. As duas capturas são armadilhas: Dxc5 é recapturada pelo peão de d6, e Dxd6 pelo de c7. A v1 capturaria e perderia a dama; a v2 **recua a dama para uma casa segura** ("se recuar, será salva").
    - Exemplo 3: `4k3/8/8/3r4/8/8/3Q4/4K3 w - - 0 1` → continua capturando a torre que está de graça (ninguém recaptura)
    - Como verificar: `motor/src/conhecimento/resposta.rs` → `nao_captura_a_peca_defendida` (exemplo 1), `a_dama_atacada_recua_para_uma_casa_segura` (exemplo 2), `continua_capturando_a_peca_de_graca` (exemplo 3), `sem_lance_legal_nao_joga` ✅
  - R3: o lance que dá xeque-mate é sempre o melhor, e o que deixa o adversário sem lance sem ser mate (afogamento) vale como saldo 0
    - De onde vem: as regras do jogo (o objetivo é o mate). Sem isso, contar só pontos ignoraria o mate, porque o rei não vale pontos.
    - Exemplo: `7k/8/6K1/8/8/8/8/Q7 w - - 0 1` → Da8 é mate
    - Como verificar: `motor/src/conhecimento/resposta.rs` → `o_xeque_mate_e_sempre_o_melhor`, `nao_afoga_o_adversario_quando_esta_ganhando` ✅
  - R4: o painel mostra a **resposta prevista**: o lance do adversário que ela considerou o pior para ela
    - De onde vem: a visão do projeto ("diz qual jogada pensou em fazer e por quê", "confere se acertou") e o glossário (resposta prevista)
    - Exemplo: `Espero: Peão de e6 captura a dama em d5 · Material: eu 0 × 1 adversário (saldo -1)`
    - Como verificar: `motor/src/conhecimento/resposta.rs` → `comenta_a_resposta_prevista`, `sem_resposta_o_comentario_diz_por_que`; `motor/tests/uci.rs` → `a_versao_mais_recente_joga_e_conta_ao_painel` ✅
- **Limites:**
  - Olha só uma resposta: não vê que, depois da resposta dele, ela poderia recapturar (trocas de várias peças).
  - Supõe que o adversário sempre faz a captura mais forte; não pensa em ameaças que demoram mais de um lance.
  - Não percebe quando a resposta do adversário dá mate nela: o rei não vale pontos, então só o material conta.
  - Continua sem nenhum princípio de estratégia (desenvolvimento, centro, rei seguro).
- **Hipótese:** deve parar de entregar peças de graça, e por isso durar mais que a v1 (14,9) e que a v0 (18,2). Ainda deve perder no nível 1, mas com alguma chance de empate.
- **Medição:**
  - 2026-10-31 (`peao medir v2`, commit `da0d979`, Stockfish 16, 10 partidas por nível): **nível 1: 0 vitórias, 0 empates, 10 derrotas**, todas por xeque-mate, com média de **21,9 lances** (de 9 a 35). **Nível vencido: nenhum ainda.**
  - **Comparação:** +7,0 lances sobre a v1 (14,9), **2,0 erros padrão: melhora real**. +3,7 sobre a v0 (18,2), 1,1 erro padrão: pode ser sorte.
  - **Hipótese confirmada em parte:** durou mais que a v1, sem dúvida. As partidas se dividem em dois grupos: umas longas (31, 31, 34, 35 lances), em que ela segura o material, e outras curtas (9, 11, 15, 16), em que leva mate cedo. O limite "não percebe quando a resposta do adversário dá mate nela" explica as curtas.
  - Partida assistida no PyChess (2026-10-31, contra o Stockfish nível 1): material empatado até o lance 15 (a v1 estava com −2 no lance 6). Acertou a resposta prevista nos lances 14 (exd4) e 22 (Dxh2). Perdeu material com dois garfos de cavalo (lances 16 a 21), que ela não vê porque olha uma resposta só. Nos lances calmos, a resposta prevista é arbitrária (a primeira da lista, já que todas empatam).
- **Situação:** medida em 2026-10-31. Implementada no mesmo dia (aprovada no mesmo dia: "pode seguir", com o R3, que vem das regras e não do livro). Manifesto: `versoes/v2/manifesto.json`. Código: `motor/src/conhecimento/resposta.rs`. É a versão que joga no PyChess.

### v3 · Nenhum material vale o mate

- **Fonte:** *Xadrez Vitorioso: Estratégias*, Yasser Seirawan e Jeremy Silman, cap. 1 p. 14
- **Citação:** p. 14: "Outro exemplo, você ganha uma peça e adquire vantagem material, mas nesse processo enfraquece as defesas do Rei. O que há de bom em ter uma peça a mais quando tudo que você pode fazer é assistir de forma passiva ao xeque-mate imposto pelo adversário? Nesse caso, você superavaliou a vantagem de ter uma peça a mais e, para resumir, perdeu a partida." Na mesma página, entre as vantagens estáticas: "segurança na posição do Rei".
- **Ensinamento:** o mate decide a partida. Um lance que deixa o adversário dar xeque-mate é o pior possível, seja qual for o material.
- **Por quê:** a v2 conta só pontos, e o rei não vale pontos. Por isso, ela não vê quando a resposta do adversário é mate. Na medição, 4 das 10 partidas acabaram cedo (9, 11, 15 e 16 lances).
- **Requisitos:**
  - R1: no pior caso de um lance, a resposta do adversário que dá xeque-mate nela vale **menos que qualquer saldo**
    - De onde vem: p. 14 ("o que há de bom em ter uma peça a mais quando [...] o xeque-mate")
    - Exemplo: o mate do louco. Depois de 1.f3 e5 (`rnbqkbnr/pppp1ppp/8/4p3/8/5P2/PPPPP1PP/RNBQKBNR w KQkq e6 0 2`), o lance 2.g4 deixa a dama preta dar mate em h4. O pior caso de g4 fica abaixo de qualquer saldo.
    - Como verificar: `motor/src/conhecimento/mate.rs` → `levar_mate_vale_menos_que_qualquer_saldo`, `sem_mate_a_avaliacao_e_o_material` ✅
  - R2: ela nunca escolhe um lance que permite mate imediato quando existe algum que não permite
    - De onde vem: p. 14
    - Exemplo: na posição do R1, ela não joga g4
    - Exemplo 2 (a dama envenenada): `r6k/6pp/8/8/4q3/8/3N1PPP/6K1 w - - 0 1` → a dama preta em e4 está de graça para o cavalo de d2, mas é o cavalo que guarda a primeira fileira. Se ele capturar, a torre preta dá mate em a1. A v2 captura; a v3 recusa.
    - Como verificar: `motor/src/conhecimento/mate.rs` → `nunca_permite_o_mate_do_louco` (40 sementes), `recusa_a_dama_que_custaria_o_mate`; `motor/src/versoes.rs` → `a_v3_nao_deixa_levar_mate` ✅
  - R3: todo o resto da v2 continua valendo (pior caso pelo material, o próprio mate como melhor lance, afogamento 0, sorteio nos empates, resposta prevista no painel)
    - De onde vem: as versões são cumulativas
    - Como verificar: `motor/src/conhecimento/mate.rs` → `continua_sabendo_o_que_a_v2_sabia`. A v3 usa o mesmo código da v2 (`resposta.rs`), trocando só a avaliação (padrão Strategy), e os testes da v2 continuam passando ✅
- **Limites:**
  - Vê só o mate **imediato** do adversário (no lance seguinte). Ameaças de mate em dois lances continuam invisíveis.
  - Continua sem ver os garfos (ataque duplo) e as trocas longas.
- **Hipótese:** as partidas curtas (mate cedo) devem sumir ou diminuir, e a média deve subir acima dos 21,9 lances da v2. Ainda deve perder no nível 1.
- **Medição:**
  - 2026-10-31 (`peao medir v3`, commit `7c89432`, Stockfish 16, 10 partidas por nível): **nível 1: 0 vitórias, 0 empates, 10 derrotas**, todas por xeque-mate, com média de **27,7 lances** (de 9 a 41). **Nível vencido: nenhum ainda.**
  - **Comparação:** +5,8 lances sobre a v2 (21,9), 1,3 erro padrão: pode ser sorte. +9,5 sobre a v0 (18,2), **2,8 erros padrão: melhora real** desde o começo.
  - **Hipótese confirmada em parte:** as partidas curtas (menos de 20 lances) caíram de 6 (v2) para 3, e a média subiu. A diferença para a v2 ainda pode ser sorte com N = 10.
  - Partida assistida no PyChess (2026-10-31, contra o Stockfish nível 1): no lance 25 ela previu "Cavalo de d1 para e3 (xeque-mate)": viu o mate chegando, e só jogou porque todos os lances levavam a ele. Acertou a resposta prevista nos lances 4 e 9. Perdeu a dama no lance 8 por um garfo de cavalo com xeque (Cc2+), o ataque duplo que ela ainda não vê. Começou sem plano (g4, g5, gxh6): não tem princípios de abertura.
- **Situação:** medida em 2026-10-31. Implementada no mesmo dia (aprovada: "sim"). Manifesto: `versoes/v3/manifesto.json`. Código: `motor/src/conhecimento/mate.rs`. É a versão que joga no PyChess.

### v4 · Desenvolver as peças

- **Fonte:** *Xadrez Vitorioso: Estratégias*, Yasser Seirawan e Jeremy Silman, cap. 2 p. 16
- **Citação:**
  - p. 16, a definição: "Pressuponho também que o leitor possua a compreensão do conceito de desenvolvimento – processo de mover as peças de suas posições iniciais para posições novas e mais eficazes."
  - p. 16, a regra: "Depois de ganhar algum material, não ataque logo o adversário. Ao invés, consolide com tranqüilidade sua posição, desenvolva todas as forças e proteja o Rei. [...] Em resumo: Seja paciente e desenvolva suas forças!"
- **Ensinamento:** tirar as peças das casas onde começaram. Uma peça que ainda está na casa inicial não ajuda em nada; quando o material está garantido, o próximo passo é pôr o exército em jogo.
- **Por quê:** quando nenhum lance muda o material, a v3 sorteia. Por isso ela começa as partidas sem plano (na partida assistida: g4, g5, gxh6), com as peças paradas em casa enquanto o adversário se desenvolve.
- **Requisitos:**
  - R1: uma peça (cavalo, bispo, torre ou dama) está **desenvolvida** quando não está em nenhuma das casas iniciais das peças do seu tipo e da sua cor. Peões e o rei não contam.
    - De onde vem: p. 16 ("mover as peças de suas posições iniciais para posições novas"). O livro diz "peças", e no livro os peões são contados à parte (*Táticas* p. 18: "Peças (não peões)"). O rei fica de fora porque a mesma frase da p. 16 o trata à parte ("desenvolva todas as forças e proteja o Rei").
    - Exemplo: na posição inicial, 0 de cada lado. Depois de 1.Cf3, as brancas têm 1. Um cavalo branco que volta para b1 ou g1 deixa de contar.
    - Como verificar: `motor/src/conhecimento/desenvolvimento.rs` → `na_posicao_inicial_nenhuma_peca_esta_desenvolvida`, `a_peca_que_sai_de_casa_esta_desenvolvida`, `peoes_e_rei_nao_contam` ✅
  - R2: o material e o mate vêm primeiro. Ela calcula o pior caso como a v3; **entre os lances com o melhor pior caso**, joga um dos que deixam mais peças dela desenvolvidas depois do próprio lance. Se houver vários, sorteia entre eles.
    - De onde vem: p. 16 ("seja paciente e desenvolva suas forças"). O desenvolvimento vem depois do material porque a regra começa com "depois de ganhar algum material", e na p. 15 a material é "a mais poderosa" das vantagens.
    - Exemplo 1: na posição inicial, ela sai sempre com um cavalo (Ca3, Cc3, Cf3 ou Ch3): são os únicos lances que desenvolvem, e nenhum perde material.
    - Exemplo 2 (não desenvolve se isso custa material): `4k3/8/8/8/1p4p1/8/PPPPPPPP/RNBQKBNR w - - 0 1` → os peões pretos de b4 e g4 atacam a3, c3, f3 e h3, as quatro casas para onde os cavalos podem ir. Ela não tira nenhum cavalo; joga um lance de peão seguro (b3, d3, d4, e3, e4 ou g3).
    - Como verificar: `motor/src/conhecimento/desenvolvimento.rs` → `na_posicao_inicial_sai_com_um_cavalo` (40 sementes), `nao_desenvolve_se_isso_custa_material` ✅
  - R3: todo o resto da v3 continua valendo (nunca permite o mate imediato, pior caso pelo material, o próprio mate como melhor lance, afogamento 0, a resposta prevista no painel)
    - De onde vem: as versões são cumulativas
    - Como verificar: `motor/src/conhecimento/desenvolvimento.rs` → `continua_sabendo_o_que_a_v3_sabia`, `sem_lance_legal_nao_joga`. A v4 usa o mesmo pior caso da v3 (`resposta.rs` → `melhores_lances`, com a avaliação `material_ou_mate`) e só desempata pelo desenvolvimento; os testes da v2 e da v3 continuam passando ✅
  - R4: o painel mostra quantas peças cada lado tem desenvolvidas, depois do comentário da v3
    - De onde vem: o pedido do usuário de ver a evolução (decisão 0013)
    - Exemplo: `Espero: ... · Material: eu 39 × 39 adversário (saldo 0) · Desenvolvidas: eu 1 × 0 adversário`
    - Como verificar: `motor/src/conhecimento/desenvolvimento.rs` → `comenta_as_pecas_desenvolvidas`; `motor/src/versoes.rs` → `a_v4_desenvolve_as_pecas`; `motor/tests/uci.rs` → `a_versao_mais_recente_joga_e_conta_ao_painel` ✅
- **Limites:**
  - Não sabe **quais** peças tirar primeiro: para ela, tirar a dama ou um cavalo vale o mesmo. O livro ainda não disse a ordem.
  - Não sabe o que é uma casa "mais eficaz": só sabe que a peça saiu de casa. Um cavalo na borda (Ca3) vale o mesmo que no centro (Cf3).
  - Não faz o roque nem protege o rei de propósito ("proteja o Rei" fica para outra versão).
  - Continua sem ver os garfos (ataque duplo): isso é a v5.
  - Depois que todas as peças saíram de casa, volta a sortear entre os lances iguais.
- **Hipótese:** as aberturas devem mudar (peças fora de casa em vez de lances de peão soltos), e isso dá para ver no painel. Na medição, o efeito deve ser **pequeno**: as derrotas da v3 vêm de táticas (garfos e mate), não da abertura. Esperamos uma média parecida com os 27,7 lances da v3, talvez um pouco maior, ainda sem vitória.
- **Medição:**
  - 2026-10-31 (`peao medir v4`, commit `b9ee6d8`, Stockfish 16, 10 partidas por nível, semente 14297694736332029264):
    - **nível 1: 1 vitória, 0 empates, 9 derrotas**, média de **29,6 lances** (de 15 a 47). **A primeira vitória do Peão: venceu de brancas, por xeque-mate, em 38 lances (partida 9).**
    - **nível 2: 0 vitórias, 0 empates, 10 derrotas**, média de **30,1 lances** (de 18 a 45). Primeira vez que a régua subiu de nível.
    - **Nível vencido: 1** (primeiro marco).
  - **Comparação no nível 1:** +1,9 lance sobre a v3 (27,7), só 0,4 erro padrão: **pode ser sorte**. +11,4 sobre a v0 (18,2), 3,5 erros padrão: melhora real desde o começo. Partidas com menos de 20 lances: 1 (a v3 teve 3, a v2 teve 6).
  - **Sobre a vitória, com honestidade:** 1 vitória em 10 contra 0 em 10 da v3 ainda não prova que a v4 joga melhor; com N = 10, uma vitória pode vir da sorte do sorteio. Mas é o primeiro marco da régua, e a partida pode ser repetida com a mesma semente.
  - **Hipótese:** confirmada quanto à média (efeito pequeno, perto dos 27,7). **Errada quanto à vitória:** esperávamos "ainda sem vitória", e veio a primeira.
- **Situação:** medida em 2026-10-31. Implementada no mesmo dia (aprovada no mesmo dia: "vamos para 4 primeiro depois para 5", contando a dama e as torres como no livro). Manifesto: `versoes/v4/manifesto.json`. Código: `motor/src/conhecimento/desenvolvimento.rs`. É a versão que joga no PyChess.

### v5 · O ataque duplo: olhar quatro meios-lances

- **Fonte:** *Xadrez Vitorioso: Táticas*, Yasser Seirawan e Jeremy Silman, cap. 2 p. 19 e 27
- **Citação:**
  - p. 19: "O ataque duplo, como o próprio nome indica, é um ataque a duas peças ou peões de uma só vez. [...] A melhor alternativa é o ataque simultâneo a duas peças ou peões, situação em que apenas um pode ser defendido pelo adversário. Esse tipo de ataque é a base de grande parte do jogo tático no xadrez."
  - p. 27: "No Diagrama 10, o material está igual, mas as brancas mudam a situação dramaticamente com 1.Cc7+, atacando tanto o Rei quanto a Torre com um garfo. As pretas têm de mover o Rei, o que permite 2.Cxa8 e deixa as brancas com uma Torre a mais." E logo depois: "aprenda com essa lição e no futuro procure se defender dessas possibilidades."
- **Ensinamento:** quem ataca duas peças de uma vez ganha uma delas, porque o adversário só consegue salvar uma. Para ver isso é preciso pensar dois lances de cada lado: eu ataco, ele salva uma, eu capturo a outra, e ele responde.
- **Por quê:** a v4 olha só um lance de cada lado (o dela e a resposta). O garfo só custa material no **segundo** lance do adversário, então ela não vê nem os garfos que sofre nem os que poderia dar. Nas partidas assistidas, os garfos de cavalo custaram a dama (v3, lance 8, Cc2+) e duas peças (v2, lances 16 a 21).
- **Requisitos:**
  - R1: ela olha **4 meios-lances** à frente: o lance dela, a resposta dele, o lance seguinte dela e a resposta seguinte dele. Supõe que cada lado escolhe o melhor para si (ela o maior saldo, ele o menor) e, no fim, avalia como a v3 (material, e levar mate pior que qualquer saldo). Se um lado fica sem lance no meio do caminho, vale como na v2: o mate é o melhor para quem deu, e o afogamento vale 0.
    - De onde vem: p. 19 ("apenas um pode ser defendido": o valor do garfo só aparece depois que o adversário salva uma peça e a outra é capturada) e p. 27 (1.Cc7+, a resposta forçada e 2.Cxa8)
    - Exemplo (Diagrama 10, p. 27): `r3k3/5ppp/5n2/1N6/8/8/5PPP/5RK1 w - - 0 1` → o material está igual (11 × 11). Pelos 4 meios-lances, Cc7+ vale **+5**: o rei preto sai, o cavalo captura a torre de a8, e nada recaptura.
    - Como verificar: `motor/src/conhecimento/ataque_duplo.rs` → `o_garfo_vale_a_peca_que_ganha` ✅
  - R2: ela **aplica** o garfo quando ele ganha material
    - De onde vem: p. 27 (Diagramas 10 e 11)
    - Exemplo 1 (Diagrama 10): joga Cc7+.
    - Exemplo 2 (Diagrama 11, o garfo real): `r3k3/5ppp/r3qn2/1N2p3/4P3/4Q3/5PPP/1R3RK1 w - - 0 1` → joga Cc7+, que ataca o rei, a dama e as duas torres.
    - Como verificar: `motor/src/conhecimento/ataque_duplo.rs` → `aplica_o_garfo_de_cavalo`, `aplica_o_garfo_real`; `motor/src/versoes.rs` → `a_v5_ve_o_ataque_duplo` ✅
  - R3: ela **se defende** do garfo: não joga um lance que deixa o adversário garfar e ganhar material, quando existe um que não deixa
    - De onde vem: p. 27 ("procure se defender dessas possibilidades")
    - Exemplo: a mesma posição do Diagrama 10, mas com as pretas jogando (`r3k3/5ppp/5n2/1N6/8/8/5PPP/5RK1 b - - 0 1`). Um lance como h6 deixa o Cc7+ ganhar a torre (−5 em 4 meios-lances). Ela joga um lance que não perde nada, como tirar a torre de a8, tirar o rei de e8 ou cobrir c7 com Cd5.
    - Como verificar: `motor/src/conhecimento/ataque_duplo.rs` → `se_defende_do_garfo` ✅
  - R4: todo o resto da v4 continua valendo: entre os lances com o melhor valor, prefere o que desenvolve as peças; nunca permite o mate imediato; captura o que está de graça; dá o mate quando pode
    - De onde vem: as versões são cumulativas
    - Como verificar: `motor/src/conhecimento/ataque_duplo.rs` → `continua_sabendo_o_que_a_v4_sabia`, `sem_lance_legal_nao_joga` ✅. Na implementação, esse teste achou um problema: com um mate em um lance disponível, ela jogava um mate em dois, porque na busca os dois valiam o mesmo (e ela poderia adiar o mate para sempre). Agora o mate mais próximo vale mais.
  - R5: o painel mostra a **sequência prevista** (a resposta dele, o lance seguinte dela e a resposta seguinte dele) e o material no fim dela, além das peças desenvolvidas
    - De onde vem: a visão do projeto ("diz qual jogada pensou em fazer e por quê") e o glossário (variante principal)
    - Exemplo, depois de 1.Cc7+ no Diagrama 10: `Espero: Rei de e8 para d8 · depois eu: Cavalo de c7 captura a torre em a8 · e ele: ... · Material: eu 11 × 6 adversário (saldo +5) · Desenvolvidas: ...`
    - Como verificar: `motor/src/conhecimento/ataque_duplo.rs` → `comenta_a_sequencia_prevista`; `motor/tests/uci.rs` → `a_versao_mais_recente_joga_e_conta_ao_painel` ✅. O material mostrado passa a ser o do fim da sequência prevista.
  - R6 (técnico, sem conhecimento novo): para pensar rápido, a busca usa a **poda alfa-beta**: deixa de olhar respostas que já não podem mudar a escolha. A escolha é **a mesma** de olhar tudo; só fica mais rápida.
    - De onde vem: sem os cortes, 4 meios-lances são cerca de 1,5 milhão de posições por lance (35⁴), e cada medição levaria horas
    - Como verificar: `motor/src/conhecimento/ataque_duplo.rs` → `a_poda_nao_muda_a_escolha` (compara valores e escolhas com a busca completa em 6 posições) ✅. No programa compilado, cada lance leva de 0,3 a 1,6 s no meio do jogo.
- **Limites:**
  - Vê só até o 4º meio-lance (o horizonte). Uma troca ou um garfo que só termina no 5º fica invisível, e ela pode achar que ganhou uma peça que será recapturada logo depois.
  - Não sabe o que é um garfo: só vê o resultado (o material ganho). Por isso também enxerga os ataques descobertos e os garfos de peão, desde que se resolvam em 4 meios-lances.
  - Pensa mais devagar que a v4, e as medições vão demorar mais.
  - O horizonte deixa ela pessimista: se ele pode capturar uma peça defendida no 4º meio-lance, ela conta a peça como perdida, porque a recaptura viria no 5º (na partida de teste, depois de 1.e4, ela previu `Dama de f3 captura o peão em f7` com saldo −1). A v2 tinha o mesmo limite, um nível antes.
  - Continua sem roque de propósito e sem saber quais peças desenvolver primeiro.
- **Hipótese:** menos peças perdidas por garfo e alguns garfos aplicados por ela. A média de lances deve subir no nível 1, com **mais de 1 vitória em 10**, e pode vir a primeira vitória no nível 2.
- **Medição:**
  - 2026-10-31 (`peao medir v5`, commit `a84e540`, Stockfish 16, 10 partidas por nível, semente 13288302209770659075):
    - **nível 1: 3 vitórias, 0 empates, 7 derrotas**, média de **74,4 lances** (de 25 a 119). Venceu de brancas (61 lances) e duas vezes de pretas (55 e 69): **a primeira vitória de pretas.**
    - **nível 2: 0 vitórias, 3 empates, 7 derrotas**, média de **65,4 lances** (de 24 a 166). **Os primeiros empates do Peão:** dois pela regra dos 50 lances (129 e 166 lances) e um por repetição tripla (46).
    - **Nível vencido: 1** (o mesmo da v4; o próximo marco continua sendo a primeira vitória no nível 2).
  - **Comparação com a v4:**
    - Duração no nível 1: **74,4 contra 29,6 lances, 4,3 erros padrão: melhora real**, a maior até agora. No nível 2: 65,4 contra 30,1, 2,4 erros padrão: também real.
    - Vitórias no nível 1: 3 em 10 contra 1 em 10. **Ainda pode ser sorte** (teste exato de Fisher, unilateral: p ≈ 0,29); com N = 10, é preciso mais partidas para afirmar.
    - Partidas com menos de 30 lances no nível 1: só 1 (a v4 teve 6).
  - **Hipótese:** confirmada. "Mais de 1 vitória em 10 no nível 1": vieram 3. "Talvez a primeira vitória no nível 2": não veio, mas vieram os primeiros empates.
  - Partidas muito longas (106, 115, 119 lances no nível 1; 129 e 166 no nível 2) sugerem que ela já segura o material, mas não sabe converter a vantagem em mate. O livro trata disso em *Estratégias* cap. 2 ("Como aproveitar uma vantagem material").
- **Situação:** medida em 2026-10-31. Implementada no mesmo dia (aprovada no mesmo dia: "sim", com o R6, a poda alfa-beta). Manifesto: `versoes/v5/manifesto.json`. Código: `motor/src/conhecimento/ataque_duplo.rs`. É a versão que joga no PyChess.

### v6 · À frente em material, trocar peças

- **Fonte:** *Xadrez Vitorioso: Estratégias*, Yasser Seirawan e Jeremy Silman, cap. 2 p. 26–27 (com *Táticas* cap. 2 p. 23)
- **Citação:**
  - *Estratégias* p. 26: "quando a superioridade material é nossa, tentamos eliminar a possibilidade de truques numa posição. Trocar peças num momento de vantagem material é um ótimo modo de evitar golpes baratos. A estratégia é a seguinte: Quando estiver numa posição de superioridade material, troque, troque!"
  - *Estratégias* p. 26: "O conceito de trocar peças é particularmente útil quando podemos chegar ao final com a vantagem de um peão ou mais. Nesse caso, o pobre adversário, reduzido a uma peça ou duas, não terá condições de se defender bem e muito menos de atacar."
  - *Táticas* p. 23: "Quando estiver à frente em material, uma boa idéia é trocar peças do mesmo valor. Por quê? Porque à medida que o número de peças no tabuleiro diminui, aumenta a importância relativa da vantagem material, mesmo quando essa vantagem é de apenas um peão."
- **Ensinamento:** quem está à frente em material quer menos peças no tabuleiro. Entre caminhos que deixam o mesmo saldo, prefira o que troca peças.
- **Por quê:** na medição da v5, várias partidas passaram de 100 lances e dois empates vieram pela regra dos 50 lances. Ela segura o material, mas, com o saldo igual, trocar ou não trocar vale o mesmo para ela, e as peças do adversário continuam no tabuleiro para os "golpes baratos".
- **Requisitos:**
  - R1: o material continua vindo primeiro. Só entre caminhos com o **mesmo saldo**, quando ela está **à frente** (saldo maior que 0) no fim da sequência prevista, vale mais o que deixa **menos material no tabuleiro** (somando os dois lados)
    - De onde vem: *Estratégias* p. 26 ("troque, troque!") e *Táticas* p. 23 ("trocar peças do mesmo valor")
    - Exemplo: com saldo +1 para ela, um fim com 20 pontos no tabuleiro vale mais que um fim com 35; um fim com saldo +2 vale mais que qualquer fim com saldo +1
    - Como verificar: `motor/src/conhecimento/trocas.rs` → `a_frente_menos_material_vale_mais`, `o_saldo_continua_vindo_primeiro` ✅
  - R2: quando ela **não** está à frente (saldo 0 ou negativo), nada muda: a avaliação é a da v5
    - De onde vem: a regra do livro é para quem tem "superioridade material"
    - Como verificar: `motor/src/conhecimento/trocas.rs` → `sem_vantagem_nada_muda` ✅
  - R3: com vantagem, ela troca peças quando pode
    - De onde vem: *Estratégias* p. 26 ("troque, troque!")
    - Exemplo: `4k3/3nr3/8/8/8/8/P2NR3/4K3 w - - 0 1` → as brancas têm um peão a mais (9 × 8), e as torres se olham na coluna e, cada uma defendida pelo seu rei. Para a v5, a troca das torres (Txe7+ Rxe7) empata com outros 11 lances, porque o saldo fica em +1 em todos. A v6 troca sempre.
    - **Correção feita na implementação (2026-10-31):** o exemplo aprovado era a troca das damas em `3r2k1/5ppp/8/8/3q4/8/P2Q1PPP/4R1K1 w - - 0 1`, com a frase "a v5 tanto troca quanto recua a dama". O teste mostrou que isso estava errado: a v5 já trocava sempre ali, porque todo recuo deixa a dama preta capturar um peão no 4º meio-lance. O exemplo não mostrava diferença entre as versões, e foi trocado por este, que mostra.
    - Como verificar: `motor/src/conhecimento/trocas.rs` → `com_vantagem_troca_pecas` (confere os 12 lances da v5, o único da v6 e 10 sementes) ✅
  - R4: todo o resto da v5 continua valendo (4 meios-lances com a poda alfa-beta, garfos, o mate mais próximo, desenvolvimento como desempate, nunca permite o mate imediato)
    - De onde vem: as versões são cumulativas
    - Como verificar: `motor/src/conhecimento/trocas.rs` → `continua_sabendo_o_que_a_v5_sabia`, `a_poda_nao_muda_a_escolha` (a busca da v5 passou a receber o critério de avaliação, padrão Strategy, sem mudar a v5) ✅
  - R5: quando ela está à frente em material, o painel avisa: `· À frente: busco trocas`
    - De onde vem: o pedido do usuário de ver a evolução (decisão 0013)
    - Como verificar: `motor/src/conhecimento/trocas.rs` → `avisa_quando_busca_trocas`; `motor/src/versoes.rs` → `a_v6_troca_pecas_quando_esta_a_frente` ✅
- **Limites:**
  - Não sabe dar o mate no final (rei e dama contra rei, por exemplo): isso pede um plano de muitos lances, além dos 4 meios-lances. Trocando tudo, ela pode chegar a finais ganhos e mesmo assim empatar pela regra dos 50 lances.
  - Não sabe promover peões de propósito: só promove se a promoção aparecer nos 4 meios-lances.
  - Quando está atrás, não evita as trocas (o livro só diz o que faz quem está à frente).
  - Não distingue troca boa de troca ruim além do material (ex.: trocar a peça ativa dela pela passiva dele).
  - No Diagrama 6 do livro (p. 26–27: `5r1k/pp5p/6p1/1N2q3/2P1P1n1/1P6/P2Q2PP/3R2K1 w - - 0 1`), o livro troca as damas com 1.Dd4. A v6 joga g3, como a v5: pelo horizonte, ela vê outros perigos antes de ver o ganho da troca.
- **Hipótese:** nas partidas em que fica à frente, o tabuleiro deve esvaziar mais cedo, com menos derrotas por "golpes baratos" depois de ganhar material. Pode vir a primeira vitória no nível 2. Mas, como ela não sabe dar mate no final, os empates pela regra dos 50 lances podem **aumentar**.
- **Medição:**
  - 2026-10-31 (`peao medir v6`, commit `7b1aade`, Stockfish 16, 10 partidas por nível):
    - nível 1: 1 vitória, 2 empates, 7 derrotas (média 57,9 lances)
    - **nível 2: 4 vitórias**, 2 empates, 4 derrotas (média 90,1)
    - **nível 3: 2 vitórias**, 1 empate, 7 derrotas (média 107,1)
    - **nível 4: 1 vitória**, 9 derrotas (média 41,7)
    - nível 5: 10 derrotas (média 41,0)
    - **Nível vencido: 4** (a v5 parou no 1). Marcos: as primeiras vitórias nos níveis 2, 3 e 4.
  - **Comparação com a v5:** no nível 2, 4 vitórias contra 0 (teste exato de Fisher, unilateral: p ≈ 0,04): **provavelmente real**. No nível 1, 1 vitória contra 3 e 57,9 contra 74,4 lances (−1,2 erro padrão): **pode ser sorte**; o nível 1 do Stockfish erra de um jeito diferente do nível 2, e N = 10 é pouco.
  - **Hipótese:** confirmada quanto à vitória no nível 2 (vieram 4, e mais vitórias nos níveis 3 e 4). Os empates pela regra dos 50 lances apareceram (3 no total), mas não aumentaram muito em relação à v5 (2).
  - Partida assistida no PyChess (2026-10-31, de brancas, contra o Stockfish nível 1): **derrota por xeque-mate no lance 38**.
    - Aberturas sem plano: Ca3, Tg1, Dc2, Da4+, e a torre indo e voltando entre a1 e b1 (lances 9, 17, 19). Como a dama e as torres contam como desenvolvidas (v4 R1, como no livro), mexer nelas empata com tirar cavalos e bispos.
    - **O horizonte a deixou pessimista desde o início:** em quase todo lance, a sequência prevista terminava com o cavalo preto capturando um peão (h2, f2) no 4º meio-lance, muitas vezes um peão defendido. Com todos os lances "perdendo um peão", ela não distingue os bons dos ruins.
    - Ganhou material no meio do jogo (lances 15 a 22, chegou a +1 e +2) e o painel avisou "À frente: busco trocas".
    - **O lance decisivo foi o 23 (d3):** a dama preta capturou em a2 e depois a torre desprotegida em b1. Ela previu a sequência inteira (Dxa2, Bxe4, Dxb1), mas pelo horizonte as outras opções pareciam ainda piores. É o "não deixe suas peças desprotegidas" de *Táticas* p. 24.
    - Nunca fez o roque; o rei saiu andando pelo centro (lances 25, 31, 33, 34, 36) e levou mate.
    - O aviso "À frente: busco trocas" usa o material **no momento** do lance; nos lances 24 e 27 ele apareceu no meio de uma troca, com a sequência prevista terminando atrás (−3 e −4).
- **Situação:** medida em 2026-10-31. Implementada no mesmo dia (aprovada no mesmo dia: "sim"; o exemplo do R3 foi corrigido na implementação, veja acima). Manifesto: `versoes/v6/manifesto.json`. Código: `motor/src/conhecimento/trocas.rs`. É a versão que joga no PyChess.

### v7 · Pacote dos três livros (decisão 0015)

- **Fonte:** os três livros da série *Xadrez Vitorioso*, de Yasser Seirawan (com Jeremy Silman em *Estratégias* e *Táticas*):
  - *Estratégias*: cap. 2 p. 20 e 26; cap. 4 p. 42–43, 52–53, 59, 65, 69, 72; cap. 6 p. 113–114 e 119
  - *Táticas*: cap. 1 p. 18; cap. 2 p. 24; cap. 5 p. 59; cap. 7 p. 75 e 80; cap. 8 p. 85–86; glossário p. 207–208
  - *Aberturas*: cap. 1–2 p. 37–38; cap. 3 p. 66 e 78–79
- **Citação:** as regras destacadas pelos próprios livros:
  - *Aberturas* p. 37: "Na abertura, são os peões e as peças menores que têm o papel principal, e não as peças maiores (a Dama e as Torres)."
  - *Aberturas* p. 38: "O objetivo da abertura é garantir a segurança do Rei e um meio-jogo equilibrado." / "O objetivo por trás de todas as aberturas e defesas é controlar o centro." / as casas e4, d4, d5 e e5: "coloque qualquer peça em uma dessas casas e ela atinge seu potencial máximo"; o centro maior cobre 16 casas (c3–c6–f6–f3).
  - *Aberturas* p. 78: "Rocar é um privilégio maravilhoso que deveria ser cobiçado. O Rei corre para um flanco e geralmente fica a salvo."
  - *Aberturas* p. 79 e *Estratégias* p. 59: "Para serem eficazes, as Torres devem ficar em colunas abertas."; *Estratégias* p. 65: "abra colunas para as Torres, permitindo que elas se movam para a sétima ou oitava fila"; *Táticas* p. 75: "a sétima fileira geralmente é a posição mais forte da Torre".
  - *Estratégias* p. 43: "Os Cavalos nunca serão bons atacantes se ficarem vagando pelas duas primeiras filas!"
  - *Estratégias* p. 52: "Coloque o Bispo numa diagonal desobstruída"; p. 53: "Se o Bispo e os peões encontram-se em casas da mesma cor, a atividade do Bispo fica muito limitada."; *Táticas* p. 208 (par de bispos): "Dois Bispos trabalham muito bem juntos".
  - *Estratégias* p. 72: "Não coloque a Dama numa posição vulnerável. Em geral essa peça deve ser uma das últimas a avançar."
  - *Estratégias* p. 69: "O Rei é uma peça forte que deve ser usada no final do jogo. Depois que a maioria das peças já foi negociada, leve o Rei para o centro e faça-o agir."
  - *Táticas* p. 59: o rei rocado fica "protegido atrás dos peões em f2, g2 e h2"; "Quando fica circulando pelo centro, sem proteção, o Rei costuma perecer".
  - *Estratégias* p. 114: "Evite criar ilhas de peões"; p. 119: "Em geral, um peão isolado, duplo ou atrasado, é considerado fraco."
  - *Táticas* p. 85–86: a promoção "é uma ocasião solene e, para participar desse ritual, vale a pena aplicar muito tempo e material"; o peão passado tem "o elevado status de peão passado".
  - *Táticas* p. 18 e 24: "Peças (não peões) sem defesa. Qualquer peça sem proteção fica vulnerável"; "Não deixe suas peças desprotegidas."
  - *Estratégias* p. 20: "esse peão, atacado de três formas, defende-se apenas de duas, o que significa que as brancas ganham" (contar as trocas até o fim).
- **Ensinamento:** a IA passa a dar nota à posição inteira, e não só ao material: centro, peças bem colocadas (cavalos à frente, bispos livres, torres em colunas abertas e na sétima), dama guardada na abertura, rei seguro pelo roque e ativo no final, estrutura de peões e peões passados. E, antes de avaliar, deixa as capturas chegarem ao fim.
- **Por quê:**
  - Até a v6, fora do material ela só sabia desempatar pelo desenvolvimento e pelas trocas. Na partida assistida da v6: lances sem plano (Ca3, Tg1, a torre indo e voltando), rei sem roque andando pelo centro até levar mate.
  - O horizonte a deixa pessimista: quase todo lance "perde um peão" no 4º meio-lance, porque ela não vê a recaptura.
  - Os livros dizem o que é bom; o pacote transforma isso em pontos.
- **Os números são nossos, não dos livros:** os livros dizem *o que* é bom, mas não *quanto vale*. Os pesos abaixo são escolhidos para que o material decida quase sempre: a soma das vantagens de posição numa posição normal fica bem abaixo de um peão. Se a medição mostrar que um peso atrapalha, ele muda numa versão nova.

  | Ensinamento | Peso (centipeões; 100 = 1 peão) |
  |---|---|
  | Material | peão 100, cavalo 300, bispo 300, torre 500, dama 900 (os valores da v1 × 100) |
  | Peão numa das 4 casas centrais (d4, e4, d5, e5) | +20 |
  | Cavalo ou bispo numa das 4 casas centrais / no centro de 16 casas | +15 / +8 |
  | Cavalo nas duas primeiras fileiras dele | −10 |
  | Cavalo ou bispo fora da casa inicial (desenvolvimento) | +10 cada |
  | Dama fora da casa inicial com 2 ou mais peças menores ainda em casa | −20 |
  | Rei rocado (nas casas de roque, atrás dos peões) com damas no tabuleiro | +30 |
  | Cada peão na frente do rei rocado (as 3 colunas dele, até 2 fileiras à frente) | +10 |
  | Rei nas colunas d ou e com damas no tabuleiro | −20 |
  | Torre em coluna aberta / semiaberta | +20 / +10 |
  | Torre na sétima fileira (a segunda do adversário) | +20 |
  | Bispo: cada casa que alcança | +2 |
  | Bispo: cada peão próprio em casa da cor dele | −4 |
  | Par de bispos | +30 |
  | Peão dobrado (cada um além do primeiro na coluna) / isolado | −15 / −15 |
  | Peão passado, pela fileira que alcançou (2ª a 7ª) | +10, +15, +25, +40, +60, +90 |
  | Peça (não peão, não rei) sem defesa | −10 |
  | No final (sem damas, ou com no máximo uma torre e uma peça menor de cada lado além dos peões): rei perto do centro | até +30 (−6 por casa de distância ao centro) |
  | À frente em material: cada ponto de material a menos no tabuleiro (a v6) | +1 |
  | Mate | 100.000 (acima de tudo; o mais próximo vale mais, como na v5) |

  Tudo vale para os dois lados: a nota é o que é bom para ela menos o que é bom para o adversário.
- **Requisitos:**
  - *Avaliação (arquivo `motor/src/conhecimento/posicional.rs`)*
  - R1: a nota é em centipeões, com o material da v1 × 100, e é simétrica: a mesma posição vista pelos dois lados dá notas opostas; na posição inicial, 0
    - De onde vem: v1 (os valores) e a tabela de pesos acima
    - Como verificar: `posicional.rs` → `na_posicao_inicial_a_nota_e_zero`, `a_nota_e_simetrica`, `o_material_vale_cem_por_ponto` ✅
  - R2: centro: peões e peças menores nas casas centrais valem mais (*Aberturas* p. 38)
    - Exemplo: depois de 1.e4, as brancas têm nota positiva só pelo peão em e4
    - Como verificar: `posicional.rs` → `o_peao_no_centro_vale_mais`, `a_peca_menor_no_centro_vale_mais` ✅
  - R3: peças menores primeiro: desenvolvimento dos cavalos e bispos; a dama fora de casa cedo perde pontos (*Aberturas* p. 37, *Estratégias* p. 72); cavalo nas duas primeiras fileiras perde pontos (*Estratégias* p. 43)
    - Exemplo: na posição inicial, depois de 1.Dh5 a nota das brancas cai; depois de 1.Cf3, sobe
    - Como verificar: `posicional.rs` → `desenvolver_as_pecas_menores_vale_mais`, `a_dama_cedo_perde_pontos`, `cavalo_atras_perde_pontos` ✅
  - R4: rei seguro: o rei rocado atrás dos peões vale mais; o rei no centro com damas no tabuleiro perde pontos (*Aberturas* p. 38 e 78, *Táticas* p. 59)
    - Exemplo: com damas no tabuleiro, o rei em g1 atrás de f2, g2 e h2 vale mais que o rei em e1
    - Como verificar: `posicional.rs` → `o_rei_rocado_atras_dos_peoes_vale_mais`, `o_rei_no_centro_perde_pontos` ✅
  - R5: torres em colunas abertas e semiabertas e na sétima fileira valem mais (*Aberturas* p. 79, *Estratégias* p. 59 e 65, *Táticas* p. 75)
    - Como verificar: `posicional.rs` → `torre_na_coluna_aberta_vale_mais`, `torre_na_setima_vale_mais` ✅
  - R6: bispos: diagonais livres valem mais; peões próprios na cor do bispo limitam; o par de bispos vale mais (*Estratégias* p. 52–53, *Táticas* p. 80 e 208)
    - Como verificar: `posicional.rs` → `bispo_com_diagonal_livre_vale_mais`, `bispo_ruim_vale_menos`, `o_par_de_bispos_vale_mais` ✅
  - R7: peões: dobrados e isolados perdem pontos; o peão passado vale mais quanto mais perto da promoção (*Estratégias* p. 114 e 119, *Táticas* p. 85–86)
    - Como verificar: `posicional.rs` → `peao_dobrado_perde_pontos`, `peao_isolado_perde_pontos`, `peao_passado_vale_mais_quanto_mais_avancado` ✅
  - R8: peças (não peões, não o rei) sem defesa perdem pontos (*Táticas* p. 18 e 24)
    - Como verificar: `posicional.rs` → `peca_sem_defesa_perde_pontos` ✅
  - R9: no final, o rei perto do centro vale mais (*Estratégias* p. 69). Como vale para os dois lados, o rei adversário empurrado para a borda também conta a favor dela, o que ajuda a dar o mate.
    - Como verificar: `posicional.rs` → `no_final_o_rei_no_centro_vale_mais`, `antes_do_final_o_rei_no_centro_nao_ganha` ✅
  - R10: à frente em material, menos material no tabuleiro vale mais (a v6, agora em centipeões)
    - Como verificar: `posicional.rs` → `a_frente_trocar_continua_valendo` ✅
  - *Busca (arquivo `motor/src/conhecimento/capturas.rs`)*
  - R11: **as capturas até o fim**: depois dos 4 meios-lances, a busca continua só com as capturas (e promoções) até não haver mais nenhuma; em cada ponto, quem joga pode também parar de capturar, se for melhor para ele (*Estratégias* p. 20, contar atacantes e defensores)
    - Exemplo: `4k3/8/4p3/3p4/8/8/3Q4/4K3 b - - 0 1` com as pretas jogando antes: se a dama captura o peão defendido no último meio-lance, a recaptura entra na conta
    - Como verificar: `capturas.rs` → `a_recaptura_depois_do_horizonte_entra_na_conta`, `quem_joga_pode_parar_de_capturar`, `o_mate_continua_sendo_visto` ✅
  - R12: a poda alfa-beta continua dando os mesmos valores da busca completa (agora com as capturas até o fim); as capturas são olhadas primeiro (a peça mais valiosa capturada pela menos valiosa), o que só muda a velocidade
    - Como verificar: `capturas.rs` → `a_poda_nao_muda_a_escolha` (compara com a busca completa, com as capturas até o fim, em 3 posições), `as_capturas_mais_valiosas_vem_primeiro` ✅
  - *O jogador e o painel (arquivo `motor/src/conhecimento/pacote.rs`)*
  - R13: tudo o que a v6 sabia continua valendo: aplica e se defende do garfo, o mate mais próximo, nunca permite o mate imediato, troca quando está à frente, desenvolvimento como desempate entre lances de nota igual
    - Como verificar: `pacote.rs` → `continua_sabendo_o_que_a_v6_sabia` ✅
  - R14: na partida assistida da v6, os erros que o pacote deveria evitar: não joga Tg1 nem Ca3 no começo; faz o roque quando pode, na abertura
    - Exemplo: depois de 1.Cf3 Cf6, ela não joga Ca3 nem Tg1; em `r1bqk2r/pppp1ppp/2n2n2/2b1p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 4 4`, o roque está no plano dela
    - **Ajuste feito na implementação (2026-10-31):** a ficha aprovada pedia o roque **neste** lance. Ela jogou Cc3 e deixou o roque para o lance seguinte: em 4 meios-lances, "Cc3 e depois o roque" e "o roque e depois Cc3" chegam à mesma posição e valem o mesmo, e o desempate pelo desenvolvimento escolhe o cavalo. O teste passou a conferir que o roque está no plano: ou ela roca agora, ou a sequência prevista tem "depois eu: Roque pequeno".
    - Como verificar: `pacote.rs` → `nao_repete_os_lances_sem_plano_da_v6`, `faz_o_roque_na_abertura` ✅
  - R15: o painel mostra a nota da posição em peões depois da sequência prevista, como `· Nota: +0,35`, além do que a v6 já mostrava
    - Como verificar: `pacote.rs` → `comenta_a_nota_da_posicao`, `escreve_a_nota_em_peoes`; `motor/src/versoes.rs` → `a_v7_e_o_pacote_dos_livros`; `motor/tests/uci.rs` → `a_versao_mais_recente_joga_e_conta_ao_painel` ✅
- **Mudanças técnicas (sem conhecimento novo), para a v7 pensar em tempo de jogo:** a primeira versão levava 83 s por lance. Com quatro ajustes, que não mudam nenhum valor nem escolha (os testes da poda conferem), caiu para 1 a 3 s no programa compilado:
  - a busca olha as capturas primeiro (a mais valiosa antes), o que faz a poda cortar muito mais; na raiz, a ordem fica a mesma, para o sorteio da v5 e da v6 não mudar;
  - os melhores lances saem numa passada só, e o comentário também usa a poda;
  - a avaliação guarda os peões de cada lado, em vez de varrer o tabuleiro a cada peão;
  - as regras ganharam `lances_legais_que` (só os lances que passam num filtro pagam a conferência do xeque) e `tem_lance_legal` (para no primeiro), usadas nas capturas até o fim; e, quando parar já corta a poda, as capturas nem são geradas.
- **Limites:**
  - Os pesos são nossos (veja acima). A torre na sétima, por exemplo, não chega a valer um peão, embora *Táticas* p. 75 diga que "muitas autoridades" aceitam o sacrifício.
  - Ficam de fora, por não virarem regra simples ou por pedirem um plano de vários lances: postos avançados dos cavalos, peão atrasado, base da cadeia de peões, casas fracas, espaço, "evite mover a mesma peça duas vezes" (pede a história da partida), luft, ataque na ala e contra-ataque no centro, e as linhas de abertura do livro *Aberturas* (o repertório).
  - Não sabe as técnicas de mate do final (rei e torre contra rei): o rei ativo e a borda ajudam, mas não garantem.
  - Ainda são 4 meios-lances de busca. Cada lance leva de 1 a 3 s (a v5 levava 0,2 s), então a medição demora bem mais.
  - Não dá para saber qual parte do pacote fez diferença (decisão 0015).
- **Hipótese:** um salto grande, porque o pacote ataca os dois defeitos vistos na v6 (falta de plano e o horizonte). Esperamos vencer pelo menos uma vez nos níveis 5 e 6, mantendo as vitórias nos níveis 2 a 4. Os empates pela regra dos 50 lances devem cair, pelo rei ativo e os peões passados.
- **Medição:** 2026-11-07, Stockfish 16, 10 partidas por nível, 100 ms por lance, commit `f84fce4`, uma partida por vez, pela regra antiga de subida.
  - Resultado:
    - nível 1: **10 vitórias**, 0 empates, 0 derrotas (média 37,3 lances)
    - nível 2: 6 V, 2 E, 2 D (média 44,6)
    - nível 3: 8 V, 1 E, 1 D (média 42,7)
    - nível 4: 7 V, 1 E, 2 D (média 52,9)
    - nível 5: 5 V, 2 E, 3 D (média 52,6)
    - nível 6: 3 V, 0 E, 7 D (média 46,2)
    - nível 7: 4 V, 0 E, 6 D (média 50,6)
    - nível 8: 4 V, 2 E, 4 D (média 53,4)
    - nível 9: 2 V, 0 E, 8 D (média 34,3)
    - nível 10: 0 V, 0 E, 10 D (média 43,7)
    - **Nível vencido: 9** pela regra antiga (a v6 parou no 4). Pela regra nova (decisão 0017), seria 1.
  - **Comparação com a v6:** no nível 1, 10 vitórias contra 1; no nível 5, 5 contra 0; nos níveis 6 a 9, 13 vitórias, onde a v6 nem chegou. **Melhora real:** diferença grande demais para ser sorte, mesmo com N = 10.
  - **Hipótese:** confirmada e superada: esperávamos vencer ao menos uma vez nos níveis 5 e 6, e vieram vitórias até o nível 9. Os níveis 2 e 3 ainda têm tropeços (6 e 8 vitórias), e o nível 2 foi pior que o 3 e o 4: com N = 10, pode ser sorte. Não dá para saber qual parte do pacote fez diferença (decisão 0015).
  - Partida assistida no PyChess (2026-10-31, de brancas, nível do adversário não informado): **vitória por xeque-mate no lance 23** (Tb8#), a primeira partida assistida que ela ganha.
    - Abertura com plano: Cc3, d4, e4, Cf3, Bd3 e o **roque no lance 7**, como o plano já previa no lance 6. Nenhum lance sem plano como os da v6 (Ca3, Tg1).
    - Trocou o bispo pelo cavalo em f6 (lance 9) e dobrou os peões das pretas; a nota subiu de +0,70 para +1,60.
    - Ganhou peões com a dama (lances 14 e 15: Dxf6, Dxh4) e chegou a +3 em material; o painel avisou "À frente: busco trocas".
    - **Viu o mate em dois:** 22.Txa6, e depois de 22...Txa6 veio 23.Tb8#. A nota do lance 22 era +7,95, e não "mate a favor", porque ela supõe que o adversário escolhe o melhor (22...Tc8 em vez de capturar a torre).
    - **Acertou a resposta prevista 4 vezes em 22** (lances 5, 9, 16 e 18). O adversário jogou lances fracos que ela não esperava (a6, b5, h5-h4).
    - Pontos fracos: 16.bxa6 deixou o peão de b2 cair (16...Dxb2); depois de 18...Bxf2+ e 19.Rxf2, o rei saiu do roque e andou até f3, sob xeques da dama.
    - **Inconsistência no painel:** o "Material" mostra o fim da sequência de 4 meios-lances, **sem** as capturas até o fim, mas a "Nota" conta essas capturas. No lance 12, o material dizia saldo −2 (logo depois de Cxf3+), e a nota +2,37 (já com a recaptura Dxf3). O código do comentário fica em `conhecimento/`, então a correção pede uma versão nova.
  - Segunda partida assistida, um teste do usuário contra o Stockfish **nível 20** (2026-10-31, de brancas): **derrota por xeque-mate no lance 25**.
    - Até o lance 12, a partida foi equilibrada (nota entre −0,08 e +0,37): Cc3, d4, Cf3, Bg5 e o roque grande no lance 8.
    - A dama andou demais (Dd3, Db5, Dxb7, Db4: quatro lances), para ganhar um peão. O peso "dama cedo" só pune com dois ou mais menores em casa, e aqui só faltava um.
    - **Os lances que perderam a partida foram o 9 (Db5) e o 10 (Dxb7).** Correção em 2026-11-07: a primeira análise apontava o lance 13 (Cb5), mas a análise lance a lance com o Stockfish (profundidade 18, só para diagnóstico, nada disso entra na IA) mostrou que as brancas já estavam em cerca de −4,7 antes dele. Perdas: lance 9, 2,73 peões; lance 10, 1,10; lance 13, 1,02. Até o lance 8 ela perdeu no máximo 0,35 por lance.
    - **A nota dela ficou cega por vários lances:** deu de −0,07 a +0,37 nos lances 9 a 13, com a posição real em −3 a −5. Só no lance 14 viu a perda (−2,39).
    - **Experimento em cópia descartável do motor (2026-11-07):** na posição do lance 9, com 6 meios-lances em vez de 4, ela troca Db5 por Dd2, um lance melhor (−2,17 contra −3,67 pelo Stockfish), mas não o melhor (e4). O custo subiu de 2,8 s para 115 s. É uma posição só: indica o rumo, não prova.
    - Depois, 18.Tf1 permitiu mate forçado, e a partida terminou em mate na coluna a. No lance 23, ela já via o mate chegando ("Nota: mate contra").
- **Situação:** medida em 2026-11-07. Implementada em 2026-10-31 (aprovada no mesmo dia: "pode ser o que achar melhor", com os pesos da tabela; o R14 foi ajustado na implementação, veja acima). Manifesto: `versoes/v7/manifesto.json`. Código: `motor/src/conhecimento/posicional.rs`, `capturas.rs` e `pacote.rs`.

### v8 · Pensar melhor: busca mais rápida e mais funda

- **Fonte:** nenhum livro: é técnica de busca, pedida pelo usuário (decisão 0016). Exemplos: partida da v7 contra o nível 20.
- **Citação:** do usuário, em 2026-11-07: "acho que podemos fazer tudo, podemos dar um salto grande".
- **Ensinamento:** nenhuma teoria nova. Ela sabe o mesmo que a v7, mas calcula mais longe no mesmo tempo, olhando primeiro os lances mais promissores e sem repetir contas.
- **Por quê:** na partida contra o nível 20, a nota ficou cega nos lances 9 a 13 (veja a v7). Com 6 meios-lances, ela evitou o Db5, mas levou 115 s em vez de 2,8 s. Sem ganhar velocidade, olhar mais longe não cabe numa partida.
- **Requisitos:**
  - R1: toda posição tem uma chave numérica; a mesma posição dá a mesma chave, e posições diferentes em peças, vez, roques ou en passant dão chaves diferentes
    - De onde vem: necessária para o R4
    - Exemplo: 1.Cf3 Cf6 2.Cg1 Cg8 volta à chave da posição inicial, com a mesma vez e os mesmos roques
    - Como verificar: `motor/src/regras/chave.rs` → `a_mesma_posicao_tem_a_mesma_chave`, `a_vez_o_roque_e_o_en_passant_mudam_a_chave` ✅
  - R2: a busca aprofunda aos poucos (1, 2, 3... meios-lances), e cada rodada olha primeiro o melhor lance da rodada anterior
    - De onde vem: técnica; é o que permite parar a qualquer momento com um lance pronto
    - Exemplo: a escolha em 4 meios-lances tem o mesmo valor da busca direta da v7 em 4 meios-lances
    - Como verificar: `pensar.rs` → `aprofundar_aos_poucos_nao_muda_o_valor` ✅
  - R3: o limite é um orçamento de posições visitadas, não o relógio: a mesma posição com a mesma semente dá sempre o mesmo lance. Ao esgotar, vale a última rodada completa
    - De onde vem: regra do projeto (testes determinísticos, domínio sem relógio)
    - Exemplo: duas buscas iguais escolhem o mesmo lance; orçamento mínimo ainda devolve um lance legal
    - Como verificar: `pensar.rs` → `o_mesmo_orcamento_da_o_mesmo_lance`, `com_orcamento_minimo_ainda_joga` ✅
  - R4: as posições já calculadas são guardadas por chave e reaproveitadas, sem mudar o valor da busca
    - De onde vem: técnica
    - Exemplo: em 3 posições, o valor com a tabela é igual ao valor sem ela, na mesma profundidade
    - Como verificar: `pensar.rs` → `a_tabela_nao_muda_o_valor` ✅
  - R5: em xeque, a busca ganha um meio-lance a mais, até um limite
    - De onde vem: técnica; a sequência de xeques da partida da v6 e da v7 terminava além do horizonte
    - Exemplo: um mate com xeques seguidos, além da profundidade normal, é encontrado
    - Como verificar: `pensar.rs` → `o_xeque_prolonga_a_busca` ✅
  - R6: na posição do lance 9 da partida contra o nível 20, dentro do orçamento padrão, ela chega a 6 meios-lances e não joga Db5
    - De onde vem: o experimento registrado na v7
    - Exemplo: `r1bq1rk1/pp3ppp/n3pb2/2Pp4/8/2NQ1N2/PPP1PPPP/2KR1B1R w - - 3 9`
    - Como verificar: `pensar.rs` → `nao_repete_a_dama_em_b5` ✅
  - R7: tudo o que a v7 sabia continua valendo, e as versões v0 a v7 seguem jogando como antes
    - De onde vem: decisão 0016
    - Exemplo: os testes de R13 e R14 da v7 repetidos na v8; os testes da v7 ficam como estão
    - Como verificar: `pensar.rs` → `continua_sabendo_o_que_a_v7_sabia` ✅
  - R8: o painel mostra até onde ela olhou e a nota dessa busca, como `· Olhei 7 meios-lances: Nota: +0,35`
    - De onde vem: visão do projeto (dizer o que pensou)
    - Exemplo: comentário de um lance qualquer
    - Como verificar: `pensar.rs` → `comenta_ate_onde_olhou`; `motor/tests/uci.rs` → `a_versao_mais_recente_joga_e_conta_ao_painel` ✅
  - R9 (acrescentado na implementação, com a aprovação delegada): a busca pode podar por aproximação, com uma chave para desligar: passar a vez (só com peças além dos peões), olhar menos os lances calmos tardios, parar quando a nota parada decide perto do horizonte e deixar de olhar capturas que não rendem. Sem a chave, o R2 e o R4 continuam exatos
    - De onde vem: técnica. Sem isso, o orçamento só chegava a 6 meios-lances em 20 s
    - Exemplo: na posição do R6, com 100 mil posições, ela olha mais longe com a poda do que sem
    - Como verificar: `pensar.rs` → `podar_olha_mais_longe`, `so_com_peoes_nao_passa_a_vez` ✅
- **Mudanças técnicas (sem conhecimento novo):** nenhum valor mudou nas versões antigas (o perft e os testes da v7 conferem).
  - Conferir o xeque a cada lance era o maior gasto. Agora só confere quem pode expor o rei: o próprio rei, uma peça alinhada com ele, o en passant, ou qualquer lance se ele já estiver em xeque. Gerar os lances caiu de 56 µs para 12 µs.
  - Os raios das peças não criam mais listas, e a nota da posição calcula uma vez o que vale para os dois lados. A nota caiu de 20 µs para cerca de 10 µs.
  - A variável `PEAO_VERSAO` escolhe outra versão para jogar pelo UCI. O teste da régua usa a v1 como adversário e caiu de 110 s para 1 s.
- **Limites:**
  - A nota é a mesma da v7: os pesos continuam sendo nossos, e a dama ainda sai cedo quando a busca não vê o prejuízo (o peso fica para a v9).
  - O orçamento é fixo (200 mil posições, cerca de 3 a 5 s por lance nesta máquina, de 7 a 8 meios-lances), sem gerenciar o relógio da partida: no PyChess ela pensa o mesmo em todo lance, e pode perder por tempo em partidas rápidas.
  - A busca não conhece a história da partida: não sabe que uma repetição empata, então pode empatar uma partida ganha.
  - A velocidade ainda é baixa, cerca de 45 mil posições por segundo. O tabuleiro de casas foi mantido: trocar por outro formato ficaria para depois.
  - O painel ainda mostra a sequência prevista e o "Material" da busca de 4 meios-lances da v7, enquanto o "Olhei" é da busca nova.
- **Hipótese:** pela regra nova (decisão 0017), vencer as 10 partidas de pelo menos um nível além do 1, a começar pelo nível 2, onde a v7 fez 6 vitórias. Um tropeço encerra a medição, então o resultado depende bastante do acaso.
- **Medição:** 2026-11-07, Stockfish 16, 10 partidas por nível, 100 ms por lance, commit `d260708`, 3 partidas ao mesmo tempo, pela regra nova de subida (decisão 0017).
  - Resultado: nível 1: **9 vitórias, 1 empate**, 0 derrotas (média 30,6 lances). A medição parou aí. **Nível vencido: nenhum ainda.**
  - O empate foi por **repetição tripla**, no lance 27 da partida 9. É o limite conhecido desta ficha: a busca não conhece a história da partida. As partidas não ficam salvas (REGUA R10, adiado), então não dá para conferir se ela estava ganhando.
  - **Comparação com a v7:** 9 V e 1 E contra 10 V no nível 1, e média de 30,6 lances contra 37,3. Com N = 10, isso **pode ser sorte** nos dois sentidos. A medição não mostra se a v8 é mais forte ou mais fraca que a v7: ela não chegou aos níveis onde a v7 perdia. As condições também mudaram (a v7 jogou uma partida por vez, pela regra antiga).
  - **Hipótese:** não confirmada: ela nem chegou ao nível 2.
- **Situação:** medida em 2026-11-07. Implementada no mesmo dia (aprovação delegada pelo usuário: "pode ir aprovando, já sabe o nosso plano e o objetivo"). Manifesto: `versoes/v8/manifesto.json`. Código: `motor/src/conhecimento/pensar.rs` e `motor/src/regras/chave.rs`. É a versão que joga no PyChess.

### v9 · Não jogar fora a vitória

- **Fonte:** nenhum livro: é técnica de busca e painel (decisão 0016). Exemplo: o empate por repetição tripla da medição da v8.
- **Citação:** do usuário, em 2026-11-07: "pode seguir como achar melhor, porém vamos fazer assim, só vai subir para o próximo nível se vencer as 10 partidas".
- **Ensinamento:** nenhuma teoria nova. Ela passa a conhecer a partida: à frente, evita repetir a posição; atrás, aceita. Também sabe que a regra dos 50 lances empata.
- **Por quê:** pela regra da decisão 0017, um empate encerra a medição, e a v8 parou no nível 1 por uma repetição tripla. A decisão 0016 previa o resto dos livros nesta versão; ele passa para a v10, para esta medição responder só a esta pergunta.
- **Requisitos:**
  - R1: a busca trata como empate (valor 0) uma posição que já apareceu na partida ou na própria sequência calculada
    - De onde vem: a medição da v8
    - Exemplo: à frente, o lance que repete a posição deixa de ser o escolhido; atrás, o lance que repete passa a ser o melhor
    - Como verificar: `pensar.rs` → `a_frente_nao_repete_a_posicao`, `atras_aceita_repetir_a_posicao` ✅
  - R2: a busca trata como empate uma posição com 100 meios-lances sem captura nem lance de peão
    - De onde vem: as regras do xadrez, já na nossa `Partida`
    - Exemplo: dama a mais, sem mate à vista, com o contador em 99: o valor é 0
    - Como verificar: `pensar.rs` → `a_regra_dos_50_lances_empata` ✅
  - R3: o árbitro da régua e o UCI mostram a partida ao jogador antes de cada lance. As versões até a v8 ignoram e jogam como antes
    - De onde vem: necessário para o R1
    - Exemplo: uma nova chamada do trait `Jogador`, que por padrão não faz nada
    - Como verificar: `motor/src/regua/arbitro.rs` → `o_arbitro_mostra_a_partida_ao_jogador`; `motor/src/uci.rs` → `o_uci_mostra_a_partida_ao_jogador` ✅
  - R4: o painel conta a sequência da busca que escolheu o lance, e o material e o aviso de trocas são do fim dessa sequência, sem a busca extra da v7
    - De onde vem: os defeitos anotados nas partidas da v7 (saldo −8 com "À frente: busco trocas")
    - Exemplo: atrás em material no fim da sequência, não aparece o aviso
    - Como verificar: `pensar.rs` → `comenta_a_sequencia_da_busca`, `so_avisa_as_trocas_se_termina_a_frente` ✅
  - R5: tudo o que a v8 sabia continua valendo, e a v8 continua jogando como antes
    - De onde vem: decisão 0016
    - Exemplo: os testes da v8 ficam como estão
    - Como verificar: `pensar.rs` → `continua_sabendo_o_que_a_v8_sabia` ✅
- **Limites:**
  - A nota, a força de cálculo e os pesos são os da v8.
  - Um mate dado exatamente no 100º meio-lance é contado como empate pela busca.
  - As partidas continuam sem ser salvas (REGUA R10).
- **Hipótese:** vencer as 10 do nível 1 e chegar ao nível 2. Um tropeço encerra a medição, então isso depende bastante do acaso.
- **Medição:** 2026-11-07, Stockfish 16, 10 partidas por nível, 100 ms por lance, commit `ac89c83`, 3 partidas ao mesmo tempo, regra nova de subida (decisão 0017). Levou 22 minutos.
  - Resultado:
    - nível 1: **10 vitórias**, 0 empates, 0 derrotas (média 26,6 lances)
    - nível 2: **10 vitórias**, 0 empates, 0 derrotas (média 31,9)
    - nível 3: 9 vitórias, 0 empates, 1 derrota (média 36,1); a derrota foi por mate, de pretas, no lance 36 da partida 10
    - **Nível vencido: 2.** É a primeira versão a vencer as 10 de um nível acima do 1.
  - **Comparação:** no nível 2, 10 vitórias contra 6 da v7 (teste exato de Fisher, unilateral: p ≈ 0,04): **provavelmente real**. No nível 3, 9 contra 8: **pode ser sorte**. Nenhum empate em 30 partidas: a v8 empatou 1 em 10 por repetição, e a v7 empatou 6 nos níveis 2 a 5. Não dá para separar quanto veio da busca da v8 e quanto da repetição da v9, porque a v8 parou no nível 1.
  - **Hipótese:** confirmada: venceu as 10 do nível 1 e chegou ao nível 2, onde também venceu as 10.
- **Situação:** medida em 2026-11-07. Implementada no mesmo dia (aprovação delegada pelo usuário: "pode seguir como achar melhor"). Manifesto: `versoes/v9/manifesto.json`. Código: `motor/src/conhecimento/pensar.rs`.

### v10 · O resto dos livros

- **Fonte:** *Xadrez Vitorioso: Estratégias*, Seirawan e Silman, cap. 4 p. 42 e 72, cap. 5 p. 80, cap. 7 p. 119 e 123; *Xadrez Vitorioso: Táticas*, cap. 3 p. 39
- **Citação:**
  - *Estratégias* p. 42: "O ponto de apoio só é ideal quando não pode ser atacado por um peão inimigo [...] Para serem efetivos, os Cavalos precisam de pontos de apoio avançados."
  - *Estratégias* p. 80: "Um Cavalo sem postos avançados é inferior a um Bispo ativo."
  - *Estratégias* p. 119: "Em geral, um peão isolado, duplo ou atrasado, é considerado fraco. [...] um peão ou uma casa só são fracos quando podem ser atacados." E p. 123: "um peão-c atrasado numa coluna aberta (o que significa que ele ficará vulnerável a ataques)".
  - *Táticas* p. 39: "Se a peça de maior valor for um Rei, a tática será chamada de cravada absoluta [...] a cravada absoluta é uma ameaça muito mais séria do que a relativa, porque o adversário não pode mover a peça cravada de jeito nenhum."
  - *Estratégias* p. 72: "Não coloque a Dama numa posição vulnerável. Em geral essa peça deve ser uma das últimas a avançar."
- **Ensinamento:** o cavalo vale mais num ponto de apoio avançado, que nenhum peão inimigo pode atacar; o peão atrasado numa coluna sem peão adversário é fraco; a peça cravada contra o próprio rei perde valor; e a dama fora de casa com qualquer peça menor ainda em casa saiu cedo demais.
- **Por quê:** é o que ficou de fora da v7 e virou regra simples (decisão 0016). Na partida da v7 contra o nível 20, a dama andou quatro vezes com só uma peça menor em casa, e o peso da v7 só punia com duas.
- **Pesos (nossos, não dos livros):** ponto de apoio 20, mais 10 se um peão próprio defende o cavalo; peão atrasado em coluna sem peão adversário −12; peça cravada contra o próprio rei −15; dama cedo com uma peça menor em casa −20 (com duas ou mais, a v7 já tirava 20).
- **Requisitos:**
  - R1: o cavalo na metade do adversário, numa casa que nenhum peão inimigo pode atacar agora nem depois de avançar, ganha pontos; com um peão próprio defendendo, ganha mais
    - De onde vem: *Estratégias* p. 42 e 80
    - Exemplo: cavalo em d5 defendido pelo peão de e4, sem peões pretos nas colunas c e e, vale mais que o mesmo cavalo com um peão preto em c7, que pode atacar com ...c6
    - Como verificar: `motor/src/conhecimento/apoio.rs` → `o_cavalo_no_ponto_de_apoio_vale_mais`, `o_peao_que_defende_o_apoio_vale_mais` ✅
  - R2: o peão atrasado (os peões próprios das colunas vizinhas estão todos à frente dele), numa coluna sem peão adversário à frente, perde pontos
    - De onde vem: *Estratégias* p. 119 e 123
    - Exemplo: peões brancos em b4 e c2: o de c2 é atrasado; com b2 e c2, nenhum é
    - Como verificar: `apoio.rs` → `o_peao_atrasado_numa_coluna_aberta_e_fraco`, `com_peao_adversario_na_frente_nao_conta` ✅
  - R3: a peça cravada contra o próprio rei por um bispo, torre ou dama inimigos perde pontos
    - De onde vem: *Táticas* p. 39
    - Exemplo: cavalo branco em d2 com o rei em e1 e um bispo preto em a5
    - Como verificar: `apoio.rs` → `a_peca_cravada_no_rei_perde_pontos` ✅
  - R4: a dama fora de casa perde pontos já com uma peça menor em casa
    - De onde vem: *Estratégias* p. 72 e a partida da v7 contra o nível 20
    - Exemplo: dama em d3 com o bispo de f1 ainda em casa
    - Como verificar: `apoio.rs` → `a_dama_cedo_conta_com_uma_peca_em_casa` ✅
  - R5: a busca da v10 é a da v9, com a nota da v7 mais estes termos; a nota continua simétrica; a v9 continua jogando como antes
    - De onde vem: decisão 0016
    - Exemplo: a mesma posição vista pelos dois lados dá notas opostas
    - Como verificar: `apoio.rs` → `a_nota_da_v10_e_simetrica`, `a_v10_pensa_com_a_nota_nova` ✅
- **Limites:**
  - Os pesos são nossos. O livro diz que o peão atrasado só é fraco se puder ser atacado; aqui, basta a coluna estar sem peão adversário.
  - Ficam de fora, por pedir planos de vários lances: casas fracas, espaço, base da cadeia de peões, ataque com poucas peças (*Estratégias* p. 158), as linhas de abertura e as técnicas de mate do final.
  - A cravada relativa (contra a dama ou a torre) não conta: a busca é que tem de vê-la.
  - Os termos novos deixam cada lance cerca de 25% mais lento, e com o mesmo orçamento ela às vezes olha um meio-lance a menos. Na posição do lance 9 da partida contra o nível 20, a v10 joga Db5 com 7 meios-lances (como a v7) e e4 com 8; a v9 joga e4 nos dois casos. Os dois lances ficam quase empatados na nota.
- **Hipótese:** passar do nível 3, onde a v9 fez 9 vitórias em 10. Como um tropeço encerra a medição, isso depende bastante do acaso.
- **Medição:** começou em 2026-11-07 e terminou em 2026-11-14, Stockfish 16, 10 partidas por nível, 100 ms por lance, commit `307d595`, 3 partidas ao mesmo tempo, regra nova (decisão 0017). A sessão foi interrompida depois de 13 partidas e a medição foi retomada do mesmo commit (REGUA R13).
  - Resultado:
    - nível 1: **10 vitórias** (média 33,7 lances)
    - nível 2: **10 vitórias** (média 30,6)
    - nível 3: **10 vitórias** (média 32,2)
    - nível 4: 7 vitórias, 0 empates, 3 derrotas (média 45,5); as 3 derrotas foram por mate, duas de brancas
    - **Nível vencido: 3** (a v9 parou no 2).
  - **Comparação com a v9:** no nível 3, 10 vitórias contra 9; pela regra nova, isso basta para subir um nível, mas uma partida de diferença **pode ser sorte**. Nenhum empate em 40 partidas, como a v9. Para saber de verdade qual é mais forte, o caminho agora é o duelo entre versões (REGUA R15).
  - **Hipótese:** confirmada: passou do nível 3.
- **Situação:** medida em 2026-11-14. Implementada em 2026-11-07 (aprovação delegada pelo usuário: "vamos seguir"). Manifesto: `versoes/v10/manifesto.json`. Código: `motor/src/conhecimento/apoio.rs`.

### v11 · Pensar pelo relógio e buscar melhor

- **Fonte:** nenhum livro: são as etapas 2 e 3 do plano da decisão 0018 (velocidade e busca).
- **Citação:** do usuário, em 2026-11-14: "vamos implementar tudo isso que informou" e "vamos seguir".
- **Ensinamento:** nenhuma teoria nova. Ela usa a nota da v10, pensa pelo relógio quando joga no PyChess e busca melhor: avalia a troca antes de olhar uma captura, olha a raiz com uma janela estreita, lembra o lance que respondeu a cada lance do adversário e olha os xeques no começo das capturas até o fim.
- **Por quê:** no PyChess, o orçamento fixo de posições a fazia pensar o mesmo tempo em todo lance, e ela podia perder por tempo. Na régua, a v10 venceu 7 de 10 no nível 4: as três derrotas foram por mate, o que pede ver mais longe e com menos desperdício.
- **Requisitos:**
  - R1: quando o jogo diz quanto tempo resta (`go wtime ... btime ... winc ... binc ... movestogo ...`, ou `go movetime ...`), ela decide quanto pensar no lance e para quando o tempo acaba, com a última rodada completa. Sem tempo informado, vale o orçamento de posições, como na régua
    - De onde vem: o protocolo UCI e a decisão 0018
    - Exemplo: 60 s restando, sem incremento → pensa no máximo cerca de 2 s; `go movetime 500` → no máximo 500 ms, menos uma margem. No programa compilado: partida de 10 s → 0,3 s por lance; 2 min + 2 s → 5,5 s
    - Como verificar: `motor/src/uci.rs` → `le_o_tempo_do_lance`, `sem_tempo_nao_ha_prazo`, `o_uci_passa_o_prazo_ao_jogador`; `pensar.rs` → `para_quando_o_prazo_acaba`, `sem_prazo_vale_o_orcamento`, `com_prazo_o_orcamento_nao_corta`; `busca_melhor.rs` → `a_v11_obedece_ao_relogio` ✅
  - R2: o domínio não lê o relógio: quem informa a hora é uma porta (`Relogio`), e os testes usam um relógio de mentira
    - De onde vem: regra de arquitetura do projeto (domínio puro)
    - Como verificar: `pensar.rs` → `para_quando_o_prazo_acaba`; `motor/src/jogador.rs` → `o_prazo_se_descreve_e_a_v0_o_ignora` ✅
  - R3: as versões até a v10 ignoram o relógio e continuam jogando como antes
    - Como verificar: `pensar.rs` → `a_v10_nao_obedece_ao_relogio` ✅
  - R4: troca avaliada antes (SEE): os dois lados recapturam na casa com a peça menos valiosa, cada um podendo parar; a captura que perde material vai para o fim da fila e sai das capturas até o fim
    - Exemplo: dama por peão defendido → −800; peão por cavalo → +300; a torre de trás entra na troca quando a da frente sai (raio X)
    - Como verificar: `motor/src/conhecimento/busca_melhor.rs` → `a_troca_conta_quem_recaptura`, `a_peca_de_tras_entra_na_troca`, `quem_recaptura_pode_parar`, `com_a_troca_avaliada_continua_sabendo` ✅
  - R5: janela estreita na raiz: a partir da 3ª rodada, só valem os lances até 50 centipeões abaixo do valor da rodada anterior; se nenhum chegar lá, a rodada é refeita inteira, sem mudar o lance escolhido
    - Como verificar: `pensar.rs` → `a_janela_e_o_contra_ataque_nao_mudam_a_escolha` ✅
  - R6: lance de contra-ataque: o lance calmo que cortou a poda depois de um lance do adversário é olhado cedo, junto dos matadores, quando o adversário jogar aquele lance de novo
    - Como verificar: `pensar.rs` → `a_janela_e_o_contra_ataque_nao_mudam_a_escolha` ✅
  - R7: **adiado:** olhar os xeques no primeiro meio-lance das capturas até o fim custaria velocidade em todas as folhas da busca; fica para depois de medir o resto
  - R8: tudo o que a v10 sabia continua valendo
    - Como verificar: `busca_melhor.rs` → `com_a_troca_avaliada_continua_sabendo` ✅
- **Limites:**
  - Na régua, sem relógio, ela pensa pelo orçamento de 200 mil posições, como a v10: o relógio só vale no PyChess.
  - A busca ainda usa um núcleo só, e a nota é recalculada a cada posição (as duas melhorias ficam para depois).
  - Ganho de velocidade pequeno: na posição de teste, de 2,6 s para 2,5 s. O que muda mais é a escolha: no lance 9 da partida contra o nível 20, a v11 joga e4 (o melhor, pelo Stockfish), e a v10 jogava Db5.
- **Hipótese:** passar do nível 4.
- **Medição:** 2026-11-14, Stockfish 16, 10 partidas por nível, 100 ms por lance, commit `05ca329`, 3 partidas ao mesmo tempo, regra nova (decisão 0017).
  - Resultado: nível 1: **9 vitórias, 1 derrota** (média 29,9 lances). A medição parou aí. **Nível vencido: nenhum ainda.**
  - **A derrota mostrou um defeito antigo** (a partida está em `dados/partidas/v11/nivel-01-partida-07.pgn`): 13.dxc6?? permitiu 13...Dh4 e 14...Dh2#, um mate em dois que ela não viu com 8 meios-lances. Na mesma posição (`r2qkb1r/pp3p2/2n3p1/3P1p2/8/2NBPp2/P1PP1PP1/R2Q1RK1 w kq - 0 13`), **a v10 também joga dxc6**; a v9 joga g3.
  - **Diagnóstico** (testes numa cópia descartável do motor, uma poda desligada de cada vez): o culpado é o **passe de vez** (v8 R9). Com 3 meios-lances restantes, depois de passar a vez sobra profundidade zero, e as capturas até o fim não veem um mate com lance calmo; o passe "mostra" que a posição está boa, e a busca corta. Exigindo 4 meios-lances para passar, a v10 e a v11 jogam Dxf3. A correção vai na v12 (as versões medidas não mudam).
  - **Comparação com a v10:** 9 contra 10 vitórias no nível 1; com N = 10, **pode ser sorte**, mas a derrota veio do defeito, que as duas versões têm. A v10 teve sorte de não cair nele.
  - **Hipótese:** não confirmada: parou no nível 1.
- **Situação:** medida em 2026-11-14. Implementada no mesmo dia (aprovação delegada pelo usuário: "vamos seguir"). Manifesto: `versoes/v11/manifesto.json`. Código: `motor/src/conhecimento/busca_melhor.rs`, `pensar.rs`, `motor/src/uci.rs` e `motor/src/jogador.rs`. 

### v12 · Não passar a vez perto do horizonte

- **Fonte:** nenhum livro: é o conserto do defeito que a medição da v11 mostrou (decisão 0018, etapa da busca).
- **Citação:** do usuário, em 2026-11-14: "vamos seguir".
- **Ensinamento:** nenhuma teoria nova. Ela só passa a vez (o lance nulo da v8 R9) quando sobram pelo menos 4 meios-lances, para que, depois do passe, a resposta do adversário ainda seja olhada por inteiro, inclusive os lances calmos que dão mate.
- **Por quê:** na medição da v11, 13.dxc6?? permitiu um mate em dois (13...Dh4 e 14...Dh2#). Com 3 meios-lances restantes, o passe deixava profundidade zero, e as capturas até o fim não viam o mate.
- **Requisitos:**
  - R1: o passe de vez exige pelo menos 4 meios-lances restantes; nas versões até a v11, continua exigindo 3
    - Como verificar: `motor/src/conhecimento/busca_melhor.rs` → `nao_deixa_o_mate_em_dois_da_v11` ✅
  - R2: na posição do lance 13 da partida perdida pela v11, `r2qkb1r/pp3p2/2n3p1/3P1p2/8/2NBPp2/P1PP1PP1/R2Q1RK1 w kq - 0 13`, ela não joga dxc6
    - Como verificar: `busca_melhor.rs` → `nao_deixa_o_mate_em_dois_da_v11` ✅
  - R3: tudo o que a v11 sabia continua valendo
    - Como verificar: `busca_melhor.rs` → `com_a_troca_avaliada_continua_sabendo`, repetido com os ajustes da v12 ✅
- **Limites:** passar a vez menos vezes deixa a busca um pouco mais cara; o corte dos lances inúteis perto do horizonte também esconde ameaças calmas e continua como está.
- **Hipótese:** vencer as 10 do nível 1 de novo e passar do nível 3, como a v10.
- **Medição:** 2026-11-14, Stockfish 16, 10 partidas por nível, 100 ms por lance, commit `7375d9f`, 3 partidas ao mesmo tempo, regra nova (decisão 0017).
  - Resultado:
    - nível 1: **10 vitórias** (média 33,5 lances)
    - nível 2: **10 vitórias** (média 28,2)
    - nível 3: **10 vitórias** (média 32,1)
    - nível 4: **9 vitórias**, 1 derrota (média 37,7)
    - **Nível vencido: 3**, como a v10, mas a uma partida de passar do 4.
  - **Comparação com a v10:** no nível 4, 9 vitórias contra 7; com N = 10, **pode ser sorte** (teste exato de Fisher, unilateral: p ≈ 0,29). Para saber de verdade, o duelo entre as duas (REGUA R15).
  - **A derrota** (`dados/partidas/v12/nivel-04-partida-10.pgn`, de pretas) foi um ataque ao rei. Depois do sacrifício 23.Bxg7, ela afastou a dama do rei (25...Da3, perda de 1,7 peão pelo Stockfish) e capturou o cavalo com 28...Dxb5??, que deixou 29.Dxh6 e o mate 6 lances depois, além do horizonte. É o item "segurança do rei" da etapa 4.
  - **Hipótese:** confirmada em parte: venceu de novo as 10 do nível 1 (o defeito do passe não apareceu), mas não passou do nível 3.
- **Situação:** medida em 2026-11-14. Implementada no mesmo dia (aprovação delegada pelo usuário: "vamos seguir"). Manifesto: `versoes/v12/manifesto.json`. Código: `motor/src/conhecimento/busca_melhor.rs` e `pensar.rs`. 

### v13 · O rei sem proteção

- **Fonte:** *Xadrez Vitorioso: Táticas*, Seirawan e Silman, cap. 1 p. 18 e cap. 5 p. 59, 60 e 65
- **Citação:**
  - *Táticas* p. 18: "Um Rei fraco (ou aberto). Quando o Rei tem uma cobertura de peões frágil, não conta com defensores ou se encontra enfraquecido por algum outro motivo, provavelmente alguma combinação será possível."
  - *Táticas* p. 59 e 60: "Quando fica circulando pelo centro, sem proteção, o Rei costuma perecer, pois as peças inimigas podem caçá-lo com facilidade."
  - *Táticas* p. 60: "O Rei negro está enfraquecido pela ausência do peão g7 [...] Sem peões ao seu redor, o Rei preto é presa certa das Torres brancas."
  - *Táticas* p. 65: "Tome cuidado especial quando o centro do tabuleiro começar a esvaziar e as Torres inimigas estiverem em colunas abertas."
- **Ensinamento:** o rei fica em perigo quando várias peças inimigas miram as casas em volta dele, e quando falta o peão próprio na coluna dele ou nas vizinhas, porque a coluna aberta é o caminho das torres e da dama até ele.
- **Por quê:** a única derrota da v12 no nível 4 foi um ataque ao rei. Depois de 23.Bxg7, com a coluna g aberta, o bispo de a1 mirando g7 e a dama de c1 mirando h6, ela jogou 28...Dxb5??, e 29.Dxh6 levou ao mate. A nota da v7 só olha os peões na frente do rei rocado; não vê quem ataca o rei nem as colunas abertas.
- **Pesos (nossos, não do livro):**
  - zona do rei: as casas em volta do rei, a do próprio rei e as três casas à frente dessas, do lado do adversário;
  - cada peça inimiga que alcança pelo menos uma casa da zona soma unidades de ataque: dama 5, torre 3, bispo 2, cavalo 2;
  - a nota perde `unidades × fator`, com o fator pelo número de atacantes: 1 → 0, 2 → 5, 3 → 8, 4 → 10, 5 ou mais → 12 centipeões;
  - cada coluna do rei, ou vizinha dele, sem peão próprio: −15;
  - os dois termos só valem com a dama adversária no tabuleiro.
- **Requisitos:**
  - R1: com duas ou mais peças inimigas mirando a zona do rei, a nota perde pontos, mais quanto mais e maiores forem os atacantes; com uma só, nada
    - De onde vem: *Táticas* p. 18 e 59
    - Exemplo: rei preto em g8; a dama branca em d3 sozinha não tira nada; com a dama em d3 e um bispo em b2 mirando g7, tira (5 + 2) × 5 = 35
    - Como verificar: `motor/src/conhecimento/rei_seguro.rs` → `um_atacante_so_nao_preocupa`, `dois_atacantes_tiram_pontos`, `mais_atacantes_tiram_mais` ✅
  - R2: cada coluna do rei, ou vizinha dele, sem peão próprio tira 15 pontos
    - De onde vem: *Táticas* p. 60 e 65
    - Exemplo: rei preto em g8 com peões em f7 e h7 e sem peão na coluna g: −15; sem os peões de f e g: −30
    - Como verificar: `rei_seguro.rs` → `a_coluna_aberta_perto_do_rei_tira_pontos` ✅
  - R3: sem a dama adversária no tabuleiro, nenhum dos dois termos conta (no final, o rei pode e deve andar, v7 R9)
    - Como verificar: `rei_seguro.rs` → `sem_a_dama_dele_o_rei_nao_corre_perigo` ✅
  - R4: a busca da v13 é a da v12, com a nota da v10 mais estes termos; a nota continua simétrica; a v12 continua jogando como antes
    - De onde vem: decisão 0016
    - Como verificar: `rei_seguro.rs` → `a_nota_da_v13_e_simetrica`, `a_v13_pensa_com_a_nota_nova` ✅
  - R5: na posição do lance 28 da partida perdida pela v12, `r3r1k1/1pp2p2/1p2b2p/nNqp4/8/3P3P/2P2PP1/B1Q1RBK1 b - - 6 28`, ela não joga Dxb5
    - De onde vem: a partida `dados/partidas/v12/nivel-04-partida-10.pgn`
    - Como verificar: `rei_seguro.rs` → `nao_pega_o_cavalo_com_o_rei_aberto` ✅
- **Limites:**
  - Os pesos são nossos. Os defensores do rei (*Táticas* p. 18, "não conta com defensores") não contam, nem as casas da zona atacadas mais de uma vez.
  - A primeira fileira fraca e o luft (*Táticas* p. 65) ficam de fora: a busca é que vê o mate na primeira fileira.
  - Os termos custam um pouco de velocidade em cada posição.
- **Hipótese:** vencer as 10 do nível 4, onde a v12 fez 9 e perdeu justamente por um ataque ao rei.
- **Medição:** de 2026-11-14 a 2026-11-15, Stockfish 16, 10 partidas por nível, 100 ms por lance, commit `112a7fc`, 3 partidas ao mesmo tempo, regra nova (decisão 0017).
  - Resultado:
    - nível 1: **10 vitórias** (média 29,5 lances)
    - nível 2: **10 vitórias** (média 33,4)
    - nível 3: **10 vitórias** (média 33,5)
    - nível 4: **9 vitórias**, 1 derrota (média 46,8)
    - **Nível vencido: 3**, como a v12 e a v10.
  - **Comparação com a v12:** o mesmo placar em todos os níveis (9 contra 9 no nível 4). A medição não mostra diferença; só o duelo entre as duas (REGUA R15) pode dizer se a nota nova ajuda. **Duelo v13 × v12** (2026-11-15, 40 partidas, aberturas sorteadas de 4 meios-lances, troca de cor, 200 mil posições por lance): 19 vitórias, 4 empates, 17 derrotas, 52,5% dos pontos, diferença de **+17 ± 105** Elo: **pode ser sorte**. A nota do rei não piorou o jogo, mas também não mostrou ganho.
  - **A derrota** (`dados/partidas/v13/nivel-04-partida-07.pgn`, de brancas, em 93 lances): com uma torre a mais, ela deixou abrir o próprio rei (19...Bxf3 20.gxf3) e, em 26.Kg2, não viu que 26...Tf6 prendia a dama: 27.Dxf6 entregou a dama por uma torre, e o final com duas torres e cavalo contra dama, bispo e cavalo terminou em mate. Em 26.Kg2 ela dava nota 0,00, como se as pretas fossem repetir os xeques. **A v12 joga os mesmos 26.Kg2 e 27.Dxf6** nessas posições: o erro não é da nota nova, é de profundidade (a dama presa fica além do horizonte).
  - **Hipótese:** não confirmada: não passou do nível 3. No lance 28 da derrota da v12, ela escolhe diferente (R5), mas a medição não teve ataque ao rei igual para conferir.
- **Situação:** medida em 2026-11-15. Implementada em 2026-11-14 (aprovação delegada pelo usuário: "vamos seguir"). Manifesto: `versoes/v13/manifesto.json`. Código: `motor/src/conhecimento/rei_seguro.rs`. É a versão que joga no PyChess.

### v14 · Pensar com os quatro núcleos

- **Fonte:** nenhum livro: é a etapa 2 do plano da decisão 0018 (velocidade), até o limite do notebook do usuário (4 núcleos, 8 linhas de execução).
- **Citação:** do usuário, em 2026-11-15: "vamos implementar tudo para podermos deixar nossa IA a melhor que tem em xadrez".
- **Ensinamento:** nenhuma teoria nova. Ela usa a nota da v13, mas pensa com quatro linhas de execução ao mesmo tempo, que dividem a mesma tabela de posições; e aproveita da tabela o que já foi calculado com mais profundidade do que a pedida.
- **Por quê:** as derrotas da v12 e da v13 no nível 4 foram perigos além do horizonte (o mate depois de 29.Dxh6; a dama presa por 26...Tf6). O duelo v13 × v12 deu empate (+17 ± 105): afinar a nota rende pouco; enxergar mais longe no mesmo tempo é o que falta. Até a v13, três dos quatro núcleos ficavam parados durante o lance.
- **Requisitos:**
  - R1: a tabela de posições pode ser lida e escrita por várias linhas de execução ao mesmo tempo, sem travas; uma posição guardada volta igual (valor, profundidade, limite e lance, com promoção e com mate), e uma entrada gravada pela metade nunca é lida como se fosse de outra posição
    - Como verificar: `motor/src/conhecimento/tabela.rs` → `guarda_e_devolve_igual`, `outra_chave_nao_le`, `entrada_rasgada_nao_vale`, `apagar_esvazia`, `outra_linha_de_execucao_le_o_que_foi_guardado` ✅
  - R2: as versões até a v13 continuam jogando como antes com a tabela nova
    - Como verificar: os testes de `pensar.rs` (`o_mesmo_orcamento_da_o_mesmo_lance`, `a_tabela_nao_muda_o_valor` e os demais) e os de cada versão, sem mudança ✅
  - R3: a v14 usa da tabela um valor calculado com mais meios-lances restantes que os pedidos; a mesma rodada custa menos posições
    - Exemplo: na posição do lance 9 da partida contra o nível 20 e numa abertura, até a rodada 6
    - Como verificar: `motor/src/conhecimento/pensar.rs` → `a_tabela_funda_economiza_posicoes` ✅
    - Correção na implementação: a primeira versão deste requisito dizia que, com um núcleo só, ela olharia um meio-lance a mais que a v13; o teste mostrou que não (7 e 7 nas duas posições). A economia existe, mas não chega a um meio-lance inteiro sozinha.
  - R4: com N núcleos, N − 1 ajudantes pensam na mesma posição, com a mesma tabela (os de número ímpar, um meio-lance mais fundo), e param quando a busca principal termina; quem escolhe o lance é a principal, com o orçamento dela
    - Como verificar: `pensar.rs` → `os_ajudantes_pensam_junto`; `nucleos.rs` → `os_ajudantes_param_com_a_principal`, `com_ajudantes_continua_sabendo` ✅
  - R5: a régua e o duelo jogam ao mesmo tempo só as partidas que cabem no notebook: `min(3, 8 ÷ núcleos)` (com a v14, 2; com as anteriores, 3, como antes), para o Stockfish, que joga pelo tempo, não ficar sem processador
    - Como verificar: `motor/src/regua/comando.rs` → `as_partidas_simultaneas_cabem_no_notebook`; `motor/src/jogador.rs` → `o_jogador_usa_um_nucleo_se_nao_disser` ✅
  - R6: tudo o que a v13 sabia continua valendo
    - Como verificar: `nucleos.rs` → `com_ajudantes_continua_sabendo` ✅
- **Antes de medir** (mesmo orçamento de 200 mil posições, no mesmo tempo, cerca de 2,5 s): no lance 28 da derrota da v12, 8 meios-lances contra 7 da v13; no lance 27 da derrota da v13, 11 contra 8; depois de 1.e4, 8 contra 7; no lance 9 da partida contra o nível 20, 7 e 7.
- **Limites:**
  - Com ajudantes, a escolha deixa de ser sempre a mesma na mesma posição (depende de qual linha de execução chega primeiro à tabela). A régua continua medindo pelo orçamento de 200 mil posições da busca principal.
  - A nota ainda é recalculada inteira em cada posição (a nota incremental fica para depois).
- **Hipótese:** vencer as 10 do nível 4.
- **Medição:** 2026-11-15, Stockfish 16, 10 partidas por nível, 100 ms por lance, commit `bf56de5`, **2 partidas ao mesmo tempo** (R5), regra nova (decisão 0017).
  - Resultado:
    - nível 1: **10 vitórias** (média 28,8 lances)
    - nível 2: **10 vitórias** (média 34,0)
    - nível 3: 9 vitórias, **1 empate**, 0 derrotas (média 35,9)
    - **Nível vencido: 2** (a v13 chegou ao 3). Nenhuma derrota em 30 partidas.
  - **O empate** (`dados/partidas/v14/nivel-03-partida-06.pgn`, de pretas, repetição em 13 lances): depois de 4...Bxh3 5.gxh3 e 7.Dxb7, as pretas estavam com dois peões a menos e repetiram Tb8/Ta8 enquanto a dama branca ia de a7 a b7. Na posição do lance 12 (`r2qkb1r/1Qp2ppp/5n2/3p4/1nPPp3/N3P2P/PP3P1P/R1B1KB1R b KQk - 6 12`, com o histórico da partida), a v14 escolhe Tb8 (0,00, 9 meios-lances) e a v13 escolhe Txa3 (+0,09, 8 meios-lances). Mas **a v13 também escolhe Tb8** quando olha 9 meios-lances (orçamento de 800 mil) ou 10 (3 milhões), com um núcleo e sem a tabela funda, sem sorteio. Então **não é defeito da v14**: olhando mais fundo, Txa3 não ganha, e o empate era o melhor que restava. O erro foi da abertura.
  - **Comparação com a v13:** uma partida de diferença no nível 3 (empate contra vitória): **pode ser sorte**. Para saber de verdade, o duelo v14 × v13. **Duelo v14 × v13** (2026-11-18, 40 partidas, aberturas sorteadas de 4 meios-lances, troca de cor, 200 mil posições por lance): 24 vitórias, 10 empates, 6 derrotas, 72,5% dos pontos, diferença de **+168 ± 105** Elo: **a v14 é mais forte** (a diferença passa da margem). Os quatro núcleos ajudam de verdade; o empate no nível 3 foi sorte do sorteio.
  - **Hipótese:** não confirmada: parou no nível 3.
- **Situação:** medida em 2026-11-15. Implementada no mesmo dia (aprovação delegada pelo usuário: "vamos implementar tudo"). Manifesto: `versoes/v14/manifesto.json`. Código: `motor/src/conhecimento/tabela.rs`, `nucleos.rs` e `pensar.rs`; `motor/src/regua/comando.rs` (R5). É a versão que joga no PyChess.

### v15 · As torres ativas e as baterias

- **Fonte:** *Xadrez Vitorioso: Táticas*, Seirawan e Silman, cap. 7 "A bateria numa diagonal ou coluna aberta", p. 75 a 78
- **Citação:**
  - *Táticas* p. 75: "diagonais e colunas abertas são essenciais para que Torres e Bispos desempenhem um papel ativo na partida. [...] Ao colocar duas Torres numa coluna ou uma Dama e um Bispo numa diagonal, criam-se situações em que a peça líder pode passear pelo território inimigo sob a proteção atenta da peça que lhe dá suporte. [...] As baterias são os poderosos murros do xadrez, e o jogador deve cultivar todas as oportunidades de criá-las."
  - *Táticas* p. 75 e 76: "Faça sempre tudo o que puder para garantir a atividade delas. São freqüentes demais as situações em que os jogadores tentam desenvolver seus Bispos, Cavalos e a Dama, mas pouco fazem para envolver as Torres na batalha."
  - *Táticas* p. 76: "Mais forte ainda do que uma Torre na sétima fileira, são duas Torres na sétima."
- **Ensinamento:** a torre vale mais quanto mais casas alcança; duas peças pesadas na mesma coluna sem nada entre elas, ou a dama e um bispo na mesma diagonal, formam uma bateria; e duas torres na sétima valem mais que a soma de cada uma.
- **Por quê:** a nota da v7 já conta a torre na coluna aberta e na sétima (v7 R5) e as casas do bispo (v7 R6), mas não a atividade da torre nem as peças que se apoiam numa linha. É o capítulo 7 do *Táticas*, ainda não lido.
- **Pesos (nossos, não do livro):** torre: 2 por casa alcançada (como o bispo da v7); bateria numa coluna sem peão próprio: 15; bateria numa diagonal: 10; duas torres na sétima: 20 a mais.
- **Requisitos:**
  - R1: a torre ganha 2 pontos por casa que alcança
    - De onde vem: *Táticas* p. 75 e 76
    - Exemplo: torre em d1 numa coluna livre vale mais que torre em a1 presa pelos próprios peões e pelo cavalo
    - Como verificar: `motor/src/conhecimento/baterias.rs` → `a_torre_ativa_vale_mais` 
  - R2: duas peças pesadas (torre ou dama) da mesma cor na mesma coluna, sem peça entre elas e sem peão próprio na coluna, ganham 15 pontos
    - De onde vem: *Táticas* p. 75 e 77
    - Exemplo: torres brancas em d1 e d2 com a coluna d sem peão branco
    - Como verificar: `baterias.rs` → `a_bateria_na_coluna_ganha_pontos`, `com_peca_no_meio_nao_e_bateria` 
  - R3: a dama e um bispo da mesma cor na mesma diagonal, sem peça entre eles, ganham 10 pontos
    - De onde vem: *Táticas* p. 75
    - Exemplo: dama em d3 e bispo em c2 na diagonal b1-h7
    - Como verificar: `baterias.rs` → `a_bateria_na_diagonal_ganha_pontos` 
  - R4: duas torres da mesma cor na sétima fileira (a segunda, para as pretas) ganham 20 pontos além dos 20 de cada uma (v7 R5)
    - De onde vem: *Táticas* p. 76
    - Exemplo: o Diagrama 72, torres brancas em d7 e e7
    - Como verificar: `baterias.rs` → `duas_torres_na_setima_valem_mais` 
  - R5: a busca é a da v14, com a nota anterior mais estes termos; a nota continua simétrica; as versões anteriores jogam como antes
    - Como verificar: `baterias.rs` → `a_nota_da_v15_e_simetrica`, `a_v15_pensa_com_a_nota_nova` 
- **Limites:** os pesos são nossos; as baterias contra uma peça cravada e o ataque descoberto pela bateria (p. 78 e 79) ficam para a busca.
- **Hipótese:** pouca diferença sozinha (como a v13); o ganho maior virá quando os pesos forem ajustados por autojogo (etapa 5).
- **Medição:**
  - **Régua longa** (2026-11-18, commit `38a63e7`, interrompida pela decisão 0019): nível 1, **10 vitórias**; nível 2, **10 vitórias**; nível 3, 1 vitória em 1 partida. Guardada em `dados/andamento-v15.txt`; retoma de onde parou quando o usuário pedir.
  - **Duelo rápido v15 × v14** (2026-12-02, REGUA R16, 100 ms por lance, 9 min 08 s, 36 MB): 75 partidas, 30 vitórias, 12 empates, 33 derrotas, 48,0% dos pontos, diferença de **−14 ± 73**: **pode ser sorte**.
  - **Segundo duelo rápido v15 × v14, com conferência** (2026-12-02, REGUA R17 e R18): 65 partidas em 9 min 01 s, 20 vitórias, 16 empates, 29 derrotas, **−48 ± 75**: pode ser sorte. Conferência pelo Stockfish (profundidade 10, 1 min 31 s, 156 MB): **v15, 37,9 centipeões perdidos por lance**, 6,5 erros e 1,0 erro grave por partida (4582 lances); **v14, 37,1**, 6,5 erros e 1,0 erro grave (4588 lances). As duas jogam quase igual, lance a lance.
  - **Hipótese:** confirmada: sozinhos, os termos novos não mudam a força. Os pesos são chutes nossos; o ajuste por autojogo é quem vai dizer quanto vale cada um.
- **Situação:** proposta em 2026-11-18; aprovada no mesmo dia (aprovação delegada pelo usuário: "pode ir aprovando"). A busca de base é a da v14, que venceu o duelo contra a v13 (+168 ± 105). Implementada no mesmo dia. Manifesto: `versoes/v15/manifesto.json`. Código: `motor/src/conhecimento/baterias.rs`.

### v16 · Os pesos que a experiência ajusta

- **Fonte:** nenhum livro novo. É a etapa 5 do plano da decisão 0018 (aprendizado por autojogo), em ciclos de até 10 minutos (decisão 0019).
- **Citação:** do usuário, em 2026-12-02: "o que temos que fazer para deixar esse bot uma IA de verdade?" e "vamos focar em coisas que podemos fazer com resultado rápido com tempo de espera de no máximo 10 minutos".
- **Ensinamento:** nenhuma teoria nova: a nota da v15, reescrita como **características × pesos**. Os livros dizem *o que* importa (cada característica vem de um ensinamento da v1 à v15, com a ficha dela); a experiência dirá *quanto* importa (os pesos).
- **Por quê:** os pesos de hoje são os números dos livros ou chutes nossos (os da v13 e da v15). Os duelos v13 × v12 (+17 ± 105) e v15 × v14 (−14 ± 73 e −48 ± 75) mostram que acrescentar termos com pesos chutados não muda a força. Para a IA aprender de verdade, ela precisa poder mudar os próprios números com o que viveu nas partidas.
- **Requisitos:**
  - R1: as características de uma posição são uma lista fixa de números, das brancas menos as pretas (por exemplo: diferença de cavalos, de peões dobrados, de casas alcançadas pelas torres); a nota é a soma de cada característica vezes o seu peso, do ponto de vista de quem pediu
    - Como verificar: `motor/src/conhecimento/pesos.rs` → `a_nota_e_a_soma_das_caracteristicas_vezes_os_pesos`, `a_nota_da_v16_e_simetrica`
  - R2: com os **pesos dos livros**, a nota da v16 é **igual** à da v15 em todas as posições conferidas (posições escolhidas a dedo e milhares de posições de partidas sorteadas). As partes da nota que não são lineares (o ataque ao rei da v13 e as trocas da v6) entram como uma característica só, com peso inicial 1 e ½. As versões antigas não mudam: as características são extraídas num módulo novo, e a v16 em diante usa só ele
    - Como verificar: `pesos.rs` → `com_os_pesos_dos_livros_e_a_nota_da_v15`
  - R3: a v16 joga com a busca da v15 e a nota da R2; as versões anteriores jogam como antes
    - Como verificar: `pesos.rs` → `a_v16_joga_como_a_v15`
  - R4: **autojogo:** `peao autojogo vN` joga partidas da versão contra ela mesma, com aberturas sorteadas de 4 meios-lances, **25 ms por lance**, **4 partidas ao mesmo tempo, com um núcleo cada** (rende mais partidas que 2 com 4 núcleos), e para em 10 minutos (nenhuma partida nova depois de 9). Guarda em `dados/autojogo/vN.txt`, uma por linha, as **posições calmas** (depois da abertura, sem xeque e com o lance seguinte da partida sem captura), cada uma com o número da partida e o resultado final (1 para as brancas, ½ empate, 0 para as pretas). Nenhuma nota de motor de fora entra (decisão 0018)
    - Como verificar: `motor/src/aprendizado/autojogo.rs` → `guarda_so_as_posicoes_calmas`, `o_resultado_e_o_das_brancas`, `le_de_volta_as_posicoes`
  - R5: **ajuste:** `peao ajustar vN` lê todas as posições de `dados/autojogo/`, calcula as características de cada uma uma vez só e separa uma partida em cada cinco para **validação** (não entra no ajuste). Acha a escala K com que `1 / (1 + 10^(−K·nota/400))` melhor prevê os resultados com os pesos de vN, e então ajusta os pesos pela descida do gradiente (Adam), para diminuir o erro quadrático médio. O passo de cada peso é dividido pelo tamanho típico da característica (a raiz da média dos quadrados), para que cada passo mude a nota mais ou menos o mesmo tanto em todas. **Os pesos do material (peão 100, cavalo e bispo 300, torre 500, dama 900) ficam fixos nos números do livro: são a régua; a experiência ajusta o resto** (correção de 2026-12-02: com só o peão fixo, o ajuste encolheu o material e a v17 ficou muito mais fraca). Guarda os pesos que deram o menor erro na **validação**, para quando o erro dela parar de cair, e para em 3 minutos. Mostra o erro antes e depois (no ajuste e na validação) e os pesos que mais mudaram, e escreve os pesos novos em `dados/ajuste/vN.txt`
    - Como verificar: `motor/src/aprendizado/ajuste.rs` → `o_passo_segue_o_tamanho_da_caracteristica`, `acha_a_escala_que_melhor_preve`, `o_gradiente_diminui_o_erro`, `aprende_o_peso_que_decide_as_partidas`, `o_material_fica_fixo`, `guarda_os_melhores_pesos_da_validacao`
  - R6: cada ajuste aceito vira uma **versão nova** (v17, v18...), com ficha curta (de onde vieram as posições, o erro antes e depois, os pesos que mais mudaram), medida pelo duelo rápido contra a anterior e pela conferência
- **Limites:** a nota continua uma soma (não é rede neural); a rede pequena vem depois, aproveitando o autojogo e o ajuste daqui. As posições de autojogo de uma versão fraca ensinam pouco no começo; por isso cada ciclo usa as partidas da versão mais recente.
- **Hipótese:** a v16 joga igual à v15 (duelo rápido: pode ser sorte). O ganho vem a partir da v17.
- **Medição:**
  - **Antes de medir:** a nota da v16 é igual à da v15 em 9.600 posições (as escolhidas e as de 60 partidas sorteadas), mas leva 11,4 µs contra 10,1 µs da v15 (12% mais lenta).
  - **Duelo rápido v16 × v15** (2026-12-02, REGUA R16): 76 partidas, 26 vitórias, 18 empates, 32 derrotas, 46,1% dos pontos, **−27 ± 69**: pode ser sorte. **Conferência** (REGUA R18): v16, 40,4 centipeões perdidos por lance, 6,4 erros e 1,0 erro grave por partida; v15, 40,2, 6,8 e 1,0.
  - **Hipótese:** confirmada: a v16 joga como a v15.
  - **Primeiro ciclo de aprendizado** (2026-12-02): autojogo com 50 ms por lance e 2 partidas de 4 núcleos: 139 partidas, 10.937 posições calmas em 9 min 03 s (40 MB). Ajuste em 1,6 s: K = 0,55; o erro na validação caiu de 0,1071 para 0,1037 em 2 rodadas e depois não melhorou mais. **Sem a parada pela validação** (experimento à parte, 3.000 rodadas), o erro no ajuste cai de 0,137 para 0,119 e o da validação **sobe** de 0,104 para 0,121, com pesos absurdos (bispo 82, torre 196): é decorar, não aprender. A validação protegeu a IA. Dois defeitos achados: o passo era o mesmo para todos os pesos (o das trocas, ½, mudava pela metade num passo só), e 139 partidas são poucas. Correção: o passo de cada peso pelo tamanho da característica, e 4 partidas de um núcleo a 25 ms por lance. Os pesos desse ciclo não viraram versão.
- **Situação:** proposta em 2026-12-02; aprovada no mesmo dia (aprovação delegada pelo usuário: "pode ir aprovando"; pedido do usuário: ciclos com espera de no máximo 10 minutos).

### v17 · Os primeiros pesos aprendidos

- **Fonte:** o autojogo da v16 (v16 R4 e R5, decisões 0018 e 0019): 2 ciclos, 594 partidas, 48.724 posições calmas em `dados/autojogo/v16.txt` (sha256 `ed6472f2…12bd`); pesos em `dados/ajuste/v17.txt` (sha256 `7da9f9b6…e818`). Nenhum livro novo e nenhuma nota de motor de fora.
- **Citação:** do usuário, em 2026-12-02: "o que temos que fazer para deixar esse bot uma IA de verdade?".
- **Ensinamento:** os mesmos 43 ensinamentos da v16, com os pesos que a experiência das partidas dela mesma sugeriu: os que melhor previram quem ganhou.
- **Por quê:** é o primeiro passo do aprendizado: ver se os pesos ajustados pelo autojogo jogam melhor que os dos livros.
- **O ajuste:** K = 0,55; erro no ajuste 0,1219 → 0,1176; **na validação 0,1196 → 0,1177** (1.698 rodadas, 30 s). Os que mais mudaram (centipeões): dama 900 → 638, bispo 300 → 158, torre 500 → 366, cavalo 300 → 238, ponto de apoio defendido 10 → 103, peão passado na 7ª 90 → 175, na 6ª 60 → 138, peça cravada −15 → +62, coluna aberta perto do rei −15 → +51, peão no centro 20 → −38. Alguns parecem contra os livros (o bispo abaixo do cavalo, a peça cravada positiva); o autojogo a 25 ms tem muitos erros, e a escala K baixa mostra que a nota exagera as vantagens, por isso o material encolheu em relação ao peão. Quem decide se isso joga melhor é o duelo.
- **Requisitos:**
  - R1: a nota da v17 é a soma das características da v16 com os pesos de `dados/ajuste/v17.txt`, copiados para o código; o peão continua valendo 100
    - Como verificar: `motor/src/conhecimento/aprendidos.rs` → `os_pesos_da_v17_sao_os_do_ajuste`, `a_nota_da_v17_e_simetrica`
  - R2: a v17 joga com a busca da v16 e aprende por autojogo como ela; as versões anteriores jogam como antes
    - Como verificar: `aprendidos.rs` → `a_v17_pensa_com_os_pesos_novos`; `motor/src/versoes.rs` → `no_autojogo_a_versao_usa_um_nucleo`
- **Limites:** 594 partidas a 25 ms por lance são poucas e cheias de erros; a escala K é achada uma vez só, com os pesos iniciais; e o material solto deixou o ajuste encolher o valor das peças.
- **Hipótese:** incerta: o erro de previsão caiu pouco (1,6% na validação), e alguns pesos contrariam os livros.
- **Medição:**
  - **Duelo rápido v17 × v16** (2026-12-02, REGUA R16): 87 partidas, 13 vitórias, 3 empates, **71 derrotas**, 16,7% dos pontos, **−280 ± 101: a v17 é mais fraca**. **Conferência** (REGUA R18): v17, **51,0 centipeões perdidos por lance**, 7,1 erros e 1,0 erro grave por partida; v16, 39,9, 4,9 e 0,8.
  - **Hipótese:** refutada. **Prever melhor quem ganha não é jogar melhor.** Com o peão fixo e a escala K achada uma vez só, o ajuste encolheu todo o material para prever partidas cheias de erros (25 ms por lance), e a v17, achando que a dama vale 638 e o bispo 158, entrega peças. Correção no ajuste (v16 R5): o valor das peças fica fixo nos números do livro, e a experiência ajusta só o resto. A v17 fica na história como o que não fazer; a versão principal continua a v16.
- **Situação:** proposta e aprovada em 2026-12-02 (aprovação delegada pelo usuário; v16 R6: cada ajuste aceito vira uma versão).

### v18 · Os pesos aprendidos, com o material do livro

- **Fonte:** as mesmas 48.724 posições de autojogo da v16 (`dados/autojogo/v16.txt`, sha256 `ed6472f2…12bd`), ajustadas de novo com o material fixo (v16 R5, correção de 2026-12-02); pesos em `dados/ajuste/v18.txt` (sha256 `9d8f3f96…0ce4`). Nenhum livro novo e nenhuma nota de motor de fora.
- **Citação:** do usuário, em 2026-12-02: "o que temos que fazer para deixar esse bot uma IA de verdade?".
- **Ensinamento:** os 43 ensinamentos da v16; o valor das peças é o do livro (1, 3, 3, 5, 9), e a experiência ajusta só os outros 38 pesos.
- **Por quê:** a v17 mostrou que ajustar o material junto com o resto encolhe o valor das peças e faz a IA entregá-las (−280 ± 101).
- **O ajuste:** K = 0,55; erro no ajuste 0,1219 → 0,1212; **na validação 0,1196 → 0,1194** (204 rodadas, 3 s). Os que mais mudaram (centipeões): duas torres na sétima 20 → −0,5, dama cedo −20 → −9,8, ponto de apoio defendido 10 → 19,6, peão passado na 7ª 90 → 98, dama cedo com uma menor em casa −20 → −12,1, bateria na coluna 15 → 21,9, peão passado na 6ª 60 → 66,8, bateria na diagonal 10 → 3,9, peça cravada −15 → −9,2, rei no centro −20 → −14,2.
- **Requisitos:**
  - R1: a nota da v18 é a soma das características da v16 com os pesos de `dados/ajuste/v18.txt`, copiados para o código; o material é o do livro
    - Como verificar: `motor/src/conhecimento/aprendidos.rs` → `os_pesos_da_v18_sao_os_do_ajuste`, `a_nota_da_v18_e_simetrica`
  - R2: a v18 joga com a busca da v16 e aprende por autojogo como ela; as versões anteriores jogam como antes
    - Como verificar: `aprendidos.rs` → `a_v18_pensa_com_os_pesos_novos`; `motor/src/versoes.rs` → `no_autojogo_a_versao_usa_um_nucleo`
- **Limites:** as mesmas 594 partidas da v17: o sinal é fraco, e só o que as partidas mostram com clareza muda.
- **Hipótese:** igual à v16 ou um pouco melhor: as mudanças são pequenas, e o erro caiu pouco.
- **Medição:**
  - **Duelo rápido v18 × v16** (2026-12-02, REGUA R16): 70 partidas, 29 vitórias, 13 empates, 28 derrotas, 50,7% dos pontos, **+5 ± 75: pode ser sorte**. **Conferência** (REGUA R18): v18, 40,8 centipeões perdidos por lance, 6,7 erros e 1,0 erro grave por partida; v16, 41,2, 6,9 e 0,9.
  - **Hipótese:** confirmada: igual à v16. Com o material fixo, o ajuste não estraga mais, mas o sinal das 594 partidas a 25 ms é fraco: o erro de previsão caiu só 0,2%. O que mais pesa nas derrotas é o erro grave de cerca de 1 por partida, que vem da busca (o que ela não enxerga), não dos pesos.
- **Situação:** proposta e aprovada em 2026-12-02 (aprovação delegada pelo usuário; v16 R6).

### v19 · A nota rápida

- **Fonte:** nenhum livro: é a etapa 2 do plano da decisão 0018 (velocidade), dentro do ciclo de 10 minutos (decisão 0019).
- **Citação:** do usuário, em 2026-12-02: "vamos focar em coisas que podemos fazer com resultado rápido", e, sobre caçar os erros graves, "pode ser".
- **Ensinamento:** nenhuma teoria nova: as 43 características da v16, com os pesos da v18, calculadas com mapas de bits, sem listas a cada posição.
- **Por quê:** `peao erros v18 v16` (REGUA R19) achou 73 erros graves em 70 partidas: 45 "outro", 18 "trocou mal", 5 "deixou peça", 5 "levou xeque"; 44 no meio-jogo, 24 nos finais. Só 9 das 73 respostas que punem dão xeque: o que falta é enxergar mais longe. Uma busca de 200 mil posições leva 24 µs por posição com a nota da v16 e 7,6 µs com uma nota só de material: **a nota consome dois terços do tempo**. Com a nota umas 4 vezes mais rápida, a busca olha quase o dobro de posições no mesmo tempo.
- **Requisitos:**
  - R1: as características calculadas pela nota rápida são **iguais**, uma a uma, às da v16, nas posições escolhidas e nas 9.600 posições de partidas sorteadas do teste da v16
    - Como verificar: `motor/src/conhecimento/nota_rapida.rs` → `as_caracteristicas_sao_as_da_v16`
  - R2: a nota rápida leva no máximo um terço do tempo da nota da v16 nas mesmas posições (medido antes de medir, fora dos testes, que não usam o relógio)
    - Como verificar: medição registrada nesta ficha
  - R3: a v19 joga com a busca e os pesos da v18 e a nota rápida; as versões anteriores jogam como antes
    - Como verificar: `nota_rapida.rs` → `a_v19_pensa_como_a_v18`
- **Limites:** só a nota fica mais rápida; a geração de lances e o resto da busca continuam iguais. A nota ainda é recalculada inteira em cada posição (a nota incremental fica para depois).
- **Hipótese:** mais forte que a v18 no duelo rápido, e menos erros graves por partida na conferência.
- **Medição:**
  - **Antes de medir (R2):** nas mesmas 24.000 posições de partidas sorteadas, a nota da v18 leva 18,6 µs e a da v19, **5,1 µs: 3,6 vezes mais rápida**, com a mesma soma (−2.442.100). R2 cumprido (no máximo um terço).
  - **Duelo rápido v19 × v18** (2026-12-03, REGUA R16): 73 partidas, 42 vitórias, 15 empates, 16 derrotas, 67,8% dos pontos, **+129 ± 76: a v19 é mais forte**. **Conferência** (REGUA R18): v19, **38,5 centipeões perdidos por lance**, 6,0 erros e **0,8 erro grave** por partida; v18, 43,4, 7,1 e 1,0. **Erros graves** (REGUA R19): 52 em 73 partidas (trocou mal 13, deixou peça 8, levou xeque 6, outro 25), contra 73 em 70 da v18.
  - **Hipótese:** confirmada. Pensar mais rápido rendeu mais que todos os pesos novos juntos.
- **Situação:** proposta e aprovada em 2026-12-03 (aprovação delegada pelo usuário).

### v20 · A geração rápida

- **Fonte:** nenhum livro: é a etapa 2 do plano da decisão 0018 (velocidade), dentro do ciclo de 10 minutos (decisão 0019), seguindo o que a v19 mostrou.
- **Citação:** do usuário, em 2026-12-02: "vamos focar em coisas que podemos fazer com resultado rápido".
- **Ensinamento:** nenhuma teoria nova: os mesmos lances legais, gerados pelos mapas de bits das peças, sem montar uma lista de casas para cada peça.
- **Por quê:** medido em 27.107 posições de partidas sorteadas, com a nota da v19 já rápida: gerar os lances legais leva **7,8 µs**, gerar só as capturas (todos os lances e depois o filtro) leva **4,6 µs**, e a nota da v19, 3,8 µs. Fazer um lance custa 0,11 µs. A geração é agora a maior conta da busca.
- **Requisitos:**
  - R1: a geração rápida dá **os mesmos lances legais** (o mesmo conjunto) que a das regras, nas posições escolhidas (roques, en passant, promoções, cravadas, xeque duplo) e em milhares de posições de partidas sorteadas; o perft da posição inicial bate com os valores conhecidos
    - Como verificar: `motor/src/regras/geracao_rapida.rs` → `da_os_mesmos_lances_que_as_regras` e `o_perft_rapido_bate_com_os_valores_conhecidos`
  - R2: as capturas rápidas são exatamente os lances legais que capturam ou promovem; "tem lance legal" rápido responde igual ao das regras
    - Como verificar: `geracao_rapida.rs` → `as_capturas_sao_as_das_regras` e `sabe_se_tem_lance_como_as_regras`
  - R3: a geração rápida leva no máximo um terço do tempo da geração das regras nas mesmas posições (medido antes de medir, fora dos testes, que não usam o relógio)
    - Como verificar: medição registrada nesta ficha
  - R4: a v20 joga com a busca, a nota e os pesos da v19 e a geração rápida; as versões anteriores continuam com a geração das regras
    - Como verificar: `motor/src/conhecimento/pensar.rs` → `cada_versao_gera_os_lances_do_seu_jeito` e `versoes.rs` → `a_v20_e_a_v19_com_a_geracao_rapida`
- **Limites:** só a geração muda. A ordem dos lances gerados pode ser outra (a busca reordena, mas os empates podem cair em outro lance), então a v20 não escolhe sempre o mesmo lance que a v19. A conferência da cravada continua fazendo o lance e olhando o rei.
- **Hipótese:** mais forte que a v19 no duelo rápido, e menos erros graves por partida na conferência.
- **Medição:**
  - **Antes de medir (R3):** nas mesmas 27.107 posições de partidas sorteadas, todos os lances legais: regras **7,86 µs**, rápida **2,42 µs (31%)**; só as capturas: 4,37 µs e **0,95 µs (22%)**; "tem lance legal": 0,72 µs e 0,35 µs. R3 cumprido (no máximo um terço). O ganho veio de três coisas: os destinos tirados dos mapas, a cravada calculada uma vez por posição (só o rei, as peças cravadas e o en passant fazem o lance para conferir) e a lista reservada de uma vez.
  - **Duelo rápido v20 × v19** (2026-12-03, REGUA R16): 75 partidas, 37 vitórias, 17 empates, 21 derrotas, 60,7% dos pontos, **+75 ± 71: a v20 é mais forte** (por pouco, fora da margem). **Conferência** (REGUA R18): v20, **36,1 centipeões perdidos por lance**, 5,8 erros e 0,8 erro grave por partida; v19, 38,6, 6,9 e 0,9. **Erros graves** (REGUA R19): 49 em 75 partidas (trocou mal 10, deixou peça 12, levou xeque 1, outro 26).
  - **Hipótese:** confirmada no duelo e na perda por lance; o erro grave por partida quase não mudou (0,8 contra 0,9).
- **Situação:** proposta e aprovada em 2026-12-03 (aprovação delegada pelo usuário).

### v21 · A nota em bloco

- **Fonte:** nenhum livro: é mais um passo de velocidade (decisão 0018, etapa 2), dentro do ciclo de 10 minutos (decisão 0019), seguindo o "próximo passo" da v20.
- **Citação:** do usuário, em 2026-12-02: "vamos focar em coisas que podemos fazer com resultado rápido".
- **Ensinamento:** nenhuma teoria nova: as mesmas 43 características da v19, mas as mais caras são contadas de uma vez para todas as peças (com os mapas inteiros), e não peça por peça.
- **Por quê:** medido em 27.107 posições de partidas sorteadas, a nota da v19 leva 3,2 µs. Os termos dos peões (dobrado, isolado, as seis fileiras do passado e o atrasado) somam 1,3 µs, porque cada um passa peão por peão; as cravadas levam 0,45 µs (dois raios em cada uma das oito direções), o ataque ao rei 0,40 µs (monta uma lista a cada posição) e as peças sem defesa 0,31 µs (uma pergunta "quem ataca esta casa?" por peça). A nota é hoje a maior conta da busca.
- **Requisitos:**
  - R1: as características da v21 são **iguais** às da v19 nas posições escolhidas (peões dobrados, isolados, passados, atrasados, cravadas, rei atacado, peças sem defesa) e em milhares de posições de partidas sorteadas
    - Como verificar: `motor/src/conhecimento/nota_em_bloco.rs` → `as_caracteristicas_sao_as_da_v19`
  - R2: a nota da v21 leva no máximo dois terços do tempo da nota da v19 nas mesmas posições (medido antes de medir, fora dos testes, que não usam o relógio)
    - Como verificar: medição registrada nesta ficha
  - R3: a v21 joga com a busca, a geração e os pesos da v20 e a nota em bloco; a nota dá o mesmo valor que a da v19
    - Como verificar: `nota_em_bloco.rs` → `a_nota_e_a_da_v19` e `versoes.rs` → `a_v21_e_a_v20_com_a_nota_em_bloco`
- **Limites:** só a velocidade da nota muda; o valor é o mesmo. Como a busca é guiada pelo número de posições ou pelo relógio, a v21 vê mais posições no mesmo tempo e pode escolher outro lance.
- **Hipótese:** mais forte que a v20 no duelo rápido, e menos centipeões perdidos por lance na conferência.
- **Medição:**
  - **Antes de medir (R2):** nas mesmas 27.107 posições de partidas sorteadas, a nota da v19 leva **3,1 a 3,2 µs** e a da v21, **1,58 µs (cerca de 50%)**, com a mesma soma das notas. R2 cumprido (no máximo dois terços). O teste de igualdade foi conferido com quatro mutações (fileira do passado, raio-x da cravada, peão atrasado, ataques do rei): todas fizeram o teste falhar.
  - **Duelo rápido v21 × v20** (2026-12-03, REGUA R16): 83 partidas em 9 min 20 s, 50 vitórias, 14 empates, 19 derrotas, 68,7% dos pontos, **+136 ± 74: a v21 é mais forte**. **Conferência** (REGUA R18): v21, **35,0 centipeões perdidos por lance**, 5,3 erros e **0,6 erro grave** por partida; v20, 39,8, 6,2 e 0,8. **Erros graves** (REGUA R19): 52 em 83 partidas (trocou mal 10, deixou peça 10, levou xeque 8, outro 24).
  - **Hipótese:** confirmada: mais forte no duelo, menos centipeões perdidos e menos erros graves por partida. Com a nota pela metade do tempo, couberam 83 partidas nos 10 minutos (75 no duelo da v20).
- **Situação:** proposta e aprovada em 2026-12-03 (aprovação delegada pelo usuário).

### v22 · A chave rápida e as notas guardadas

- **Fonte:** nenhum livro: é mais um passo de velocidade (decisão 0018, etapa 2), dentro do ciclo de 10 minutos (decisão 0019), seguindo o que a v21 mostrou.
- **Citação:** do usuário, em 2026-12-04: "agora podemos continuar a implementação".
- **Ensinamento:** nenhuma teoria nova: a mesma nota da v21, mas guardada numa tabela pela chave da posição, para não ser calculada de novo quando a busca volta à mesma posição; e a mesma chave, calculada com os números das peças já prontos numa tabela.
- **Por quê:** contando as chamadas dentro de 12 buscas de verdade da v21 (um núcleo, 200 mil posições cada), a nota ainda leva **42% do tempo**: 2,34 milhões de notas, mas de só 1,26 milhão de posições diferentes. **46% das notas são contas repetidas**: a mesma posição chega por outra ordem de lances, e perto do horizonte a mesma posição é avaliada duas vezes (a poda pela nota e a poda dos lances calmos). Recalcular a nota custa 1,58 µs. **Primeira tentativa:** só a tabela de notas poupou 35% das notas, mas a busca ficou só 3% mais rápida, porque cada posição da busca das capturas passou a calcular a chave (0,27 µs, três multiplicações por peça e o tabuleiro percorrido casa a casa). Por isso a chave também entra na versão.
- **Requisitos:**
  - R1: a chave rápida é **igual** à chave das regras em milhares de posições de partidas sorteadas (com roques, en passant e promoções); com a tabela de notas e a chave rápida, a busca dá **o mesmo valor e o mesmo lance** que sem ela, com o mesmo orçamento de posições, em posições de abertura, de meio-jogo e táticas
    - Como verificar: `motor/src/regras/chave.rs` → `a_chave_rapida_e_a_mesma`; `motor/src/conhecimento/pensar.rs` → `guardar_as_notas_nao_muda_a_escolha`
  - R2: com a tabela, a busca calcula **menos notas** que sem ela, para as mesmas posições visitadas
    - Como verificar: `pensar.rs` → `guardar_as_notas_evita_contas_repetidas`
  - R3: a mesma busca da v21 (mesmo orçamento) leva no máximo 85% do tempo com a tabela (medido antes de medir, fora dos testes, que não usam o relógio)
    - Como verificar: medição registrada nesta ficha
  - R4: a v22 joga com tudo da v21, a chave rápida e a tabela de notas; as versões anteriores continuam com a chave das regras e sem a tabela
    - Como verificar: `motor/src/versoes.rs` → `a_v22_e_a_v21_com_a_chave_rapida_e_as_notas_guardadas`
- **Limites:** só a velocidade muda. A tabela nasce vazia a cada lance e é de cada linha de execução (não é dividida entre os núcleos); quando duas posições caem no mesmo lugar, fica a última. Num lugar, a chave inteira confere a posição, então uma nota nunca vem de outra posição (salvo duas posições com a mesma chave de 64 bits, que é raríssimo).
- **Hipótese:** mais forte que a v21 no duelo rápido, por ver mais posições no mesmo tempo.
- **Medição:**
  - **Antes de medir (R3):** as mesmas 12 buscas da v21 (um núcleo, mesmo orçamento de posições), com os mesmos lances e valores: a chave rápida leva **0,060 µs** (a das regras, 0,28 µs); a tabela de 2¹⁸ lugares (6 MB por núcleo) calcula 0,93 milhão de notas em vez de 1,57 milhão; a busca inteira leva **86% do tempo** da v21. **R3 não cumprido, por pouco** (pedia no máximo 85%). Com 2¹⁶ lugares, 87%; lugares menores (16 bytes) não mudaram nada. O resto do tempo está na geração dos lances, que continua a maior conta.
  - **Duelo rápido v22 × v21** (2026-12-04, REGUA R16): 74 partidas em 9 min 12 s, 34 vitórias, 18 empates, 22 derrotas, 58,1% dos pontos, **+57 ± 71: pode ser sorte**. **Conferência** (REGUA R18): v22, **35,2 centipeões perdidos por lance**, 5,8 erros e 0,9 erro grave por partida; v21, 36,8, 6,1 e 1,0. **Erros graves** (REGUA R19): 58 em 74 partidas (trocou mal 9, deixou peça 7, levou xeque 6, outro 36).
  - **Hipótese:** não confirmada: o placar é a favor da v22, mas dentro da margem, e a perda por lance quase não mudou. Ganhar 14% de tempo é pouco para aparecer em 74 partidas. Fica como versão em jogo por não ser pior e ser mais rápida, mas o próximo ganho de velocidade precisa vir da geração.
- **Situação:** proposta e aprovada em 2026-12-04 (aprovação delegada pelo usuário).

### v23 · Os lances conferidos sem jogar e ordenados de uma vez

- **Fonte:** nenhum livro: é mais um passo de velocidade (decisão 0018, etapa 2), dentro do ciclo de 10 minutos (decisão 0019), seguindo o que a v22 mostrou.
- **Citação:** do usuário, em 2026-12-05: "continua".
- **Ensinamento:** nenhuma teoria nova: os mesmos lances legais, na mesma ordem, mas conferidos sem fazer o lance (o rei não pisa em casa atacada, a peça cravada só anda na linha do rei e, em xeque, as outras peças só capturam quem dá o xeque ou se põem no caminho dele); e os lances postos na mesma ordem da v22 com uma ordenação só, em vez de duas.
- **Por quê:** amostrando a pilha de chamadas de 8 buscas da v22 (um núcleo, 300 mil posições cada; 594 amostras pelo gdb), a ordenação dos lances leva **18,5% do tempo**: a lista é ordenada uma vez pela captura mais valiosa, recalculando a peça capturada a cada comparação, e de novo pelo grupo e pelo histórico. Como a segunda ordenação mantém a ordem dos empates, uma ordenação só pela chave composta dá a mesma ordem. A conferência do próprio rei leva **10%**: o rei, as peças cravadas e, em xeque, **todos** os lances são feitos para ver se o rei fica atacado. Num experimento fora do projeto, as duas mudanças juntas levaram a mesma busca a **84% do tempo**, com os mesmos valores.
- **Requisitos:**
  - R1: os lances conferidos sem jogar são **iguais e na mesma ordem** que os da geração rápida da v20, em todos os lances e só nas capturas, nas posições escolhidas (xeque simples e duplo, cravada em xeque, en passant que expõe o rei, roques, promoções) e em milhares de posições de partidas sorteadas; o perft bate com os valores conhecidos
    - Como verificar: `motor/src/regras/geracao_rapida.rs` → `conferir_sem_jogar_da_os_mesmos_lances` e `o_perft_conferido_bate_com_os_valores_conhecidos`
  - R2: com a ordenação de uma vez e a geração conferida, a busca dá **o mesmo valor e o mesmo lance** que a da v22, com o mesmo orçamento de posições, em posições de abertura, de meio-jogo e táticas
    - Como verificar: `motor/src/conhecimento/pensar.rs` → `ordenar_de_uma_vez_nao_muda_a_escolha`
  - R3: a mesma busca da v22 (mesmo orçamento) leva no máximo 88% do tempo (medido antes de medir, fora dos testes, que não usam o relógio)
    - Como verificar: medição registrada nesta ficha
  - R4: a v23 joga com tudo da v22, a geração conferida e a ordenação de uma vez; as versões anteriores continuam com a geração rápida e as duas ordenações
    - Como verificar: `motor/src/versoes.rs` → `a_v23_e_a_v22_com_os_lances_conferidos_e_ordenados_de_uma_vez`
- **Limites:** só a velocidade muda: os lances, a ordem e os valores são os mesmos da v22. O en passant e o roque ainda são conferidos fazendo o lance (são raros), e "tem lance legal?" continua como na v20, porque para no primeiro lance que serve.
- **Hipótese:** mais forte que a v22 no duelo rápido, por ver mais posições no mesmo tempo.
- **Medição:**
  - **Antes de medir (R3):** as mesmas 8 buscas da v22 (um núcleo, 300 mil posições cada), cinco vezes, com os mesmos lances e valores em todas: a v23 leva de 87,5% a 90,9% do tempo, **mediana 88,2%**. **R3 não cumprido, por pouco** (pedia no máximo 88%). O experimento fora do projeto parecia dar 84%, mas, repetido lado a lado, deu o mesmo que a v23: a diferença era a máquina mais quente ou mais fria. Cada teste do R1 e do R2 foi conferido com mutações (cravada sem descontar o xeque, xeque duplo tratado como simples, rei fugindo pela linha do ataque, ordem sem o desempate, capturas sem ordem): todas fizeram o teste falhar.
  - **Duelo rápido v23 × v22** (2026-12-05, REGUA R16): 91 partidas em 9 min 09 s, 46 vitórias, 13 empates, 32 derrotas, 57,7% dos pontos, **+54 ± 68: pode ser sorte**. **Conferência** (REGUA R18): v23, **32,4 centipeões perdidos por lance**, 5,1 erros e 0,5 erro grave por partida; v22, 34,7, 5,1 e 0,6. **Erros graves** (REGUA R19): 50 em 91 partidas (trocou mal 12, deixou peça 4, levou xeque 8, outro 26).
  - **Hipótese:** não confirmada no duelo (a favor da v23, mas dentro da margem), como na v22: cada passo de 12% a 14% de tempo é pequeno demais para aparecer em 90 partidas. A perda por lance e o erro grave por partida caíram um pouco. Desde a v21, as duas versões de velocidade somadas levam a mesma busca a cerca de 76% do tempo.
- **Situação:** proposta e aprovada em 2026-12-05 (aprovação delegada pelo usuário).

### v24 · A nota numa passada

- **Fonte:** nenhum livro: é mais um passo de velocidade (decisão 0018, etapa 2), dentro do ciclo de 10 minutos (decisão 0019), medido com a régua mais fina (decisão 0021).
- **Citação:** do usuário, em 2026-12-05: "continua".
- **Ensinamento:** nenhuma teoria nova: as mesmas 43 características da v21, contadas numa passada só por lado. Cada peça tem o ataque calculado uma vez, e dele saem as casas defendidas, as casas dos bispos e das torres, a bateria da dama com o bispo e a mira na zona do rei. Os peões passados são calculados uma vez para as seis fileiras.
- **Por quê:** com um núcleo, a v23 vê cerca de **330 mil posições por segundo**, e a nota leva **36% do tempo** da busca (amostras do gdb). Uma nota custa **1,65 µs**, em 100 mil posições a dois lances das posições de teste. Medindo cada característica separadamente, as maiores custam de 70 a 165 ns: o ataque ao rei, as peças sem defesa, as cravadas, as casas das torres e as trocas. As outras custam uns 30 ns cada, pelas 86 chamadas indiretas (43 por lado) e pelas contas repetidas: os passados, por exemplo, são calculados seis vezes, e os ataques das mesmas peças, quatro. Uma nota "preguiçosa", que decidisse só pelo material quando a vantagem é folgada, foi medida e descartada. Em 707 mil notas da busca das capturas, ela só pouparia uns 10% com segurança, porque a nota fica a menos de 100 centipeões do material em 84% das posições.
- **Requisitos:**
  - R1: as características da v24 são **iguais** às da v21 nas posições escolhidas e em milhares de posições de partidas sorteadas
    - Como verificar: `motor/src/conhecimento/nota_numa_passada.rs` → `as_caracteristicas_sao_as_da_v21`
  - R2: a nota da v24 leva no máximo metade do tempo da nota da v21 nas mesmas posições (medido antes de medir, fora dos testes, que não usam o relógio)
    - Como verificar: medição registrada nesta ficha
  - R3: a v24 joga com tudo da v23 e a nota numa passada; a nota dá o mesmo valor que a da v21
    - Como verificar: `nota_numa_passada.rs` → `a_nota_e_a_da_v21` e `motor/src/versoes.rs` → `a_v24_e_a_v23_com_a_nota_numa_passada`
- **Limites:** só a velocidade da nota muda; o valor é o mesmo. Como a busca é guiada pelo relógio, a v24 vê mais posições no mesmo tempo e pode escolher outro lance.
- **Hipótese:** mais forte que a v23 no duelo rápido com um núcleo (REGUA R20), por ver uns 25% a mais de posições no mesmo tempo.
- **Medição:**
  - **Antes de medir (R2):** nas mesmas 100 mil posições, a nota da v21 leva de 1,8 a 2,0 µs e a da v24, **0,69 a 0,81 µs (cerca de 39%)**, com a mesma soma das notas. R2 cumprido (no máximo metade). A primeira passada, que só juntava os ataques, chegou a 51%; o resto veio de contar em bloco as torres na coluna aberta e semiaberta, os cavalos no apoio e os peões na cor dos bispos, e de trocar a tabela de funções que empurra os peões por dois deslocamentos escolhidos pela cor. A busca inteira (4 posições, um núcleo, 300 mil posições cada) dá os mesmos valores e leva **77% do tempo** da v23: de cerca de 315 mil para **410 mil posições por segundo**.
  - **Duelo rápido v24 × v23** (2026-12-05, REGUA R16 e R20, um núcleo por versão, 8 partidas ao mesmo tempo): 348 partidas, 161 vitórias, 76 empates, 111 derrotas, 57,2% dos pontos, **+50 ± 33: a v24 é mais forte**. **Conferência** (REGUA R18): v24, **33,1 centipeões perdidos por lance**, 5,4 erros e 0,5 erro grave por partida; v23, 35,2, 5,8 e 0,6. **Erros graves** (REGUA R19): 206 em 348 partidas (trocou mal 34, deixou peça 30, levou xeque 17, outro 125).
  - **Hipótese:** confirmada: mais forte no duelo, fora da margem, e menos centipeões perdidos por lance. É a primeira versão de velocidade medida com a régua mais fina desde o começo.
- **Situação:** proposta e aprovada em 2026-12-05 (aprovação delegada pelo usuário); medida em 2026-12-05.

### v25 · Os pesos aprendidos da v24

- **Fonte:** o autojogo da v24 (v16 R4 e R5, decisões 0018 e 0019): 3 ciclos de 10 minutos, **2.055 partidas**, 190.692 posições calmas em `dados/autojogo/v24.txt` (sha256 `9c35ed9b…5ac6`), ajustadas junto com as 48.724 da v16; pesos em `dados/ajuste/v25.txt` (sha256 `e7a92081…2aa8`, cópia de `dados/ajuste/v24-1796663504.txt`). Nenhum livro novo e nenhuma nota de motor de fora.
- **Citação:** do usuário, em 2026-12-07: "continua".
- **Ensinamento:** os mesmos 43 ensinamentos da v24, com o material do livro, e os outros 38 pesos que a experiência das partidas dela mesma sugeriu.
- **Por quê:** a v18 ajustou os pesos com 594 partidas lentas da v16, e o sinal foi fraco (+5 ± 75). A v24 é uns 4 vezes mais rápida: em 30 minutos jogou 2.055 partidas, com o triplo de posições. Depois da v24, ajustes de busca testados fora do projeto não ajudaram: deixar de olhar os lances calmos tardios perto do horizonte deu **−136 ± 34**; podar os lances sem esperança também a 2 meios-lances do fim, **−16 ± 33**; passar a vez com um meio-lance a menos de resposta, **+12 ± 23** (duas rodadas). Uma tabela de ataques indexada por multiplicação (os números mágicos), para os raios das peças de linha, deu só uns 3% de velocidade.
- **O ajuste:** K = 0,65; 239.416 posições (192.882 no ajuste, 46.534 na validação); erro no ajuste 0,1126 → 0,1118; **na validação 0,1097 → 0,1094** (211 rodadas). Os que mais mudaram (centipeões): duas torres na sétima −0,5 → 52,9; ponto de apoio defendido 19,6 → 42,4; peão passado na 7ª 98,0 → 119,5, na 6ª 66,8 → 83,6, na 5ª 44,8 → 57,8; rei no centro −14,2 → 0,7; rei rocado 28,1 → 14,7; bateria na coluna 21,9 → 9,2; cavalo atrás −14,5 → −2,4; peão passado na 2ª 14,2 → 2,6.
- **Requisitos:**
  - R1: a nota da v25 é a soma das características da v24 com os pesos de `dados/ajuste/v25.txt`, copiados para o código; o material é o do livro
    - Como verificar: `motor/src/conhecimento/aprendidos.rs` → `os_pesos_da_v25_sao_os_do_ajuste`, `a_nota_da_v25_e_a_das_caracteristicas_com_os_pesos_novos`
  - R2: a v25 joga com tudo da v24, só a nota muda; ela aprende por autojogo a partir dos pesos novos; as versões anteriores jogam como antes
    - Como verificar: `motor/src/versoes.rs` → `a_v25_e_a_v24_com_os_pesos_aprendidos`
- **Limites:** o erro de previsão caiu pouco (0,3% na validação); as partidas do autojogo são a 25 ms por lance, mais fracas que as do duelo.
- **Hipótese:** mais forte que a v24 no duelo rápido. Num experimento fora do projeto, com o mesmo código, duas rodadas deram +24 ± 33 e +41 ± 33 (juntas, cerca de +32 ± 23).
- **Medição:**
  - **Duelo rápido v25 × v24** (2026-12-07, REGUA R16 e R20, um núcleo por versão, 8 partidas ao mesmo tempo, commit `6d8f365`): 354 partidas, 150 vitórias, 71 empates, 133 derrotas, 52,4% dos pontos, **+17 ± 32: pode ser sorte**. Somado aos dois duelos do experimento com o mesmo código (+24 ± 33 e +41 ± 33): 1.039 partidas, 453 vitórias, 213 empates, 373 derrotas, 53,9% dos pontos, **cerca de +27 ± 19**. **Conferência** (REGUA R18): v25, **34,2 centipeões perdidos por lance**, 5,5 erros e 0,6 erro grave por partida; v24, 34,6, 5,3 e 0,6.
  - **Hipótese:** confirmada só pela soma dos três duelos; a medição oficial sozinha não sai da margem, e a conferência dá um empate técnico. O ganho é pequeno, como o erro de previsão do ajuste já sugeria. É a primeira vez que os pesos aprendidos jogam melhor que os do livro e da v18.
  - **Incidente:** um primeiro duelo oficial foi descartado porque a cobertura dos testes rodou ao mesmo tempo, disputando os núcleos.
- **Situação:** proposta e aprovada em 2026-12-07 (aprovação delegada pelo usuário; v16 R6: cada ajuste aceito vira uma versão); medida em 2026-12-07.

### v26 · A rede pequena

- **Fonte:** o autojogo (decisões 0018, 0019, 0023 e 0024): as posições de `dados/autojogo/` com o resultado de cada partida. Nenhum livro novo e nenhuma nota de motor de fora.
- **Citação:** do usuário, em 2026-12-07: "sim, como é feito a rede neural? Pode ir implementando".
- **Ensinamento:** nenhuma teoria nova escrita por nós: uma rede pequena, que vê cada peça em cada casa, aprende com o resultado das partidas o que os 43 ensinamentos não enxergam, e corrige a nota da v25.
- **Por quê:** a nota da v25 é uma soma de 43 itens com pesos fixos. Ela não combina itens: um peão passado vale o mesmo com o rei inimigo longe ou perto. O ajuste dos 38 pesos já mostra o limite: 2.055 partidas deram cerca de +27 ± 19, e o erro de previsão caiu só 0,3%. A rede tem uns 25 mil números para aprender, e a nuvem gera mais de um milhão de posições por rodada.
- **A rede:** 768 entradas (12 peças × 64 casas; numa posição, só as das peças presentes ficam ligadas) → 32 neurônios escondidos, cada um a soma dos pesos das entradas ligadas mais um viés, com os negativos zerados → uma saída, a soma dos neurônios vezes os seus pesos mais um viés, em centipeões para as brancas. A nota da v26 é a nota da v25 mais essa correção.
- **O treino:** a previsão é a mesma do ajuste dos pesos, `1 / (1 + 10^(−K·nota/400))`, com a nota da v25 mais a correção; o erro é a média de `(resultado − previsão)²`. A rede começa com os pesos da saída zerados, então começa igual à v25; os da entrada começam pequenos e sorteados com semente fixa. Ela aprende pela descida do gradiente (Adam) em lotes, uma partida em cada 5 fica para a validação, e fica a rede com o menor erro na validação. Cada posição também entra espelhada (cores trocadas, tabuleiro virado e o resultado invertido), para a rede aprender o mesmo para os dois lados.
- **Requisitos:**
  - R1: cada peça numa casa liga uma das 768 entradas, sempre a mesma para a mesma peça na mesma casa; a posição espelhada liga as entradas espelhadas
    - Como verificar: `motor/src/conhecimento/rede.rs` → `cada_peca_liga_uma_entrada`, `o_espelho_liga_as_entradas_espelhadas`
  - R2: a conta da rede: cada escondido é o viés mais a soma das entradas ligadas, com os negativos zerados; a saída é o viés mais a soma dos escondidos vezes os pesos; a rede com a saída zerada dá zero
    - Como verificar: `rede.rs` → `a_rede_soma_as_entradas_ligadas`, `a_rede_zerada_da_zero`
  - R3: a rede vai para um arquivo de bytes e volta igual; um arquivo do tamanho errado dá erro em português
    - Como verificar: `rede.rs` → `a_rede_vai_e_volta_do_arquivo`, `o_arquivo_do_tamanho_errado_da_erro`
  - R4: o treino começa igual à nota de base, aprende um padrão simples, é repetível com a mesma semente e usa cada posição também espelhada
    - Como verificar: `motor/src/aprendizado/treino_da_rede.rs` → `a_rede_nova_nao_muda_a_nota`, `o_treino_aprende_um_padrao_simples`, `o_treino_e_repetivel`, `cada_posicao_entra_tambem_espelhada`
  - R5: `peao treinar` lê `dados/autojogo/`, treina por até 8 minutos, relata o erro na validação antes e depois e escreve a rede num arquivo novo em `dados/rede/`
    - Como verificar: `motor/src/aprendizado/comandos.rs` → `o_treino_relata_e_escreve_a_rede`, `o_treino_sem_posicoes_diz_o_que_rodar`
  - R6: a v26 joga com tudo da v25; a nota é a da v25 mais a correção da rede de `motor/src/conhecimento/redes/v26.rede`, treinada com as posições de autojogo do notebook; as versões anteriores jogam como antes
    - Como verificar: `motor/src/conhecimento/rede.rs` → `a_rede_da_v26_e_a_do_arquivo`, `a_nota_da_v26_e_a_da_v25_mais_a_rede`; `motor/src/versoes.rs` → `a_v26_e_a_v25_com_a_rede`
  - R7: a rodada na nuvem também treina a rede com as posições dela e guarda o arquivo junto com os outros dados
    - Como verificar: o resumo de uma rodada do GitHub Actions depois do push
- **Limites:** a rede é calculada inteira em cada posição (sem atualizar só o que o lance mudou), então a nota fica mais lenta e a busca vê menos posições. No notebook há só umas 240 mil posições (as da v16 e da v24): para 25 mil números, é pouco. A rede é das brancas: o espelho no treino ensina a simetria, mas não a garante.
- **Hipótese:** incerta. Com as posições do notebook, igual à v25 ou um pouco melhor; o ganho de verdade deve vir com as rodadas da nuvem.
- **O treino** (2026-12-07, no notebook): 239.416 posições da v16 e da v24, 478.832 com os espelhos (385.764 no treino, 93.068 na validação), K = 0,65; erro no treino 0,1118 → 0,1091, **na validação 0,1094 → 0,1085** (9 rodadas, cerca de 1 minuto). Antes, numa cópia do projeto: com passo 0,001, o erro no treino caiu até 0,081 enquanto o da validação subia, a rede decorava as partidas; passo 0,0001 com lote de 1.024 e um freio que puxa os pesos para zero pararam todos perto de 0,1085. O limite eram os dados: umas 2.600 partidas.
- **Medição:**
  - **Velocidade:** a busca com a rede vê cerca de 432 mil posições por segundo, contra 485 mil da v25 (89%).
  - **Duelo rápido v26 × v25** (2026-12-07, REGUA R16 e R20, commit `6f226c5`): 349 partidas, 116 vitórias, 50 empates, 183 derrotas, 40,4% dos pontos, **−68 ± 34: a v26 é mais fraca**. **Conferência** (REGUA R18): v26, **35,9 centipeões perdidos por lance**, 6,1 erros e 0,5 erro grave por partida; v25, 33,5, 5,4 e 0,5.
  - **Hipótese:** refutada. Com 2.600 partidas, a rede decorou mais do que aprendeu, e ainda deixou a busca 11% mais lenta. A v26 fica na história; a estrutura (a rede, o treino e o `peao treinar`) fica pronta para dados maiores. A primeira rodada da nuvem, terminada no mesmo dia, jogou **15.991 partidas (1,5 milhão de posições)** em umas 4 horas: o próximo treino usa esses dados.
  - **Experimento com os dados da nuvem** (fora do projeto, mesmo código com outra rede): 1.736.528 posições (as do notebook mais as 1.497.112 da primeira rodada da nuvem), 3.473.056 com os espelhos, K = 0,80; erro **na validação 0,1105 → 0,1079** (2,4%, contra 0,8% com os dados do notebook; 17 rodadas, 2 min 15 s, 0,9 GB). Duelo contra a v25: 370 partidas, 138 vitórias, 47 empates, 185 derrotas, **−44 ± 33: ainda mais fraca**. Mais dados ajudaram (de −68 para −44), mas não bastaram. Suspeitas para a próxima versão da rede: o custo de calcular a rede inteira em cada posição (11% de velocidade), a correção aprendida só em posições calmas de partidas a 25 ms e a rede ainda decorando (no treino o erro caiu 6,3%).
- **Situação:** proposta e aprovada em 2026-12-07 (aprovação delegada pelo usuário: "pode ir implementando"); medida em 2026-12-07.

### v27 · A rede com freio

- **Fonte:** o autojogo das duas primeiras rodadas da nuvem (decisões 0023 e 0024) e do notebook: 3.681.229 posições em `dados/autojogo/` (v16 e v24 do notebook, v25 e v26 da nuvem), com o resultado de cada partida; rede em `motor/src/conhecimento/redes/v27.rede`. Nenhum livro novo e nenhuma nota de motor de fora.
- **Citação:** do usuário, em 2026-12-07: "temos que ir ajustando até a versão mais nova ficar melhor que a versão anterior / temos que ir ajustando, ir moldando"; em 2026-12-08: "vamos coletar os dados e vamos melhorar o que tiver que melhorar".
- **Ensinamento:** a rede da v26, treinada de novo com 15 vezes mais posições, corrige a nota da v25 só até **meio peão** (50 centipeões) para cada lado. Ela afina a nota; não manda nela.
- **Por quê:** a v26 perdeu da v25 (−68 ± 34; na nuvem, −71, −76 e −81) com uma rede treinada em 240 mil posições. Nos experimentos (cópia do projeto, duelos contra a v25), mais dados ajudaram (−44 com 1,7 milhão de posições), mas o salto veio de **limitar a correção**: sem limite −44, ±200 −33, ±100 +30 e +12, ±50 +23. A rede aprende com posições calmas de partidas a 25 ms por lance; quando ela discorda muito da v25, quase sempre está errada, e quando discorda pouco, acerta mais que erra. Com a rede nova (3,7 milhões de posições): ±100 deu +14 ± 33; **±50 deu +35 ± 33 e +56 ± 33** (686 partidas, cerca de +45 ± 23).
- **O treino** (2026-12-08, `peao treinar` no notebook): 3.681.229 posições, 7.362.458 com os espelhos (5.886.788 no treino, 1.475.670 na validação), K = 0,75; erro no treino 0,1113 → 0,1041, **na validação 0,1109 → 0,1081** (16 rodadas, 4 min 47 s, 1,9 GB).
- **Requisitos:**
  - R1: a correção da rede é limitada a ±50 centipeões: a nota da v27 é a nota da v25 mais a correção da rede da v27, cortada em ±50, para quem tem a vez; uma rede que pede mais de 50 corrige só 50
    - Como verificar: `motor/src/conhecimento/rede.rs` → `a_correcao_fica_no_limite`, `a_nota_da_v27_e_a_da_v25_mais_a_rede_com_freio`
  - R2: a rede da v27 é a do arquivo `motor/src/conhecimento/redes/v27.rede`, a de `dados/rede/1796735819.rede`; a da v26 não muda
    - Como verificar: `rede.rs` → `a_rede_da_v27_e_a_do_arquivo`, `a_rede_da_v26_e_a_do_arquivo`
  - R3: a v27 joga com tudo da v25 (busca e pesos) e a nota da R1, e o autojogo dela parte dos pesos da v25; as versões anteriores jogam como antes
    - Como verificar: `motor/src/versoes.rs` → `a_v27_e_a_v25_com_a_rede_com_freio`
- **Limites:** a rede continua calculada inteira em cada posição (a busca fica uns 10% mais lenta). O limite de 50 foi escolhido pelos duelos, não por teoria; com mais dados, o freio pode afrouxar. A rede ainda decora um pouco (no treino o erro caiu 6,5%; na validação, 2,5%).
- **Hipótese:** a v27 é mais forte que a v26 (a v26 perde da v25) e deve ficar uns 30 a 50 pontos acima da v25.
- **Medição:**
  - **Duelo rápido v27 × v26** (2026-12-08, REGUA R16 e R20, commit `c45a830`): 343 partidas, 192 vitórias, 55 empates, 96 derrotas, 64,0% dos pontos, **+100 ± 35: a v27 é mais forte**. **Conferência** (REGUA R18): v27, **36,0 centipeões perdidos por lance**, 5,5 erros e 0,8 erro grave por partida; v26, 39,6, 6,6 e 0,8.
  - **Contra a v25** (a mais forte antes dela, nos experimentos com o mesmo código e a mesma rede): +35 ± 33 e +56 ± 33, cerca de **+45 ± 23** em 686 partidas.
  - **Hipótese:** confirmada. A v27 é a primeira versão com rede que ganha da v25: com 15 vezes mais posições e o freio de meio peão, a rede passou a ajudar. É a versão em jogo.
- **Situação:** proposta e aprovada em 2026-12-08 (aprovação delegada pelo usuário: "vamos coletar os dados e vamos melhorar o que tiver que melhorar"); medida em 2026-12-08.

### v28 · O freio mais curto

- **Fonte:** nenhum dado novo: a mesma rede da v27 (`motor/src/conhecimento/redes/v27.rede`). Só muda o tamanho do freio, escolhido pelos duelos.
- **Citação:** do usuário, em 2026-12-08: "pode seguir com os próximos ajustes".
- **Ensinamento:** a rede da v27 corrige a nota da v25 só até **30 centipeões** para cada lado, em vez de 50.
- **Por quê:** depois da v27, a mesma rede foi testada com outros freios, em duelos rápidos contra a própria v27 (cópia do projeto): ±20 deu −3 ± 33, **±30 deu +25 ± 32 e +31 ± 33** (695 partidas, cerca de +28 ± 23), ±75 deu −29 ± 32. Com freio largo, a rede erra mais do que acerta quando discorda muito da v25; com freio muito curto, ela quase não ajuda.
- **Requisitos:**
  - R1: o freio é um número da versão: a nota com freio recebe o limite; a v27 continua com 50 e a v28 usa 30, com a mesma rede
    - Como verificar: `motor/src/conhecimento/rede.rs` → `a_correcao_fica_no_limite`, `a_nota_da_v28_e_a_rede_da_v27_com_freio_de_30`
  - R2: a v28 joga com tudo da v27, menos a nota; o autojogo dela parte dos pesos da v25; as versões anteriores jogam como antes
    - Como verificar: `motor/src/versoes.rs` → `a_v28_e_a_v27_com_o_freio_mais_curto`
- **Limites:** o freio foi escolhido para esta rede; uma rede treinada com mais dados pode pedir outro. Duelos de 10 minutos têm margem de ±33: o ganho somado (+28 ± 23) é pequeno.
- **Hipótese:** a v28 fica de 20 a 30 pontos acima da v27.
- **Medição:**
  - **Duelo rápido v28 × v27** (2026-12-08, REGUA R16 e R20, commit `5bd289b`): 326 partidas, 127 vitórias, 69 empates, 130 derrotas, 49,5% dos pontos, **−3 ± 34: pode ser sorte**. **Conferência** (REGUA R18): v28, 34,2 centipeões perdidos por lance, 5,7 erros e 0,7 erro grave por partida; v27, 34,2, 5,8 e 0,7.
  - **Somando os três duelos** (os dois do experimento e o oficial, cerca de 1.020 partidas): cerca de **+18 ± 19**, dentro da margem.
  - **Hipótese:** não confirmada. Entre 30 e 50, o tamanho do freio quase não muda a força: os dois primeiros duelos tiveram sorte. A v28 joga como a v27. O ganho de verdade tem de vir de uma rede que erre menos (mais partidas, partidas com mais tempo por lance), para o freio poder afrouxar.
- **Situação:** proposta e aprovada em 2026-12-08 (aprovação delegada pelo usuário: "pode seguir com os próximos ajustes"); medida em 2026-12-08.

### v29 · A sequência guardada

- **Fonte:** nenhuma: é técnica da busca (decisão 0016), um conserto do que o painel conta. Issue #50.
- **Citação:** do usuário, em 2026-12-08: "vamos seguir como planejamos, bom que temos como histórico que às vezes nos enganamos achando que temos que atacar um ponto sendo que não é esse ponto que devemos atacar de fato".
- **Ensinamento:** a busca guarda, enquanto pensa, a sequência que espera depois de cada lance (a **linha principal**), em vez de relê-la da tabela no fim.
- **Por quê:** o painel conta a sequência prevista ("Espero: ... · depois eu: ... · e ele: ...") relendo a tabela de posições depois da busca. A tabela é dividida pelos 4 núcleos e "quem chega por último fica": a posição de um lance da sequência pode ter sido trocada ou apagada, e a sequência sai curta. O teste do programa de verdade (`motor/tests/uci.rs`) falhava cerca de 1 vez em 6 por isso, na v27 e na v28, e travava commits ao acaso.
- **Requisitos:**
  - R1: quando um lance melhora o valor de uma posição, a busca anota a sequência dela: o lance e a sequência da posição seguinte. Na raiz, ao fim de cada rodada completa, fica guardada a sequência esperada depois de cada lance olhado por inteiro
    - Como verificar: `motor/src/conhecimento/pensar.rs` → `a_busca_guarda_a_sequencia_de_cada_lance`
  - R2: o painel da v29 conta a sequência guardada do lance escolhido, mesmo que a tabela tenha sido apagada depois da busca; se a guardada tiver menos de 3 meios-lances (a tabela resolveu uma posição no caminho), ela é completada pela tabela, como antes
    - Como verificar: `pensar.rs` → `a_sequencia_guardada_nao_depende_da_tabela`, `a_sequencia_curta_e_completada_pela_tabela`
  - R3: guardar a sequência não muda nenhuma escolha: com os mesmos ajustes, a v29 escolhe os mesmos lances, com o mesmo valor e as mesmas rodadas que a v28, e olha as mesmas posições
    - Como verificar: `pensar.rs` → `guardar_a_sequencia_nao_muda_a_escolha`
  - R4: a v29 joga com tudo da v28 e conta a sequência guardada; as versões anteriores contam a sequência relida da tabela, como antes
    - Como verificar: `motor/src/versoes.rs` → `a_v29_e_a_v28_com_a_sequencia_guardada`
- **Limites:** se a tabela resolve uma posição no meio da linha principal, a sequência guardada para ali e é completada pela tabela, que ainda pode ter sido trocada (bem mais raro).
- **Hipótese:** a v29 joga como a v28 (duelo: pode ser sorte), e o teste do programa de verdade deixa de falhar.
- **Medição:**
  - **Teste do programa de verdade:** 30 rodadas seguidas, 30 passaram (antes, cerca de 1 falha em 6).
  - **Duelo rápido v29 × v28** (2026-12-08, REGUA R16 e R20, commit `5a4aa17`): 338 partidas, 122 vitórias, 89 empates, 127 derrotas, 49,3% dos pontos, **−5 ± 32: pode ser sorte**. **Conferência** (REGUA R18): v29, 33,8 centipeões perdidos por lance, 5,6 erros e 0,6 erro grave por partida; v28, 33,7, 5,6 e 0,6.
  - **Hipótese:** confirmada: a v29 joga como a v28, e o painel não perde mais a sequência.
- **Situação:** proposta e aprovada em 2026-12-08 (aprovação delegada pelo usuário: "vamos seguir como planejamos"); medida em 2026-12-08.

### v30 · A torre atrás do peão passado

- **Fonte:** *Xadrez Vitorioso: Finais*, Yasser Seirawan, cap. 4 (Finais de Torre), p. 97, 99 e 115.
- **Citação:** "A Torre precisa estar atrás do peão passado." (p. 97); "As brancas recolocaram favoravelmente a Torre em sua posição ideal, atrás do peão passado, com um ganho de tempo." (p. 99)
- **Ensinamento:** no final, o lugar da torre é atrás do peão passado: atrás do nosso, ela empurra o peão; atrás do dele, ela o persegue até a promoção.
- **Por quê:** `peao erros v29 v28` (REGUA R19, 2026-12-08) achou 223 erros graves em 338 partidas, e **105 deles nos finais** (47%), embora o final seja uma parte pequena de cada partida. Nos finais, 65 desses erros são "outro" (nem peça deixada nem troca ruim: peça no lugar errado) e **50 são finais com torres** (27 só com torres, 23 com torres e peças menores). O Peão já sabe "rei ativo no final" (v7 R9), mas não sabe onde pôr a torre.
- **Requisitos:**
  - R1: um **peão passado** é o da v7 R7 (sem peão inimigo à frente, na coluna dele e nas vizinhas). Uma torre está **atrás** dele quando está na mesma coluna, do lado de onde o peão veio (fileira menor para um peão branco, maior para um preto), sem nenhuma peça entre os dois. Vale para o peão passado dos dois lados
    - De onde vem: p. 97 (a torre preta contra o peão branco) e p. 99 (a torre branca atrás do peão-g preto)
    - Exemplo: em `8/1P6/8/8/8/8/8/1R2K2k w - - 0 1`, a torre de b1 está atrás do peão branco de b7; em `1R6/8/8/1p6/8/8/8/4K2k w - - 0 1`, a torre de b8 está atrás do peão preto de b5 (ele vem de cima); em `8/8/8/1p6/8/8/8/1R2K2k w - - 0 1`, a torre de b1 está à frente do peão preto, não atrás
    - Como verificar: `motor/src/conhecimento/finais.rs` → `a_torre_atras_do_meu_peao_passado_conta`, `a_torre_atras_do_peao_passado_dele_conta`, `a_torre_a_frente_do_peao_nao_conta`, `atras_de_peao_que_nao_e_passado_nao_conta`
  - R2: uma peça entre a torre e o peão corta a ligação: a torre não está atrás
    - Exemplo: `8/1P6/8/8/1N6/8/8/1R2K2k w - - 0 1`: o cavalo em b4 corta; a torre de b1 não conta
    - Como verificar: `finais.rs` → `uma_peca_no_meio_corta_a_torre_do_peao`
  - R3: **só no final** (a definição da v7 R9, a mesma da nota da v25), cada torre minha atrás de um peão passado vale **+20** e cada uma dele, −20. Fora do final, o termo vale 0
    - De onde vem: o livro não dá número; 20 é o mesmo valor da torre em coluna aberta (v7, *Estratégias* p. 59), escolha nossa
    - Como verificar: `finais.rs` → `no_final_a_torre_atras_vale_vinte`, `fora_do_final_o_termo_vale_zero`
  - R4: a nota da v30 é a da v29 (a da v25 com a rede da v27 e o freio de ±30) mais o termo do R3; a v30 joga com tudo da v29 e essa nota. As versões anteriores não mudam
    - Como verificar: `finais.rs` → `a_nota_da_v30_e_a_da_v29_mais_a_torre_atras`; `motor/src/versoes.rs` → `a_v30_e_a_v29_com_a_torre_atras_do_peao_passado`
- **Limites:** não sabe as posições Lucena e Philidor (construir a ponte, a torre na sexta), não conta os tempos de uma corrida de peão e não leva o rei junto com o peão: cada uma dessas é uma ideia do mesmo capítulo, para versões futuras. A rede foi treinada sem este termo e pode corrigir em parte o que ele soma.
- **Hipótese:** menos erros graves nos finais com torres (eram 50 em 338 partidas na v29). No duelo contra a v29, o ganho deve ser pequeno, porque os finais de torre aparecem em parte das partidas: provavelmente "pode ser sorte".
- **Medição:**
  - **Duelo rápido v30 × v29** (2026-12-08, REGUA R16 e R20, commit `5918ba3`): 344 partidas em 9 min 15 s, 144 vitórias, 60 empates, 140 derrotas, 50,6% dos pontos, **+4 ± 33: pode ser sorte**.
  - **Conferência** (R18), nas mesmas partidas: v30, 33,1 centipeões perdidos por lance, 5,4 erros e 0,5 erro grave por partida; v29, 33,6, 5,4 e 0,6.
  - **Erros graves** (R19, `peao erros v30 v29`): 196 em 344 partidas (0,57 por partida; a v29 tinha 223 em 338, 0,66, no duelo contra a v28). **Nos finais com torres (sem dama), 40; a v29 tinha 50.** Nos outros finais, 58 (eram 55); no meio-jogo, 81 (eram 102); na abertura, 17 (eram 16). As duas contagens vêm de duelos diferentes, e a diferença de 50 para 40 cabe no acaso (cerca de ±19).
  - **Hipótese:** confirmada no rumo, sem prova: o duelo deu "pode ser sorte", como previsto, e os erros graves nos finais com torres caíram de 50 para 40, dentro do acaso.
- **Situação:** proposta e aprovada pelo usuário em 2026-12-08 ("vamos testar assim"); implementada e medida em 2026-12-08.

### v31 · Pacote dos finais: o rei, o peão e o mate básico

- **Fonte:** *Xadrez Vitorioso: Finais*, Yasser Seirawan: cap. 1 (Mates básicos), p. 15, 16 e 20; cap. 2 (Finais de Rei e peão), p. 43, 49 e 50; cap. 4 (Finais de Torre), p. 97. Pacote pedido pelo usuário em 2026-12-08: "se quiser colocar mais informação de uma só vez pode colocar, não tem problema" (decisão 0015).
- **Citação:**
  - "o lado mais forte precisa conduzir o Rei adversário para a lateral do tabuleiro" (p. 15); "As brancas também devem ativar seu Rei" (p. 15); "O rei precisa avançar no tabuleiro e contribuir pra forçar o Rei inimigo a recuar." (p. 16); "a Dama só pode dar o xeque-mate em um Rei que foi forçado para a borda do tabuleiro" (p. 20)
  - "se o Rei defensor está diretamente em frente ao peão, o final resulta em empate" (p. 43)
  - "Se o Rei defensor não consegue entrar no quadrado, o peão pode correr à vontade, sem ajuda, até a linha de chegada." (p. 49–50)
  - "Rei precisa acompanhar o peão até a casa de promoção." (p. 97)
- **Ensinamento:** no final, o rei trabalha: contra o rei sozinho, o lado mais forte empurra o rei dele para a borda e aproxima o seu; o rei acompanha o nosso peão passado e se põe na frente do dele; e, só com reis e peões, o peão que o rei dele não alcança (fora do quadrado) promove sozinho.
- **Por quê:** a v30 ainda faz 98 erros graves nos finais em 344 partidas (`peao erros v30 v29`), a maioria "outro": peça e rei no lugar errado. Dos empates da v29, 18 foram pela regra dos 50 lances, alguns com dama contra rei sozinho (partida 140: a v29 tinha dama contra rei e não progredia).
- **Requisitos:**
  - R1: **mate básico:** quando um lado tem só o rei e o outro tem dama ou torre, o lado mais forte ganha **10 por casa** que o rei dele está longe do centro (0 a 3) e **10 por casa** que o seu rei está mais perto do rei dele (8 menos a distância entre os reis, contada em lances de rei)
    - De onde vem: p. 15, 16 e 20
    - Exemplo: em `8/8/8/8/8/8/1Q6/k1K5 w - - 0 1` o rei preto está no canto (3 do centro) e os reis estão a 2 casas: as brancas ganham 10 · 3 + 10 · (8 − 2) = 90
    - Como verificar: `motor/src/conhecimento/pacote_dos_finais.rs` → `contra_o_rei_sozinho_vale_a_borda_e_a_aproximacao`, `o_rei_sozinho_no_centro_vale_menos`, `sem_rei_sozinho_ou_sem_peca_pesada_nao_vale`
  - R2: **o rei acompanha o peão:** no final, para cada peão passado meu, perco **5 por casa** de distância entre o meu rei e ele
    - De onde vem: p. 97
    - Exemplo: em `8/8/8/8/1P6/8/8/K6k w - - 0 1`, o rei branco está a 3 casas do peão de b4: −15
    - Como verificar: `pacote_dos_finais.rs` → `o_rei_longe_do_peao_passado_perde`, `o_rei_perto_do_peao_perde_menos`
  - R3: **o rei na frente do peão dele:** no final, o meu rei numa casa à frente de um peão passado dele, na mesma coluna, vale **+20**
    - De onde vem: p. 43
    - Exemplo: em `8/1k6/8/8/1P6/8/8/K7 w - - 0 1`, o rei preto em b7 está na frente do peão de b4: +20 para as pretas
    - Como verificar: `pacote_dos_finais.rs` → `o_rei_na_frente_do_peao_dele_vale`, `o_rei_atras_ou_ao_lado_nao_esta_na_frente`
  - R4: **a regra do quadrado:** quando só restam reis e peões, um peão passado que o rei dele não alcança vale **+400**. O rei alcança quando a distância dele até a casa de promoção, menos 1 se a vez é dele, é no máximo o número de lances que o peão precisa (contando o passo duplo da casa inicial)
    - De onde vem: p. 49–50
    - Exemplo: em `8/8/8/8/8/1P6/8/K6k w - - 0 1` (vez das brancas) o peão de b3 precisa de 5 lances e o rei preto está a 7 casas de b8: fora do quadrado, +400. Com o rei preto em g7 (`8/6k1/8/8/8/1P6/8/K7 w - - 0 1`), ele entra no quadrado: 0
    - Como verificar: `pacote_dos_finais.rs` → `o_peao_que_o_rei_dele_nao_alcanca_vale_400`, `o_rei_dentro_do_quadrado_alcanca_o_peao`, `a_vez_dele_conta_um_lance_a_mais`, `o_passo_duplo_conta_um_lance_so`, `vale_para_o_peao_preto`, `com_pecas_a_regra_do_quadrado_nao_vale`
  - R5: a nota da v31 é a da v30 mais os quatro termos (R1 a R4); a v31 joga com tudo da v30 e essa nota. As versões anteriores não mudam
    - Como verificar: `pacote_dos_finais.rs` → `a_nota_da_v31_e_a_da_v30_mais_o_pacote`, `fora_do_final_o_rei_e_o_peao_nao_contam`; `motor/src/versoes.rs` → `a_v31_e_a_v30_com_o_pacote_dos_finais`
- **Limites:** sem oposição (p. 42–48), sem Lucena e Philidor (p. 115) e sem os mates com bispos e cavalo. A regra do quadrado não confere se o próprio rei atrapalha o peão nem se o peão dele promove antes. Os números (10, 5, 20 e 400) são escolha nossa: o livro não dá valores. A rede foi treinada sem esses termos.
- **Hipótese:** menos erros graves nos finais (98 na v30) e menos empates pela regra dos 50 lances. No duelo contra a v30, ganho pequeno, provavelmente "pode ser sorte", como na v30.
- **Medição:**
  - **Duelo rápido v31 × v30** (2026-12-08, REGUA R16 e R20, commit `b93ad81`): 352 partidas, 135 vitórias, 74 empates, 143 derrotas, 48,9% dos pontos, **−8 ± 32: pode ser sorte**.
  - **Conferência** (R18), nas mesmas partidas: v31, 32,7 centipeões perdidos por lance, 5,2 erros e 0,6 erro grave por partida; v30, 32,3, 4,9 e 0,6.
  - **Erros graves** (R19, `peao erros v31 v30`): 179 em 352 partidas (a v30 tinha 196 em 344). **Nos finais, 103 (eram 98)**: com torres 45 (eram 40), só reis e peões 2 (eram 2), outros finais 56 (eram 56). Só 7 erros graves aconteceram com um rei sozinho. A queda total veio do meio-jogo (58, eram 81), onde o pacote não age: é acaso.
  - **Empates pela regra dos 50 lances:** 21 (no duelo da v30 contra a v29, 16); por repetição, 30 (eram 22).
  - **Hipótese:** não confirmada. O pacote não diminuiu os erros graves nos finais nem os empates pelos 50 lances. A causa mais provável: as situações que ele ensina são raras nas partidas. Só 2 erros graves em finais só de reis e peões (onde vale a regra do quadrado) e 7 com um rei sozinho (onde vale o mate básico); a maioria dos erros dos finais está nos finais com damas ou peças menores e peões (56) e nos de torres (45). Lição: antes de escolher um ensinamento, contar quantas vezes a situação dele aparece nos erros.
- **Situação:** proposta e aprovada pelo usuário em 2026-12-08 ("sim"); implementada e medida em 2026-12-08.

### v32 · O rei vai buscar o peão passado dele

- **Fonte:** *Xadrez Vitorioso: Finais*, Yasser Seirawan: cap. 3 (Finais de Dama e peão), p. 78; cap. 4 (Finais de Torre), p. 99.
- **Citação:** "o único caminho para a vitória das brancas é levar seu Rei de volta a fim de capturar o peão-e2 e ajudar a executar o xeque-mate. A Dama não pode vencer sozinha." (p. 78); "O lado superior sempre será capaz de ganhar um tempo para aproximar seu Rei e tomar o peão passado." (p. 78); "nos Diagramas 73 e 74, os Reis aproximaram-se um do outro na briga pelo controle de casas vitais" (p. 99)
- **Ensinamento:** no final, o rei vai na direção do peão passado do adversário, para pará-lo e tomá-lo: nem a dama nem a torre conseguem sozinhas.
- **Por quê:** somando os erros graves de final da v30 e da v31 (`peao erros`), **104 dos 201 (52%)** aconteceram com o adversário tendo um peão passado, e em **47** deles o melhor lance era de rei. Exemplos: partida 270 (v31 × v30), dama contra o peão de e2: jogou Rd6 e Rc7, afastando o rei, quando o certo era Rd4 e Re5 (perdeu 702 e 394); partida 255, dama contra os peões de c4 e d3: jogou Df4 e De4 em vez de Re3 (perdeu 815 e 321). A v31 já sabe acompanhar o próprio peão (R2) e ficar na frente do dele (R3), mas não sabe ir atrás do peão dele quando não está na frente.
- **Requisitos:**
  - R1: no final, para cada peão passado dele, perco **5 por casa** de distância entre o meu rei e esse peão (contada em lances de rei); o mesmo vale para ele, com os meus peões passados
    - De onde vem: p. 78 e 99
    - Exemplo: em `8/8/8/8/1p6/8/8/K6k w - - 0 1`, o rei branco em a1 está a 3 casas do peão passado preto de b4: −15 para as brancas e +15 para as pretas (as brancas não têm peão passado)
    - Como verificar: `motor/src/conhecimento/rei_contra_o_peao.rs` → `o_rei_longe_do_peao_dele_perde`, `o_rei_perto_do_peao_dele_perde_menos`, `o_peao_dele_que_nao_e_passado_nao_conta`
  - R2: a nota da v32 é a da v31 mais o termo do R1, só no final; a v32 joga com tudo da v31 e essa nota. As versões anteriores não mudam
    - Como verificar: `rei_contra_o_peao.rs` → `a_nota_da_v32_e_a_da_v31_mais_o_rei_contra_o_peao`, `fora_do_final_o_rei_contra_o_peao_nao_conta`; `motor/src/versoes.rs` → `a_v32_e_a_v31_com_o_rei_contra_o_peao`
- **Limites:** não confere se o rei chega a tempo (a regra do quadrado da v31 só vale com reis e peões), nem escolhe entre dois peões passados: soma a distância até cada um. O 5 é escolha nossa, o mesmo do R2 da v31.
- **Hipótese:** menos erros graves nos finais com peão passado do adversário (104 em 201, somando a v30 e a v31) e, entre eles, menos erros em que o melhor lance era de rei (47). No duelo contra a v31, ganho pequeno, provavelmente "pode ser sorte".
- **Medição:**
  - **Duelo rápido v32 × v31** (2026-12-08, REGUA R16 e R20, commit `de3fd01`): 355 partidas, 147 vitórias, 68 empates, 140 derrotas, 51,0% dos pontos, **+7 ± 33: pode ser sorte**.
  - **Conferência** (R18), nas mesmas partidas: v32, 32,9 centipeões perdidos por lance, 5,2 erros e 0,6 erro grave por partida; v31, 33,1, 4,9 e 0,6.
  - **Erros graves** (R19): 183 em 355 partidas; 79 nos finais (no duelo da v31, 103); com peão passado do adversário, 42 (eram 57), e, entre eles, com o melhor lance de rei, **11 (eram 24)**. Vêm de duelos diferentes: apontam o rumo, não medem o ganho.
  - **Empates pela regra dos 50 lances:** 9 (no duelo da v31, 21).
  - **A soma da nuvem (decisão 0026)** para as duas versões anteriores, com o notebook: v30 × v29, 1.382 partidas, **+3 ± 16**; v31 × v30, 1.737 partidas, **+6 ± 15**. Os ensinamentos de final valem pouco cada um (no máximo uns 20 pontos).
  - **Hipótese:** confirmada no rumo: o duelo deu "pode ser sorte", e os erros do alvo caíram de 24 para 11 (em duelos diferentes). A soma da nuvem vai dizer o tamanho do ganho.
- **Situação:** proposta e aprovada pelo usuário em 2026-12-08 ("vamos ir implementando mais e mais capítulos"); implementada e medida em 2026-12-08.

### v33 · Com material a mais, não trocar peões

- **Fonte:** *Xadrez Vitorioso: Finais*, Yasser Seirawan, cap. 4 (Finais de Torre), p. 141.
- **Citação:** "Os princípios a seguir orientam os finais com peão extra. • O defensor deve tentar trocar peões. • O atacante deve evitar a troca de peões." (p. 141)
- **Ensinamento:** no final, quem está à frente em material quer peões no tabuleiro, e quem está atrás quer trocá-los: com poucos peões, a vantagem fica difícil de virar vitória.
- **Por quê:** nos 385 erros graves de final dos duelos da v29 à v32 (`peao erros`), **73 (19%)** foram em finais só de torres com material desigual: 34 do lado que estava à frente e 39 do lado que estava atrás. É o maior grupo depois do rei e do peão passado (v32). Hoje, a v6 ensina o contrário para os peões: à frente, ela prefere menos material no tabuleiro, peões incluídos.
- **Requisitos:**
  - R1: no final, quem está à frente em material (dama 9, torre 5, bispo e cavalo 3, peão 1) ganha **5 por peão** no tabuleiro, dos dois lados; quem está atrás perde o mesmo. Com material igual, o termo vale 0
    - De onde vem: p. 141
    - Exemplo: em `6k1/5ppp/8/8/8/8/5PPP/3R2K1 w - - 0 1`, com uma torre a mais e 6 peões no tabuleiro, as brancas ganham 30; em `6k1/6pp/8/8/8/8/6PP/3R2K1 w - - 0 1`, depois de trocar um par de peões (4 no tabuleiro), ganham 20
    - Como verificar: `motor/src/conhecimento/trocar_peoes.rs` → `quem_esta_a_frente_ganha_com_os_peoes`, `trocar_peoes_ajuda_quem_esta_atras`, `com_material_igual_nao_conta`
  - R2: a nota da v33 é a da v32 mais o termo do R1, só no final; a v33 joga com tudo da v32 e essa nota. As versões anteriores não mudam
    - Como verificar: `trocar_peoes.rs` → `a_nota_da_v33_e_a_da_v32_mais_os_peoes`, `fora_do_final_os_peoes_nao_contam`; `motor/src/versoes.rs` → `a_v33_e_a_v32_com_os_peoes`
- **Limites:** não separa os peões que podem virar peão passado dos que não podem; não confere se os peões estão no mesmo lado do tabuleiro, como no exemplo do livro. Os outros dois princípios da mesma página (o atacante troca as torres e avança os peões com o rei) a v6 e a v31 já cobrem em parte. O 5 é escolha nossa.
- **Hipótese:** menos erros graves nos finais de torres com material desigual (73 em quatro duelos). No duelo contra a v32, ganho pequeno: a medida que decide é a soma da nuvem.
- **Medição:**
  - **Duelo rápido v33 × v32** (2026-12-08, REGUA R16 e R20, commit `caa7aa3`): 351 partidas, 116 vitórias, 68 empates, 167 derrotas, 42,7% dos pontos, **−51 ± 33: A é mais fraca**.
  - **Conferência** (R18), nas mesmas partidas: v33, 33,7 centipeões perdidos por lance, 5,5 erros e 0,5 erro grave por partida; v32, 31,8, 5,1 e 0,4.
  - **Erros graves** (R19): 196 em 351 partidas.
  - **Por que piorou:** o "final" do código (v7 R9) é qualquer posição **sem damas**, mesmo no meio-jogo. Ali, com 14 peões no tabuleiro, um peão a mais vale +70 e um a menos, −70: um salto de 140 por um peão, quase o dobro do valor dele. A v33 joga pelo peão, gulosa à frente e desesperada atrás. O livro fala de finais de torre com um peão extra e poucos peões; o termo foi aplicado num lugar muito maior, e o salto no material igual distorce a nota.
  - **Hipótese:** refutada: a v33 é mais fraca que a v32.
- **Situação:** proposta e aprovada em 2026-12-08, pela autorização do usuário de seguir pelos capítulos ("vamos ir implementando mais e mais capítulos"); implementada e medida em 2026-12-08.

### v34 · Não trocar peões, só no final de verdade

- **Fonte:** *Xadrez Vitorioso: Finais*, Yasser Seirawan, cap. 4 (Finais de Torre), p. 141 (o mesmo trecho da v33).
- **Citação:** "Os princípios a seguir orientam os finais com peão extra. • O defensor deve tentar trocar peões. • O atacante deve evitar a troca de peões." (p. 141)
- **Ensinamento:** no final de verdade, com poucas peças, quem está à frente em material quer peões no tabuleiro, e quem está atrás quer trocá-los; quanto maior a vantagem, mais vale guardar os peões.
- **Por quê:** a v33 tentou este ensinamento e ficou **mais fraca (−51 ± 33)**, por dois defeitos de desenho: agia em toda posição sem damas, mesmo no meio-jogo, e dava um salto de ±5 por peão no tabuleiro assim que o material deixava de ser igual (um peão a mais com 14 peões valia +70). A v34 parte da v32 (sem o termo da v33) e corrige os dois.
- **Requisitos:**
  - R1: o **final de verdade** é quando cada lado tem no máximo 8 pontos de peças (dama 9, torre 5, bispo e cavalo 3; sem contar os peões). Uma posição sem damas com as torres e as peças menores ainda no tabuleiro não é final de verdade
    - De onde vem: p. 141 fala de finais de torre; o limite de 8 pontos é o da v7 R9, sem a regra "sem damas"
    - Exemplo: `6k1/5ppp/8/8/8/8/5PPP/3R2K1 w - - 0 1` é final de verdade; `r1b1kb1r/pppppppp/2n2n2/8/8/2N2N2/PPPPPPPP/R1B1KB1R w - - 0 1` (sem damas) não é
    - Como verificar: `motor/src/conhecimento/guardar_peoes.rs` → `com_poucas_pecas_e_final_de_verdade`, `sem_damas_mas_com_muitas_pecas_nao_e`
  - R2: no final de verdade, o termo vale **2 × a vantagem de material (limitada a 3) × os peões no tabuleiro** (dos dois lados), a favor de quem está à frente; com material igual, 0
    - De onde vem: p. 141; o 2 e o limite de 3 são escolha nossa, para que um peão a mais não salte a nota
    - Exemplo: torre e 3 peões contra torre e 2 peões (vantagem 1, 5 peões): +10 para quem está à frente; trocando um par de peões (3 peões): +6. Com uma torre a mais e 6 peões (vantagem 5, limitada a 3): +36
    - Como verificar: `guardar_peoes.rs` → `um_peao_a_mais_vale_pouco`, `trocar_peoes_ajuda_quem_esta_atras`, `a_vantagem_conta_ate_tres`, `com_material_igual_nao_conta`
  - R3: a nota da v34 é a da **v32** mais o termo do R2; a v34 joga com tudo da v32 e essa nota. A v33 e as anteriores não mudam
    - Como verificar: `guardar_peoes.rs` → `a_nota_da_v34_e_a_da_v32_mais_os_peoes`, `fora_do_final_de_verdade_os_peoes_nao_contam`; `motor/src/versoes.rs` → `a_v34_e_a_v32_com_os_peoes_guardados`
- **Limites:** não separa os peões que podem virar peão passado; não confere se os peões estão do mesmo lado do tabuleiro. Os números (2 e 3) são nossos.
- **Hipótese:** a v34 joga pelo menos como a v32 (o termo é pequeno e só age em finais de verdade), com um ganho pequeno: "pode ser sorte" no duelo, e a soma da nuvem diz o tamanho.
- **Medição:**
  - **Duelo rápido v34 × v32** (2026-12-08, REGUA R16 e R20, commit `3865932`): 355 partidas, 148 vitórias, 65 empates, 142 derrotas, 50,8% dos pontos, **+6 ± 33: pode ser sorte**.
  - **Conferência** (R18), nas mesmas partidas: v34, 33,7 centipeões perdidos por lance, 5,4 erros e 0,6 erro grave por partida; v32, 33,6, 5,3 e 0,6.
  - **Hipótese:** confirmada: corrigidos os dois defeitos da v33, o ensinamento não atrapalha mais e joga pelo menos como a v32. A soma da nuvem vai dizer o tamanho do ganho.
- **Situação:** proposta e aprovada em 2026-12-08 (aprovação delegada pelo usuário: "não precisa da minha aprovação pode ir implementando e ajustando e testando").

### v35 · O bispo cresce quando os peões saem

- **Fonte:** *Xadrez Vitorioso: Finais*, Yasser Seirawan, cap. 7 (Bispo contra Cavalo), p. 235.
- **Citação:** "À medida que os peões vão sendo trocados e a posição fica aberta, o Bispo começa a despontar como a peça superior" (p. 235); "Bispos são peças poderosas de longo alcance que funcionam muito bem em posições abertas." (cap. 5, p. 179)
- **Ensinamento:** no final, cada peão que sai do tabuleiro abre a posição e faz o bispo valer mais que o cavalo.
- **Por quê:** nos 385 erros graves de final da v29 à v32, **44 (11%)** foram em finais de peças menores. Hoje o Peão dá o mesmo valor ao bispo e ao cavalo (3 pontos, v1) em qualquer fase; o livro diz que, no final aberto, o bispo é superior.
- **Requisitos:**
  - R1: no final de verdade (v34 R1), cada lado soma **(bispos − cavalos) × (16 − peões no tabuleiro)**, e a nota é a minha soma menos a dele; com as mesmas peças menores dos dois lados (ou sem elas), 0
    - De onde vem: p. 235 (e p. 179); o peso 1 por peão que saiu é escolha nossa. O termo cresce aos poucos, peão a peão, sem salto
    - Exemplo: bispo contra cavalo com 8 peões no tabuleiro: +16 para o lado do bispo; com 2 peões: +28
    - Como verificar: `motor/src/conhecimento/bispo_aberto.rs` → `o_bispo_vale_mais_que_o_cavalo_no_final`, `com_menos_peoes_o_bispo_vale_mais`, `pecas_iguais_nao_contam`
  - R2: a nota da v35 é a da v34 mais o termo do R1, só no final de verdade; a v35 joga com tudo da v34 e essa nota. As versões anteriores não mudam
    - Como verificar: `bispo_aberto.rs` → `a_nota_da_v35_e_a_da_v34_mais_o_bispo`, `fora_do_final_de_verdade_o_bispo_nao_cresce`; `motor/src/versoes.rs` → `a_v35_e_a_v34_com_o_bispo_aberto`
- **Limites:** conta os peões, não a estrutura (se estão bloqueados ou dos dois lados do tabuleiro, p. 235). Não sabe o bispo errado (p. 180) nem que o cavalo detesta bloquear peões das colunas a e h (p. 206). O peso é nosso.
- **Hipótese:** pequeno ganho ou nada: os finais de peças menores são 11% dos erros de final. Duelo contra a v34: "pode ser sorte".
- **Medição (2026-12-08):** duelo rápido v35 × v34: 134 vitórias, 65 empates, 164 derrotas, 45,9% dos pontos, **−29 ± 33** (pode ser sorte, mas pende para pior). Conferência: v35 perde 33,8 centipeões por lance, com 0,6 erro grave por partida; a v34, 32,9 e 0,5. A hipótese não se confirmou: o termo não ajuda e talvez atrapalhe. Suspeitas: o par de bispos e o valor do bispo (v1) já contam parte disso, e 1 por peão que saiu chega a +28, quase um terço de peão, alto para um final sem estrutura avaliada. A melhor versão continua a v34; a próxima parte dela.
- **Situação:** implementada e medida em 2026-12-08; proposta e aprovada em 2026-12-08 (aprovação delegada pelo usuário: "não precisa da minha aprovação pode ir implementando e ajustando e testando").

### v36 · Com material a mais, trocar peças

- **Fonte:** *Xadrez Vitorioso: Finais*, Yasser Seirawan, cap. 4 (Finais de Torre), p. 141, e cap. 8 (Torre contra peças menores), p. 283.
- **Citação:** com um peão a mais, o atacante evita trocar peões, troca as torres e avança os peões com o apoio do rei (p. 141); "Um dos grandes pontos fortes [da torre] é sua capacidade de ser trocada para permitir um final vitorioso de Rei e peão." (p. 283)
- **Ensinamento:** no final, quem está à frente em material quer trocar as peças (não os peões); quem está atrás quer guardá-las. É a outra metade da v34.
- **Por quê:** nos 385 erros graves de final da v29 à v32, **73 (19%)** foram em finais de torre com material desigual, o maior grupo que ainda não tem ensinamento. A v34 já guarda os peões de quem está à frente; falta querer trocar as peças.
- **Requisitos:**
  - R1: no final de verdade (v34 R1), a nota é **2 × a vantagem de material (até 3) × (16 − os pontos de peças, sem os peões, dos dois lados)**; com material igual, 0
    - De onde vem: p. 141 e 283; o peso 2 e o limite de 3 são escolha nossa, como na v34. O termo cresce peça a peça, sem salto no material igual
    - Exemplo: torre e 3 peões contra torre e 2 (vantagem 1, 10 pontos de peças): +12; trocadas as torres: +32, então trocar as torres vale +20 para quem está à frente
    - Como verificar: `motor/src/conhecimento/trocar_pecas.rs` → `trocar_as_torres_ajuda_quem_esta_a_frente`, `com_as_torres_vale_pouco`, `com_material_igual_nao_conta`, `a_vantagem_conta_ate_tres`
  - R2: a nota da v36 é a da v34 mais o termo do R1, só no final de verdade; a v36 joga com tudo da v34 e essa nota. As versões anteriores não mudam
    - Como verificar: `trocar_pecas.rs` → `a_nota_da_v36_e_a_da_v34_mais_as_trocas`, `fora_do_final_de_verdade_as_trocas_nao_contam`; `motor/src/versoes.rs` → `a_v36_e_a_v34_com_as_trocas`
- **Limites:** não sabe quais trocas ganham (torre trocada que leva a um final de rei e peão perdido, por exemplo); a busca é que vê. Parte da v34, não da v35, que pendeu para pior.
- **Hipótese:** pequeno ganho: os finais com material desigual são comuns nos erros. Duelo contra a v34: "pode ser sorte" ou um pouco melhor.
- **Medição (2026-12-08):** duelo rápido v36 × v34: 151 vitórias, 66 empates, 151 derrotas, 50,0% dos pontos, **−0 ± 32** (pode ser sorte). Conferência: v36 33,3 centipeões perdidos por lance e 0,5 erro grave por partida; v34 33,4 e 0,5. Joga igual à v34: o termo não atrapalha, mas o ganho, se existe, é menor que a régua. Fica como base do pacote seguinte.
- **Situação:** implementada e medida em 2026-12-08; proposta e aprovada em 2026-12-08 (aprovação delegada pelo usuário: "não precisa da minha aprovação pode ir implementando e ajustando e testando").

### v37 · O resto do livro de finais (pacote)

- **Fonte:** *Xadrez Vitorioso: Finais*, Yasser Seirawan: cap. 2 (Rei e peão), p. 42–45; cap. 4 (Torre), p. 103–106; cap. 5 (Bispo), p. 180; cap. 6 (Cavalo), p. 206; cap. 9 (Dama contra Torre), p. 291.
- **Citação:** "Os Reis ficam cara a cara e, uma vez que nenhum deles pode avançar, um tem de ceder e este é o jogador que 'perde' a oposição." (p. 42); "Rei defensor precisa ser mantido o mais distante possível do peão passado. Isso é feito usando-se a Torre para isolar o Rei" (p. 103); "o Bispo não controla a casa de promoção a8. As brancas estão com o Bispo errado, e a partida está decididamente empatada" (p. 180); o cavalo é menos eficaz nas bordas (p. 206); o lado com a dama força "o deslocamento do Rei defensor para a lateral do tabuleiro até encurralá-lo em um canto" (p. 291).
- **Ensinamento:** pacote com o que falta do livro: a oposição, o rei cortado pela torre (Lucena e Philidor), o bispo errado, o cavalo na borda e a dama contra a torre.
- **Por quê:** o usuário pediu que o resto do livro entre de uma vez ("seria legal colocar tudo que falta na próxima versão?" → "pode ser"; decisão 0015). Cada ensinamento de final, sozinho, fica abaixo da régua (±33); juntos, o efeito tem mais chance de aparecer. Parte da v36, que joga igual à v34.
- **Requisitos:**
  - R1 (oposição, p. 42): só com reis e peões, se os reis estão na mesma coluna ou na mesma fileira com uma casa entre eles, quem **não** tem a vez tem a oposição e ganha 10; o outro perde 10. Fora disso, 0
    - Exemplo: rei branco em e4, preto em e6, vez das brancas: −10 para as brancas, +10 para as pretas
    - Como verificar: `motor/src/conhecimento/resto_dos_finais.rs` → `quem_nao_tem_a_vez_tem_a_oposicao`, `reis_longe_nao_tem_oposicao`, `com_pecas_a_oposicao_nao_conta`
  - R2 (rei cortado, p. 103): para cada peão passado meu, se uma torre minha está numa coluna **entre** a do rei dele e a do peão (sem contar as duas), ganho 15; o mesmo vale para ele, contra mim
    - Exemplo: peão branco em e5, rei preto em b6, torre branca em d1: +15 para as brancas; com a torre em a1 ou na coluna e, 0
    - Como verificar: `resto_dos_finais.rs` → `a_torre_corta_o_rei_do_peao`, `a_torre_fora_do_meio_nao_corta`
  - R3 (bispo errado, p. 180): um lado tem só o rei, um bispo e peões, todos na mesma coluna de borda (a ou h); o bispo não é da cor da casa de promoção; o outro lado tem só o rei, a no máximo uma casa da casa de promoção. Aí a posição é de **bispo errado**
    - Exemplo: brancas com Rc6, Bd4 e peão a6; pretas com Rb8: bispo errado. Com o bispo em e4 (cor de a8) ou o rei preto em e8, não
    - Como verificar: `resto_dos_finais.rs` → `o_bispo_errado_e_reconhecido`, `o_bispo_da_cor_da_promocao_nao_e_errado`, `com_o_rei_longe_o_bispo_nao_e_errado`
  - R4 (cavalo na borda, p. 206): no final de verdade, cada cavalo meu na borda (coluna a ou h, fileira 1 ou 8) tira 8; cada um dele soma 8
    - Como verificar: `resto_dos_finais.rs` → `o_cavalo_na_borda_vale_menos`
  - R5 (dama contra torre, p. 291): se ele tem só o rei e uma torre e eu tenho uma dama, ganho 10 × (distância do rei dele ao centro + 8 − distância entre os reis), como no mate básico (v31 R1); o mesmo vale para ele
    - Exemplo: rei preto em a8, torre em b2, rei branco em c6, dama branca: +90 para as brancas; com um peão preto a mais, 0
    - Como verificar: `resto_dos_finais.rs` → `dama_contra_torre_empurra_o_rei`, `com_peoes_dama_contra_torre_nao_conta`
  - R6: a nota da v37 é a da v36 mais R1, R5 e, no final de verdade, R2 e R4; com bispo errado (R3), a nota é dividida por 8 (perto do empate). A v37 joga com tudo da v36 e essa nota. As versões anteriores não mudam
    - Como verificar: `resto_dos_finais.rs` → `a_nota_da_v37_e_a_da_v36_mais_o_pacote`, `com_o_bispo_errado_a_nota_cai_para_um_oitavo`, `fora_do_final_de_verdade_o_cortado_e_o_cavalo_nao_contam`; `motor/src/versoes.rs` → `a_v37_e_a_v36_com_o_pacote`
- **Limites:** a oposição só olha os reis cara a cara (não a oposição a distância); o rei cortado olha só colunas (não fileiras); Lucena e Philidor exatos dependem de lances, e a busca é que os acha. Os pesos (10, 15, 8, 10 e 1/8) são nossos.
- **Hipótese:** pequeno ganho, +0 a +20: as situações são raras, mas os termos não agem fora delas. Duelo contra a v36.
- **Medição (2026-12-08):** duelo rápido v37 × v36: 131 vitórias, 79 empates, 145 derrotas, 48,0% dos pontos, **−14 ± 32** (pode ser sorte). Conferência: v37 33,2 centipeões perdidos por lance, 5,2 erros e 0,6 erro grave por partida; v36 32,7, 4,8 e 0,6. O pacote não mostrou ganho: as situações dele são raras nas partidas, e a diferença fica dentro da régua, pendendo um pouco para pior. A melhor versão continua a v36 (igual à v34). Com isso, o livro de finais está todo usado; o próximo ganho deve vir de outro lado (profundidade nos finais, rede mais barata).
- **Situação:** implementada e medida em 2026-12-08; proposta e aprovada em 2026-12-08 (pacote pedido pelo usuário; aprovação delegada: "não precisa da minha aprovação pode ir implementando e ajustando e testando").

### v38 · A rede treinada de novo, com freio de 75

- **Fonte:** o autojogo da nuvem desde a v25: 4.952.844 posições em `dados/autojogo/` (a v25 da nuvem e todas as rodadas da v27 à v37), com o resultado de cada partida; rede em `motor/src/conhecimento/redes/v38.rede` (a de `dados/rede/1796829139.rede`). Nenhum livro novo e nenhuma nota de motor de fora.
- **Citação:** do usuário, em 2026-12-09: "analisa os dados dos auto jogos e continua"; antes, em 2026-12-08: "vamos coletar os dados e vamos melhorar o que tiver que melhorar".
- **Ensinamento:** a rede, treinada de novo com as partidas das versões mais fortes, corrige a nota da v36 até **75 centipeões** para cada lado, em vez de 30.
- **Por quê:** a rede da v27 foi treinada com 3,7 milhões de posições das versões v16 a v26; desde então a nuvem jogou mais 3,3 milhões de posições das versões v27 a v37. A ficha da v28 já dizia que "uma rede que erre menos" pode ter o freio afrouxado. Os duelos da nuvem também mostraram que os oito ensinamentos de final somados ficaram perto de zero e que só 22% dos erros graves são no final de verdade: o ganho tinha de vir de outro lado.
- **O treino** (2026-12-09, `peao treinar` no notebook, numa pasta com só esses arquivos): 4.952.844 posições, 9.905.688 com os espelhos (7.923.774 no treino, 1.981.914 na validação), K = 0,80; erro no treino 0,1086 → 0,1021, **na validação 0,1088 → 0,1058** (14 rodadas, 5 min 42 s, 2,5 GB). A v16, a v24 e a v26 ficaram de fora: com elas, o treino passaria dos 4 GB.
- **O freio**, escolhido por duelos contra a v36 numa cópia do projeto (a nota da v36 com a rede nova e só o freio mudando): 30 deu +3 ± 34; 50 deu +48 ± 33 e +22 ± 34; **75 deu +40 ± 34 e +39 ± 35** (671 partidas, cerca de +40 ± 24); 100 deu +9 ± 34.
- **Requisitos:**
  - R1: os termos dos finais da v30 à v36 (torre atrás do peão, mate básico, rei e peão, regra do quadrado, rei contra o peão, guardar os peões, trocar peças) somados à nota da v28 dão exatamente a nota da v36
    - Como verificar: `motor/src/conhecimento/rede_de_novo.rs` → `os_finais_somados_a_v28_dao_a_v36`
  - R2: a rede da v38 é a do arquivo `motor/src/conhecimento/redes/v38.rede`; a da v27 não muda
    - Como verificar: `rede_de_novo.rs` → `a_rede_da_v38_e_a_do_arquivo`
  - R3: a nota da v38 é a da v25 mais a correção da rede da v38, cortada em ±75, mais os termos dos finais do R1
    - Como verificar: `rede_de_novo.rs` → `a_nota_da_v38_e_a_rede_nova_com_freio_de_75_mais_os_finais`
  - R4: a v38 joga com tudo da v36 e a nota do R3; as versões anteriores jogam como antes
    - Como verificar: `motor/src/versoes.rs` → `a_v38_e_a_v36_com_a_rede_nova`
- **Limites:** a rede continua calculada inteira em cada posição. O freio foi escolhido por quatro pares de duelos (margem de ±24 cada soma). A v37 (o pacote de finais) fica de fora: a nuvem a mediu mais fraca que a v36 (−10 ± 8 em 5.214 partidas). Com todos os dados de `dados/autojogo/` (7 milhões de posições), o `peao treinar` passaria dos 4 GB: o próximo treino precisa escolher os arquivos ou ler em partes.
- **Hipótese:** a v38 fica uns 30 a 40 pontos acima da v36. Duelo rápido contra a v36: "A é mais forte".
- **Medição:**
  - **Duelo rápido v38 × v36** (2026-12-09, REGUA R16 e R20, commit `1622f30`): 334 partidas, 169 vitórias, 58 empates, 107 derrotas, 59,3% dos pontos, **+65 ± 34: a v38 é mais forte**. **Conferência** (REGUA R18): v38, **29,8 centipeões perdidos por lance**, 5,0 erros e 0,4 erro grave por partida; v36, 31,4, 5,2 e 0,5.
  - **Somando os três duelos com o freio de 75** (os dois do experimento e o oficial, cerca de 1.000 partidas): cerca de **+48 ± 20**.
  - **Hipótese:** confirmada. É o maior ganho desde a v27, e a primeira vez que o Peão perde menos de 30 centipeões por lance. Os dados da nuvem fizeram a rede errar menos, e o freio pôde afrouxar de 30 para 75. A v38 é a versão em jogo.
- **Situação:** implementada e medida em 2026-12-09; proposta e aprovada em 2026-12-09 (aprovação delegada pelo usuário: "não precisa da minha aprovação pode ir implementando e ajustando e testando").

### v39 · A rede da v38 treinada de novo, com as posições mais novas

- **Fonte:** o autojogo da nuvem, agora com 4 jobs paralelos (decisão 0027): as **5 milhões de posições mais novas** de `dados/autojogo/`, a maior parte da v38. Nenhum livro novo e nenhuma nota de motor de fora.
- **Citação:** do usuário, em 2026-12-10: "Podemos fazer o seguinte na versão 39, vamos implementar tudo isso que propôs, porém o livro somente na 40".
- **Ensinamento:** a cada leva grande de partidas da versão mais forte, a rede é treinada de novo e o freio é escolhido de novo.
- **Por quê:** a v38 ganhou da v36 (+65 ± 34 no notebook, +27 ± 9 na nuvem contra a v37) só com mais dados e um freio mais largo. Com todos os dados juntos (7 milhões de posições e crescendo), o `peao treinar` passaria dos 4 GB (decisão 0019).
- **Requisitos:**
  - R1: o `peao treinar` lê os arquivos de `dados/autojogo/` do mais novo para o mais antigo (pela versão no nome, depois pelo nome) e para quando já tem **5 milhões de posições**; o treino usa só as 5 milhões mais novas
    - De onde vem: o treino da v38 usou 4,95 milhões de posições e 2,5 GB; 5 milhões cabem nos 4 GB
    - Como verificar: `motor/src/aprendizado/comandos.rs` → `os_arquivos_vao_do_mais_antigo_ao_mais_novo`, `le_so_os_arquivos_mais_novos_que_bastam`, `um_erro_de_leitura_aparece`, `treina_so_com_as_posicoes_mais_novas`
  - R2: a rede da v39 é a do arquivo `motor/src/conhecimento/redes/v39.rede`, treinada com o R1; as anteriores não mudam
    - Como verificar: `motor/src/conhecimento/rede_da_v39.rs` → `a_rede_da_v39_e_a_do_arquivo`
  - R3: a nota da v39 é a da v25 mais a correção da rede da v39, cortada no freio escolhido pelos duelos, mais os termos dos finais (v38 R1)
    - Como verificar: `rede_da_v39.rs` → `a_nota_da_v39_e_a_rede_nova_com_freio_mais_os_finais`
  - R4: a v39 joga com tudo da v38 e a nota do R3; as versões anteriores jogam como antes
    - Como verificar: `motor/src/versoes.rs` → `a_v39_e_a_v38_com_a_rede_nova`
- **Limites:** o freio é escolhido por duelos (margem de ±24 a cada par). O peão passado mais valioso, pedido pelo ajuste dos pesos em todas as rodadas, só entra se ganhar num experimento à parte.
- **Hipótese:** a v39 fica uns 20 a 40 pontos acima da v38.
- **Medição** (2026-12-10, duelos rápidos contra a v38 numa cópia do projeto, REGUA R16 e R20):
  - **Rede com as 5 milhões de posições mais novas** (todas da v38; validação 0,1071 → 0,1045): freio 75, **−30 ± 34**; 100, **−32 ± 34**; 150, **−42 ± 34** ("A é mais fraca"). Treinada só com partidas de uma versão contra ela mesma, a rede pega os vícios dela.
  - **Rede com dados misturados** (5,38 milhões: um arquivo da v38 e as rodadas da v27 à v37; validação 0,1071 → 0,1045): freio 75, **+1 ± 34**.
  - **Peão passado mais valioso**, com o mesmo custo de conta: 6ª 128 e 7ª 190, **+6 ± 32**; 6ª 105 e 7ª 155, **+21 ± 33, −2 ± 33 e +6 ± 33** (1.069 partidas, cerca de **+8 ± 19**). Um primeiro teste que calculava as características duas vezes deu −49 e −47: mediu o custo, não a ideia.
  - **Nota mais rápida:** pular os termos dos finais fora do final e juntar as entradas da rede antes da conta dá notas idênticas em 20.000 posições de autojogo, mas só 4% mais rápido (1.650 → 1.577 ns por nota). Medida por dentro, a nota é **36% do tempo da busca** (4,2 s de 11,8 s de CPU): nem uma nota instantânea faria a busca 1,6 vez mais rápida, e a rede incremental daria uns 12%.
  - **Conclusão:** nada superou a v38. Mais dados de autojogo da mesma família de versões e ajustes de peso chegaram ao limite; a v38 continua a versão em jogo.
- **Situação:** proposta e aprovada em 2026-12-10 (pedido do usuário); **não entrou** (2026-12-10). O R1 ficou como ferramenta do treino (`motor/src/aprendizado/`, commit `6eec6e3`); R2 a R4 não foram implementados. O livro de combinações segue como v40, como o usuário pediu.

### v40 · O livro de combinações (pacote)

- **Fonte:** *Xadrez Vitorioso: Combinações*, Yasser Seirawan: cap. 2 (padrões de xeque-mate), p. 28–31 e 64; cap. 3 (o sacrifício clássico do Bispo), p. 70–71; cap. 4 (o caso da Torre desajeitada), p. 99–100; Resumo, p. 213.
- **Citação:** "Esse lance tira vantagem da primeira fila fraca das pretas." (p. 30); "a casa-h7 das pretas é uma fraqueza potencial, já que está sendo defendida apenas pelo Rei. O peão-e5 branco desempenha funções importantes: ele impede o acesso do Cavalo preto a f6, que guardaria h7. O Cavalo branco dispõe de acesso livre e desimpedido a g5." (p. 70); "Uma consequência essencial do sacrifício do Bispo é que a Dama imediatamente se une à caça ao Rei preto." (p. 71); "Fique familiarizado com ataques como aqueles dirigidos contra a casa-f7 (ou f2)." (p. 213); "assim que ocupam um posto avançado perto do Rei adversário, eles conseguem exercer sua influência ao máximo" (p. 64); "Observe como postos avançados, como o Cavalo em d5 ou f5, podem alavancar um ataque na ala do Rei." (p. 213); "A Torre levanta-se até a sexta fila, onde desempenha um papel ativo ao projetar-se de um lado para o outro." (p. 99); "elas precisam de colunas abertas e têm um ótimo desempenho em filas abertas!" (p. 100).
- **Ensinamento:** pacote com o que o livro ensina e cabe na nota: a primeira fileira fraca, o presente de grego (o sacrifício clássico do bispo em h7), o ataque a f7/f2, o cavalo no ponto de apoio perto do rei dele e a torre na fileira aberta. O resto do livro (calcular xeques, capturas e ameaças, reconhecer padrões de mate) é trabalho da busca.
- **Por quê:** o usuário pediu o livro inteiro numa versão ("vamos colocar o livro todo na 40, pois colocar capítulo por capítulo demora muito"). Só 22% dos erros graves da v36 eram no final de verdade; o livro de combinações fala do meio-jogo e do ataque ao rei, onde estão os outros. A v39 não superou a v38, então a v40 parte da v38.
- **Requisitos:**
  - R1 (primeira fileira fraca, p. 28–30): meu rei na minha primeira fileira, todas as casas da minha segunda fileira na coluna dele e nas vizinhas ocupadas por peças ou peões meus (sem luft), nenhuma torre ou dama minha na primeira fileira e o adversário com torre ou dama: −20 para mim. O mesmo vale para ele, a meu favor
    - Exemplo: brancas com Rg1 e peões f2, g2 e h2, sem torre nem dama na fileira 1, e as pretas com uma torre: −20 para as brancas. Com o peão em h3 (luft), ou uma torre branca em e1, ou as pretas sem torre e sem dama: 0
    - Como verificar: `motor/src/conhecimento/combinacoes.rs` → `o_rei_sem_luft_na_primeira_fileira_perde_20`, `com_luft_a_primeira_fileira_nao_e_fraca`, `a_torre_na_primeira_fileira_guarda`, `sem_torre_nem_dama_dele_nao_ha_perigo`
  - R2 (presente de grego, p. 70–71): o rei dele em g8 (g1, se ele é das brancas) com o peão dele em h7 (h2), sem cavalo dele em f6 (f3), meu peão em e5 (e4), meu bispo na diagonal b1–h7 (b8–h2) sem nada entre ele e h7 (h2), meu cavalo a um salto de g5 (g4) e a minha dama no tabuleiro: +30 para mim. O mesmo vale para ele
    - Exemplo: depois de 1.e4 e6 2.d4 d5 3.Cc3 Cf6 4.Bd3 Bb4 5.e5 Cfd7 6.Cf3 0-0 (Diagrama 62), `rnbq1rk1/pppn1ppp/4p3/3pP3/1b1P4/2NB1N2/PPP2PPP/R1BQK2R w KQ - 4 7`: +30 para as brancas. Com um cavalo preto em f6, ou sem o peão em e5, ou com uma peça em f5: 0
    - Como verificar: `combinacoes.rs` → `o_presente_de_grego_preparado_vale_30`, `o_cavalo_em_f6_guarda_h7`, `sem_o_peao_em_e5_nao_ha_presente`, `a_diagonal_fechada_nao_ve_h7`, `o_presente_de_grego_das_pretas`
  - R3 (ataque a f7, p. 31 e 213): com o rei dele em e8 (e1) e o peão dele em f7 (f2), +6 para cada peça minha que ataca f7 (f2). O mesmo vale para ele
    - Exemplo: depois de 1.e4 e5 2.Cf3 Cc6 3.Bc4: +6 para as brancas (o bispo); com o cavalo em g5, +12. Com o rei preto rocado: 0
    - Como verificar: `combinacoes.rs` → `cada_peca_que_ataca_f7_vale_6`, `com_o_rei_rocado_f7_nao_conta`
  - R4 (cavalo perto do rei, p. 64 e 213): +15 para cada cavalo meu no ponto de apoio (na metade dele, onde nenhum peão dele pode atacá-lo) a no máximo 3 casas do rei dele. O mesmo vale para ele
    - Exemplo: cavalo branco em f5, sem peão preto que possa atacá-lo, e rei preto em g8: +15. Com o rei preto em b8, ou um peão preto em g7 que pode ir a g6: 0
    - Como verificar: `combinacoes.rs` → `o_cavalo_no_apoio_perto_do_rei_vale_15`, `o_cavalo_longe_do_rei_nao_conta`, `o_cavalo_que_um_peao_expulsa_nao_conta`
  - R5 (torre na fileira aberta, p. 99–100): +10 para cada torre minha da minha 3ª à minha 6ª fileira numa fileira sem nenhum peão. O mesmo vale para ele
    - Exemplo: torre branca em d3 com a 3ª fileira sem peões: +10; com um peão em h3, ou com a torre em d1: 0
    - Como verificar: `combinacoes.rs` → `a_torre_levantada_na_fileira_aberta_vale_10`, `um_peao_fecha_a_fileira`, `na_primeira_fileira_a_torre_nao_conta`
  - R6: a nota da v40 é a da v38 mais R1 a R5. A v40 joga com tudo da v38 e essa nota. As versões anteriores não mudam
    - Como verificar: `combinacoes.rs` → `a_nota_da_v40_e_a_da_v38_mais_o_pacote`; `motor/src/versoes.rs` → `a_v40_e_a_v38_com_as_combinacoes`
- **Limites:** são cinco sinais na nota, não as combinações: quem acha o Bxh7+, o mate do fundão ou o sacrifício em f7 é a busca. O presente de grego olha só o roque pequeno; o ataque a f7 só o rei no centro; a fileira aberta só as fileiras sem peões. Os pesos (20, 30, 6, 15 e 10) são nossos. O livro inteiro entra num pacote só, a pedido do usuário (decisão 0015).
- **Hipótese:** de 0 a +20 contra a v38: a rede, treinada com o autojogo, já pode ter aprendido parte disso; os termos são pequenos e agem no meio-jogo, onde ficam 78% dos erros graves.
- **Medição (2026-12-10):** duelo rápido v40 × v38 (REGUA R16 e R20): 118 vitórias, 62 empates, 151 derrotas, 45,0% dos pontos, **−35 ± 34: a v40 é mais fraca**. Um primeiro duelo, com a nota montando as vistas do tabuleiro dez vezes e com a medição de cobertura rodando ao lado, deu −37 ± 34; somando os dois, cerca de **−36 ± 24**. Conferência (REGUA R18): v40, 36,3 centipeões perdidos por lance, 5,9 erros e 0,8 erro grave por partida; v38, 35,3, 5,8 e 0,7.
  - **Diagnóstico** em 20.000 posições de autojogo da v38: a primeira fileira fraca aparece em 0,5% delas e o lado que ela favorece tende a **perder** (−0,18 no acerto médio: aparece quando as torres saíram para atacar); o ataque a f7 aparece em 2,5% e também aponta para o lado errado (−0,13); o presente de grego **nunca** aparece; o cavalo perto do rei (11,5%) e a torre na fileira aberta (13,5%) apontam para quem ganhou (+0,17 e +0,16).
  - **Experimento** numa cópia do projeto, só com o cavalo perto do rei e a torre na fileira aberta: **+16 ± 33** contra a v38. Os termos raros pesam mais do que a frequência deles sugere: a busca olha milhões de posições hipotéticas, e o −20 da primeira fileira pune toda saída de torre da primeira fileira de um rei sem luft.
  - **Hipótese:** não confirmada. A melhor continua a v38; a próxima versão fica só com R4 e R5.
- **Situação:** implementada e medida em 2026-12-10; proposta e aprovada em 2026-12-10 (pedido do usuário; aprovação delegada: "não precisa da minha aprovação pode ir implementando e ajustando e testando").

### v41 · As combinações que os dados confirmaram

- **Fonte:** *Xadrez Vitorioso: Combinações*, Yasser Seirawan: cap. 2, p. 64; cap. 4, p. 99–100; Resumo, p. 213 (os mesmos trechos da v40 R4 e R5).
- **Citação:** "assim que ocupam um posto avançado perto do Rei adversário, eles conseguem exercer sua influência ao máximo" (p. 64); "Observe como postos avançados, como o Cavalo em d5 ou f5, podem alavancar um ataque na ala do Rei." (p. 213); "elas precisam de colunas abertas e têm um ótimo desempenho em filas abertas!" (p. 100).
- **Ensinamento:** do pacote da v40, ficam só o cavalo no ponto de apoio perto do rei dele e a torre na fileira aberta.
- **Por quê:** a v40 ficou mais fraca que a v38 (−35 ± 34). Nas posições de autojogo, a primeira fileira fraca e o ataque a f7 apontam para o lado que perde, e o presente de grego nunca aparece; o cavalo e a torre apontam para quem ganha. Num experimento, só os dois deram +16 ± 33 contra a v38. É o caminho da v33 para a v34: tirar o que os dados desmentem.
- **Requisitos:**
  - R1: a nota da v41 é a da v38 mais o cavalo perto do rei (v40 R4) e a torre na fileira aberta (v40 R5), com os mesmos valores (15 e 10); a primeira fileira fraca, o presente de grego e o ataque a f7 ficam de fora
    - Exemplo: no Diagrama 62 (`rnbq1rk1/pppn1ppp/4p3/3pP3/1b1P4/2NB1N2/PPP2PPP/R1BQK2R w KQ - 4 7`), a v41 dá a nota da v38, sem os +30 do presente de grego
    - Como verificar: `motor/src/conhecimento/combinacoes.rs` → `a_nota_da_v41_e_a_da_v38_mais_o_cavalo_e_a_torre`, `a_v41_nao_ve_o_presente_de_grego`
  - R2: a v41 joga com tudo da v38 e a nota do R1; as versões anteriores, a v40 inclusive, não mudam
    - Como verificar: `motor/src/versoes.rs` → `a_v41_e_a_v38_com_o_cavalo_e_a_torre`
- **Limites:** o resto do livro de combinações (calcular xeques, capturas e ameaças; os padrões de mate) continua com a busca. Os pesos (15 e 10) são nossos.
- **Hipótese:** de 0 a +20 contra a v38 (o experimento deu +16 ± 33).
- **Medição (2026-12-10):** duelo rápido v41 × v38 (REGUA R16 e R20): 138 vitórias, 63 empates, 129 derrotas, 51,4% dos pontos, **+9 ± 34** (pode ser sorte). Somando o experimento idêntico da v40 (+16 ± 33), 678 partidas: 290 vitórias, 123 empates e 265 derrotas, cerca de **+13 ± 24**. Conferência (REGUA R18): v41, 35,9 centipeões perdidos por lance, 6,1 erros e 0,7 erro grave por partida; v38, 36,0, 6,2 e 0,6.
  - **Hipótese:** confirmada no rumo (de 0 a +20), dentro da margem: a v41 joga pelo menos como a v38. É o primeiro livro desde a v30 que não pende para pior.
- **Situação:** implementada e medida em 2026-12-10; proposta e aprovada em 2026-12-10 (aprovação delegada: "não precisa da minha aprovação pode ir implementando e ajustando e testando").

### v42 · A rodada incompleta aproveitada

- **Fonte:** nenhuma: é técnica da busca (decisão 0016). Diagnóstico do autojogo e dos duelos de 2026-12-20.
- **Citação:** do usuário, em 2026-12-20: "olhas os resultados e vamos seguir".
- **Ensinamento:** quando o tempo acaba no meio de uma rodada, os lances que ela já terminou valem: o melhor da rodada anterior é sempre o primeiro olhado, então, se ele terminou, a rodada nova já sabe mais que a anterior.
- **Por quê:** em 100 ms por lance o Peão visita umas 35 mil posições, e cada rodada custa cerca de 3 vezes a anterior: a 6ª termina perto de 28 mil, e a 7ª começa e é jogada fora inteira quando o tempo acaba. Uns 20% de todo lance eram trabalho perdido. A soma da nuvem mostrou que a v41 joga como a v40 (+7 ± 8 em 5.911 partidas) e os livros renderam pouco; a busca tem mais a ganhar. Num experimento fora do projeto, reduzir mais os lances tardios (−15 ± 32), com o histórico rebaixando os que falharam e a tabela guardada entre lances (+2 ± 34), e a raiz com janela fechada (−24 ± 33) não ganharam; só a rodada incompleta ganhou: **+21 ± 33 e +42 ± 33, cerca de +32 ± 24** em 707 partidas contra a v41.
- **Requisitos:**
  - R1: quando o tempo (ou o orçamento) acaba no meio de uma rodada, os lances da raiz que a rodada terminou de olhar valem: se terminou pelo menos um, a busca conclui com os melhores deles, o valor deles e o número dessa rodada; um lance interrompido no meio não conta
    - Como verificar: `motor/src/conhecimento/pensar.rs` → `a_rodada_incompleta_vale_com_algum_lance_terminado`, `o_lance_interrompido_nao_conta`
  - R2: se nenhum lance da rodada terminou, vale a última rodada completa, como antes
    - Como verificar: `pensar.rs` → `sem_nenhum_lance_terminado_vale_a_rodada_anterior`
  - R3: a v42 joga com tudo da v41 e o R1; as versões anteriores jogam como antes (só a rodada completa vale)
    - Como verificar: `motor/src/versoes.rs` → `a_v42_e_a_v41_aproveitando_a_rodada_incompleta`
- **Limites:** só muda o que acontece quando o tempo acaba; a busca dentro da rodada é a mesma. Os ajudantes da busca com vários núcleos continuam como antes.
- **Hipótese:** de +20 a +40 contra a v41 (o experimento deu cerca de +32 ± 24).
- **Medição (2026-12-20):** duelo rápido v42 × v41 (REGUA R16 e R20): 178 vitórias, 70 empates, 96 derrotas, 61,9% dos pontos, **+84 ± 34: a v42 é mais forte**. Somando os dois duelos do experimento (+32 ± 24), cerca de **+50 ± 20** em 1.051 partidas. Conferência (REGUA R18): v42, **34,0** centipeões perdidos por lance, 5,4 erros e 0,6 erro grave por partida; v41, 36,4, 5,8 e 0,6.
  - **Hipótese:** confirmada (de +20 a +40), talvez acima: é o maior ganho desde a v19. O tempo que a busca jogava fora valia mais que todo o livro de combinações.
- **Situação:** implementada e medida em 2026-12-20; proposta e aprovada em 2026-12-20 (aprovação delegada: "não precisa da minha aprovação pode ir implementando e ajustando e testando").

### v43 · Quatro ajustes da busca (pacote)

- **Fonte:** nenhuma: técnica da busca (decisão 0016), em pacote como a v11. Experimentos de 2026-12-20.
- **Citação:** do usuário, em 2026-12-20: "sim, troca pra v42 e continua evoluindo" e "beleza, continua evoluindo".
- **Ensinamento:** quatro ajustes pequenos que, juntos, fazem a busca da v42 render mais no mesmo tempo: guardar a tabela de posições entre os lances, não repetir uma conta igual, passar a vez com um corte maior quando falta muito e não procurar afogamento nas capturas até o fim.
- **Por quê:** com a rodada incompleta aproveitada (v42), o tempo poupado vira profundidade. Sozinhos, cada um deu de +5 a +23 contra a v42 (dentro da margem); juntos, em cinco duelos numa cópia do projeto: +18, +13, +5, +46 e +33, **+23 ± 15 em 1.668 partidas**.
- **Requisitos:**
  - R1: a tabela de posições passa de um lance para o seguinte na mesma partida: a busca do lance seguinte começa com o que a anterior calculou
    - Como verificar: `motor/src/conhecimento/pensar.rs` → `a_tabela_passa_de_um_lance_para_o_seguinte`
  - R2: quando um lance que não é o primeiro passa do melhor com a janela fechada, ele só é olhado de novo se mudar alguma coisa: se tinha olhado menos meios-lances, olha de novo inteiro com a janela fechada; se a janela inteira já é fechada, ou se o lance continua sem passar do melhor, o valor fica. Sem as podas, o valor e os melhores lances são os mesmos, com menos posições visitadas
    - Como verificar: `pensar.rs` → `nao_repetir_a_conta_da_o_mesmo_valor_com_menos_posicoes`
  - R3: ao passar a vez, a busca olha, além dos 3 meios-lances a menos de sempre, mais um a menos para cada 4 que faltavam
    - Como verificar: `pensar.rs` → `o_passe_maior_corta_mais_quando_falta_muito`
  - R4: nas capturas até o fim, fora do xeque, a busca não confere se ainda há lance legal: a posição sem lance e sem xeque vale a nota parada, em vez de zero
    - Como verificar: `pensar.rs` → `nas_capturas_o_afogamento_nao_e_conferido`
  - R5: a v43 joga com tudo da v42 e os ajustes R1 a R4; as versões anteriores jogam como antes
    - Como verificar: `motor/src/versoes.rs` → `a_v43_e_a_v42_com_os_quatro_ajustes`
- **Limites:** o afogamento continua conferido na busca principal; só nas capturas até o fim ele passa (é raro e custava 5% do tempo). No duelo, a tabela recomeça em cada partida; no programa de jogo (UCI), ela segue de uma partida para a outra, o que não muda nenhum resultado, porque cada posição tem a sua chave.
- **Hipótese:** de +10 a +35 contra a v42 (o experimento deu +23 ± 15).
- **Medição (2026-12-20):** duelo rápido v43 × v42 (REGUA R16 e R20): 141 vitórias, 73 empates, 119 derrotas, 53,3% dos pontos, **+23 ± 33** (pode ser sorte). Somando os cinco duelos do experimento, 2.001 partidas: 838 vitórias, 455 empates e 708 derrotas, cerca de **+23 ± 14: a v43 é mais forte**. Conferência (REGUA R18): v43, **34,1** centipeões perdidos por lance, 5,5 erros e 0,6 erro grave por partida; v42, 35,0, 5,5 e 0,7.
  - **Hipótese:** confirmada (de +10 a +35).
- **Situação:** implementada e medida em 2026-12-20; proposta e aprovada em 2026-12-20 (aprovação delegada: "não precisa da minha aprovação pode ir implementando e ajustando e testando").

### v44 · A ordem escolhida aos poucos

- **Fonte:** nenhuma: técnica da busca (decisão 0016), só velocidade, como a v22 e a v23.
- **Citação:** do usuário, em 2026-12-20: "beleza, continua evoluindo" e "continua evoluindo".
- **Ensinamento:** em vez de ordenar todos os lances de uma posição antes de olhar, a busca escolhe a cada passo o próximo da fila entre os que sobraram. Ela quase sempre corta nos primeiros lances, e o resto nunca precisa ser ordenado.
- **Por quê:** o perfil por amostragem da v43 (gdb, 1.218 amostras) mostrou que ordenar os lances custava 18,6% do tempo da busca, a maior parte na própria ordenação (montar a lista das chaves, copiar e comparar), e não no cálculo das chaves. Numa cópia do projeto, a busca até 9 meios-lances em 5 posições foi de 4,72 s para 4,53 s (4% mais rápida), com os mesmos valores. Uma tabela de posições 4 vezes maior, testada junto, empatou (+1 ± 33) e ficou de fora.
- **Requisitos:**
  - R1: com a ordem aos poucos, os lances saem na mesma ordem da ordenação completa: a cada passo, o de menor chave entre os que sobraram e, nos empates, o que vinha antes
    - Como verificar: `motor/src/conhecimento/pensar.rs` → `a_ordem_aos_poucos_e_a_mesma_da_ordenacao`
  - R2: a ordem aos poucos não muda a busca: com o mesmo orçamento, os mesmos lances, o mesmo valor, as mesmas rodadas e as mesmas posições visitadas
    - Como verificar: `pensar.rs` → `a_ordem_aos_poucos_nao_muda_a_busca`
  - R3: a v44 joga com tudo da v43 e o R1; as versões anteriores ordenam tudo, como antes
    - Como verificar: `motor/src/versoes.rs` → `a_v44_e_a_v43_com_a_ordem_aos_poucos`
- **Limites:** as capturas até o fim continuam ordenadas de uma vez (as listas são curtas). Como joga igual à v43, mais rápido, o ganho esperado é pequeno.
- **Hipótese:** contra a v43, de 0 a +10 (pode ser sorte, a régua não vê tão pouco), com a busca uns 4% mais rápida.
- **Medição (2026-12-20):** tempo da busca (cópia do projeto, 5 posições até 9 meios-lances, um núcleo): 4,72 s → 4,53 s, os mesmos valores. Duelo rápido v44 × v43 (REGUA R16 e R20): 121 vitórias, 82 empates, 119 derrotas, 50,3% dos pontos, **+2 ± 33** (pode ser sorte). Conferência (REGUA R18): v44, 33,2 centipeões perdidos por lance, 5,3 erros e 0,7 erro grave por partida; v43, 33,4, 5,5 e 0,7.
  - **Hipótese:** confirmada: joga como a v43, mais rápida; a régua não vê 4%.
- **Situação:** implementada e medida em 2026-12-20; proposta e aprovada em 2026-12-20 (aprovação delegada: "não precisa da minha aprovação pode ir implementando e ajustando e testando").

## Livros

### 1. *Xadrez Vitorioso: Estratégias*, Yasser Seirawan e Jeremy Silman (Artmed, 2006)

Arquivo: `dados/livros/Xadrez Vitorioso - Estratégias - Yasser Seirawan.pdf` (página do PDF = página do livro + 1).

| Capítulo | Páginas | Lido | Ensinamentos tirados |
|---|---|---|---|
| Introdução | 9–10 | sim | os quatro elementos: força (material), tempo, espaço e estrutura de peões |
| 1. A importância da estratégia | 11–14 | sim | contar os pontos (v1); pensar na resposta do adversário, mandamento nº 5 (v2); nenhum material vale o mate, p. 14 (v3); as cinco vantagens estáticas (p. 14): material, mobilidade, estrutura de peões, espaço, rei seguro |
| 2. Como aproveitar uma vantagem material | 15–30 | sim (p. 15–29) | valores das peças (v1); a definição de desenvolvimento e "seja paciente e desenvolva suas forças" (p. 16, v4); "troque, troque!" (p. 26, v6 proposta); depois de ganhar material, consolidar, desenvolver e proteger o rei (p. 19); escolher um alvo e um plano (p. 20); quem está por cima deve recusar sacrifícios e cuidar do desenvolvimento (p. 25); ganhar material só vale se a mobilização acompanhar (p. 29) |
| 3. Como barrar o contrajogo inimigo | 31–40 | regras destacadas (OCR) | "Não tente tornar o jogo excitante!" (p. 36); destruir o contrajogo com vantagem permanente (p. 39) |
| 4. Para onde levar as peças? | 41–78 | regras destacadas (OCR) | cavalos à frente (p. 42–43), bispo em diagonal livre e bispo ruim (p. 52–53), torres em colunas abertas e na sétima (p. 59 e 65), rei ativo no final (p. 69), a dama por último (p. 72): v7 |
| 5. Peças menores superiores | 79–94 | regras destacadas (OCR, p. 79–94) | um Cavalo sem postos avançados é inferior a um Bispo ativo (p. 80, v10) |
| 6. Como usar os peões | 95–118 | regras destacadas (OCR) | ilhas de peões (p. 114, v7); base da cadeia (p. 113) e casas críticas (p. 108), fora da v7 |
| 7. A criação de alvos | 119–138 | regras destacadas (OCR) | peão isolado, duplo ou atrasado é fraco (p. 119, v7: isolado e duplo) |
| 8. O domínio territorial | 139–154 | regras destacadas (OCR) | centro bloqueado é jogo nas alas; com mais espaço, não troque (p. 140–141); fora da v7 |
| 9. O ataque ao Rei | 155–170 | regras destacadas (OCR) | "não ataque com apenas uma ou duas peças" (p. 158); contra-ataque no centro (p. 155); fora da v7 |
| 10. Erros de estratégia | 171–182 | não | |
| 11. Os grandes mestres da estratégia | 183–204 | não | |
| 12. Solução dos testes | 205–212 | não | |

### 2. *Xadrez Vitorioso: Táticas*, Yasser Seirawan e Jeremy Silman

Arquivo: `dados/livros/Xadrez Vitorioso - Táticas.pdf` (tem texto; dá para buscar palavras).

| Capítulo | Lido | Ensinamentos tirados |
|---|---|---|
| 1. Definições | sim | tática = "manobras que aproveitam oportunidades imediatas"; sinais de que há combinação: rei fraco, rei sem lances, peças sem defesa, peças mal protegidas |
| 2. O ataque duplo | até a p. 34 (ataques e xeques descobertos, xeques duplos, garfos de cada peça, garfos como combinação) | o ataque duplo: "o ataque simultâneo a duas peças ou peões, situação em que apenas um pode ser defendido" (p. 19), v5; "não deixe suas peças desprotegidas" (p. 24); "nunca dê o xeque apenas porque ele está disponível" (p. 33) |
| 3. A cravada | p. 39 | cravada absoluta e relativa (p. 39, v10: a absoluta) |
| 4. O espeto | não | |
| 5. O Rei: táticas e combinações | p. 59 a 61 e 65 a 66 (como destruir a proteção do rei; a primeira fileira fraca e o luft) | o rei sem proteção é caçado; sem peões em volta, é presa das torres; cuidado com as torres inimigas em colunas abertas (v13); dar luft contra o mate na primeira fileira (ainda sem versão) |
| 6. A deflexão | não | |
| 7. A bateria numa diagonal ou coluna aberta | p. 75 a 80 | colunas e diagonais abertas tornam torres e bispos ativos; baterias na coluna e na diagonal; torre na sétima e duas torres na sétima (v15, proposta) |
| 8. O poder dos peões | não | |
| 9. A isca | não | |
| 10. O sacrifício de desobstrução | não | |
| 11. Raios X e moinhos de vento | não | |
| 12. Zwischenzug | não | |
| 13. Outros tipos de empates | não | |
| 14 a 20. Partidas dos grandes atacantes | não | |
| 21 a 25. Testes e soluções | não | |

### 3. *Xadrez Vitorioso: Aberturas*, Yasser Seirawan

Arquivo: `dados/livros/Xadrez Vitorioso - Aberturas - Xadrez Vitorioso - Aberturas - Yasser Seirawan.pdf` (páginas digitalizadas).

Lido por OCR (cap. 1 a 3, os princípios): peões e peças menores primeiro (p. 37), segurança do rei e controle do centro (p. 38), evitar mover a mesma peça duas vezes (p. 66), o roque (p. 78), torres em colunas abertas (p. 79): v7. As linhas de cada abertura (o repertório) ficaram de fora.

### 4. *Xadrez Vitorioso: Finais*, Yasser Seirawan

Arquivo: `dados/livros/Xadrez Vitorioso - Finais.pdf` (308 páginas, tem texto; dá para buscar palavras). Fornecido pelo usuário em 2026-12-08, depois do diagnóstico dos erros graves da v29 nos finais.

| Capítulo | Páginas | Lido | Ensinamentos tirados |
|---|---|---|---|
| Introdução | 11–14 | sim | nos finais, centralização, peças ativas e peões passados viram estratégias reais; a torre supera as peças menores (p. 13) |
| 1. Mates básicos! | 15–40 | p. 31–32 | "leve o Rei e as outras peças para o centro" (p. 32), que o Peão já sabe (v7 R9) |
| 2. Finais de Rei e peão | 41–76 | p. 42–45 | a oposição (p. 42, **v37**); a regra do quadrado (v31) |
| 3. Finais de Dama e peão | 77–94 | p. 77–84 | a dama não vence sozinha: o rei vai buscar o peão (p. 78, **v32**); peões das colunas a, c, f e h empatam contra a dama se o rei dela estiver longe (p. 79–82); o rei defensor na frente do peão passado (p. 83, como na v31 R3) |
| 4. Finais de Torre | 95–178 | p. 95–99, 115 e 141 | troca as torres (p. 141, **v36**); a torre atrás do peão passado (p. 97 e 99, **v30**); o rei acompanha o peão, que não avança além do alcance dele (p. 97); Lucena (construir a ponte) e Philidor (torre na sexta), p. 115; com peão a mais, o defensor troca peões, o atacante evita trocá-los, troca as torres e avança os peões com o apoio do rei (p. 141) |
| 5. Finais de Bispo | 179–202 | p. 179–180 | o bispo funciona bem em posições abertas (p. 179, v35); o bispo errado no peão-torre (p. 180) |
| 6. Finais de Cavalo | 203–234 | p. 206 | o cavalo é menos eficaz nas bordas e detesta bloquear peões das colunas a e h (p. 206) |
| 7. Bispo contra Cavalo | 235–266 | p. 235 | com os peões trocados e a posição aberta, o bispo supera o cavalo (p. 235, **v35**); o cavalo prefere peões num flanco só e posições fechadas |
| 8. Torre contra peças menores | 267–290 | p. 267 e 283 | a torre supera a peça menor; ela pode ser trocada para chegar a um final vitorioso de rei e peão (p. 283, **v36**); o defensor com bispo evita a oposição dos reis e o canto da cor do bispo (p. 267) |
| 9. Dama contra Torre | 291–306 | p. 291 | o lado da dama empurra o rei da torre para a borda (p. 291, **v37**) |

### 5. *Xadrez Vitorioso: Combinações*, Yasser Seirawan

Arquivo: `dados/livros/xadrez vitorioso - combinações.pdf` (220 páginas digitalizadas), lido por OCR em `dados/livros/combinacoes-ocr.txt` (a página impressa é a do PDF menos 1). Fornecido pelo usuário em 2026-12-10, para entrar inteiro num pacote (**v40**).

| Capítulo | Páginas | Lido | Ensinamentos tirados |
|---|---|---|---|
| Introdução | 9–14 | p. 9–10 | a série e o porquê do livro |
| 1. Começo: três categorias de combinação | 15–24 | só pelo Resumo | combinações vêm de vantagens: explore-as (p. 213) |
| 2. Xeque-mate! Reconhecimento de padrões | 25–68 | p. 28–32 e 64 | a primeira fileira fraca e o mate do fundão (p. 28–30, **v40 R1**); o padrão contra f7/f2 (p. 31, **v40 R3**); o cavalo no posto avançado perto do rei (p. 64, **v40 R4**) |
| 3. O sacrifício clássico do Bispo | 69–96 | p. 69–72 | as condições do presente de grego: h7 só com o rei, o peão em e5, o cavalo para g5, a dama para h5 (p. 70–71, **v40 R2**) |
| 4. O caso da Torre desajeitada | 97–124 | p. 97–100 | torres precisam de colunas abertas e jogam em filas abertas; o levantamento de torre (p. 99–100, **v40 R5**) |
| 5. Erros grosseiros e tiros pela culatra | 125–144 | não | |
| 6. Combinações inspiradoras | 145–172 | não | |
| 7–8. Posições de teste e soluções | 173–212 | não | |
| Resumo | 213–214 | sim | conselhos de ataque e defesa: f7/f2, cavalo em d5/f5, centro, trocar peças quando à frente (v36), desconfiar de colunas abertas contra o rei (v13) |

## Ideias de ensinamentos (fila, ainda sem ficha)

Só sugestões, tiradas do que já foi lido. O usuário escolhe o que entra e em que ordem.

- Escolher um alvo e um plano (Estratégias p. 20)
- Promover peões e dar o mate no final
- A cravada e o espeto (Táticas caps. 3 e 4)
- Rei seguro, geralmente pelo roque (Estratégias p. 14)
- Peças sem defesa ficam vulneráveis (Táticas cap. 1)
