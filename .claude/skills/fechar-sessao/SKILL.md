---
name: fechar-sessao
description: Encerra a sessão de trabalho do projeto Peão. Roda os testes, pede a revisão do subagente revisor, atualiza o diário e o roteiro, e faz o commit. Use quando o usuário quiser encerrar ou salvar o progresso.
disable-model-invocation: true
---

# Fechar a sessão

1. **Testes:** rode todas as suítes (harness e, se existir, `cargo test`). Se algo falhar, pare e conserte primeiro com `/tdd`.
2. **Revisão:** peça ao subagente `revisor` que revise as mudanças desde o último commit. Corrija o que for violação de regra. Leve ao usuário o que for opinião.
3. **Diário:** acrescente ao **final** de `docs/DIARIO.md` uma entrada `## AAAA-MM-DD` com:
   - **Feito:** o que foi implementado (comportamentos, não arquivos);
   - **Decisões:** as fichas criadas em `docs/decisoes/`, se houver;
   - **Próximo passo:** uma frase concreta, para a próxima sessão começar por ela.
4. **Roteiro:** atualize a seção "Agora" de `docs/ROTEIRO.md` (fase, próximo passo, bloqueios) e marque `[x]` as fases cujo critério de pronto foi cumprido.
5. **Commit:** mostre ao usuário o `git status` e a mensagem proposta (em português, no imperativo, dizendo o porquê). Commite depois da confirmação. O hook roda os testes de novo antes.
