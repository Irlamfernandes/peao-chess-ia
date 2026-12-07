# 0023. Autojogo contínuo no GitHub Actions

- **Data:** 2026-12-07
- **Situação:** aceita (muda o limite "só no notebook" da decisão 0018)

## Contexto

O autojogo da v24 mostrou que mais partidas dão pesos melhores: 594 partidas da v16 deram
+5 ± 75; 2.055 da v24 deram cerca de +27 ± 19 (ficha da v25). Mas cada ciclo de 10 minutos
ocupa o notebook (decisões 0018 e 0019). O usuário propôs: "colocar em uma hospedagem gratuita
e deixar rodando um script para ficar fazendo auto jogo na hospedagem e não no meu pc", e
escolheu o GitHub Actions: "deixamos ele lá rodando sempre (...) ele sempre pega a versão atual
(...) grava o resultado (...) e sempre que acharmos interessante pegamos o resultado da
execução. Assim podemos deixar o note para realizar outras coisas e/ou testar mais também".

## Decisão

- O fluxo `.github/workflows/autojogo.yml` roda **a cada 6 horas** (e quando pedido à mão), numa
  máquina gratuita do GitHub (repositório público, 4 núcleos). Cada rodada:
  1. compila a `main` e descobre a versão mais recente (o nome que ela dá no UCI) e a anterior;
  2. **mede** a mais recente contra a anterior: 3 duelos rápidos de 10 minutos (REGUA R16);
  3. faz **autojogo** da mais recente, em ciclos de 10 minutos, até umas 4 horas e meia;
  4. **ajusta** os pesos com as partidas da rodada;
  5. guarda `dados/` como arquivo da execução (90 dias) e escreve um resumo na página dela.
- A máquina do GitHub **só gera dados e candidatos**. Um candidato vira versão só no notebook,
  com ficha, manifesto e medição, como sempre (decisões 0013 e 0019).
- O autojogo pode rodar **no notebook ou nessa máquina**. O resto da 0018 continua: o Stockfish
  não entra no servidor, não dá nota às posições nem escolhe lances.

## Consequências

- O notebook fica livre. Uma rodada de 6 horas joga umas 15 a 20 mil partidas de autojogo,
  contra umas 680 por ciclo de 10 minutos no notebook.
- O duelo joga 8 partidas ao mesmo tempo (REGUA R20) em 4 núcleos: os dois lados dividem os
  núcleos por igual, então a comparação é justa, mas as versões jogam mais fraco que no notebook.
  Esses duelos complementam a medição da ficha; não a substituem.
- Os dados ficam no GitHub (público), como o código. São só partidas da própria IA.
- Um fluxo agendado de um repositório sem atividade por 60 dias é desligado pelo GitHub;
  qualquer commit o mantém ligado.
- As únicas peças de fora são as ações oficiais do GitHub (`actions/checkout` e
  `actions/upload-artifact`), que só montam a máquina: não entram no motor (decisão 0005).

## Alternativas consideradas

- **Oracle Cloud (plano gratuito):** máquina ligada sempre, mas pede cadastro com cartão e usa
  processador ARM (a compilação da decisão 0022 é para x86). Fica para depois, se o Actions não
  bastar.
- **Render, Railway, Fly, Google Cloud gratuito:** processamento pequeno demais, ou a máquina dorme.
- **Colab e Kaggle:** feitos para uso interativo; cortam a sessão.
- **Continuar só no notebook:** ocupa o notebook, que é o que o usuário quer evitar.
