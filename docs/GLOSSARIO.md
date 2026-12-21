# Glossário

Os termos de xadrez e do projeto, com o nome que usamos no código. Use **sempre**
o mesmo nome para o mesmo conceito. Termo novo → acrescente aqui antes de usar.

## Tabuleiro e peças

| Termo | No código | Significado |
|---|---|---|
| Tabuleiro | `Tabuleiro` | As 64 casas e o que há em cada uma |
| Casa | `Casa` | Uma das 64 posições (a1 a h8) |
| Coluna | `coluna` | Linha vertical, de a até h |
| Fileira | `fileira` | Linha horizontal, de 1 a 8 |
| Diagonal | `diagonal` | Linha inclinada de casas da mesma cor |
| Peça | `Peca` | Rei, dama, torre, bispo, cavalo ou peão, de uma cor |
| Tipo de peça | `TipoDePeca` | O que a peça é, sem a cor: rei, dama, torre, bispo, cavalo ou peão |
| Letra da peça | `letra` | A letra do FEN: maiúscula para as brancas (`K Q R B N P`), minúscula para as pretas |
| Cor | `Cor` | `Brancas` ou `Pretas` |
| Rei, Dama, Torre, Bispo, Cavalo, Peão | `Rei`, `Dama`, `Torre`, `Bispo`, `Cavalo`, `Peao` | Tipos de peça |

## Lances

| Termo | No código | Significado |
|---|---|---|
| Lance | `Lance` | Movimento de uma peça de uma casa para outra |
| Captura | `captura` | Lance que toma uma peça adversária |
| Roque (pequeno/grande) | `roque_pequeno`, `roque_grande` | Movimento conjunto de rei e torre |
| En passant | `en_passant` | Captura especial de peão que acabou de avançar duas casas |
| Promoção | `promocao` | Peão que chega à última fileira e vira outra peça |
| Lance legal | `lances_legais` | Lance que não deixa o próprio rei em xeque |
| Lance pseudolegal | `lances_pseudolegais` | Lance que segue o movimento da peça, mas pode deixar o próprio rei em xeque |
| Origem / destino | `origem`, `destino` | De que casa a peça sai e para que casa vai |
| Texto do lance | `de_texto`, `to_string` | Origem e destino colados, como `e2e4`; promoção com a letra no fim, como `e7e8q` |
| Direção | `direcao` | Passo de (colunas, fileiras) que uma peça repete, como (1, 1) na diagonal |
| Raio | `raio` | As casas numa direção até a primeira ocupada (inclusive) ou a borda |
| Alcance | `alcance` | Quantas vezes a peça pode repetir a direção: 1 (rei, cavalo) ou 7 (torre, bispo, dama) |
| Casa atacada | `casa_atacada` | Casa que uma peça adversária poderia capturar |
| Jogar um lance | `com_lance` | A posição que resulta de fazer o lance |
| Estado da partida | `EstadoDaPartida` | Em andamento, xeque-mate, afogamento ou um dos empates |
| Partida | `Partida` | A posição atual e as anteriores (para detectar a repetição tripla) |
| Vez | `vez` | De qual cor é o próximo lance |

## Situações da partida

| Termo | No código | Significado |
|---|---|---|
| Posição | `Posicao` | Tabuleiro, vez, direitos de roque, en passant e contadores |
| Posição inicial | `inicial`, `FEN_INICIAL` | Como as peças começam a partida |
| Direitos de roque | `DireitosDeRoque` | Que roques ainda são permitidos (rei e torre ainda não se moveram) |
| Lado do roque | `LadoDoRoque` | `Pequeno` (lado do rei) ou `Grande` (lado da dama) |
| Casa de en passant | `en_passant` | A casa que o peão pulou ao avançar duas casas, onde ele pode ser capturado |
| Contador dos 50 lances | `contador_dos_50_lances` | Meio-lances desde a última captura ou lance de peão |
| Número do lance | `numero_do_lance` | Começa em 1 e sobe depois de cada lance das pretas |
| Campo do FEN | `CampoDoFen` | Cada uma das seis partes do FEN, separadas por espaço |
| Xeque | `xeque` | Rei atacado |
| Xeque-mate | `xeque_mate` | Xeque sem lance legal: fim de partida |
| Afogamento | `afogamento` | Sem lance legal e sem xeque: empate |
| Regra dos 50 lances | `regra_dos_50_lances` | Empate após 50 lances sem captura nem lance de peão |
| Repetição tripla | `repeticao_tripla` | Empate quando a mesma posição ocorre três vezes |
| Material insuficiente | `material_insuficiente` | Empate quando ninguém consegue dar mate |
| FEN | `fen` | Texto padrão que descreve uma posição |
| PGN | `pgn` | Texto padrão que descreve uma partida |
| Perft | `perft` | Contagem de posições alcançáveis até uma profundidade (testa os lances) |

