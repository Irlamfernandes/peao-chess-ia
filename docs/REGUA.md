# A régua: como medimos o nível da IA

Ficha da Fase 3 do roteiro. Ela segue o mesmo modelo das fichas de ensinamento
(decisão 0013): requisitos numerados, cada um com origem, exemplo e como verificar.
A régua **não ensina nada** à IA. Ela só joga contra ela e conta os resultados (decisão 0010).

- **Situação:** aprovada pelo usuário em 2026-10-31 ("vamos seguir"). Implementação: R1 a R7, R9 e R12 prontos. **R8 (marcos), R10 (PGN) e R11 (relatório) adiados** em 2026-10-31 pelo usuário, que prefere assistir às partidas no próprio jogo ("seria bom gerar a partida pelo jogo mesmo") e quer ver primeiro a IA usar o que aprende no livro. Retomar quando os marcos começarem a aparecer.

## O objetivo, nas palavras do usuário

> "nosso objetivo é ir colocando informação até ganhar 1 vez e assim aumentar o nível e ver se
> ganha no nível 2 e assim vai, até ver o quanto de informação e o que de informação precisamos
> para ganhar o Stockfish pelo menos 1 vez, e assim vai até jogar no nível máximo, que é 20, e
> assim vamos começar a medir em tantas partidas, tantas vitórias etc."

Desde a decisão 0017, subir de nível exige vencer todas as partidas; a primeira vitória em cada nível continua sendo um marco.

Ou seja, **o marco é a primeira vitória em cada nível**. A pergunta que a régua responde é:
"com quais ensinamentos a IA ganhou pela primeira vez no nível N?". A estatística mais fina
(muitas partidas, porcentagens, margem de erro) vem depois, quando ela já estiver ganhando.

## A escada: os níveis 1 a 20 do Stockfish, iguais aos do PyChess

O adversário é o **Stockfish 16** (`/usr/games/stockfish`), configurado do mesmo jeito que o
PyChess configura o "nível N" (conferido em `pychess/Players/UCIEngine.py`, função `setOptionStrength`):

| Nível | Skill Level | Força limitada (`UCI_Elo`) | Como pensa |
|---|---|---|---|
| 1 a 3 | N | 1320 + N × 93,5 (≈ 1413 a 1600) | só N lances à frente (`go depth N`) |
| 4 a 18 | N | 1320 + N × 93,5 (≈ 1694 a 3003) | 100 ms por lance (`go movetime 100`) |
| 19 | 19 | sem limite de Elo | 100 ms por lance |
| 20 | 20 | sem limite (força máxima) | 100 ms por lance |

Assim, "ganhou no nível 3 da régua" quer dizer o mesmo que "ganhou do Stockfish nível 3 no PyChess".
A única diferença: o PyChess, nos níveis 4 a 20, divide o tempo do relógio da partida, e a régua
usa um tempo fixo por lance, para todas as medições terem as mesmas condições.

## Requisitos

- R1: cada partida é arbitrada pelas nossas regras (a `Partida` do motor). Um lance ilegal de qualquer lado é derrota de quem o fez.
  - De onde vem: decisão 0010 (o resultado precisa ser confiável)
  - Exemplo: se o adversário mandar `e2e5` na posição inicial, a IA vence com o motivo "lance ilegal do adversário"
  - Como verificar: `motor/src/regua/arbitro.rs` → `o_lance_ilegal_do_adversario_e_derrota_dele`, `um_texto_que_nao_e_lance_e_derrota_do_adversario`, `o_lance_ilegal_da_ia_e_derrota_dela`, `a_falha_do_adversario_nao_vira_resultado` ✅
- R2: a partida termina em xeque-mate, afogamento, regra dos 50 lances, repetição tripla, material insuficiente ou **no limite de 300 lances**, que conta como empate
  - De onde vem: as regras (Fase 1). O limite existe para nenhuma partida ficar infinita.
  - Exemplo: duas v0 jogando entre si sempre terminam
  - Como verificar: `motor/src/regua/arbitro.rs` → `a_ia_que_leva_mate_perde`, `a_ia_que_da_mate_vence`, `a_repeticao_tripla_e_empate`, `no_limite_de_lances_e_empate`, `o_mate_no_ultimo_lance_vale_mais_que_o_limite`, `toda_partida_termina` ✅
