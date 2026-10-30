# 0009. Fronteira do conhecimento

- **Data:** 2026-10-29
- **Situação:** aceita

## Contexto

Para a evolução ser verdadeira, toda melhora de nível precisa ter uma causa registrada.
Há dois riscos: conhecimento entrar "escondido" no código (por exemplo, eu colocar valores
de peças por conta própria) e o motor mudar entre medições, inflando o resultado.

## Decisão

- Todo conhecimento de xadrez vive em **`motor/src/conhecimento/`**. O resto do motor (regras, busca, protocolo) não pode conter conhecimento estratégico.
- Um hook **bloqueia** mudanças nessa pasta se não houver uma versão nova (`versoes/vN/manifesto.json`) ainda não commitada.
- A **busca é igual** para todas as versões numa comparação. Se o motor mudar, as versões antigas são medidas de novo antes de se comparar (decisão 0007, experimento controlado).

## Consequências

- Não dá para "ensinar" algo à IA sem registro, nem por engano.
- O revisor confere se apareceu conhecimento fora da pasta (ex.: valores de peças na busca).
