# Peão: IA de xadrez feita do zero

Uma IA de xadrez que começa sabendo só as regras e aprende aos poucos, apenas com os
dados que fornecemos. Cada informação nova vira uma versão medida, para que o progresso
apareça em relatórios e gráficos. Ela pensa como um humano: tenta descobrir o plano do
adversário, explica o lance e confere se acertou.

- Visão: [docs/VISAO.md](docs/VISAO.md)
- Onde estamos: [docs/ROTEIRO.md](docs/ROTEIRO.md)
- Histórico das sessões: [docs/DIARIO.md](docs/DIARIO.md)
- Decisões: [docs/decisoes/](docs/decisoes/)

## Harness: as regras do projeto, garantidas

O projeto é desenvolvido com o Claude Code. As regras vivem em três camadas:

| Camada | Onde | Papel |
|---|---|---|
| **Rules** | `CLAUDE.md`, `.claude/rules/` | O que lembrar sempre (TDD, complexidade, padrões, português) |
| **Skills** | `.claude/skills/` | Como fazer: `/tdd`, `/nova-decisao`, `/nova-versao-conhecimento`, `/fechar-sessao` |
| **Hooks** | `.claude/settings.json` + `.claude/harness/` | O que é garantido automaticamente |
| **Agente** | `.claude/agents/revisor.md` | Revisão das mudanças contra as regras |

### O que os hooks garantem

| Momento | O que acontece |
|---|---|
| Início da sessão | Mostra ao Claude a fase atual do roteiro, a última entrada do diário e o estado do git |
| Antes de editar | **Bloqueia** código sem teste (TDD), alterações em arquivos imutáveis, mudanças no conhecimento da IA sem versão nova e dependências externas não aprovadas |
| Antes de editar | **Pergunta ao usuário** antes de apagar ou pular um teste |
| Antes de um comando | **Bloqueia** instalar pacotes (`pip install`, `cargo add`...): tudo do zero |
| Depois de editar | Mede a complexidade ciclomática e **avisa** toda função acima de 1 |
| Antes do `git commit` | **Bloqueia** o commit com teste falhando ou cobertura abaixo de 100% |
| Ao terminar uma tarefa | **Impede** de encerrar com teste falhando (só bloqueia uma vez, depois avisa) |

Os hooks são escritos em Python, só com a biblioteca padrão, e têm seus próprios testes.
O medidor de cobertura também é feito do zero (`sys.monitoring`):

```bash
python3 .claude/harness      # testes + cobertura (precisa dar 100%)
```

## Como a IA aprende e como é medida

- **Aprende** só com livros e ensinamentos de xadrez que fornecemos, um por versão (decisão 0006).
- **É medida** contra um programa de xadrez externo com níveis de dificuldade (ainda a escolher): até que nível ela vence com o que sabe (decisão 0010).
- Todo o conhecimento fica em `motor/src/conhecimento/`, e só muda com uma versão registrada (decisão 0009).
