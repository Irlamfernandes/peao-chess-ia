# 0008. Cobertura de 100%, medida e não só presumida

- **Data:** 2026-10-29
- **Situação:** aceita

## Contexto

Com TDD bem feito, a cobertura tende a 100%: todo código nasce para fazer um teste passar.
Mas basta um descuido (um ramo a mais, um método de Null Object nunca chamado) para
aparecer código sem teste sem ninguém notar. Na primeira medição do harness, isso aconteceu:
um método do Null Object não tinha teste.

## Decisão

- **100% de cobertura de linhas é obrigatório**, e a medição o confirma.
- Python: o medidor do harness é feito do zero com `sys.monitoring` (`python3 .claude/harness`). Os hooks de parada e de commit o executam.
- Rust: quando o motor existir, a cobertura será medida com uma ferramenta de desenvolvimento (ex.: `cargo-llvm-cov`). Ela exige decisão própria, pois é externa, mesmo não fazendo parte da IA.

## Consequências

- Linha sem teste bloqueia o commit, e o relatório aponta o arquivo e a linha.
- Os corpos de assinatura (`...` em Protocols) não contam como código.
