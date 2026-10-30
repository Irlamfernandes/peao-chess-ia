# 0001. Harness com hooks em Python puro e testados

- **Data:** 2026-10-29
- **Situação:** aceita

## Contexto

O projeto é longo e feito em muitas sessões. Regras escritas sozinhas podem ser
esquecidas. É preciso que as regras mais importantes sejam **garantidas**, não só lembradas.

## Decisão

Três camadas: **rules** (o que lembrar), **skills** (como fazer) e **hooks** (o que é
garantido). Os hooks são escritos em Python só com a biblioteca padrão, ficam em
`.claude/harness/` e seguem o próprio TDD que fiscalizam.

## Consequências

- O hook bloqueia código de produção sem teste, protege arquivos imutáveis, mede a complexidade e exige testes verdes ao parar e ao commitar.
- Nenhuma instalação extra: basta o `python3` do sistema.
- Mudar uma regra significa mudar a rule, a skill e o hook de forma coerente.

## Alternativas consideradas

- **Só CLAUDE.md:** fácil de esquecer ou de pular sob pressão.
- **Hooks em shell:** difíceis de testar e com complexidade alta escondida.
