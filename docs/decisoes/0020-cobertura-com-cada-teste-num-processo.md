# 0020. Cobertura com cada teste num processo próprio

- **Data:** 2026-12-05
- **Situação:** aceita

## Contexto

O usuário perguntou: "não da para fazer todas as verificações em no maximo 10 minutos?". A medição
da cobertura do motor (decisão 0011) levava 28 minutos, embora os 483 testes rodem em 21 segundos
sem ela. Isso estourava o ciclo de 10 minutos (decisão 0019) e o tempo-limite de 600 segundos do
hook. A causa: o `cargo llvm-cov` roda os testes de cada binário como threads de um processo só,
e todos incrementam os mesmos contadores da cobertura nas funções quentes da busca e da nota. A
disputa por esses contadores entre os núcleos multiplicava o custo da instrumentação.

## Decisão

A suíte do motor passa a rodar `guardiao/cobertura_do_motor.py`. Ele compila os testes
instrumentados (pelo `cargo llvm-cov show-env`) numa pasta própria, `target/cobertura`, roda cada
teste no seu processo, um por núcleo ao mesmo tempo, e gera o relatório do `cargo llvm-cov` com a
mesma regra: 100% das linhas, sem o `main.rs`.

## Consequências

- Todas as verificações (harness, formatação, clippy, testes e cobertura do motor) levam **8 min 22 s**
  com a compilação instrumentada feita do zero, contra cerca de 29 minutos antes.
- A compilação instrumentada fica guardada e não troca de lugar com a compilação normal.
- A regra dos 100% e o que fica de fora da conta não mudaram.
- Um teste novo muito pesado na busca volta a pesar cerca de 16 vezes sob a instrumentação: os testes
  da busca devem continuar pequenos.

## Alternativas consideradas

- **`cargo llvm-cov` com `--test-threads=1`:** sem disputa, mas os testes rodam em fila, cerca de 9
  minutos só para eles.
- **cargo-nextest (um processo por teste):** faz o mesmo, mas é uma ferramenta a instalar, fora do
  que o harness permite.
- **Diminuir os testes pesados quando a cobertura roda:** enfraqueceria os testes da busca.