- R3: o adversário de cada nível é configurado como na tabela acima (Skill Level, `UCI_LimitStrength`, `UCI_Elo` e o jeito de pensar)
  - De onde vem: o pedido do usuário de usar os níveis do Stockfish de 1 a 20, os mesmos do PyChess
  - Exemplo: nível 2 → `setoption name Skill Level value 2`, `setoption name UCI_LimitStrength value true`, `setoption name UCI_Elo value 1507`, `go depth 2`
  - Como verificar: `motor/src/regua/nivel.rs` → `o_nivel_2_configura_o_stockfish_como_o_pychess`, `o_elo_de_cada_nivel_segue_a_conta_do_pychess`, `nos_niveis_19_e_20_a_forca_nao_e_limitada`, `a_partir_do_nivel_4_pensa_por_tempo_fixo` ; `motor/src/regua/motor_externo.rs` → `prepara_o_motor_com_a_forca_do_nivel`, `pede_o_lance_com_os_lances_da_partida_e_le_o_bestmove` ✅
- R4: em cada nível, a IA joga **N = 10 partidas**, 5 de brancas e 5 de pretas, alternando
  - De onde vem: decisão 0010 ("alternando as cores")
  - Exemplo: partidas 1, 3, 5, 7, 9 com a IA de brancas
  - Como verificar: `motor/src/regua/placar.rs` → `a_ia_alterna_as_cores_comecando_de_brancas` ✅
- R5: o placar de cada nível: **vitórias, empates e derrotas**, e quantos lances a IA durou em média
  - De onde vem: "tantas partidas, tantas vitórias" (o usuário). A duração mostra a evolução **antes** da primeira vitória: perder em 40 lances é melhor que perder em 15.
  - Exemplo: nível 1: 0 V, 1 E, 9 D, média de 23 lances
  - Como verificar: `motor/src/regua/placar.rs` → `o_placar_conta_os_resultados_e_os_lances`, `sem_partidas_a_media_e_zero` ✅
- R6: a régua começa no nível 1 e **só sobe se a IA vencer todas as partidas do nível** (decisão 0017). Para no primeiro nível com empate ou derrota, que também entra no resultado.
  - De onde vem: o usuário, em 2026-11-07: "só passa para o próximo nível se ganhar as 10 partidas". Até a v7, a régua subia com pelo menos uma vitória
  - Exemplo: nível 1 com 10 vitórias, nível 2 com 10, nível 3 com 9 → mede os níveis 1, 2 e 3 e para
  - Como verificar: `motor/src/regua/placar.rs` → `sobe_vencendo_todas_e_para_no_primeiro_tropeco`, `empate_nao_sobe_de_nivel`, `vencendo_sempre_chega_ao_nivel_20`, `a_falha_do_adversario_interrompe_a_escada`; `motor/src/regua/medicao.rs` → `com_uma_derrota_nao_sobe_de_nivel` ✅
- R7: **nível vencido** = o maior nível com todas as partidas vencidas (decisão 0017). Se não houver nenhum, é "nenhum ainda".
  - De onde vem: decisão 0017
  - Exemplo: o exemplo do R6 → nível vencido = 2
  - Como verificar: `motor/src/regua/placar.rs` → `o_nivel_vencido_e_o_maior_com_todas_as_vitorias` ✅
- R8: **marcos:** a primeira vez que alguma versão vence num nível fica registrada como marco: versão, data e a partida (PGN). O caderno mostra os marcos em "Onde estamos".
  - De onde vem: "ver o quanto de informação e o que de informação precisamos para ganhar"
  - Exemplo: "Primeira vitória no nível 1: v4 (2026-11-20), partida 7"
  - Como verificar: teste que detecta um marco novo no histórico
