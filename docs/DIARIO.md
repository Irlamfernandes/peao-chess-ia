# Diário de bordo

Uma entrada por sessão, a mais recente no final. O hook de início de sessão
mostra a última entrada ao Claude. Formato: data, o que foi feito, decisões, próximo passo.

## 2026-10-29

**Feito**
- Definida a visão do projeto ([VISAO.md](VISAO.md)).
- Um primeiro laboratório de avaliação em Python foi feito antes das regras e **apagado** a pedido do usuário. Ele continua no histórico do git (commit `fd04da0`), para consulta.
- Construído o harness: CLAUDE.md, rules, skills, subagente revisor e hooks em Python puro, com testes:
  - início de sessão: injeta o roteiro, o diário e o git;
  - antes de editar: bloqueia código sem teste e arquivos imutáveis;
  - depois de editar: mede a complexidade e avisa o que passar de 1;
  - antes de commitar e ao parar: exige testes verdes.

**Decisões**: 0001 a 0005 em [decisoes/](decisoes/).

**Próximo passo**: instalar o Rust e começar a Fase 1 (regras do xadrez) com `/tdd`.

## 2026-10-30

**Feito**
- O usuário definiu a fonte do conhecimento (livros e ensinamentos) e a régua de medição (jogo de 100 níveis, sem nenhuma informação de fora para a IA).
- Harness reforçado, tudo com TDD:
  - **fronteira do conhecimento**: `motor/src/conhecimento/` só muda com uma versão nova registrada;
  - **guarda de dependências**: bloqueia crates externos no Cargo.toml e `pip install`/`cargo add` no terminal;
  - **guarda contra enfraquecer testes**: apagar ou pular um teste pede a confirmação do usuário;
  - **medidor de cobertura feito do zero** (`sys.monitoring`), exigindo 100%. Na primeira medição ele achou um método do Null Object sem teste;
  - **glossário** de xadrez em português (`docs/GLOSSARIO.md`) e lista de dependências aprovadas (`docs/DEPENDENCIAS.md`, vazia).
- A própria guarda do TDD barrou o Claude ao criar o `apoio.py` dos testes, o que revelou uma regra que faltava: pastas `testes/` e `tests/` já são código de teste.

**Decisões**: 0006 (livros e ensinamentos), 0007 (medição por níveis), 0008 (cobertura 100% medida), 0009 (fronteira do conhecimento).

- Correção: o "jogo de 100 níveis" era só um exemplo do usuário. A decisão 0010 substitui a 0007: o adversário de medição (um programa com níveis) ainda será escolhido.

**Próximo passo**: instalar o Rust, responder às perguntas em aberto do roteiro (qual jogo, se aceita UCI) e começar a Fase 1 com `/tdd`.

## 2026-12-03

**Feito**
- Ciclo de 10 minutos (decisão 0019): v16 a v21, cada uma com ficha, manifesto e medição no caderno ([ENSINAMENTOS.md](ENSINAMENTOS.md)).
- Velocidade, três passos seguidos, todos ganhando no duelo rápido:
  - v19, a nota rápida: +129 ± 76 contra a v18;
  - v20, a geração rápida: +75 ± 71 contra a v19;
  - v21, a nota em bloco: +136 ± 74 contra a v20.
- Perda por lance na conferência do Stockfish: de 43,4 centipeões (v18) para 35,0 (v21). Erro grave por partida: de 1,0 para 0,6.
- O `peao ajustar` passou a guardar cada ajuste num arquivo novo, sem apagar o anterior.
- A cobertura completa leva cerca de 28 minutos, mais que os 10 minutos do hook de commit; por isso ela é rodada à mão antes de cada commit.

**Decisões**: nenhuma nova (aprovações delegadas pelo usuário, decisões 0018 e 0019).

**Próximo passo**: escolher com o usuário entre mais velocidade (geração e chave incrementais, sem depender de livro) e os finais (mate com dama contra rei, que a v21 ainda não sabe dar), que precisam de páginas de livro dele.

