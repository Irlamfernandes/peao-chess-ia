# 0014. A régua em Rust, com os níveis 1 a 20 do Stockfish e o marco da primeira vitória

- **Data:** 2026-10-31
- **Situação:** aceita. Substitui a 0002 só no ponto "laboratório de avaliação em Python" e detalha a 0010.

## Contexto

A Fase 3 precisa de uma régua automática. O usuário definiu o objetivo: "ir colocando
informação até ganhar 1 vez e assim aumentar o nível [...] até jogar no nível máximo, que é 20".
Ele joga contra o Stockfish no PyChess, e os níveis que ele conhece são os de lá.

A decisão 0002 punha o laboratório em Python. Mas o juiz das partidas precisa das regras do
xadrez, que só existem no motor, em Rust.

## Decisão

- **A régua é escrita em Rust, dentro do motor** (`peao medir vN`). As regras do motor arbitram cada partida. O restante da 0002 continua valendo (Rust no motor e Python no harness).
- **O adversário é o Stockfish 16**, nos níveis 1 a 20, configurado como o PyChess faz (Skill Level, `UCI_LimitStrength` e `UCI_Elo`; nos níveis 1 a 3, `go depth N`; nos outros, um tempo fixo por lance).
- **O marco é a primeira vitória em cada nível**: 10 partidas por nível, alternando as cores, subindo enquanto houver ao menos uma vitória. A estatística mais fina vem numa ficha futura.
- Os requisitos estão em `docs/REGUA.md`.

## Consequências

- Uma linguagem só para o motor e a régua, e as regras não são duplicadas.
- "Venceu no nível N" quer dizer o mesmo na régua e no PyChess.
- A régua depende do Stockfish instalado (`sudo apt install stockfish`).

## Alternativas consideradas

- **Régua em Python, como na 0002:** exigiria reescrever as regras em Python ou criar um juiz à parte no motor.
- **Escada com um nível 0 aleatório e porcentagens desde o início:** o usuário preferiu o marco da primeira vitória contra os níveis que ele já conhece.