## O pensamento da IA

| Termo | No código | Significado |
|---|---|---|
| Busca | `busca` | Olhar lances à frente ("se eu jogo X, ele joga Y...") |
| Profundidade | `profundidade` | Quantos lances à frente a busca olha |
| Avaliação | `avaliacao` | Nota de uma posição, em centipeões, do ponto de vista de quem joga |
| Centipeão | `centipeoes` | 1/100 de peão (100 = um peão de vantagem) |
| Variante principal | `variante_principal` | A sequência de lances que a busca considera a melhor |
| Ataque duplo / garfo | `ataque_duplo` | Atacar duas peças de uma vez, para que o adversário só salve uma; o garfo é feito por uma peça só (v5) |
| Meio-lance | `meio_lance` | O lance de um lado só; um lance completo tem dois meios-lances (brancas e pretas) |
| Poda alfa-beta | `alfa`, `beta` | Deixar de olhar respostas que já não podem mudar a escolha; dá o mesmo lance que olhar tudo, mais rápido |
| Chave da posição | `chave` | Número que identifica a posição: peças, vez, roques e en passant (v8) |
| Aprofundar aos poucos | `rodada` | Buscar com 1, 2, 3... meios-lances, usando cada rodada para ordenar a seguinte (v8) |
| Rodada incompleta | `rodada_incompleta` | A rodada que o tempo interrompeu; os lances da raiz que ela já terminou valem (v42) |
| Orçamento de posições | `orcamento` | Quantas posições a busca pode visitar num lance; substitui o relógio (v8) |
| Tabela de posições | `Tabela` | Onde a busca guarda o que já calculou, pela chave da posição (v8) |
| Tabela entre lances | `tabela_entre_lances` | A tabela de posições passa de um lance para o seguinte da mesma partida (v43) |
| Não repetir a conta | `sem_repetir_a_conta` | Só olhar de novo um lance quando a nova conta puder dar outro resultado (v43) |
| Passe maior | `passe_maior` | Ao passar a vez, um meio-lance a menos para cada 4 que faltavam (v43) |
| Capturas sem afogamento | `capturas_sem_afogamento` | Nas capturas até o fim, não conferir se ainda há lance legal (v43) |
| Ordem aos poucos | `ordem_aos_poucos` | Escolher o próximo lance da fila a cada passo, em vez de ordenar todos antes (v44) |
| Lance matador | `matadores` | Lance calmo que cortou a poda numa posição irmã e é olhado cedo (v8) |
| Ponto de apoio | `ponto_de_apoio` | Casa avançada que nenhum peão inimigo pode atacar, boa para um cavalo (v10) |
| Peão atrasado | `atrasado` | Peão cujos vizinhos de coluna estão todos à frente dele, sem peão que o defenda ao avançar (v10) |
| Cravada | `cravada` | Peça que não pode sair da linha sem expor uma mais valiosa; contra o rei, é a cravada absoluta (v10) |
| Zona do rei | `zona_do_rei` | As casas em volta do rei, a dele e as três à frente delas; quem mira ali ataca o rei (v13) |
| Coluna aberta | `coluna_aberta` | Coluna sem peões; perto do rei, sem peão próprio, é o caminho das torres até ele (v13) |
| Bateria | `bateria` | Duas peças da mesma cor numa linha, sem nada entre elas, a da frente apoiada pela de trás: torres ou torre e dama numa coluna, dama e bispo numa diagonal (v15) |
| Sétima fileira | `setima` | A segunda fileira do adversário (a 7ª para as brancas, a 2ª para as pretas), onde a torre ataca os peões que ainda não saíram (v7, v15) |
| Plano suposto | `plano_suposto` | O que a IA acha que o adversário quer fazer |
| Valor da peça | `valor` | Os pontos de cada peça no livro: peão 1, cavalo 3, bispo 3, torre 5, dama 9 (v1) |
| Pontos / saldo de material | `pontos`, `saldo` | A soma dos valores de um lado; os meus pontos menos os do adversário (v1) |
| Pior caso | `pior_caso` | O saldo depois da resposta do adversário que for pior para mim (v2) |
| Peça desenvolvida / desenvolvimento | `desenvolvidas`, `desenvolvimento` | Cavalo, bispo, torre ou dama fora das casas onde começou; tirar as peças de casa (v4) |
| Resposta prevista | `resposta_prevista` | O lance que a IA espera do adversário |
| Conferência | `conferencia` | Comparação entre a previsão e o lance real |
| Jogador | `Jogador` | Quem escolhe o lance numa posição; cada versão da IA é um jogador (Strategy) |
| Jogador aleatório | `Aleatorio` | A v0: sem conhecimento, sorteia um dos lances legais |
| Semente | `semente` | O número que inicia o sorteio; a mesma semente repete os mesmos sorteios |
| Narração | `narracao`, `descrever` | O lance contado em português: "Cavalo de g1 para f3" |
| Desenho do tabuleiro | `desenho`, `desenhar` | O tabuleiro em texto com os símbolos das peças (♔ ♚ ...), para o painel |
| Veredito | `Veredito` | `Acertou`, `Equivalente`, `MelhorParaMim` ou `PiorParaMim` |

