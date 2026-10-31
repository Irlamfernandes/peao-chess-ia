# A régua: como medimos o nível da IA

Ficha da Fase 3 do roteiro. Ela segue o mesmo modelo das fichas de ensinamento
(decisão 0013): requisitos numerados, cada um com origem, exemplo e como verificar.
A régua **não ensina nada** à IA. Ela só joga contra ela e conta os pontos (decisão 0010).

- **Situação:** proposta, aguardando a aprovação do usuário

## Por quê

Hoje, para saber se a IA melhorou, é preciso assistir a uma partida. A régua joga sozinha
dezenas de partidas contra adversários cada vez mais fortes e diz até onde a IA chega.
Assim, cada ensinamento do caderno vira um número: "a v0 chegou ao nível X, a v1 ao nível Y".

## A escada de níveis (proposta)

| Nível | Adversário | Como joga |
|---|---|---|
| 0 | **Aleatório** (a v0, congelada) | sorteia um lance legal |
| 1 a 5 | Stockfish 16, Skill Level 0 | pensa só 1, 2, 3, 4 ou 5 lances à frente (`go depth N`) |
| 6 a 25 | Stockfish 16, Skill Level 1 a 20 | 100 ms por lance (`go movetime 100`) |

- **Nível 0:** é o "quem só sabe mover". Ele é interno, mas não ensina nada: só dá à escada um primeiro degrau que as primeiras versões conseguem subir. Sem ele, a v1 e as seguintes provavelmente dariam 0% em tudo, e a evolução não apareceria.
- **Níveis 1 a 5:** o Stockfish mais fraco que existe, e ainda limitado na profundidade.
- **Níveis 6 a 25:** os 20 níveis do Stockfish. O 25 é o Stockfish no máximo.

## Requisitos

- R1: cada partida é arbitrada pelas nossas regras (a `Partida` do motor). Um lance ilegal de qualquer lado é registrado como derrota de quem o fez.
  - De onde vem: decisão 0010 (o resultado precisa ser confiável)
  - Exemplo: se o adversário mandar `e2e5` na posição inicial, a partida acaba com vitória da IA e o motivo "lance ilegal do adversário"
  - Como verificar: teste com um adversário falso que joga um lance ilegal
- R2: a partida termina em xeque-mate, afogamento, regra dos 50 lances, repetição tripla, material insuficiente ou **no limite de 300 lances**, que conta como empate
  - De onde vem: as regras (Fase 1). O limite existe para nenhuma partida ficar infinita.
  - Exemplo: duas v0 jogando entre si sempre terminam
  - Como verificar: testes com adversários falsos e posições de fim conhecidas
- R3: em cada nível, a IA joga **N = 20 partidas**, 10 de brancas e 10 de pretas
  - De onde vem: decisão 0010 ("alternando as cores")
  - Exemplo: no nível 3, as partidas 1, 3, 5... com a IA de brancas e as 2, 4, 6... de pretas
  - Como verificar: teste que conta as cores das partidas de um nível
- R4: pontos: vitória = 1, empate = ½, derrota = 0. A **pontuação do nível** é pontos ÷ partidas.
  - De onde vem: decisão 0010
  - Exemplo: 8 vitórias, 4 empates e 8 derrotas = 10 pontos = 50%
  - Como verificar: teste da conta
- R5: a régua sobe os níveis em ordem, a partir do 0, e **para depois de 2 níveis seguidos com 0%** (acima disso não há chance de pontuar, e não vale gastar tempo)
  - De onde vem: economia de tempo, sem mudar o resultado
  - Exemplo: 100%, 60%, 10%, 0%, 0% → para no nível 4
  - Como verificar: teste com resultados falsos
- R6: **nível alcançado** = o maior nível com pontuação de pelo menos 50%. Se nem o nível 0 chegar a 50%, o nível alcançado é "nenhum".
  - De onde vem: decisão 0010
  - Exemplo: 100%, 60%, 10%, 0%, 0% → nível alcançado = 1
  - Como verificar: teste com resultados falsos
- R7: cada pontuação vem com a **margem de erro** (intervalo de 95%), e o relatório diz "pode ser sorte" quando a diferença entre duas versões cabe dentro dela
  - De onde vem: a regra dos "relatórios honestos" (`.claude/rules/conhecimento.md`)
  - Exemplo: 11 de 20 = 55%, com margem de cerca de ±21 pontos percentuais
  - Como verificar: teste da conta da margem com valores conhecidos
- R8: toda medição registra **as condições**: versão, commit do motor, data, adversário e versão dele, a escada usada, N, o tempo por lance, a semente da IA e o resultado de cada nível. O registro é **acrescentado** em `relatorios/historico.jsonl`, que é imutável (o hook bloqueia mudar o que já está lá).
  - De onde vem: decisão 0010 (experimento controlado)
  - Exemplo: uma linha JSON por medição
  - Como verificar: teste do formato da linha
- R9: as partidas de cada medição ficam salvas em PGN em `dados/partidas/` (fora do git), para poderem ser revistas e reproduzidas no PyChess
  - De onde vem: o desejo de ver a evolução
  - Como verificar: teste do PGN de uma partida curta conhecida
- R10: um **relatório** com gráfico (pontuação por nível, uma linha por versão) e a tabela de níveis alcançados, gerado a partir do histórico
  - De onde vem: a visão do projeto ("relatórios, gráficos etc.")
  - Como verificar: teste de que o relatório contém as versões e os números do histórico
- R11: a régua roda com um comando só: `peao medir v0`
  - Como verificar: teste de ponta a ponta com um adversário falso e N pequeno

## Limites

- O Stockfish com Skill Level abaixo de 20 tem sorteio interno, sem semente que possamos fixar. Repetir uma medição pode dar números um pouco diferentes. A margem de erro (R7) existe por isso.
- A ordem de força da escada (o nível 5 mais fraco que o 6, por exemplo) é suposta, não medida. Se a curva mostrar um degrau fora de ordem, a escada será revista numa decisão nova.

## Hipótese

- v0: cerca de 50% no nível 0 (é ela contra ela mesma) e 0% a partir do nível 1. Nível alcançado: 0.
- v1: perto de 100% no nível 0, e ainda perto de 0% a partir do nível 1.

## Decisão técnica que acompanha esta ficha

A régua é escrita **em Rust, dentro do motor**, e não em Python como dizia a decisão 0002 para as
ferramentas. O juiz das partidas precisa das regras do xadrez, que só existem no motor. Fazer em
Python exigiria reescrever as regras ou criar um juiz à parte. Se a ficha for aprovada, isso vira
uma decisão nova, que substitui a 0002 nesse ponto.