- R9: toda medição registra **as condições**: versão, commit do motor, data, adversário e versão dele, N, tempo por lance, a semente da IA e o placar de cada nível. O registro é **acrescentado** em `relatorios/historico.jsonl`, que é imutável (o hook bloqueia mudar o que já está lá).
  - De onde vem: decisão 0010 (experimento controlado)
  - Exemplo: uma linha JSON por medição
  - Como verificar: `motor/src/regua/historico.rs` → `a_linha_registra_as_condicoes_e_o_placar_de_cada_nivel`, `sem_vitoria_o_nivel_vencido_e_nulo_e_aspas_sao_escapadas`, `converte_o_instante_para_a_data`; `motor/src/regua/comando.rs` → `mede_relata_e_acrescenta_ao_historico`, `sem_adversario_nada_vai_para_o_historico`, `avisa_quando_nao_consegue_gravar_o_historico` ✅
- R10: as partidas ficam salvas em PGN em `dados/partidas/vN/` (fora do git), uma por arquivo (`nivel-03-partida-07.pgn`), assim que terminam, para rever no PyChess, inclusive a da primeira vitória. Os lances vão na notação algébrica padrão do PGN, com as letras do inglês (K, Q, R, B, N), que é o que o formato exige
  - De onde vem: o desejo de ver a evolução; retomado em 2026-11-14, na etapa "medir melhor" da decisão 0018
  - Exemplo: o mate do louco perdido de brancas → `1. f3 e5 2. g4 Qh4# 0-1`
  - Como verificar: `motor/src/regras/san.rs` → `peao_e_peca_simples`, `capturas_de_peca_de_peao_e_en_passant`, `roques`, `promocao_xeque_e_mate`, `desempata_pela_coluna_pela_fileira_e_pelas_duas`; `motor/src/regua/pgn.rs` → `escreve_o_mate_do_louco`, `de_pretas_e_com_empate`; `motor/src/regua/comando.rs` → `retoma_com_a_semente_guardada_e_apaga_o_andamento` ✅
- R11: um **relatório** gerado a partir do histórico: `python3 -m ferramentas` grava `relatorios/relatorio.html` (fora do git), com o nível vencido de cada versão pelas duas regras de subida, a duração média das partidas e a tabela com cada medição. Página sem nada de fora, com modo escuro e o valor de cada coluna ao passar o mouse
  - De onde vem: a visão do projeto ("relatórios, gráficos etc."); retomado em 2026-11-14 (decisão 0018)
  - Exemplo: v9 → nível 2 pela regra nova, 3 pela antiga, 28,9 lances por partida
  - Como verificar: `ferramentas/testes/test_relatorio.py` (8 testes; `python3 -m ferramentas testes` mede a cobertura) ✅
- R12: a régua roda com um comando só: `peao medir v0`
  - Como verificar: `motor/tests/regua.rs` → `mede_a_v0_contra_um_motor_uci_e_registra_no_historico` (com o próprio Peão como adversário UCI), `explica_quando_o_pedido_esta_errado`; `motor/src/regua/comando.rs` → `le_a_versao_e_o_numero_de_partidas`, `explica_o_que_esta_errado_no_pedido` ✅

- R15: **duelo entre versões:** `peao duelo vA vB [pares]` joga pares de partidas entre duas versões (20 pares, 40 partidas, se não disser). Cada par começa com 4 meios-lances sorteados, e A joga uma partida de cada cor. O relato termina com o placar de A, a fração dos pontos, a diferença de força estimada em pontos Elo com a margem de 95% e o veredito: "A é mais forte", "A é mais fraca" ou "pode ser sorte". O duelo só mede: nenhuma versão aprende com ele
  - De onde vem: decisão 0018 (etapa "medir melhor"); com 10 partidas por nível, quase toda diferença entre versões "pode ser sorte"
  - Exemplo: 30 vitórias, 10 empates e 10 derrotas → 70% dos pontos → "A é mais forte"; 6 vitórias e 4 derrotas → "pode ser sorte"
  - Como verificar: `motor/src/regua/duelo.rs` → `a_abertura_e_sorteada_legal_e_repetivel`, `segue_a_abertura_e_depois_pensa`, `o_placar_e_da_versao_a`, `o_rival_sem_lance_perde`, `so_afirma_quando_o_acaso_nao_explica`, `a_diferenca_segue_os_pontos`, `relata_o_duelo_inteiro`, `relata_cada_partida`; `motor/src/regua/comando.rs` → `le_o_pedido_de_duelo`, `duela_e_relata`; `motor/src/principal.rs` → `com_o_argumento_medir_mede_uma_versao` ✅