## O projeto

| Termo | No código | Significado |
|---|---|---|
| UCI | `uci` | O protocolo de texto com que o jogo conversa com a IA (decisão 0012) |
| Sessão | `Sessao` | A conversa com o jogo: a partida atual, o jogador e quem acompanha |
| Acontecimento | `Acontecimento` | Algo que o motor publica: nova partida, lance do adversário, meu lance |
| Observador | `Observador` | Quem acompanha os acontecimentos (padrão Observer), como o painel |
| Painel | `painel` | A tela, numa janela à parte, onde a IA conta o que acontece e o que pensa |
| Autor do lance | `Autor` | `Adversario` ou `Eu` |
| Ensinamento | `Ensinamento` | Uma lição tirada de um livro de xadrez (decisão 0006) |
| Versão de conhecimento | `VersaoDeConhecimento` | O que a IA sabe numa etapa: v0, v1, ... |
| Manifesto | `Manifesto` | A ficha de uma versão: o que entrou, as fontes e os hashes |
| Régua | `regua` | O programa que mede a IA contra o Stockfish, nível por nível (`docs/REGUA.md`) |
| Nível | `Nivel` | Um degrau da escada: o Stockfish de 1 a 20, configurado como no PyChess |
| Árbitro | `arbitro` | Quem conduz uma partida da régua e decide o desfecho, pelas nossas regras |
| Desfecho | `Desfecho` | Como a partida acabou para a IA: vitória, empate ou derrota, e o motivo |
| Placar | `Placar` | Vitórias, empates e derrotas da IA num nível, e quantos lances ela durou |
| Nível vencido | `nivel_vencido` | O maior nível com pelo menos uma vitória (decisão 0014) |
| Marco | `Marco` | A primeira vez que alguma versão vence num nível |
| Nível alcançado | `nivel_alcancado` | Maior nível do adversário de medição com ≥ 50% dos pontos (decisão 0010) |
| Medição | `Medicao` | Uma série de partidas de uma versão contra os níveis do adversário |
| Rede | `Rede` | A rede neural pequena da v26: entradas, escondidos e saída, com números aprendidos no autojogo |
| Entrada da rede | `entradas` | Uma das 768 combinações de peça e casa; ligada quando aquela peça está naquela casa |
| Escondido (neurônio) | `escondidos` | Uma soma das entradas ligadas, com os negativos zerados; cada um aprende a reparar num padrão |
| Viés | `vies` | O número somado a um escondido ou à saída mesmo sem nenhuma entrada ligada |
| Espelho | `espelhada` | A posição com as cores trocadas e o tabuleiro virado: o que vale para as brancas vale para as pretas |
| Treino | `treinar` | Ajustar os números da rede pelo gradiente, para a nota prever o resultado das partidas |
| Fase (bot ou IA) | `fase` | **Bot** até a v16: tudo o que o Peão sabe foi escrito à mão, a partir dos livros. **IA** da v17 em diante: os números vêm da experiência dele, nas partidas contra si mesmo |
| Virada | `VERSAO_DA_VIRADA` | A v17, a primeira versão com números aprendidos no autojogo: onde o bot vira IA |
| Versão fechada | `so_as_fechadas` | Uma versão que já tem a seguinte criada; a mais nova de `versoes/` ainda está em ajuste |
| Freio da rede | `nota_com_freio`, `FREIO_DA_V27`, `FREIO_DA_V28` | O limite de quanto a rede pode corrigir a nota da v25, para cada lado: 50 centipeões na v27, 30 na v28 |
| Peão passado | `passados` | Peão sem peão inimigo à frente, na coluna dele e nas vizinhas: nada o impede de promover (v7 R7) |
| Final | `no_final` | A partida sem damas e com pouco material de peças, onde o rei deve ser ativo (v7 R9) |
| Torre atrás do peão passado | `torres_atras_dos_passados`, `TORRE_ATRAS_DO_PEAO_PASSADO` | A torre na coluna de um peão passado, do lado de onde ele veio e sem peça no meio: empurra o nosso e persegue o dele (*Finais* p. 97, v30) |
| Rei sozinho | `so_o_rei` | O lado que só tem o rei: o outro, com dama ou torre, dá o mate básico empurrando-o para a borda (*Finais* p. 15, v31) |
| Distância entre casas | `distancia` | Quantos lances de rei separam duas casas: a maior das diferenças de coluna e de fileira |
| Quadrado do peão | `fora_do_quadrado` | O quadrado entre o peão passado e a fileira de promoção: o rei dele que não consegue entrar nele não alcança o peão (*Finais* p. 49–50, v31) |
| Rei contra o peão | `rei_contra_o_peao` | No final, o rei que vai na direção do peão passado do adversário para pará-lo e tomá-lo (*Finais* p. 78, v32) |
| Trocar peões | `trocar_peoes` | No final, quem está à frente em material evita trocar peões e quem está atrás procura trocá-los (*Finais* p. 141, v33) |
| Final de verdade | `com_poucas_pecas` | Cada lado com no máximo 8 pontos de peças (sem contar os peões): o final sem o caso "sem damas" do `no_final` (v34) |
| Guardar os peões | `guardar_peoes` | No final de verdade, quem está à frente evita trocar peões, tanto mais quanto maior a vantagem (*Finais* p. 141, v34) |
| Trocar peças | `trocar_pecas` | No final de verdade, quem está à frente em material quer trocar as peças (não os peões), tanto mais quanto maior a vantagem (*Finais* p. 141 e 283, v36) |
| Oposição | `oposicao` | Os reis cara a cara, com uma casa entre eles: quem tem de mover cede, e o outro "tem a oposição" (*Finais* p. 42, v37) |
| Rei cortado | `rei_cortado` | A torre numa coluna entre o rei do defensor e o peão passado, que isola o rei do peão (*Finais* p. 103, v37) |
| Bispo errado | `bispo_errado` | O bispo que não controla a casa de promoção do peão-torre: com o rei defensor no canto, empate (*Finais* p. 180, v37) |
| Cavalo na borda | `cavalo_na_borda` | O cavalo na coluna a ou h ou na fileira 1 ou 8, onde rende menos (*Finais* p. 206, v37) |
| Dama contra torre | `dama_contra_torre` | O lado da dama empurra o rei da torre para a borda e o canto (*Finais* p. 291, v37) |
| Bispo aberto | `bispo_aberto` | No final, o bispo vale mais que o cavalo a cada peão que sai do tabuleiro (*Finais* p. 235, v35) |
| Primeira fileira fraca | `primeira_fileira_fraca` | O rei na primeira fileira sem luft (as casas da frente ocupadas pelas próprias peças) e sem torre ou dama guardando a fileira: a torre ou a dama dele dá o mate do fundão (*Combinações* p. 28–30, v40) |
| Luft | `luft` | A casa de fuga que o rei ganha quando um peão da frente dele avança (*Combinações* p. 69) |
| Presente de grego | `presente_de_grego` | O sacrifício clássico do bispo em h7 (h2): o rei rocado com h7 defendido só por ele, o peão em e5 tirando f6 do cavalo, o cavalo indo a g5 e a dama a h5 (*Combinações* p. 70–71, v40) |
| Ataque a f7 | `ataque_a_f7` | As peças que miram f7 (f2) enquanto o rei dele está em e8 (e1): a casa só é defendida pelo rei (*Combinações* p. 31 e 213, v40) |
| Cavalo perto do rei | `cavalo_perto_do_rei` | O cavalo no ponto de apoio a até 3 casas do rei dele, como em d5 ou f5, alavancando o ataque (*Combinações* p. 64 e 213, v40) |
| Fileira aberta | `torre_na_fileira_aberta` | A fileira sem nenhum peão: a torre que sobe até ela (levantamento de torre) anda de um lado para o outro (*Combinações* p. 99–100, v40) |
