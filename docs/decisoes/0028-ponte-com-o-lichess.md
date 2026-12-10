# 0028. A ponte com o Lichess: conta de bot e programa nosso

- **Data:** 2026-12-10
- **Situação:** aceita

## Contexto

O usuário quer ver o Peão jogando contra pessoas e outros bots, e criou uma conta no Lichess. As
regras do Lichess proíbem ajuda de programa numa conta pessoal; um motor só pode jogar numa
**conta de bot**, que joga pela API de bots e nunca mais volta a ser conta humana. Existe um
programa pronto para isso (o `lichess-bot`, em Python), mas ele traz dependências de fora, e o
projeto é feito do zero (decisão 0005, regra 4). Nas palavras do usuário: "criei uma conta no
linchess, como eu coloco nossa IA la?" e, quando eu ia deixar a ponte para depois da v39, "faz
antes da 39". Depois, quando eu sugeri que ele mesmo desafiasse o Peão: "mas não quero jogar
contra minha propria IA".

## Decisão

A conta **Peao_IA** virou conta de bot (2026-12-10, pelo próprio usuário, com uma chave só com a
permissão `bot:play`). A ponte é **nossa**, em Python puro, só com a biblioteca padrão:
`python3 -m ferramentas lichess [versão]` (sem versão, a mais forte medida, hoje a v38).

- **O Peão vai atrás de partidas:** livre, ele desafia para uma **blitz 3+2 valendo nota** um
  bot sorteado entre os 10 online de nota de blitz firme mais perto da dele. Enquanto a nota do
  Peão é provisória, vale o **desempenho nas últimas 20 partidas** (média dos adversários mais
  400 × (vitórias − derrotas) / partidas): o Lichess começa as contas de bot em 3000 provisório,
  e ganhando de bots de 1400 essa nota não sai do lugar (17 vitórias em 17 partidas, e ela foi
  só a 3003). Recusado o desafio, ou
  acabada a partida, desafia outro. Desafiar pessoas não: as regras do Lichess só toleram bot
  desafiando bot.
- **E aceita quem o desafiar:** xadrez normal com relógio, de bullet a clássico; recusa
  variantes, correspondência e partida sem relógio. O desafio criado pela própria conta (por
  quem está logado nela no site) fica como está.
- `ferramentas/lichess.py`: essas regras, sem rede, mais de quem é a vez e a tradução do estado
  do Lichess para o `position` e o `go` do UCI.
- `ferramentas/ponte_lichess.py`: os adaptadores: a API (fluxos de JSON e POST), o motor por UCI
  num processo aberto e o laço que atende os acontecimentos, uma partida por vez.
- A chave fica em `~/.config/peao/lichess-token` (permissão 600), fora do repositório, e nunca é
  impressa.

## Consequências

- Para o Peão jogar, o notebook (ou outra máquina com o motor compilado) precisa ficar ligado com
  a ponte rodando.
- Enquanto joga uma partida, os desafios novos esperam; os que expiram nesse meio-tempo se perdem.
- Um desafio pode sumir sem o Lichess avisar (aconteceu com o maia9 na primeira hora). Por isso um
  **vigia** confere a cada minuto se o Peão está em partida; livre em duas conferências seguidas,
  desafia outro. Ele olha só as partidas em andamento: a lista de desafios pendentes pede uma
  permissão a mais na chave (`challenge:read`).
- A nota do Peão no Lichess vira mais uma medida de força, de fora, mas não substitui a régua.
- As partidas do Lichess são só para ver e jogar; não viram dado de treino nem medição de versão
  (a régua continua a da decisão 0010).
- Para rodar a ponte sem o notebook, por exemplo na nuvem, é preciso uma decisão nova (a chave
  teria de virar um segredo do repositório).

## Alternativas consideradas

- **`lichess-bot` (o programa oficial):** traz pacotes de fora (`requests`, `chess` e outros), contra
  a regra 4.
- **Jogar na conta pessoal:** proibido pelas regras de jogo limpo do Lichess.
- **Rodar a ponte na nuvem do GitHub:** os jobs duram no máximo 6 horas e já são usados para o
  autojogo (decisão 0027); fica para depois, se o usuário quiser.
