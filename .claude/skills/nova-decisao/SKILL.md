---
name: nova-decisao
description: Registra uma decisão de arquitetura ou de rumo do projeto Peão como ficha numerada em docs/decisoes/. Use quando uma escolha importante for tomada (linguagem, biblioteca, formato, arquitetura, mudança de regra) ou quando uma decisão antiga for substituída.
argument-hint: "[título da decisão]"
---

# Registrar uma decisão

Decisão: $ARGUMENTS

1. Liste `docs/decisoes/` e use o **próximo número** com 4 dígitos (`0006`, `0007`, ...).
2. Copie a estrutura de `docs/decisoes/MODELO.md` para `NNNN-titulo-em-kebab-case.md`.
3. Preencha **contexto, decisão, consequências e alternativas**, de forma curta e direta. Use as palavras do usuário quando a decisão vier dele.
4. Se ela **substitui** uma decisão antiga: **não edite a antiga** (o hook bloqueia). Escreva na nova "Substitui a NNNN" e explique o porquê.
5. Se a decisão muda uma regra, atualize de forma coerente a **rule** (`.claude/rules/`), a **skill** e o **hook** afetados, e também o `CLAUDE.md`, se for inegociável.
6. Se a decisão responde a uma "Pergunta em aberto" do `docs/ROTEIRO.md`, remova a pergunta de lá.
