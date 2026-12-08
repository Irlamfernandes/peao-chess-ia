# 0025. O relatório vira um site, só com as versões fechadas

- **Data:** 2026-12-07
- **Situação:** aceita

## Contexto

O relatório com os gráficos (REGUA R11 e R21) só existia no notebook, gerado à mão. O usuário
pediu: "esse relatorio poderia ser visual como um site [...] a cada versão nova o site atualiza e
mostra os numeros [...] porem seria legal mostrar até a versão que está fechada, exemplo, estamos
ajustando a versão 26 então os numeros tem que mostrar somente até a versão 25".

## Decisão

O relatório é publicado no **GitHub Pages** do repositório (que já é público), por um workflow que
roda `python3 -m ferramentas` a cada push na `main` que mexe em `relatorios/`, `versoes/` ou
`ferramentas/`. A versão mais nova com pasta em `versoes/` é a **versão em ajuste** e não aparece:
o site mostra os números até a criada antes dela. Quando a v27 for criada, a v26 entra no site.

## Consequências

- O site se atualiza sozinho: basta acrescentar o duelo em `relatorios/duelos.jsonl` e dar push.
- Os números de uma versão aparecem só quando a seguinte é criada, mesmo que já estejam medidos.
- Localmente, `python3 -m ferramentas` gera a mesma página, com o mesmo corte.
- O site é público, como o repositório; nele só entram os números que já estão no git.

## Alternativas consideradas

- **Publicar o relatório como artefato de cada execução:** precisaria baixar a cada vez; não é um site.
- **Cortar pela versão em jogo (`PEAO_VERSAO`) ou por uma lista à mão:** mais um lugar para lembrar
  de atualizar; a pasta da versão nova já marca, sozinha, quando a anterior fecha.
- **Hospedagem fora do GitHub:** mais uma conta e mais um segredo, sem ganho.
