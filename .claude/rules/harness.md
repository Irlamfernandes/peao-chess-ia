---
paths:
  - ".claude/**"
---

# Regras para o próprio harness

- O harness segue o mesmo TDD que fiscaliza: teste em `.claude/harness/testes/` antes do código.
- Rodar os testes com a cobertura (precisa dar 100%): `python3 .claude/harness`
- Rodar só os testes, mais rápido: `python3 -m unittest discover -s .claude/harness/testes -t .claude/harness`
- Toda guarda devolve uma lista de `Achado` (vazia = tudo certo) e entra em `GUARDAS_DE_EDICAO` ou `GUARDAS_DE_COMANDO` em `guardiao/ganchos.py`.
- Os hooks nunca podem quebrar a sessão: erros viram mensagens, não exceções.
- Uma regra nova precisa ser coerente em três lugares: a **rule** (o que lembrar), a **skill** (como fazer) e o **hook** (o que é garantido), quando couber.
- Nova suíte de testes no projeto → registre uma `Suite` em `guardiao/verificacao.py`.
- Novo arquivo imutável → acrescente o padrão em `guardiao/guarda_imutavel.py` (com teste).
- Mudanças em `settings.json` só valem depois de abrir `/hooks` ou reiniciar a sessão.
