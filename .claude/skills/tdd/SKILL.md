---
name: tdd
description: Ciclo TDD do projeto Peão (vermelho → verde → refatorar) para implementar qualquer comportamento novo ou corrigir um bug, em Rust ou Python. Use sempre antes de escrever código de produção.
argument-hint: "[comportamento a implementar]"
---

# Ciclo TDD

Comportamento pedido: $ARGUMENTS

Siga **exatamente** esta ordem. Não pule passos, mesmo para mudanças pequenas.

## 1. Entender

- Confira em `docs/ROTEIRO.md` se o comportamento pertence à fase atual. Se não, avise o usuário.
- Quebre em comportamentos pequenos e liste-os. Implemente **um por vez**.

## 2. Vermelho

- Escreva **um** teste para o primeiro comportamento.
  - Python: `test_<modulo>.py`, com `unittest`.
  - Rust: módulo `#[cfg(test)] mod testes` no arquivo (ou `tests/<modulo>.rs`).
- O nome do teste descreve o comportamento em português.
- **Rode e mostre que falha pelo motivo certo.** Se passar de primeira, o teste não testa nada novo: revise.

## 3. Verde

- Escreva o **mínimo** de código para passar. Nada de "já que estou aqui".
- Rode **todos** os testes. Todos verdes.

## 4. Refatorar

- Leia o aviso de complexidade do hook. Toda função acima de 1 → tente reduzir (veja `.claude/rules/codigo-limpo.md`).
- Melhore os nomes, remova duplicação e confira os comentários e docstrings em português.
- Rode os testes de novo. Continua verde.

## 5. Próximo

- Volte ao passo 2 com o próximo comportamento da lista.
- Ao final, resuma para o usuário: os comportamentos implementados, os testes criados e as funções que ficaram acima de 1 (e por quê).
