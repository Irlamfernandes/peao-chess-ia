# Peão: uma IA de xadrez que aprende aos poucos

O Peão começa sabendo só as regras do xadrez. A cada versão recebe um pouco
mais de conhecimento, vindo de dados que nós fornecemos, e é medido de novo.
O objetivo é ver, com números e gráficos, quanto cada informação nova rendeu.

Ele joga "como um humano, só que rápido". A cada lance ele:

1. olha o que o adversário jogou e tenta deduzir o plano dele;
2. escolhe um lance e explica o porquê;
3. diz qual resposta espera do adversário;
4. depois confere se acertou e, se errou, se a resposta foi melhor ou pior para ele.

## Arquitetura

| Parte | Linguagem | Papel |
|---|---|---|
| `motor/` | Rust | Regras, geração de lances, busca (o "pensar") e protocolo UCI |
| `peao/` | Python | Harness: versões de conhecimento, arena, relatórios |
| `versoes/` | JSON | Um manifesto por versão: o que entrou, fontes e hashes |
| `dados/` | — | PGNs e outros dados brutos (fora do git) |
| `relatorios/` | JSONL/HTML | Histórico de avaliações (versionado) e relatório gerado |

**A busca é fixa e o conhecimento é versionado.** Toda melhora de nível vem
de uma nova versão de conhecimento, então a comparação entre versões é justa.

## Uso

```bash
make instalar            # cria .venv e instala o comando `peao`
source .venv/bin/activate

peao versao nova --descricao "Valor das peças" --fonte dados/material.pgn
peao versao listar
peao avaliacao registrar --versao v1 --confronto sf-1350:1350:3-2-5 --confronto sf-1500:1500:1-1-8
peao relatorio           # gera relatorios/relatorio.html
```

O confronto segue o formato `nome:elo_do_adversario:vitorias-empates-derrotas`.
O Elo sai com margem de erro de 95%. No relatório, um ganho menor que a
margem aparece como "pode ser sorte".

## Qualidade

- TDD: todo módulo nasce com testes (`testes/`).
- Complexidade ciclomática máxima de 5 por função (ruff C901).
- Nomes, comentários e docstrings em português.

```bash
make verificar           # testes + lint + complexidade + formatação
```

## Roteiro

- [x] **Harness**: versionamento de conhecimento, Elo com margem, histórico, pensamento comentado, relatório
- [ ] **Motor v0 (Rust)**: tabuleiro, lances legais (validados por *perft*), UCI
- [ ] **Arena**: partidas automáticas contra o Stockfish limitado (`UCI_Elo`) via cutechess-cli
- [ ] **v1 Material**: valor das peças
- [ ] **v2 Casas**: tabelas de posição (centro, desenvolvimento)
- [ ] **v3 Aberturas**: livro extraído de PGNs
- [ ] **v4+ Avaliação aprendida**: treino com 10 mil → 100 mil → 1 milhão de partidas
- [ ] **Painel de pensamento**: segunda tela mostrando o raciocínio ao vivo
