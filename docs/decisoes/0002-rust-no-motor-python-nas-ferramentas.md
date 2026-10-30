# 0002. Rust no motor, Python nas ferramentas

- **Data:** 2026-10-29
- **Situação:** aceita

## Contexto

O usuário pediu "a melhor linguagem", sem limite de quantidade. A força de um motor de
xadrez depende muito da velocidade: mais posições por segundo dão mais profundidade
de busca, e mais profundidade dá mais Elo.

## Decisão

- **Rust** para o motor: regras, geração de lances, busca, avaliação e protocolo UCI.
- **Python** para as ferramentas ao redor: laboratório de avaliação, relatórios e harness.

## Consequências

- Motor rápido, com tipos fortes e testes embutidos (`#[cfg(test)]`).
- Duas linguagens, com convenções de teste diferentes (a guarda do TDD conhece as duas).
- A comunicação entre as partes passa pelo protocolo UCI e por arquivos de dados.

## Alternativas consideradas

- **Tudo em Python:** de 10 a 50 vezes mais lento na busca, teto de força bem menor.
- **C++:** tão rápido quanto, mas mais fácil de errar com memória.
