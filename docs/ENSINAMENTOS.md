# Caderno de ensinamentos

Até onde a IA já aprendeu, sem precisar ler o código. Cada ensinamento vem de um livro
fornecido pelo usuário e vira **uma versão**, com **requisitos** verificáveis, testes e
medição (decisões 0006 e 0013). O caminho é **passo a passo, devagar e documentado**:
a graça é ver a evolução.

Os PDFs ficam em `dados/livros/` (fora do git, por direitos autorais).
As páginas citadas são as **impressas no livro**.

## Onde estamos

- **Versão em jogo:** v0 (só as regras; sorteia um lance legal)
- **Próximo ensinamento:** v1 · Valor das peças e contar os pontos. **Proposta**, aguardando o usuário aprovar os requisitos.
- **Antes da v1:** a régua automática (Fase 3), para a v0 ganhar o número dela e a v1 sair medida contra ela.
- **Livro em estudo:** *Xadrez Vitorioso: Estratégias*, lido até a p. 17 (início do cap. 2).

## Como um ensinamento entra (sempre nesta ordem)

1. **Leitura:** o trecho do livro é lido, e o que foi lido é marcado em "Livros" abaixo.
2. **Ficha proposta:** fonte (livro, capítulo, página), o ensinamento em uma frase e **requisitos numerados** (R1, R2...), cada um verificável por teste. Situação: *proposta*.
3. **Aprovação:** o usuário aprova (ou muda) os requisitos. Situação: *aprovada*. Nada entra sem isso.
4. **Código com TDD:** cada requisito ganha pelo menos um teste, que a ficha cita. O hook só libera `motor/src/conhecimento/` com a ficha registrada e com requisitos.
5. **Medição:** mesmas condições da versão anterior. O resultado entra na ficha. Situação: *medida*.
6. **Uma versão por vez.** A próxima só começa depois da medição da anterior.

## Versões

### v0 · Só as regras

- **Fonte:** nenhuma (as regras do xadrez)
- **Ensinamento:** nenhum. A IA conhece os lances legais e sorteia um deles.
- **Requisitos:**
  - R1: joga sempre um lance legal. Teste: `jogador::sempre_escolhe_um_lance_legal`, `tests/partida_completa.rs`.
  - R2: sem lance legal, não joga nada (mate ou afogamento). Teste: `jogador::sem_lance_legal_nao_escolhe_nada`.
- **Medição:** ainda não há régua. Em 2026-10-31 perdeu uma partida para o Stockfish (nível 1 do PyChess).
- **Situação:** em jogo.

### v1 · Valor das peças e contar os pontos

- **Fonte:** *Xadrez Vitorioso: Estratégias*, cap. 1 p. 12 ("M número 3: para jogar melhor, é preciso saber contar os pontos") e cap. 2 p. 15 (os valores das peças).
- **Ensinamento:** cada peça vale pontos (peão 1, cavalo 3, bispo 3, torre 5, dama 9). Somando os pontos de cada lado, sabe-se quem está ganhando em material, e é melhor ficar com mais pontos.
- **Requisitos:**
  - R1: os valores são peão 1, cavalo 3, bispo 3, torre 5 e dama 9 (p. 15). O rei não entra na conta, porque nunca sai do tabuleiro.
  - R2: os pontos de um lado são a soma dos valores das peças dele. No exemplo do livro, duas torres e quatro peões somam 14, e torre, bispo, cavalo e cinco peões somam 16 (p. 12).
  - R3: o saldo de material é "meus pontos menos os do adversário". No exemplo da p. 12, quem tem 14 está com saldo de −2.
  - R4: entre os lances legais, a IA escolhe um dos que deixam o saldo maior **logo depois do próprio lance**. Se houver vários, sorteia entre eles.
  - R5: o painel mostra o saldo de material depois de cada lance da IA.
- **Limite conhecido:** ela ainda não olha a resposta do adversário. Captura uma peça defendida sem ver que perde a dela no lance seguinte. Olhar à frente é a Fase 4 ("o pensar"), medida à parte.
- **Medição:** pendente (precisa da régua).
- **Situação:** proposta, aguardando a aprovação do usuário.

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
