# Projeto Peão: IA de xadrez feita do zero

Uma IA de xadrez que começa sabendo só as regras e aprende aos poucos, **apenas
com dados fornecidos pelo usuário**, até chegar ao nível mais alto possível. Cada
informação nova vira uma versão, e cada versão é medida, para que a evolução
apareça em relatórios e gráficos. Ela joga pensando como um humano (lê o plano do
adversário, prevê a resposta, explica o lance e confere se acertou), só que rápido.
Visão completa: [docs/VISAO.md](docs/VISAO.md).

## Regras inegociáveis

1. **Sem teste, não tem código.** TDD sempre: vermelho → verde → refatorar. Um hook bloqueia código de produção sem teste. **Cobertura de 100%**, medida. Apagar ou pular teste só com a confirmação do usuário.
2. **Complexidade ciclomática: meta 1 em toda função.** Não há teto, mas cada ponto acima de 1 precisa valer a pena. Um hook mede e avisa a cada edição.
3. **Os melhores padrões de projeto, sempre** que simplificarem (ver `.claude/rules/padroes-de-projeto.md`).
4. **Tudo do zero:** nenhuma biblioteca de xadrez ou de aprendizado de máquina. Um hook bloqueia dependências não listadas em `docs/DEPENDENCIAS.md`.
5. **Português em tudo:** nomes, comentários, docstrings, mensagens, commits e conversa. Os termos de xadrez seguem o `docs/GLOSSARIO.md`.
6. **A IA só aprende com livros e ensinamentos que o usuário fornece**, um por versão, sempre medido contra um adversário externo com níveis de dificuldade (decisão 0010). Nunca adicione conhecimento por conta própria. Todo conhecimento vive em `motor/src/conhecimento/`, e um hook só libera mudanças ali com versão nova.
7. **A história não se reescreve:** versões, avaliações e decisões já registradas são imutáveis (o hook bloqueia). Muda-se criando uma nova.
8. **Só termina com teste verde.** Os hooks rodam os testes ao parar e antes de cada commit.
9. **Passo a passo, documentado e com requisitos.** Todo ensinamento tem ficha no caderno (`docs/ENSINAMENTOS.md`): fonte com página, requisitos numerados (R1, R2...) aprovados pelo usuário e o teste de cada um, **antes** do código. Um ensinamento por vez, devagar, para a evolução ficar visível (decisão 0013); um pacote com vários, só quando o usuário pede (decisão 0015). O hook bloqueia o conhecimento sem ficha.

## Onde está cada coisa

| Caminho | Para quê |
|---|---|
| `docs/VISAO.md` | A ideia do projeto, nas palavras do usuário |
| `docs/ROTEIRO.md` | Fases, critérios de pronto e **onde estamos agora** |
| `docs/DIARIO.md` | O que foi feito em cada sessão e o próximo passo |
| `docs/ENSINAMENTOS.md` | **Caderno de ensinamentos:** onde estamos, a ficha de cada versão e o que foi lido de cada livro |
| `docs/REGUA.md` | A régua: como o nível da IA é medido (níveis, partidas, relatório) |
| `docs/COMO-JOGAR.md` | Como cadastrar o Peão num jogo e abrir o painel |
| `docs/decisoes/` | Uma ficha por decisão importante (imutáveis) |
| `docs/GLOSSARIO.md` | Termos de xadrez e o nome de cada um no código |
| `docs/DEPENDENCIAS.md` | As únicas dependências externas aceitas (hoje nenhuma) |
| `.claude/rules/` | Regras detalhadas (algumas só valem para certas pastas) |
| `.claude/skills/` | Procedimentos: `/tdd`, `/nova-decisao`, `/nova-versao-conhecimento`, `/fechar-sessao` |
| `.claude/agents/revisor.md` | Subagente que revisa o código contra as regras |
| `.claude/harness/` | Código dos hooks (Python puro, com testes) |

## Fluxo de trabalho

1. Leia o contexto do início de sessão (roteiro, diário, git) e confirme a tarefa da fase atual.
2. Para cada comportamento, siga `/tdd`. Para cada ensinamento, primeiro a ficha no caderno, depois a aprovação do usuário e só então `/tdd`.
3. Decisão de arquitetura ou de rumo → `/nova-decisao`.
4. Ao encerrar → `/fechar-sessao` (diário, roteiro e commit).

Testes e cobertura do harness: `python3 .claude/harness`
