# 0024. O autojogo na nuvem segue a versão nova sozinho

- **Data:** 2026-12-07
- **Situação:** aceita (completa a 0023)

## Contexto

Na 0023, o autojogo no GitHub Actions roda a cada 6 horas com a versão mais recente da `main`.
Uma versão nova esperaria até a rodada seguinte. O usuário perguntou: "podemos fazer um jeito
que sempre que subirmos um ajuste ou versão nova ele já pegar de forma automática sem precisar
parar e começar de novo?".

## Decisão

- Todo push na `main` que muda o motor (`motor/`, `Cargo.toml`, `Cargo.lock`, `.cargo/` ou o
  próprio fluxo) pede uma rodada nova. Mudanças só nos documentos não pedem.
- Continua uma rodada por vez: a nova espera na fila, e só a mais recente fica nela.
- A rodada em andamento confere a `main` depois de cada ciclo de 10 minutos de autojogo. Se o
  motor mudou, ela encerra o autojogo, ajusta os pesos com o que jogou, guarda os dados e
  termina; a da fila começa em seguida, com a versão nova.

## Consequências

- Nenhuma ação à mão: subir a versão basta. A troca leva no máximo uns 10 minutos (o ciclo em
  andamento), ou uns 40 se a rodada ainda estiver nos duelos do começo.
- Nada se perde: a rodada encerrada mais cedo guarda as partidas e os pesos dela. O resumo diz
  por que ela parou.
- Muitos pushes seguidos encurtam as rodadas; cada uma ainda mede a versão e guarda o que jogou.

## Alternativas consideradas

- **Cancelar a rodada em andamento no push:** troca na hora, mas perde o ajuste dos pesos dela.
- **Esperar a rodada de 6 horas:** simples, mas a versão nova ficaria horas sem jogar.
