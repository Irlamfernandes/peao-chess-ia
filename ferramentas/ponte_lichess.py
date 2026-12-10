"""A ponte entre o Lichess e o motor (decisão 0028): `python3 -m ferramentas lichess [versão]`.

Desafia um dos bots online de nota parecida (blitz 3+2) e fica ouvindo o fluxo de acontecimentos
da conta de bot: aceita os desafios de xadrez normal com relógio, recusa os outros e, quando uma
partida começa, joga até ela acabar, uma por vez. Recusado o desafio, ou acabada a partida,
desafia outro. Cada
lance vem do motor por UCI, como num programa de xadrez qualquer. A chave da conta fica fora do
repositório, em `~/.config/peao/lichess-token`, e nunca é impressa.
"""

from __future__ import annotations

import itertools
import json
import os
import random
import subprocess
import threading
import time
import urllib.error
import urllib.parse
import urllib.request
from collections.abc import Callable, Iterable, Iterator, Mapping
from dataclasses import dataclass
from pathlib import Path
from types import MappingProxyType

from ferramentas.lichess import (
    comando_de_pensar,
    adversarios_proximos,
    comando_de_posicao,
    desafio_da_propria_conta,
    lance_a_jogar,
    nota_de_blitz,
    nota_para_procurar,
    resposta_ao_desafio,
)

ENDERECO = "https://lichess.org"

RAIZ = Path(__file__).resolve().parent.parent

CAMINHO_DA_CHAVE = Path.home() / ".config/peao/lichess-token"

# O desafio que o Peão faz: blitz de 3 minutos mais 2 segundos por lance, valendo nota, cor
# sorteada. É rápido para jogar muitas partidas e dá tempo de a busca ver uns 5 meios-lances.
DESAFIO_DE_BLITZ: Mapping[str, str] = MappingProxyType(
    {"rated": "true", "clock.limit": "180", "clock.increment": "2", "variant": "standard", "color": "random"}
)

# Quantos bots online de nota parecida entram no sorteio (para não desafiar sempre o mesmo).
ADVERSARIOS_SORTEADOS = 10

BOTS_ONLINE = "/api/bot/online?nb=50"

# As últimas partidas de blitz valendo nota, para o desempenho (JSON, uma por linha).
PARTIDAS_RECENTES = "/api/games/user/{}?max=20&rated=true&perfType=blitz&moves=false"

# De quantos em quantos segundos o vigia confere se o Peão ficou livre.
INTERVALO_DO_VIGIA = 60

SEM_CAMPOS: Mapping[str, str] = MappingProxyType({})

# Os fluxos vêm em JSON, um por linha; sem pedir, a exportação de partidas viria em PGN.
EM_LINHAS: Mapping[str, str] = MappingProxyType({"Accept": "application/x-ndjson"})

# A versão mais forte medida até agora (ficha da v38).
VERSAO_PADRAO = "v38"


@dataclass(frozen=True)
class Lichess:
    """A API de bots do Lichess: fluxos de JSON (um por linha) e pedidos POST."""

    chave: str
    abrir: Callable = urllib.request.urlopen

    def pedido(self, caminho: str, dados: bytes | None = None, extras: Mapping[str, str] = SEM_CAMPOS) -> urllib.request.Request:
        """Um pedido com a chave da conta (POST quando leva dados, mesmo vazios)."""
        cabecalhos = {"Authorization": f"Bearer {self.chave}", **extras}
        return urllib.request.Request(ENDERECO + caminho, data=dados, headers=cabecalhos)

    def fluxo(self, caminho: str) -> Iterator[dict]:
        """Os acontecimentos de um fluxo; as linhas vazias são só o Lichess dizendo que está vivo."""
        return map(json.loads, filter(bytes.strip, self.abrir(self.pedido(caminho, extras=EM_LINHAS))))

    def ler(self, caminho: str) -> dict:
        """O JSON de um caminho (um GET comum, sem fluxo)."""
        with self.abrir(self.pedido(caminho)) as resposta:
            return json.load(resposta)

    def conta(self) -> dict:
        """Os dados da conta da chave (o nome do bot, por exemplo)."""
        return self.ler("/api/account")

    def postar(self, caminho: str, campos: Mapping[str, str] = SEM_CAMPOS) -> int:
        """Manda um POST (mesmo sem campos) e devolve a situação HTTP; um erro do Lichess não
        derruba a ponte."""
        try:
            with self.abrir(self.pedido(caminho, urllib.parse.urlencode(campos).encode())) as resposta:
                return resposta.status
        except urllib.error.HTTPError as erro:
            return erro.code


