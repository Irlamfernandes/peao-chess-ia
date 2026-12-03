# Diário de bordo

Uma entrada por sessão, a mais recente no final. O hook de início de sessão
mostra a última entrada ao Claude. Formato: data, o que foi feito, decisões, próximo passo.

## 2026-10-29

**Feito**
- Definida a visão do projeto ([VISAO.md](VISAO.md)).
- Um primeiro laboratório de avaliação em Python foi feito antes das regras e **apagado** a pedido do usuário. Ele continua no histórico do git (commit `fd04da0`), para consulta.
- Construído o harness: CLAUDE.md, rules, skills, subagente revisor e hooks em Python puro, com testes:
  - início de sessão: injeta o roteiro, o diário e o git;
  - antes de editar: bloqueia código sem teste e arquivos imutáveis;
  - depois de editar: mede a complexidade e avisa o que passar de 1;
  - antes de commitar e ao parar: exige testes verdes.

**Decisões**: 0001 a 0005 em [decisoes/](decisoes/).

**Próximo passo**: instalar o Rust e começar a Fase 1 (regras do xadrez) com `/tdd`.

## 2026-10-30

**Feito**
- O usuário definiu a fonte do conhecimento (livros e ensinamentos) e a régua de medição (jogo de 100 níveis, sem nenhuma informação de fora para a IA).
- Harness reforçado, tudo com TDD:
  - **fronteira do conhecimento**: `motor/src/conhecimento/` só muda com uma versão nova registrada;
  - **guarda de dependências**: bloqueia crates externos no Cargo.toml e `pip install`/`cargo add` no terminal;
  - **guarda contra enfraquecer testes**: apagar ou pular um teste pede a confirmação do usuário;
  - **medidor de cobertura feito do zero** (`sys.monitoring`), exigindo 100%. Na primeira medição ele achou um método do Null Object sem teste;
  - **glossário** de xadrez em português (`docs/GLOSSARIO.md`) e lista de dependências aprovadas (`docs/DEPENDENCIAS.md`, vazia).
- A própria guarda do TDD barrou o Claude ao criar o `apoio.py` dos testes, o que revelou uma regra que faltava: pastas `testes/` e `tests/` já são código de teste.

**Decisões**: 0006 (livros e ensinamentos), 0007 (medição por níveis), 0008 (cobertura 100% medida), 0009 (fronteira do conhecimento).

- Correção: o "jogo de 100 níveis" era só um exemplo do usuário. A decisão 0010 substitui a 0007: o adversário de medição (um programa com níveis) ainda será escolhido.

**Próximo passo**: instalar o Rust, responder às perguntas em aberto do roteiro (qual jogo, se aceita UCI) e começar a Fase 1 com `/tdd`.

## 2026-12-03

**Feito**
- Ciclo de 10 minutos (decisão 0019): v16 a v21, cada uma com ficha, manifesto e medição no caderno ([ENSINAMENTOS.md](ENSINAMENTOS.md)).
- Velocidade, três passos seguidos, todos ganhando no duelo rápido:
  - v19, a nota rápida: +129 ± 76 contra a v18;
  - v20, a geração rápida: +75 ± 71 contra a v19;
  - v21, a nota em bloco: +136 ± 74 contra a v20.
- Perda por lance na conferência do Stockfish: de 43,4 centipeões (v18) para 35,0 (v21). Erro grave por partida: de 1,0 para 0,6.
- O `peao ajustar` passou a guardar cada ajuste num arquivo novo, sem apagar o anterior.
- A cobertura completa leva cerca de 28 minutos, mais que os 10 minutos do hook de commit; por isso ela é rodada à mão antes de cada commit.

**Decisões**: nenhuma nova (aprovações delegadas pelo usuário, decisões 0018 e 0019).

**Próximo passo**: escolher com o usuário entre mais velocidade (geração e chave incrementais, sem depender de livro) e os finais (mate com dama contra rei, que a v21 ainda não sabe dar), que precisam de páginas de livro dele.
