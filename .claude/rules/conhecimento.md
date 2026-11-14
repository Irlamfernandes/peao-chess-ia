---
paths:
  - "versoes/**"
  - "dados/**"
  - "relatorios/**"
  - "motor/src/conhecimento/**"
---

# Regras do conhecimento da IA

- **Só o usuário decide o que a IA aprende.** Nunca adicione dados, heurísticas ou conhecimento por conta própria. Sugira e espere a aprovação.
- **A fonte são livros e ensinamentos de xadrez** fornecidos pelo usuário (decisão 0006). Cada versão registra o livro, o capítulo ou trecho e o ensinamento.
- **Nada de informação de fora:** a IA não consulta bases, motores ou a internet. O **autojogo** é permitido desde a decisão 0018, só no notebook do usuário; o Stockfish nunca dá nota a posições de treino nem escolhe lances (ele é a régua).
- **A busca é técnica e pertence à versão** (decisão 0016): não vem de livro, mas tem ficha, manifesto e medição como qualquer versão. Partidas fornecidas pelo usuário e partidas de autojogo podem treinar a IA; notas dadas por um motor, não.
- **Uma informação por versão**, para que o ganho de nível possa ser atribuído a ela. Exceção: um **pacote** com vários ensinamentos, só quando o usuário pede (decisões 0015 e 0016).
- **Caderno primeiro** (decisão 0013): antes de qualquer código, a versão ganha ficha em `docs/ENSINAMENTOS.md`, com fonte (livro, capítulo, página), o ensinamento em uma frase e **requisitos numerados** (`R1:`, `R2:` ...), cada um verificável por teste. O usuário aprova os requisitos. Um hook bloqueia `motor/src/conhecimento/` sem essa ficha.
- **Ao ler um livro**, marque no caderno o que foi lido (capítulo e páginas) e o que saiu dele, mesmo que ainda não vire versão.
- Cada teste de conhecimento cita o requisito que cobre (ex.: `// v1 R2`), e a ficha cita o teste.
- Todo conhecimento vive em **`motor/src/conhecimento/`**, e um hook bloqueia mudanças ali sem versão nova (decisão 0009). Nenhum conhecimento estratégico fora dessa pasta.
- Toda versão tem **manifesto** e é **medida** antes da próxima (`/nova-versao-conhecimento`).
- **Experimento controlado** (decisão 0010): mesmo motor, mesmo adversário, mesmo tempo por lance e mesmo N de partidas. Se o motor mudar, meça de novo as versões antigas antes de comparar.
- Os **dados brutos** ficam fora do git, em `dados/`. Só os hashes entram no manifesto.
- Versões e medições já registradas são **imutáveis** (o hook bloqueia).
- **Relatórios honestos:** nível alcançado com N partidas e a curva por nível. Diferença dentro da variação natural aparece como "pode ser sorte".
