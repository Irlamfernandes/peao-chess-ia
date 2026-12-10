# Como ver o Peão jogando

São duas janelas: o **jogo** (qualquer programa de xadrez que aceite motor externo UCI)
e o **painel do Peão**, onde a IA conta os lances (decisão 0012).

## 1. Compilar

```bash
cargo build --release
```

O programa fica em `target/release/peao` (caminho completo: rode `realpath target/release/peao`).

## 2. Abrir o painel

Num terminal, deixado ao lado do jogo:

```bash
./target/release/peao painel
```

Ele mostra `Painel do Peão: esperando a partida...` e, a cada lance, uma linha nova:

```
══════════ Nova partida ══════════
Lance 1 · Adversário (brancas): Peão de e2 para e4
Lance 1 · Eu (pretas): Cavalo de g8 para f6
```

## 3. Cadastrar o Peão no jogo

No jogo, procure algo como **"Motores" → "Novo motor" / "Instalar motor UCI"** e aponte para
o arquivo `target/release/peao`. O nome que aparece é **Peao v0**. Depois, comece uma partida
contra ele (ou ponha o Peão contra o computador do jogo, num nível escolhido).

O jogo e o painel se encontram pelo arquivo `peao-painel.txt`, na pasta temporária do sistema.
Para usar outro arquivo, defina a variável `PEAO_PAINEL` com o mesmo caminho nos dois.

### Jogar com outra versão

O jogo usa a versão mais recente (hoje a v27, também a mais forte). Para escolher outra (por
exemplo, a v25, para comparar), crie um arquivo `peao-v25.sh` ao lado do programa e cadastre esse arquivo no jogo:

```bash
#!/bin/sh
PEAO_VERSAO=v25 exec "$(dirname "$0")/target/release/peao" "$@"
```

Depois, `chmod +x peao-v25.sh`. O nome que aparece no jogo passa a ser **Peao v25**.

## Testado no Ubuntu: PyChess + Stockfish

```bash
sudo apt install pychess stockfish
```

No PyChess: **Editar → Motores → Novo** e escolher `target/release/peao`. Depois, **Jogo → Novo jogo**
com **Peao v0** de um lado e **stockfish** do outro.

**Desligue o livro de aberturas do PyChess** (Preferências → profundidade máxima do livro = 0, ou
`book_depth_max = 0` em `~/.config/pychess/config`, com o PyChess fechado). Sem isso, o PyChess joga
os 13 primeiros meios-lances **no lugar dos motores**: o Peão só entra no lance 7, depois de um
começo que ele não sabe fazer. Isso seria informação de fora (regra 6) e inflaria a medição.

## No Lichess (decisão 0028)

O Peão joga na conta de bot **Peao_IA** (https://lichess.org/@/Peao_IA). A chave da conta fica
em `~/.config/peao/lichess-token`, nunca no repositório. Com o motor compilado (passo 1):

```bash
python3 -m ferramentas lichess        # joga com a versão mais forte (hoje a v38)
python3 -m ferramentas lichess v27    # ou com outra versão
```

Enquanto o comando estiver rodando, o Peão desafia sozinho, para uma blitz 3+2 valendo nota, um
bot online de nota parecida; recusado o desafio ou acabada a partida, desafia outro. Também
aceita quem o desafiar (xadrez normal com relógio, de bullet a clássico). Joga uma partida por
vez e mostra o endereço de cada uma no terminal; as partidas e a nota ficam no perfil. Ctrl+C
para parar.

Para desafiá-lo de uma conta pessoal (nunca logado na própria Peao_IA):
https://lichess.org/?user=Peao_IA#friend, com "Tempo real".

## O site com a evolução (decisão 0025)

https://irlamfernandes.github.io/peao-chess-ia/ mostra os gráficos de cada versão: a diferença contra
a anterior, a força acumulada, os centipeões por lance e os erros graves. Ele se atualiza sozinho a
cada push que mexe em `relatorios/`, `versoes/` ou `ferramentas/`, e mostra **só as versões
fechadas**: a mais nova de `versoes/` está em ajuste e entra no site quando a seguinte for criada.
Para ver a mesma página no notebook: `python3 -m ferramentas` e abra `relatorios/relatorio.html`.

## Ver a evolução em até 10 minutos (decisão 0019)

Na raiz do projeto, depois de compilar:

```bash
./target/release/peao rapido v15 v14     # duelo rápido: 100 ms por lance, para em 10 minutos
./target/release/peao conferir v15 v14   # o Stockfish confere os lances desse duelo (uns 3 minutos)
```

- O **duelo rápido** diz o placar de A contra B e se a diferença é real ou "pode ser sorte". As
  partidas ficam em `dados/duelos/rapido-v15-v14.txt`.
- A **conferência** dá, para cada versão, quantos centipeões ela perde por lance em média e
  quantos erros (perda de 100 a 299) e erros graves (300 ou mais) faz por partida. Menos é
  melhor. O Stockfish só confere: a nota dele nunca ensina a IA.
- **Aprender com a experiência (v16 em diante):**

  ```bash
  ./target/release/peao autojogo v16   # 10 minutos: ela joga contra ela mesma e guarda as posições
  ./target/release/peao ajustar v16    # até 3 minutos: ajusta os pesos pelo resultado das partidas
  ```

  As posições se acumulam em `dados/autojogo/`; os pesos novos ficam num arquivo novo a cada ajuste,
  `dados/ajuste/v16-<hora>.txt` (nunca por cima de um anterior), e viram a versão seguinte, medida pelo duelo rápido contra a anterior.
- **Autojogo contínuo no GitHub (decisões 0023, 0024, 0026 e 0027):** a cada 6 horas, e sempre que um push
  muda o motor, o GitHub Actions compila a `main` e faz autojogo da versão mais recente em 4 jobs paralelos, por
  umas 4 horas e meia cada (uns 8 milhões de posições por rodada). Quando a versão é nova (push ou disparo manual),
  um job ao lado mede a mais recente contra a anterior em uns 15 duelos rápidos somados. O treino da rede e o
  ajuste dos pesos ficam no notebook. O resumo aparece na página de cada execução (aba
  **Actions → Autojogo contínuo**). Para trazer os dados para o notebook:

  ```bash
  gh run list --workflow autojogo.yml          # as execuções
  gh run download <número> --dir dados/nuvem/<número>   # as partidas das 4 partes e os duelos
  gh workflow run autojogo.yml                 # começar uma rodada agora
  ```

  Uma versão nova entra sozinha: a rodada em andamento termina no fim do ciclo de 10 minutos
  (guardando o que jogou) e a próxima começa com ela. Os pesos de lá são só candidatos: viram versão no notebook, com ficha e medição.
- A medição longa contra os níveis do Stockfish (`peao medir vN`) leva horas; rode só quando
  quiser, por exemplo à noite. Ela retoma de onde parou.

## O que esperar da v0

Ela só conhece as regras: sorteia um lance legal a cada vez. Deve perder sempre, mas
**nunca** jogar um lance ilegal. É o ponto de partida para medir cada conhecimento novo.
