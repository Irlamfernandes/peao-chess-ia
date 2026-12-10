"""As regras da ponte com o Lichess (decisão 0028), sem rede e sem motor.

O Lichess conversa por JSON: manda desafios e o estado de cada partida (lances em notação UCI,
separados por espaço, e os relógios em milissegundos). O motor conversa por UCI. Aqui ficam só as
traduções entre os dois e a escolha dos desafios aceitos; a rede e o processo do motor ficam em
`ponte_lichess.py`.
"""

from __future__ import annotations

import statistics
from collections.abc import Callable

# Os ritmos com relógio: o Peão divide o tempo que resta (REGUA R4), então sem relógio não joga.
RITMOS_COM_RELOGIO = frozenset({"ultraBullet", "bullet", "blitz", "rapid", "classical"})

# Por que recusar um desafio, na ordem em que se confere: o motivo é um dos que o Lichess aceita.
RECUSAS: tuple[tuple[Callable[[dict], bool], str], ...] = (
    (lambda desafio: desafio["variant"]["key"] != "standard", "standard"),
    (lambda desafio: desafio["speed"] not in RITMOS_COM_RELOGIO, "timeControl"),
)

# Os relógios que o `go` do UCI recebe, com o mesmo nome que o Lichess usa.
RELOGIOS = ("wtime", "btime", "winc", "binc")

CORES = ("white", "black")

# A nota com que toda conta começa no Lichess (Glicko-2).
NOTA_INICIAL = 1500

# Quantos pontos de nota vale ganhar em vez de empatar, na conta do desempenho.
DESEMPENHO_POR_PONTO = 400

VEZ_DA_FEN = {"w": 0, "b": 1}


def resposta_ao_desafio(desafio: dict) -> tuple[str, str]:
    """`("accept", "")` para xadrez normal com relógio; senão `("decline", motivo)`."""
    motivo = next(filter(lambda recusa: recusa[0](desafio), RECUSAS), (None, ""))[1]
    return (("accept", "decline")[bool(motivo)], motivo)


def nota_de_blitz(conta: dict) -> int:
    """A nota de blitz da conta; sem partidas de blitz ou com nota provisória, a inicial (o
    Lichess começa as contas de bot em 3000 provisório, o que não diz nada da força)."""
    perfil = conta["perfs"].get("blitz", {})
    return {True: NOTA_INICIAL}.get(perfil.get("prov", False), perfil.get("rating", NOTA_INICIAL))


def nota_firme(conta: dict) -> bool:
    """Se a conta tem nota de blitz que não é provisória: quem não joga blitz costuma recusar."""
    return conta["perfs"].get("blitz", {"prov": True}).get("prov", False) is False


def adversarios_proximos(bots: list[dict], nome: str, nota: int, quantos: int) -> list[dict]:
    """Os `quantos` bots online de nota firme mais perto da do Peão (ele mesmo fora): com eles a
    partida é equilibrada, e um bot forte demais costuma recusar quem tem nota baixa."""
    outros = filter(lambda bot: bot["id"] != nome.lower(), filter(nota_firme, bots))
    return sorted(outros, key=lambda bot: abs(nota_de_blitz(bot) - nota))[:quantos]


def resultado(partida: dict, nome: str) -> tuple[int, int]:
    """A nota do adversário na partida e o resultado do bot: 1 vitória, 0 empate, -1 derrota."""
    minha = CORES[partida["players"]["white"]["user"]["id"] != nome.lower()]
    outra = CORES[minha == "white"]
    return partida["players"][outra]["rating"], {minha: 1, outra: -1}.get(partida.get("winner"), 0)


def valor_da_partida(partida: dict, nome: str) -> int:
    """O desempenho de uma partida só: a nota do adversário, mais 400 na vitória e menos 400 na
    derrota."""
    nota, pontos = resultado(partida, nome)
    return nota + DESEMPENHO_POR_PONTO * pontos


def nota_de_desempenho(partidas: list[dict], nome: str) -> int:
    """O desempenho nas partidas: a média dos adversários mais 400 × (vitórias − derrotas) /
    partidas (a conta usual da FIDE para desempenho); sem partidas, a nota inicial."""
    valores = list(map(lambda partida: valor_da_partida(partida, nome), partidas))
    return round(statistics.fmean({0: [NOTA_INICIAL]}.get(len(valores), valores)))


def nota_para_procurar(conta: dict, partidas: list[dict], nome: str) -> int:
    """A nota que guia a procura: a do Lichess, quando firme; antes disso, o desempenho nas
    partidas recentes (a nota provisória de 3000 não sai do lugar ganhando de bots fracos)."""
    return (nota_de_desempenho(partidas, nome), nota_de_blitz(conta))[nota_firme(conta)]


def desafio_da_propria_conta(desafio: dict, nome: str) -> bool:
    """Se o desafio foi criado pela conta do bot (no site, por quem está logado nela): esse não
    se aceita nem se recusa, porque recusar o próprio desafio o cancelaria."""
    return desafio["challenger"]["id"] == nome.lower()


def comando_de_posicao(fen_inicial: str, lances: str) -> str:
    """O `position` do UCI: a posição inicial (ou a FEN) e os lances já jogados."""
    base = {"startpos": "position startpos"}.get(fen_inicial, f"position fen {fen_inicial}")
    return " moves ".join(filter(None, (base, lances)))


def comando_de_pensar(estado: dict) -> str:
    """O `go` do UCI com os relógios da partida."""
    return " ".join(("go", *map(lambda relogio: f"{relogio} {estado[relogio]}", RELOGIOS)))


def quem_joga(fen_inicial: str, lances: str) -> str:
    """A cor da vez: a de quem começa (a FEN diz; a posição inicial, brancas) mais os lances feitos."""
    comeca = VEZ_DA_FEN[(fen_inicial + " w").split()[1]]
    return CORES[(comeca + len(lances.split())) % 2]


def lance_a_jogar(cor: str, fen_inicial: str, estado: dict) -> bool:
    """Se é a vez do bot numa partida que está em andamento."""
    return (estado["status"], quem_joga(fen_inicial, estado["moves"])) == ("started", cor)