## 2026-12-08

**Feito**
- Relatório com gráficos virou site, no GitHub Pages (decisão 0025): https://irlamfernandes.github.io/peao-chess-ia/. Ele mostra só as versões fechadas (a mais nova de `versoes/` está em ajuste), com o bot (até a v16) em laranja e a IA (da v17 em diante) em azul, e a virada marcada na v17.
- A nuvem jogou 20.796 partidas da v26 numa noite (1,9 milhão de posições) e confirmou a v26 mais fraca que a v25 (−71, −76, −81). O passo de treinar a rede (v26 R7) faltava no workflow e foi acrescentado.
- **v27, a rede com freio:** a rede treinada com 3,7 milhões de posições, corrigindo a nota da v25 em até meio peão. Experimentos contra a v25: ±100 deu +14 ± 33; ±50 deu +35 ± 33 e +56 ± 33. Duelo oficial: **+100 ± 35 contra a v26**; 36,0 centipeões perdidos por lance (a v26, 39,6).
- O procedimento de versão nova ganhou o passo do site: criar a vN mostra a anterior no site.

**Decisões**: 0025 (o site, só com as versões fechadas).

- **v28, o freio mais curto:** a mesma rede com freio de ±30. Experimentos contra a v27: ±20 −3, ±30 +25 e +31, ±75 −29. Duelo oficial: **−3 ± 34**; somando os três, cerca de +18 ± 19: joga como a v27.
- Teste instável achado: a sequência prevista no painel às vezes sai curta, porque é relida da tabela que os 4 núcleos dividem (issue #50).

- **v29, a sequência guardada:** a busca anota a linha principal enquanto pensa; o painel não depende mais da tabela dividida pelos núcleos. O teste do programa de verdade passou 30 vezes seguidas. Duelo: −5 ± 32 contra a v28 (joga igual). O usuário preferiu não mexer na v28 já medida: a história fica certa.
- Ideia do usuário: prever o adversário. A busca já prevê e planeja; o que falta é **conferir se acertou** (VISAO) e medir a taxa de acerto.

- A nuvem passou a duelar a versão atual contra a anterior, alternando com o autojogo, e a somar os duelos (decisão 0026, REGUA R22): umas 4 mil partidas por rodada, margem perto de ±10.
- A rede nova (5,5 milhões de posições) deu 0 ± 34 contra a v29 com freio ±50: o freio deixou de ser o gargalo.
- Diagnóstico (`peao erros v29 v28`): 223 erros graves em 338 partidas, **47% nos finais**, quase todos "outro" (peça no lugar errado), 50 em finais com torres. O usuário trouxe o livro *Xadrez Vitorioso: Finais*.
- **v30, a torre atrás do peão passado** (*Finais* p. 97 e 99): no final, +20 por torre atrás de um peão passado, nosso ou dele. Duelo: **+4 ± 33 contra a v29** (pode ser sorte); 33,1 centipeões perdidos por lance (a v29, 33,6); erros graves nos finais com torres de 50 para 40 (dentro do acaso).

- **v31, pacote dos finais** (o usuário liberou pacotes: "se quiser colocar mais informação de uma só vez pode colocar"): o mate básico (p. 15–20), o rei que acompanha o peão (p. 97), o rei na frente do peão dele (p. 43) e a regra do quadrado (p. 49–50). Duelo: **−8 ± 32 contra a v30** (pode ser sorte); erros graves nos finais 103 (eram 98). As situações do pacote quase não aparecem: só 2 erros graves em finais de reis e peões e 7 com um rei sozinho. Lição: contar a frequência da situação nos erros antes de escolher o ensinamento.
- Os erros graves por partida pareciam cair (v29 0,66 · v30 0,57 · v31 0,51), mas cada número veio de um duelo diferente. O duelo direto **v31 × v29** (333 partidas) deu **−1 ± 34**, com 37,8 e 38,0 centipeões por lance e 0,8 e 0,9 erro grave por partida: na mesma régua, jogam igual. A mesma v31 fez 0,51 erro grave num duelo e 0,8 no outro. Regra: só comparar versões nas mesmas partidas; a contagem de erros por tipo serve para escolher o alvo, não para medir o ganho.
- **v32, o rei vai buscar o peão passado dele** (*Finais* p. 78 e 99): mira 52% dos erros graves de final (104 de 201 com peão passado do adversário; em 47, o melhor lance era de rei).
- v32 medida: **+7 ± 33 contra a v31**; os erros do alvo (peão passado dele, melhor lance de rei) caíram de 24 para 11, em duelos diferentes.
- O loop da nuvem (decisão 0026) entregou as primeiras somas: com o notebook, v30 × v29 **+3 ± 16** (1.382 partidas) e v31 × v30 **+6 ± 15** (1.737 partidas). Os ensinamentos de final são reais no rumo, mas pequenos.
- **v33, com material a mais, não trocar peões** (*Finais* p. 141): **−51 ± 33 contra a v32, mais fraca**. O "final" do código inclui qualquer posição sem damas; ali, um peão a mais com 14 peões no tabuleiro valia +70. Lição: um termo de final precisa valer só no final de verdade, e não pode ter salto no material igual.
- **v34, não trocar peões, só no final de verdade**: o ensinamento da v33 sem os dois defeitos (só com poucas peças; 2 × vantagem até 3 × peões, sem salto). **+6 ± 33 contra a v32**. O usuário delegou as aprovações: "não precisa da minha aprovação pode ir implementando e ajustando e testando".
- **v35, o bispo cresce quando os peões saem** (*Finais* p. 179 e 235): (bispos − cavalos) × peões que saíram, só no final de verdade. **−29 ± 33 contra a v34** (pende para pior); conferência 33,8 contra 32,9 centipeões por lance. A melhor continua a v34.
- **v36, com material a mais, trocar peças** (*Finais* p. 141 e 283): 2 × vantagem (até 3) × pontos de peças que saíram, só no final de verdade. **−0 ± 32 contra a v34**, joga igual; conferência 33,3 contra 33,4. O usuário pediu que o que falta do livro entre num pacote só, a v37.
- **v37, o resto do livro de finais (pacote pedido pelo usuário)**: oposição, rei cortado pela torre, bispo errado, cavalo na borda e dama contra torre. **−14 ± 32 contra a v36** (pode ser sorte); conferência 33,2 contra 32,7. O livro de finais está todo usado; nenhum ensinamento de final passou da régua sozinho. A melhor continua a v36.
- **Somas da nuvem** (2026-12-09): v32 × v31 +19 ± 19; v33 × v32 −27 ± 23 (mais fraca); v37 × v36 **−10 ± 8 em 5.214 partidas** (mais fraca). Os oito ensinamentos de final somaram perto de zero. Diagnóstico: só 22% dos erros graves da v36 são no final de verdade; a busca chega a uns 5 meios-lances no meio-jogo em 100 ms (o Stockfish da régua vê 10); a rede custa meio meio-lance.
- Experimento fora do projeto: podar os lances calmos tardios perto do horizonte deu **−267 ± 39** (jogava fora xeques e defesas contra mate). Só a futilidade nos dois últimos meios-lances ficou para medir.
- **v38, a rede treinada de novo**: 4,95 milhões de posições da nuvem (v25 e v27 a v37), freio de 30 para 75, escolhido por duelos (30: +3; 50: +48 e +22; 75: +40 e +39; 100: +9). **+65 ± 34 contra a v36**, cerca de +48 ± 20 somando três duelos; 29,8 centipeões perdidos por lance. Pedido do usuário: "analisa os dados dos auto jogos e continua".
- Experimento fora do projeto, em cima da v38: a poda de futilidade nos dois últimos meios-lances (sem podar xeques) deu +19 ± 33 e −5 ± 33, cerca de **+7 ± 23**: não virou versão. A rede da v38 é pequena (32 escondidos); atualizá-la só no que o lance muda renderia uns 10%, pouco para a mudança na busca.
- **Nuvem confirma a v38** (rodada 48349798671): **v38 × v37 +27 ± 9** em 5.024 partidas (15 duelos); a segunda rodada da v37 deu v37 × v36 −2 ± 8 (somando as duas, cerca de −6 ± 6). O ganho real da v38 fica perto de +30 (o duelo do notebook, +65, teve sorte). A rodada jogou 10.280 partidas de autojogo (963 mil posições). O ajuste dos pesos repete o sinal das rodadas anteriores: peão passado na 7ª de 119 para 190 e na 6ª de 84 para 128.

**Decisões**: 0026 (duelos na nuvem, somados).

**Próximo passo**: seguir pelos capítulos do livro de finais (pedido do usuário: "vamos ir implementando mais e mais capítulos"), um ensinamento por versão, escolhido pela frequência nos erros: finais de torre com peão a mais (p. 141), peças menores (cap. 5 a 7); medir cada um também pela soma da nuvem; depois, a profundidade nos finais e a rede mais barata.

## 2026-12-10

- **O Peão no Lichess** (decisão 0028): o usuário criou a conta **Peao_IA** e a fez virar conta de bot (chave só com `bot:play`, guardada fora do repositório). A ponte é nossa, em Python puro (`python3 -m ferramentas lichess`): desafia bots online de nota parecida para blitz 3+2 e aceita quem o desafiar. Na estreia, **21 vitórias em 21 partidas**, quase todas por mate, contra bots de 1300 a 1600 (sargon, turochamp, turkjs, Jibbby). O Lichess começa os bots em 3000 provisório, e ganhando de bots fracos a nota não se mexe; por isso a procura usa o desempenho das últimas 20 partidas (cerca de 1840). O usuário liga e desliga os jogos ("joga" / "para").
- **v39 não entrou.** O treino agora lê só as 5 milhões de posições mais novas (R1, commit `6eec6e3`). Mas a rede treinada só com partidas da v38 perdeu dela (freio 75: −30; 100: −32; 150: −42), e a de dados misturados empatou (+1 ± 34). O peão passado mais valioso, que o ajuste dos pesos pedia em toda rodada, deu cerca de **+8 ± 19** em 1.069 partidas. Um primeiro teste desse peso deu −48, porque calculava as características duas vezes: mediu o custo, não a ideia.
- **Onde vai o tempo:** a nota é **36% do tempo da busca** (4,2 s de 11,8 s de CPU). A rede custa uns 600 ns por nota, as características uns 600 e os termos dos finais uns 300. Atalhos com notas idênticas deram só 4%; a rede incremental daria uns 12%. A velocidade da nota não é mais o gargalo.

**Decisões**: 0028 (a ponte com o Lichess).

- **v40, o livro de combinações em pacote** (pedido do usuário: "vamos colocar o livro todo na 40"): primeira fileira fraca (p. 28–30), presente de grego (p. 70–71), ataque a f7 (p. 31 e 213), cavalo no ponto de apoio perto do rei (p. 64 e 213) e torre na fileira aberta (p. 99–100). **−35 ± 34 contra a v38** (um primeiro duelo, com a nota mais cara e a cobertura rodando ao lado, deu −37). Em 20.000 posições de autojogo, a primeira fileira fraca (0,5%) e o ataque a f7 (2,5%) apontam para o lado que **perde**, o presente de grego nunca aparece, e o cavalo (11,5%) e a torre (13,5%) apontam para quem ganha. Termos raros pesam mais do que parecem: a busca olha milhões de posições hipotéticas.
- **v41, só o que os dados confirmaram** (o cavalo e a torre): **+9 ± 34 contra a v38**; com o experimento idêntico (+16 ± 33), cerca de **+13 ± 24** em 678 partidas. Joga pelo menos como a v38. Lição: antes de medir um termo novo, contar nas posições de autojogo se ele aparece e se aponta para quem ganhou (dez minutos de conta poupam dois duelos).

**Próximo passo**: a nuvem mede a v41 em milhares de partidas (o push dispara os duelos); com isso, decidir se a v41 vira a versão do Lichess. O Peão volta a jogar lá quando o usuário disser "joga".

## 2026-12-20

- **A nuvem mediu a v41:** v41 × v40 **+7 ± 8** em 5.911 partidas (17 duelos). A v40 não era tão mais fraca quanto o notebook mostrou (−35 ± 34), e a v41 não ficou provada melhor que a v38. As combinações valem pouco. O site, que falhara ao publicar a v41 por um erro do GitHub, foi publicado de novo.
- **Onde vai o tempo da busca** (cronômetros numa cópia do projeto, busca até 8 meios-lances): a nota 30%, gerar lances e capturas 16%, ordenar 12%, fazer o lance 5%. O Peão visita umas 330 mil posições por segundo, e cada rodada custa umas 3 vezes a anterior.
- **Experimentos de busca contra a v41** (cópia do projeto, duelos rápidos): reduzir mais os lances tardios (pela profundidade e pela ordem) **−15 ± 32**; com o histórico rebaixando os lances que falharam e a tabela guardada entre lances, **+2 ± 34** contra essa; com a raiz de janela fechada, **−24 ± 33**, embora chegasse à mesma profundidade com 25% menos posições. Reduzir mais faz perder táticas.
- **v42, a rodada incompleta aproveitada:** em 100 ms, a 6ª rodada termina perto de 28 mil posições, e a 7ª era jogada fora inteira quando o tempo acabava. Agora os lances que ela terminou valem (o melhor da anterior é sempre o primeiro). Experimento: +21 ± 33 e +42 ± 33. Oficial: **+84 ± 34 contra a v41**, cerca de **+50 ± 20** somando tudo; 34,0 centipeões perdidos por lance (a v41, 36,4). O maior ganho desde a v19.

- **A ponte do Lichess joga com a v42** (pedido do usuário: "sim, troca pra v42 e continua evoluindo").
- **Perfil por amostragem:** o `perf` é bloqueado pelo sistema, então o `gdb` interrompe a busca a cada 10 ms e anota a pilha (1.200 amostras). Achados: a nota 44% (com o cache), a chave da posição recalculada peça por peça, o percurso das casas de cada mapa caro (cadeia de iteradores e uma conferência por casa). O percurso direto, bit a bit, deixou a busca **12% mais rápida** com os mesmos resultados (commit `20122bc`, sem versão: vale para todas). O lance guardado olhado antes de ordenar os outros poupou só 1%.
- **v43, quatro ajustes da busca (pacote):** a tabela de posições passa de um lance para o seguinte, um lance só é olhado de novo quando a conta pode mudar, o passe corta um meio-lance a mais para cada 4 que faltavam, e as capturas até o fim não conferem o afogamento. Sozinhos, de +5 a +23 (dentro da margem); juntos, cinco duelos de experimento e o oficial: **+23 ± 14** em 2.001 partidas; conferência 34,1 contra 35,0.

- **Tabela 4 vezes maior** (32 MB, com a tabela entre lances): +1 ± 33 contra a v43; o tamanho de hoje basta.
- **v44, a ordem escolhida aos poucos:** o perfil da v43 mostrou ordenar os lances em 18,6% do tempo, quase tudo na ordenação em si. A busca agora escolhe o próximo da fila a cada passo, na mesma ordem; joga igual à v43, 4% mais rápida. Duelo **+2 ± 33**; conferência 33,2 contra 33,4. A ponte do Lichess passa a jogar com a v44.

**Próximo passo**: a nuvem mede a v44. A nota é a maior fatia do tempo (a v25 e a rede); gerar os lances, a seguinte.