class Motor:
    """O motor por UCI, num processo à parte que fica aberto entre as partidas."""

    def __init__(self, processo) -> None:
        self.processo = processo
        self.enviar("uci")
        self.esperar("uciok")

    def enviar(self, linha: str) -> None:
        """Manda uma linha ao motor."""
        self.processo.stdin.write(linha + "\n")
        self.processo.stdin.flush()

    def esperar(self, comeco: str) -> str:
        """Lê o que o motor diz até a linha que começa com `comeco`."""
        return next(filter(lambda linha: linha.startswith(comeco), self.processo.stdout))

    def nova_partida(self) -> None:
        """Avisa o motor de que começa outra partida."""
        self.enviar("ucinewgame")

    def lance(self, posicao: str, pensar: str) -> str:
        """O lance que o motor escolhe na posição, com o relógio dado."""
        self.enviar(posicao)
        self.enviar(pensar)
        return self.esperar("bestmove").split()[1]


def lancar_motor(versao: str, abrir_processo: Callable = subprocess.Popen):
    """Abre o motor compilado (`target/release/peao`) jogando com a versão pedida."""
    return abrir_processo(
        [str(RAIZ / "target/release/peao")],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        text=True,
        env={**os.environ, "PEAO_VERSAO": versao},
    )


@dataclass(frozen=True)
class Ponte:
    """O que a ponte usa ao atender: o Lichess, o motor, o nome do bot e como sortear adversários."""

    lichess: Lichess
    motor: Motor
    nome: str
    sorteio: Callable = random.sample


def procurar(ponte: Ponte, evento: dict) -> None:
    """Desafia um dos bots online de nota mais perto da do Peão (a firme do Lichess ou, antes
    dela, o desempenho nas últimas partidas); sem nenhum online, espera."""
    recentes = list(ponte.lichess.fluxo(PARTIDAS_RECENTES.format(ponte.nome.lower())))
    nota = nota_para_procurar(ponte.lichess.conta(), recentes, ponte.nome)
    bots = adversarios_proximos(list(ponte.lichess.fluxo(BOTS_ONLINE)), ponte.nome, nota, ADVERSARIOS_SORTEADOS)
    for adversario in ponte.sorteio(bots, min(1, len(bots))):
        situacao = ponte.lichess.postar(f"/api/challenge/{adversario['id']}", DESAFIO_DE_BLITZ)
        print(f"Desafiando {adversario['username']} ({nota_de_blitz(adversario)}) para uma blitz 3+2: {situacao}", flush=True)


def procurar_se_era_meu(ponte: Ponte, evento: dict) -> None:
    """Quando o desafio do Peão é recusado ou some, procura outro adversário."""
    ACOES_DO_PROPRIO[desafio_da_propria_conta(evento["challenge"], ponte.nome)](ponte, evento)


def responder_desafio(ponte: Ponte, evento: dict) -> None:
    """Responde ao desafio de outra pessoa; o criado pela própria conta fica como está."""
    desafio = evento["challenge"]
    RESPOSTAS[desafio_da_propria_conta(desafio, ponte.nome)](ponte.lichess, desafio)


def deixar_o_proprio(lichess: Lichess, desafio: dict) -> None:
    """O desafio criado pela conta do bot espera a resposta do outro, sem a ponte mexer nele."""
    print(f"Desafio {desafio['id']}: criado pela própria conta, fica como está", flush=True)


def aceitar_ou_recusar(lichess: Lichess, desafio: dict) -> None:
    """Aceita ou recusa o desafio, dizendo o motivo da recusa."""
    acao, motivo = resposta_ao_desafio(desafio)
    print(f"Desafio {desafio['id']}: {acao} {motivo}".rstrip(), flush=True)
    lichess.postar(f"/api/challenge/{desafio['id']}/{acao}", {"reason": motivo})