- R13: a medição **pode ser retomada**: cada partida terminada fica salva em `dados/andamento-vN.txt`. Rodar o mesmo `peao medir vN` continua da partida seguinte, com a mesma semente. Se o commit ou o número de partidas mudou, o arquivo não vale, e a medição recomeça. Ao registrar no histórico, o arquivo é apagado
  - De onde vem: o usuário, em 2026-11-07: "o problema é ficar com o pc ligado durante 6 horas ou mais"
  - Exemplo: desligar o PC no nível 4, partida 6; ao medir de novo, ela joga a partida 7 do nível 4, e o placar conta as 6 anteriores
  - Como verificar: `motor/src/regua/andamento.rs` → `le_de_volta_o_que_guardou`, `outro_commit_recomeca`, `outro_numero_de_partidas_recomeca`, `uma_linha_cortada_no_meio_e_ignorada`; `motor/src/regua/medicao.rs` → `nao_joga_de_novo_a_partida_ja_guardada`; `motor/src/regua/comando.rs` → `retoma_com_a_semente_guardada_e_apaga_o_andamento` ✅
- R14: as partidas de um nível são jogadas **ao mesmo tempo**, 3 por vez, cada uma com o seu Stockfish, sem mudar as condições de cada partida (nível, tempo por lance, cor e semente). O total é o mesmo: N partidas por nível
  - De onde vem: o mesmo pedido do R13. O processador tem 4 núcleos, e cada partida usa um por vez (ela e o Stockfish se alternam), então 3 partidas cabem sem disputar núcleo
  - Exemplo: as partidas 1, 2 e 3 do nível 1 começam juntas; o placar é o mesmo que seria jogando uma por vez
  - Como verificar: `motor/src/regua/medicao.rs` → `as_partidas_se_dividem_entre_os_adversarios`, `a_falha_de_um_adversario_interrompe_a_medicao` ✅
- R16: **duelo rápido:** `peao rapido vA vB` é o duelo do R15 com **100 ms por lance** para cada versão, pelo relógio de verdade, e **para em 10 minutos**: depois de 9 minutos nenhuma partida nova começa, e as que estão em jogo terminam. O relato começa dizendo o ritmo e termina como o do R15 (placar, fração dos pontos, diferença de força com a margem e o veredito)
  - De onde vem: decisão 0019, do usuário: "tempo de espera de no máximo 10 minutos"
  - Exemplo: v15 contra v14 joga umas 90 partidas em 10 minutos e diz "A é mais forte", "A é mais fraca" ou "pode ser sorte"
  - Limite: as versões até a v10 não obedecem ao relógio (pensam pelo orçamento de posições)
  - Como verificar: `motor/src/regua/duelo.rs` → `com_prazo_cada_lance_tem_o_seu_tempo`, `para_de_comecar_partidas_na_hora_marcada`; `motor/src/regua/comando.rs` → `le_o_pedido_de_duelo_rapido`, `duela_rapido_e_relata`; `motor/src/principal.rs` → `com_o_argumento_medir_mede_uma_versao`
- R17: o duelo rápido **guarda as partidas** em `dados/duelos/rapido-vA-vB.txt`, uma linha por partida, no mesmo formato do andamento (R13): resultado de A, motivo, cor de A e os lances. Um duelo novo entre as mesmas versões substitui o arquivo
  - De onde vem: decisão 0019 ("ver a evolução em jogadas"): para conferir os lances, é preciso guardá-los
  - Como verificar: `motor/src/regua/andamento.rs` → `le_as_partidas_guardadas`; `motor/src/regua/duelo.rs` → `devolve_cada_partida_jogada`; `motor/src/regua/comando.rs` → `duela_rapido_e_relata`
