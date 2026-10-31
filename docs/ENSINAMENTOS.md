# Caderno de ensinamentos

Até onde a IA já aprendeu, sem precisar ler o código. Cada ensinamento vem de um livro
fornecido pelo usuário e vira **uma versão**, com **requisitos** verificáveis, testes e
medição (decisões 0006 e 0013). O caminho é **passo a passo, devagar e documentado**:
a graça é ver a evolução.

Os PDFs ficam em `dados/livros/` (fora do git, por direitos autorais).
As páginas citadas são as **impressas no livro**.

## Onde estamos

- **Versão em jogo:** v0 (só as regras; sorteia um lance legal). Medida em 2026-10-31: nível 1 com 0 vitórias em 10, média de 18,2 lances por partida.
- **Nível vencido até agora:** nenhum. A primeira vitória no nível 1 é o próximo marco.
- **Próximo ensinamento:** v1 · Valor das peças e contar os pontos. **Implementada** em 2026-10-31; falta medir (`peao medir v1`) e assistir no PyChess.
- **Livro em estudo:** *Xadrez Vitorioso: Estratégias*, lido até a p. 17 (início do cap. 2).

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
- **Medição:** pendente (precisa da régua, Fase 3)
- **Situação:** implementada em 2026-10-31 (aprovada pelo usuário no mesmo dia: "vamos seguir"). Manifesto: `versoes/v1/manifesto.json`. Código: `motor/src/conhecimento/material.rs` (R1 a R4) e `contar_pontos.rs` (R5 e R6). É a versão que joga no PyChess (`peao` usa sempre a mais recente).

## Livros

### 1. *Xadrez Vitorioso: Estratégias*, Yasser Seirawan e Jeremy Silman (Artmed, 2006)

Arquivo: `dados/livros/Xadrez Vitorioso - Estratégias - Yasser Seirawan.pdf` (página do PDF = página do livro + 1).

| Capítulo | Páginas | Lido | Ensinamentos tirados |
|---|---|---|---|
| Introdução | 9–10 | sim | os quatro elementos: força (material), tempo, espaço e estrutura de peões |
| 1. A importância da estratégia | 11–14 | sim | contar os pontos (v1); as cinco vantagens estáticas (p. 14): material, mobilidade, estrutura de peões, espaço, rei seguro |
| 2. Como aproveitar uma vantagem material | 15–30 | até a p. 17 | valores das peças (v1); "seja paciente e desenvolva suas forças" (p. 16), candidato |
| 3. Como barrar o contrajogo inimigo | 31–40 | não | |
| 4. Para onde levar as peças? | 41–78 | não | |
| 5. Peças menores superiores | 79–94 | não | |
| 6. Como usar os peões | 95–118 | não | |
| 7. A criação de alvos | 119–138 | não | |
| 8. O domínio territorial | 139–154 | não | |
| 9. O ataque ao Rei | 155–170 | não | |
| 10. Erros de estratégia | 171–182 | não | |
| 11. Os grandes mestres da estratégia | 183–204 | não | |
| 12. Solução dos testes | 205–212 | não | |

### 2. *Xadrez Vitorioso: Táticas*, Yasser Seirawan e Jeremy Silman

Arquivo: `dados/livros/Xadrez Vitorioso - Táticas.pdf` (tem texto; dá para buscar palavras).

| Capítulo | Lido | Ensinamentos tirados |
|---|---|---|
| 1. Definições | sim | tática = "manobras que aproveitam oportunidades imediatas"; sinais de que há combinação: rei fraco, rei sem lances, peças sem defesa, peças mal protegidas |
| 2. O ataque duplo | não | |
| 3. A cravada | não | |
| 4. O espeto | não | |
| 5. O Rei: táticas e combinações | não | |
| 6. A deflexão | não | |
| 7. A bateria numa diagonal ou coluna aberta | não | |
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

Ainda não aberto. Fica por último na ordem sugerida.

## Ideias de ensinamentos (fila, ainda sem ficha)

Só sugestões, tiradas do que já foi lido. O usuário escolhe o que entra e em que ordem.

- Desenvolver as peças antes de atacar ("seja paciente e desenvolva suas forças", Estratégias p. 16)
- Rei seguro, geralmente pelo roque (Estratégias p. 14)
- Peças sem defesa ficam vulneráveis (Táticas cap. 1)
