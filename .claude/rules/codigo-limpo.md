# Código limpo

## Complexidade ciclomática: meta 1

- Toda função deve ter **complexidade 1** (nenhum `if`, laço ou `and`/`or`) sempre que possível.
- **Não há teto**, mas cada ponto acima de 1 precisa ser justificado: antes de aceitar, tente as técnicas abaixo.
- O hook pós-edição mede e avisa. **Leia o aviso e tente reduzir** antes de seguir.

| Em vez de... | Use |
|---|---|
| cadeia de `if/elif` por tipo ou valor | **tabela de despacho** (dicionário/array de funções) |
| `if tipo == ...` espalhado | **polimorfismo** (Strategy, trait/protocolo) |
| `if x is None` | **Null Object** ou valor padrão |
| laço com `if` dentro | `filter`/`map`/iteradores, ou extrair o predicado |
| função longa com vários passos | **funções pequenas** com nomes que contam a história |
| flag booleana que muda o comportamento | duas funções, ou uma estratégia injetada |

## Nomes e estrutura

- Nomes em **português**, completos e intencionais: `casas_atacadas`, e não `ca` ou `tmp`.
- Termos de xadrez seguem o **[glossário](../../docs/GLOSSARIO.md)**. Termo novo entra no glossário antes de entrar no código.
- Funções pequenas, com **um único nível de abstração** e um único motivo para mudar.
- **Sem números mágicos:** constantes com nome (`VALOR_DO_PEAO = 100`).
- **Imutável por padrão.** Sem estado global mutável.
- Falhe cedo, com mensagens de erro claras em português.
- Sem código morto ou comentado. O git guarda o passado.

## Comentários

- Em **português**, em tudo: todo módulo, classe e função pública tem docstring (ou `///` no Rust).
- O comentário explica o **porquê** e as regras do domínio (ex.: por que o en passant só vale no lance seguinte). O código já mostra o "como".
