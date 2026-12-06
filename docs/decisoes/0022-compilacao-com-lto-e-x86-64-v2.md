# 0022. Compilação com otimização entre módulos e o nível de processador x86-64-v2

- **Data:** 2026-12-05
- **Situação:** aceita

## Contexto

Depois da v24, a busca faz cerca de 420 mil posições por segundo num núcleo. Duas opções de
compilação deixam o mesmo código mais rápido, sem mudar nenhum lance:

- **otimização entre módulos** (`lto = "fat"` e `codegen-units = 1`): o compilador enxerga o
  programa inteiro e junta funções de módulos diferentes;
- **nível de processador:** sem ele, o Rust compila para o x86-64 de 2003, que não tem a
  instrução que conta os bits de um número (POPCNT). Os mapas de casas contam bits o tempo todo.

Medido numa cópia do projeto (4 posições, 300 mil posições cada, um núcleo, duas rodadas):

| Compilação | Posições por segundo (v24) |
|---|---|
| padrão | 419 a 421 mil |
| otimização entre módulos | 439 a 443 mil (+5%) |
| + x86-64-v2 | 460 a 471 mil (+11%) |
| + x86-64-v3 | 468 a 482 mil (+13%) |
| + o processador desta máquina (native) | 459 a 463 mil (+10%) |

Os valores e as profundidades da busca saíram iguais em todas.

## Decisão

O programa de release compila com **otimização entre módulos** (`Cargo.toml`) e para o
**nível x86-64-v2** (`.cargo/config.toml`).

## Consequências

- Todas as versões ficam uns 10% mais rápidas ao mesmo tempo. O duelo entre duas versões
  continua justo, porque as duas ganham igual.
- As medições anteriores (duelos, conferências, Stockfish) foram feitas com a compilação antiga
  e ficam como estão. Comparar uma medição antiga com uma nova mistura as duas compilações.
- A compilação de release leva mais tempo (cerca de um minuto a mais). Os testes e a cobertura
  não usam o perfil de release.
- O programa roda em qualquer processador x86 de 2009 para cá (o x86-64-v2), não só neste.

## Alternativas consideradas

- **x86-64-v3 (AVX2):** uns 2% a mais, dentro do ruído da medição, e deixa de rodar em
  processadores sem AVX2 (alguns Pentium e Celeron recentes).
- **O processador desta máquina (`native`):** não foi mais rápido que o v2 e o programa só
  rodaria em máquinas iguais.
- **Uma versão nova (v25) com a compilação:** a compilação vale para todas as versões; uma
  versão não muda como as outras são compiladas.
