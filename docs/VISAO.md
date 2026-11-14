# Visão do projeto Peão

Registro da ideia original do usuário. É a referência para resolver dúvidas de rumo.

## O objetivo

Criar do zero uma IA de xadrez que aprenda **desde o básico até o nível de imbatível**.

## Como ela aprende

- **Não aprende sozinha jogando contra si mesma.** Aprende com os **dados que o usuário fornece**.
- Começa sabendo só **como se joga xadrez** (as regras).
- O conhecimento é **adicionado aos poucos**, até ela conhecer "todas as jogadas que existem no mundo".
- **Não se coloca tudo de uma vez.** A graça é ver até onde ela chega com cada pedaço de informação.
- O usuário vai baixar partidas de xadrez para ela jogar e descobrir o nível que alcança com o que sabe.
- **Mudança em 2026-11-14 (decisão 0018):** o usuário liberou o autojogo, "vamos mudar a regra, mas vamos fazer o que podemos fazer usando o meu notebook, vamos chegar no limite que podemos chegar". Ela pode aprender jogando contra si mesma, no notebook dele; o Stockfish continua sendo só a régua.

## O que precisa ficar registrado

- **Versionar tudo.**
- Ter um **relatório de cada informação adicionada** e de **quanto o nível melhorou** com ela.
- Gerar **relatórios, gráficos etc.** do progresso.

## Como ela joga (pensar como humano, só que rápido)

A cada lance ela:

1. olha o que o adversário jogou e **tenta descobrir o plano dele**;
2. **diz qual jogada pensou em fazer e por quê**;
3. efetua a jogada;
4. depois **confere se estava certa**: a jogada foi boa? O que ela deduziu que o adversário faria aconteceu? Se não, o que ele fez foi **melhor ou pior** para ela?

## O resultado final

O jogo aberto no PC e a IA em outra tela: dá para assistir ela jogando contra a máquina,
e na tela dela ela vai falando o que fez, o que o adversário fez, o que previu e se acertou.

## Como construir

- Tudo do zero, com a melhor arquitetura e a melhor linguagem para cada parte.
- Complexidade ciclomática a menor possível (meta 1), com os melhores padrões de projeto.
- TDD sempre: sem teste, não tem código.
- Clean code e comentários em português em tudo.