- R18: **qualidade das jogadas:** `peao conferir vA vB` lê as partidas do R17 e pede ao Stockfish, com força total e **profundidade 10**, a nota de cada posição, do ponto de vista de quem tem a vez, limitada a ±1000 centipeões (mate conta como ±1000). A **perda** de um lance é quanto a nota de quem jogou caiu: `max(0, nota antes + nota depois)`, porque a nota depois é do adversário. Os 4 meios-lances sorteados da abertura não contam. Para cada versão, o relato dá a **perda média por lance**, os **erros** (perda de 100 a 299) e os **erros graves** (perda de 300 ou mais) por partida. 4 Stockfish trabalham ao mesmo tempo, e depois de 9 minutos nenhuma partida nova é conferida. O Stockfish só confere: a nota dele nunca treina a IA (decisão 0018)
  - De onde vem: decisão 0019, do usuário: "ver a evolução em jogadas"
  - Exemplo: "v15: 37,9 centipeões perdidos por lance · 6,5 erro e 1,0 erro grave por partida (4582 lances)"
  - Limites: os limites de erro (100 e 300) e a profundidade 10 são nossos; a profundidade 10 do Stockfish joga muito mais forte que o Peão, o bastante para servir de juiz
  - Como verificar: `motor/src/regua/conferencia.rs` → `le_a_nota_do_stockfish`, `o_mate_vale_o_limite`, `a_perda_e_a_queda_da_nota_de_quem_jogou`, `a_abertura_sorteada_nao_conta`, `separa_os_lances_de_cada_versao`, `relata_a_qualidade_de_cada_versao`, `para_de_conferir_na_hora_marcada`; `motor/src/regua/motor_externo.rs` → `pede_a_nota_na_profundidade_dez`; `motor/src/regua/comando.rs` → `le_o_pedido_de_conferencia`, `confere_e_relata`
- R19: **os erros graves:** `peao erros vA vB` confere as partidas do duelo rápido como o R18 e, para cada lance **de A** que perdeu 300 centipeões ou mais, pergunta ao Stockfish (profundidade 10) o melhor lance antes do erro e a melhor resposta depois dele. Cada erro sai numa linha com a partida, o número do lance, o lance jogado e o melhor (em notação de xadrez), a resposta que pune, a perda e a posição em FEN, e ganha um **tipo**, dado pelas regras do próprio Peão: **"deixou peça"** (a resposta que pune é uma captura), **"levou xeque"** (a resposta dá xeque, sem captura), **"trocou mal"** (o lance errado foi uma captura) ou **"outro"**. O relato termina com quantos erros de cada tipo. Os erros vão também para `dados/erros/vA-vB.txt`. O Stockfish só aponta: nada disso treina a IA (decisão 0018)
  - De onde vem: o erro grave de cerca de 1 por partida, que não muda da v14 à v18; o usuário, em 2026-12-02, aprovou começar por ele ("pode ser")
  - Exemplo: "Partida 12, lance 23 de pretas: jogou Cxe4, o melhor era Td8; a resposta Bxe4 pune; perdeu 340 · deixou peça"
  - Como verificar: `motor/src/regua/erros.rs` → testes a escrever junto com o código
- R20: **o duelo rápido com um núcleo por versão:** desde 2026-12-05, o `peao rapido vA vB` do R16 joga cada versão com **um núcleo só** e **8 partidas ao mesmo tempo**, uma por linha de execução do notebook. Os 100 ms por lance e a parada em 10 minutos não mudam. O relato começa dizendo também "um núcleo por versão, 8 partidas ao mesmo tempo"
  - De onde vem: decisão 0021; com cerca de 80 partidas e margem de ±67, os ganhos da v22 e da v23 davam "pode ser sorte"
  - Exemplo: v23 contra v21 joga umas 335 partidas em 10 minutos e dá +78 ± 33, "A é mais forte"
  - Limite: o duelo mede a diferença entre as duas versões, não a força no jogo, onde elas usam os 4 núcleos; os duelos rápidos até a v23 foram medidos do jeito antigo
  - Como verificar: `motor/src/versoes.rs` → `toda_versao_tem_a_forma_de_um_nucleo`; `motor/src/regua/comando.rs` → `o_duelo_rapido_usa_cada_versao_com_um_nucleo`, `duela_rapido_e_relata`
