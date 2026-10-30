# 0011. Cobertura do Rust com cargo-llvm-cov

- **Data:** 2026-10-30
- **Situação:** aceita (aprovada pelo usuário)

## Contexto

A decisão 0008 exige 100% de cobertura medida. No Python o medidor é feito do zero. No
Rust, medir cobertura exige instrumentar o compilador, o que seria um projeto à parte.

## Decisão

- Usar o **`cargo-llvm-cov`** como ferramenta de desenvolvimento para medir a cobertura do motor.
- Ele **não faz parte da IA**: não é dependência no `Cargo.toml`, só roda os testes medindo.
- A suíte do motor nos hooks roda `cargo llvm-cov --workspace --fail-under-lines=100`. Abaixo de 100%, o commit é bloqueado.
- A instalação é feita pelo usuário (a guarda de comandos bloqueia `cargo install` vindo do Claude):
  `rustup component add llvm-tools-preview && cargo install cargo-llvm-cov`

## Consequências

- O motor tem a mesma garantia de cobertura do harness desde o primeiro arquivo.
- Sem o `cargo-llvm-cov` instalado, a suíte do motor falha e avisa que o comando não foi encontrado.

## Alternativas consideradas

- **Medidor próprio para Rust:** coerente com o "do zero", mas desvia o foco da IA por muito tempo.
- **Só `cargo test`, sem medir:** contraria a decisão 0008.
