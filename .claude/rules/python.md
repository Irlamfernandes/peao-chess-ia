---
paths:
  - "**/*.py"
---

# Regras para Python (ferramentas e harness)

- **Só a biblioteca padrão.** Qualquer pacote externo precisa de decisão registrada (decisão 0005).
- Testes com **`unittest`** (padrão), em arquivos `test_<nome>.py`.
- `from __future__ import annotations` e type hints em tudo.
- Dados como `@dataclass(frozen=True)`. Comportamento variável como Protocol + implementações (Strategy).
- Prefira `map`, `filter` e tabelas de despacho a laços com `if`, quando ficar legível.
- Docstring em português em todo módulo, classe e função pública.