- R21: **os duelos no relatório:** o relatório do R11 ganha a parte "Duelos: cada versão contra a anterior", lida de `relatorios/duelos.jsonl` (um duelo por linha, acrescentado a cada versão medida, com placar, diferença, margem, a conferência do Stockfish e a régua usada). Quatro gráficos: a diferença de cada versão com a margem (barra azul ganhou, vermelha perdeu, clara quando pode ser sorte), a força acumulada seguindo contra quem cada uma jogou, os centipeões perdidos por lance e os erros graves por partida; e a tabela com os números
  - De onde vem: o pedido do usuário em 2026-12-07 ("criar um relatorio com graficos mostrando os nossos numeros de cada versão")
  - Exemplo: a v26 aparece como barra vermelha, −68 ± 34, "mais fraca", e a força acumulada cai de +482 para +414
  - Site (decisão 0025): a página é publicada em https://irlamfernandes.github.io/peao-chess-ia/ a cada push, com destaques no topo (última versão fechada, força acumulada, último duelo, centipeões por lance), e mostra só as **versões fechadas**: a mais nova de `versoes/` está em ajuste e fica de fora. As duas fases têm cores diferentes em todos os gráficos: **laranja para o bot** (até a v16, regras escritas à mão) e **azul para a IA** (da v17 em diante, aprende jogando), com a linha tracejada "A virada: de bot para IA" antes da v17, a legenda em cada gráfico, a coluna "Fase" na tabela e o cartão "A IA desde a virada"
  - Como verificar: `ferramentas/testes/test_duelos.py` (11 testes) e `ferramentas/testes/test_relatorio.py` → `TestComOsDuelos`, `TestSoAsFechadas` ✅
- R22: **os duelos somados:** `python3 -m ferramentas somar ARQUIVOS...` lê as linhas "vA contra vB: N vitórias, N empates, N derrotas" de cada arquivo, soma os placares de cada par e relata, numa linha por par, os pontos, a diferença e a margem com a mesma conta do R16. A rodada da nuvem joga um duelo a cada dois ciclos e soma todos no resumo
  - De onde vem: decisão 0026, do usuário: "deixar no actions rodando versão atual contra a versão antiga como um loop"
  - Exemplo: dois duelos v29 × v28 de −5 ± 32 (122 vitórias, 89 empates, 127 derrotas) somados dão −5 ± 23: a mesma diferença, com a margem menor
  - Limite: só soma duelos com a mesma régua (100 ms por lance, um núcleo por versão)
  - Como verificar: `ferramentas/testes/test_somar_duelos.py` (8 testes) ✅
## Limites

- O Stockfish com força limitada tem sorteio interno, sem semente que possamos fixar. Repetir uma medição pode dar placares um pouco diferentes.
- Com 10 partidas, **uma vitória pode ser sorte**. Por isso, quando a IA começar a vencer, a próxima etapa é aumentar N e medir porcentagens com margem de erro ("começar a medir em tantas partidas"), numa ficha nova.

## Hipótese

- v0 e v1: **nenhuma vitória no nível 1** (10 derrotas). A v1 deve durar mais lances que a v0, porque não entrega peças de graça e aproveita as que o adversário deixa soltas.

## Decisão técnica que acompanha esta ficha

A régua é escrita **em Rust, dentro do motor**, e não em Python como dizia a decisão 0002 para as
ferramentas. O juiz das partidas precisa das regras do xadrez, que só existem no motor. Fazer em
Python exigiria reescrever as regras ou criar um juiz à parte. Se a ficha for aprovada, isso vira
uma decisão nova, que substitui a 0002 nesse ponto.
