# TDD: sem teste, não tem código

Vale para todo código do projeto, inclusive o próprio harness.

## O ciclo (sempre nesta ordem)

1. **Vermelho:** escreva **um** teste para o próximo comportamento. Rode e **veja falhar pelo motivo certo** (falta da função, valor errado), não por erro de digitação.
2. **Verde:** escreva o **mínimo** de código para passar. Nada além do que o teste pede.
3. **Refatorar:** com tudo verde, melhore nomes, remova duplicação e reduza a complexidade. Rode de novo.
4. Repita. Passos pequenos.

## Como escrever bons testes

- **Um comportamento por teste**, com nome que descreve o comportamento em português: `test_bispo_nao_atravessa_pecas`, e não `test_bispo_2`.
- Estrutura **Prepara / Age / Confere**, separada por linhas em branco.
- Testes **rápidos, determinísticos e isolados**: sem rede, sem relógio real, sem ordem entre testes. Dependências entram por injeção.
- **Bug encontrado → primeiro um teste que o reproduz**, depois a correção.
- **Nunca apague, pule ou enfraqueça um teste para ele passar.** Se o teste está errado, diga ao usuário por quê.
- Teste comportamento público, não detalhes internos.

## Cobertura: 100%, medida

TDD bem feito leva a 100% de cobertura, e a medição confirma (decisão 0008). Linha sem
teste bloqueia o commit. Se o medidor apontar uma linha, escreva o teste que faltou. Não
apague a linha só para fechar a conta, a menos que ela seja realmente código morto.

## Testes não se enfraquecem

Apagar um teste ou marcá-lo para pular (`skip`, `#[ignore]`) faz o hook **pedir a
confirmação do usuário**. Explique o porquê ao pedir.

## Convenções que o hook fiscaliza

| Linguagem | Para editar `x` | É preciso existir antes |
|---|---|---|
| Python | `x.py` | `test_x.py` em algum lugar do projeto |
| Rust | `x.rs` | módulo `#[cfg(test)]` no arquivo, ou `tests/x.rs` |

Isentos: tudo dentro de `testes/` ou `tests/`, e também `__init__.py`, `__main__.py`, `conftest.py`, `main.rs`, `lib.rs` e `mod.rs`. Esses só ligam as peças e não podem ter lógica.
