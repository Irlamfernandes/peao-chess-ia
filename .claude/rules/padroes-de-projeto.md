# Padrões de projeto

Use os melhores padrões **sempre que simplificarem**. Um padrão que não simplifica é
cerimônia: prefira o mais simples que funciona (YAGNI).

## Arquitetura: portas e adaptadores (hexagonal)

- O **domínio** (regras do xadrez, busca, avaliação, pensamento comentado) é puro: sem arquivos, rede, relógio ou terminal.
- **Portas** são traits/protocolos que o domínio define (ex.: `FonteDeConhecimento`, `Observador`).
- **Adaptadores** ficam nas bordas: UCI, leitura de PGN e FEN, arquivos de versões, painel de pensamento.
- Dependências apontam **para dentro**: os adaptadores conhecem o domínio, nunca o contrário.

## SOLID

Responsabilidade única · aberto para extensão e fechado para modificação · substituição de Liskov · interfaces pequenas · inversão de dependência (injete, não instancie lá dentro).

## Catálogo recomendado para este projeto

| Padrão | Onde usar |
|---|---|
| **Value Object** | `Casa`, `Lance`, `Peca`, `Cor`: imutáveis e com igualdade por valor |
| **Tabela de despacho** | movimentos por tipo de peça, comandos UCI, pesos de avaliação |
| **Strategy** | avaliação por versão de conhecimento, convenções por linguagem |
| **Command** | lance com `fazer`/`desfazer` na busca |
| **Observer** | o motor publica "pensamentos" e o painel e os relatórios assinam |
| **Null Object** | adversário ou conhecimento "vazio", sem `if None` |
| **Repository** | versões de conhecimento e histórico de avaliações |
| **Builder** | montar posições de teste legíveis |
| **Factory** | criar o motor com a versão de conhecimento escolhida |

Registre em `docs/decisoes/` toda escolha de arquitetura que não seja óbvia.