def jogar_partida(ponte: Ponte, evento: dict) -> None:
    """Joga a partida até o fim: a cada estado em que é a vez do bot, pede o lance ao motor."""
    partida, cor = evento["game"]["gameId"], evento["game"]["color"]
    print(f"Partida {partida} de {cor}: https://lichess.org/{partida}", flush=True)
    eventos = ponte.lichess.fluxo(f"/api/bot/game/stream/{partida}")
    completo = next(eventos)
    fen = completo["initialFen"]
    ponte.motor.nova_partida()
    estados = itertools.chain([completo["state"]], filter(lambda evento: evento["type"] == "gameState", eventos))
    for estado in filter(lambda estado: lance_a_jogar(cor, fen, estado), estados):
        lance = ponte.motor.lance(comando_de_posicao(fen, estado["moves"]), comando_de_pensar(estado))
        ponte.lichess.postar(f"/api/bot/game/{partida}/move/{lance}")
    print(f"Partida {partida} terminou.", flush=True)


def ignorar(ponte: Ponte, evento: dict) -> None:
    """Os acontecimentos que a ponte não precisa tratar (desafio dos outros cancelado, chat...)."""


RESPOSTAS = {False: aceitar_ou_recusar, True: deixar_o_proprio}

ACOES_DO_PROPRIO = {False: ignorar, True: procurar}

ACOES = {
    "challenge": responder_desafio,
    "gameStart": jogar_partida,
    "gameFinish": procurar,
    "challengeDeclined": procurar_se_era_meu,
    "challengeCanceled": procurar_se_era_meu,
}


def atender(ponte: Ponte) -> None:
    """Procura um adversário e depois trata cada acontecimento da conta, até o fluxo fechar."""
    procurar(ponte, {})
    for evento in ponte.lichess.fluxo("/api/stream/event"):
        ACOES.get(evento["type"], ignorar)(ponte, evento)


def livre(ponte: Ponte) -> bool:
    """Se o Peão está sem partida em andamento (a lista de desafios pendentes pede outra
    permissão da chave, por isso o vigia não a usa)."""
    return ponte.lichess.ler("/api/account/playing")["nowPlaying"] == []


def conferir(ponte: Ponte, esperar: Callable) -> bool:
    """Espera um intervalo e confere se o Peão está livre."""
    esperar(INTERVALO_DO_VIGIA)
    return livre(ponte)


def vigiar(ponte: Ponte, esperar: Callable = time.sleep, rodadas: Iterable = itertools.count()) -> None:
    """Confere a cada minuto. Livre em duas conferências seguidas, o desafio que saiu não deu
    partida num minuto (recusado sem aviso, ou sem resposta): procura outro. Isso cobre o
    desafio que some sem o Lichess avisar nada."""
    conferencias = map(lambda _: conferir(ponte, esperar), rodadas)
    for par in itertools.pairwise(conferencias):
        ACOES_DO_PROPRIO[par == (True, True)](ponte, {})


def iniciar_vigia(ponte: Ponte, criar_linha: Callable = threading.Thread) -> None:
    """Põe o vigia para rodar ao lado do atendimento; ele morre junto com o programa."""
    criar_linha(target=vigiar, args=(ponte,), daemon=True).start()


def principal(
    argumentos: list[str],
    abrir: Callable = urllib.request.urlopen,
    lancar: Callable = lancar_motor,
    caminho_da_chave: Path = CAMINHO_DA_CHAVE,
    vigia: Callable = iniciar_vigia,
) -> int:
    """Liga o motor na versão pedida (a mais forte, sem pedido) e atende o Lichess."""
    versao = [*argumentos, VERSAO_PADRAO][0]
    lichess = Lichess(caminho_da_chave.read_text().strip(), abrir)
    nome = lichess.conta()["username"]
    motor = Motor(lancar(versao))
    print(f"Peão {versao} no Lichess como {nome}, procurando partidas (Ctrl+C para sair).", flush=True)
    ponte = Ponte(lichess, motor, nome)
    vigia(ponte)
    atender(ponte)
    return 0
