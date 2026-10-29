# Convenções do projeto Peão

- Converse e escreva código em português (nomes, comentários, docstrings, mensagens).
- TDD: escreva o teste antes da implementação; `make verificar` precisa passar antes de commitar.
- Complexidade ciclomática máxima de 5 por função (ruff C901). Prefira funções pequenas e dados imutáveis (`@dataclass(frozen=True)`).
- Python sem dependências de execução; pytest e ruff só como dependências de desenvolvimento.
- `versoes/` e `relatorios/historico.jsonl` só recebem acréscimos: nunca reescreva versões ou avaliações antigas.
- Toda melhora de força deve vir de uma nova versão de conhecimento (`peao versao nova`) seguida de avaliação registrada.
