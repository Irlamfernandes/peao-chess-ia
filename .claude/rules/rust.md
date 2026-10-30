---
paths:
  - "**/*.rs"
  - "**/Cargo.toml"
---

# Regras para Rust (motor)

- **Workspace na raiz:** o `Cargo.toml` da raiz é o marcador que faz o hook rodar `cargo test`.
- **Testes de unidade** num módulo `#[cfg(test)] mod testes` no fim de cada arquivo. **Integração** em `tests/`.
- **Sem crates externos** de xadrez ou de aprendizado de máquina (decisão 0005). Qualquer crate novo precisa de decisão registrada.
- Sem `unwrap()`, `expect()` ou `panic!` fora dos testes: use `Result` com tipos de erro próprios.
- **Tipos fortes:** newtypes para `Casa`, `Lance` etc. Nada de `u8` solto representando conceitos do domínio.
- Prefira **métodos em enums** e tabelas constantes (`const`) a `match` gigantes espalhados.
- `cargo fmt` e `cargo clippy -- -W clippy::pedantic -W clippy::cognitive_complexity` sem avisos.
- Nomes em português (`snake_case` para funções, `CamelCase` para tipos) e documentação `///` em português.
- O ponto de entrada (`main.rs`) só liga as peças. A lógica fica em módulos testados.
