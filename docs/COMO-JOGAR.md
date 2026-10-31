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

## O que esperar da v0

Ela só conhece as regras: sorteia um lance legal a cada vez. Deve perder sempre, mas
**nunca** jogar um lance ilegal. É o ponto de partida para medir cada conhecimento novo.
