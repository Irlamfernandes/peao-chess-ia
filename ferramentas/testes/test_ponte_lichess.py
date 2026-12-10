"""Testes da ponte com o Lichess (decisão 0028), com a rede e o motor de mentira."""

from __future__ import annotations

import contextlib
import io
import json
import tempfile
import unittest
import urllib.error
from pathlib import Path

import urllib.parse

from ferramentas.ponte_lichess import (
    DESAFIO_DE_BLITZ,
    ENDERECO,
    Lichess,
    Motor,
    Ponte,
    atender,
    iniciar_vigia,
    lancar_motor,
    principal,
    livre,
    vigiar,
)

FEN_COM_PRETAS_NA_VEZ = "7k/8/8/8/8/8/1q6/K6R b - - 0 1"

CONTA = {"id": "peao_ia", "username": "Peao_IA", "perfs": {"blitz": {"rating": 3000, "prov": True}}}

CORPO_DO_DESAFIO = urllib.parse.urlencode(DESAFIO_DE_BLITZ).encode()

ONLINE = "/api/bot/online?nb=50"

RECENTES = "/api/games/user/peao_ia?max=20&rated=true&perfType=blitz&moves=false"


def primeiros(lista: list, quantos: int) -> list:
    """Um sorteio sem acaso, para o teste saber quem sai: os primeiros da lista."""
    return lista[:quantos]


class RespostaDeMentira(io.BytesIO):
    """Uma resposta HTTP: dá para ler linha a linha e usar com `with`."""

    status = 200


class RedeDeMentira:
    """Faz o papel do `urlopen`: guarda cada pedido e responde com as linhas de cada caminho."""

    def __init__(self, fluxos: dict[str, list[dict]], erros: frozenset[str] = frozenset()) -> None:
        self.fluxos = fluxos
        self.erros = erros
        self.pedidos: list = []

    def __call__(self, pedido):
        self.pedidos.append(pedido)
        caminho = pedido.full_url.removeprefix(ENDERECO)
        linhas = b"\n\n".join(map(lambda evento: json.dumps(evento).encode(), self.fluxos.get(caminho, [])))
        return [lambda: RespostaDeMentira(linhas), lambda: self.falhar(pedido)][caminho in self.erros]()

    @staticmethod
    def falhar(pedido):
        raise urllib.error.HTTPError(pedido.full_url, 400, "Bad Request", {}, None)

    def postados(self) -> list[tuple[str, bytes]]:
        """Os caminhos e os corpos dos POSTs, na ordem."""
        posts = filter(lambda pedido: pedido.get_method() == "POST", self.pedidos)
        return list(map(lambda pedido: (pedido.full_url.removeprefix(ENDERECO), pedido.data), posts))


class ProcessoDeMentira:
    """Um motor UCI: lê o que a ponte escreve e responde com as linhas preparadas."""

    def __init__(self, respostas: str) -> None:
        self.stdin = io.StringIO()
        self.stdout = io.StringIO(respostas)

    def escrito(self) -> list[str]:
        """As linhas que a ponte mandou ao motor."""
        return self.stdin.getvalue().splitlines()


def estado(lances: str, situacao: str = "started") -> dict:
    """O estado de uma partida como o Lichess manda."""
    return {
        "type": "gameState", "moves": lances, "wtime": 60000, "btime": 60000,
        "winc": 0, "binc": 0, "status": situacao,
    }


def desafio(identificador: str, quem_desafia: str, variante: str) -> dict:
    """Um desafio de blitz como o Lichess manda."""
    return {"id": identificador, "challenger": {"id": quem_desafia}, "variant": {"key": variante}, "speed": "blitz"}


def partida_completa(fen: str, lances: str) -> dict:
    """O primeiro aviso do fluxo de uma partida: a posição inicial e o estado."""
    return {"type": "gameFull", "initialFen": fen, "state": estado(lances)}


class LancadorDeMentira:
    """Faz o papel de quem abre o processo do motor: guarda cada chamada."""

    def __init__(self) -> None:
        self.chamadas: list = []

    def __call__(self, *args, **kwargs) -> ProcessoDeMentira:
        self.chamadas.append((args, kwargs))
        return ProcessoDeMentira("uciok\n")


class TestLichess(unittest.TestCase):
    def test_o_fluxo_le_um_json_por_linha_e_pula_as_linhas_vazias(self) -> None:
        rede = RedeDeMentira({"/api/stream/event": [{"type": "a"}, {"type": "b"}]})

        eventos = list(Lichess("segredo", rede).fluxo("/api/stream/event"))

        self.assertEqual(eventos, [{"type": "a"}, {"type": "b"}])
        self.assertEqual(rede.pedidos[0].get_header("Authorization"), "Bearer segredo")
        self.assertEqual(rede.pedidos[0].get_header("Accept"), "application/x-ndjson")
        self.assertEqual(rede.pedidos[0].get_method(), "GET")

    def test_postar_manda_os_campos_e_devolve_a_situacao(self) -> None:
        rede = RedeDeMentira({})

        situacao = Lichess("segredo", rede).postar("/api/challenge/x/decline", {"reason": "standard"})

        self.assertEqual(situacao, 200)
        self.assertEqual(rede.postados(), [("/api/challenge/x/decline", b"reason=standard")])
        self.assertEqual(rede.pedidos[0].get_header("Authorization"), "Bearer segredo")

    def test_um_erro_do_lichess_vira_a_situacao_sem_derrubar_a_ponte(self) -> None:
        rede = RedeDeMentira({}, frozenset({"/api/bot/game/x/move/e2e4"}))

        self.assertEqual(Lichess("segredo", rede).postar("/api/bot/game/x/move/e2e4"), 400)


    def test_a_conta_diz_o_nome_do_bot(self) -> None:
        rede = RedeDeMentira({"/api/account": [{"username": "Peao_IA", "title": "BOT"}]})

        self.assertEqual(Lichess("segredo", rede).conta()["username"], "Peao_IA")
        self.assertEqual(rede.pedidos[0].get_header("Authorization"), "Bearer segredo")


    def test_ler_devolve_o_json_do_caminho(self) -> None:
        rede = RedeDeMentira({"/api/account/playing": [{"nowPlaying": []}]})

        self.assertEqual(Lichess("segredo", rede).ler("/api/account/playing"), {"nowPlaying": []})


class TestMotor(unittest.TestCase):
    def test_comeca_pelo_uci_e_espera_o_uciok(self) -> None:
        processo = ProcessoDeMentira("id name Peao v38\nuciok\n")

        Motor(processo)

        self.assertEqual(processo.escrito(), ["uci"])

    def test_o_lance_e_o_do_bestmove(self) -> None:
        processo = ProcessoDeMentira("uciok\ninfo depth 1\nbestmove e2e4\n")
        motor = Motor(processo)

        lance = motor.lance("position startpos", "go wtime 1 btime 1 winc 0 binc 0")

        self.assertEqual(lance, "e2e4")
        self.assertEqual(processo.escrito()[1:], ["position startpos", "go wtime 1 btime 1 winc 0 binc 0"])

    def test_lancar_o_motor_escolhe_a_versao(self) -> None:
        lancador = LancadorDeMentira()

        lancar_motor("v38", lancador)

        (args, kwargs), = lancador.chamadas
        self.assertTrue(args[0][0].endswith("target/release/peao"))
        self.assertEqual(kwargs["env"]["PEAO_VERSAO"], "v38")


class TestAtender(unittest.TestCase):
    def atender(self, fluxos: dict, respostas_do_motor: str) -> tuple[RedeDeMentira, ProcessoDeMentira, str]:
        rede = RedeDeMentira({"/api/account": [CONTA], **fluxos})
        processo = ProcessoDeMentira("uciok\n" + respostas_do_motor)
        saida = io.StringIO()

        with contextlib.redirect_stdout(saida):
            atender(Ponte(Lichess("segredo", rede), Motor(processo), "Peao_IA", primeiros))

        return rede, processo, saida.getvalue()

    def test_aceita_e_recusa_desafios(self) -> None:
        normal = {"type": "challenge", "challenge": desafio("a1", "fulano", "standard")}
        variante = {"type": "challenge", "challenge": desafio("b2", "fulano", "atomic")}

        rede, _, saida = self.atender({"/api/stream/event": [normal, variante, {"type": "challengeCanceled", "challenge": desafio("d4", "fulano", "standard")}]}, "")

        self.assertEqual(
            rede.postados(),
            [("/api/challenge/a1/accept", b"reason="), ("/api/challenge/b2/decline", b"reason=standard")],
        )
        self.assertIn("a1: accept", saida)

    def test_deixa_em_paz_o_desafio_criado_pela_propria_conta(self) -> None:
        meu = {"type": "challenge", "challenge": desafio("c3", "peao_ia", "standard")}

        rede, _, saida = self.atender({"/api/stream/event": [meu]}, "")

        self.assertEqual(rede.postados(), [])
        self.assertIn("c3", saida)

    def test_joga_quando_e_a_vez_do_bot(self) -> None:
        comeco = {"type": "gameStart", "game": {"gameId": "g1", "color": "black"}}
        partida = [partida_completa("startpos", "e2e4"), {"type": "chatLine"}, estado("e2e4 e7e5 g1f3"),
                   estado("e2e4 e7e5 g1f3 b8c6"), estado("e2e4 e7e5 g1f3 b8c6 f1c4", "resign")]

        rede, processo, saida = self.atender(
            {"/api/stream/event": [comeco], "/api/bot/game/stream/g1": partida},
            "bestmove e7e5\nbestmove b8c6\n",
        )

        self.assertEqual(
            rede.postados(),
            [("/api/bot/game/g1/move/e7e5", b""), ("/api/bot/game/g1/move/b8c6", b"")],
        )
        self.assertEqual(
            processo.escrito()[1:],
            ["ucinewgame", "position startpos moves e2e4", "go wtime 60000 btime 60000 winc 0 binc 0",
             "position startpos moves e2e4 e7e5 g1f3", "go wtime 60000 btime 60000 winc 0 binc 0"],
        )
        self.assertIn("g1", saida)

    def test_joga_de_uma_fen(self) -> None:
        comeco = {"type": "gameStart", "game": {"gameId": "g2", "color": "black"}}

        rede, _, _ = self.atender(
            {"/api/stream/event": [comeco], "/api/bot/game/stream/g2": [partida_completa(FEN_COM_PRETAS_NA_VEZ, "")]},
            "bestmove b2a1\n",
        )

        self.assertEqual(rede.postados(), [("/api/bot/game/g2/move/b2a1", b"")])


class TestProcura(TestAtender):
    def bots(self) -> list[dict]:
        """Dois bots online: um forte e um de nota perto da do Peão."""
        return [
            {"id": "forte", "username": "Forte", "perfs": {"blitz": {"rating": 2700}}},
            {"id": "perto", "username": "Perto", "perfs": {"blitz": {"rating": 1540}}},
        ]

    def test_ao_comecar_desafia_um_bot_de_nota_perto(self) -> None:
        rede, _, saida = self.atender({ONLINE: self.bots(), "/api/stream/event": []}, "")

        self.assertEqual(rede.postados(), [("/api/challenge/perto", CORPO_DO_DESAFIO)])
        self.assertIn("Perto", saida)

    def test_o_desempenho_recente_leva_a_bots_mais_fortes(self) -> None:
        vitoria = {"players": {"white": {"user": {"id": "peao_ia"}, "rating": 3000},
                               "black": {"user": {"id": "x"}, "rating": 2300}}, "winner": "white"}

        rede, _, _ = self.atender({ONLINE: self.bots(), RECENTES: [vitoria], "/api/stream/event": []}, "")

        self.assertEqual(rede.postados(), [("/api/challenge/forte", CORPO_DO_DESAFIO)])

    def test_sem_bots_online_espera_ser_desafiado(self) -> None:
        rede, _, _ = self.atender({"/api/stream/event": []}, "")

        self.assertEqual(rede.postados(), [])

    def test_desafia_de_novo_quando_recusam_o_seu_desafio(self) -> None:
        recusado = {"type": "challengeDeclined", "challenge": {"id": "x", "challenger": {"id": "peao_ia"}}}

        rede, _, _ = self.atender({ONLINE: self.bots(), "/api/stream/event": [recusado]}, "")

        self.assertEqual(len(rede.postados()), 2)

    def test_o_desafio_cancelado_de_outra_pessoa_nao_faz_procurar(self) -> None:
        cancelado = {"type": "challengeCanceled", "challenge": {"id": "x", "challenger": {"id": "fulano"}}}

        rede, _, _ = self.atender({ONLINE: self.bots(), "/api/stream/event": [cancelado]}, "")

        self.assertEqual(len(rede.postados()), 1)

    def test_desafia_de_novo_quando_a_partida_acaba(self) -> None:
        fim = {"type": "gameFinish", "game": {"gameId": "g1"}}

        rede, _, _ = self.atender({ONLINE: self.bots(), "/api/stream/event": [fim]}, "")

        self.assertEqual(len(rede.postados()), 2)


class LinhaDeMentira:
    """Faz o papel do `threading.Thread`: guarda como foi criada e se começou."""

    criadas: list = []

    def __init__(self, **kwargs) -> None:
        self.kwargs = kwargs
        self.comecou = False
        LinhaDeMentira.criadas.append(self)

    def start(self) -> None:
        self.comecou = True


class TestVigia(unittest.TestCase):
    def ponte(self, jogando: list) -> tuple[Ponte, RedeDeMentira]:
        rede = RedeDeMentira({
            "/api/account": [CONTA],
            "/api/account/playing": [{"nowPlaying": jogando}],
            ONLINE: [{"id": "perto", "username": "Perto", "perfs": {"blitz": {"rating": 1540}}}],
        })
        return Ponte(Lichess("segredo", rede), Motor(ProcessoDeMentira("uciok\n")), "Peao_IA", primeiros), rede

    def test_livre_e_sem_partida_em_andamento(self) -> None:
        self.assertTrue(livre(self.ponte([])[0]))
        self.assertFalse(livre(self.ponte([{"gameId": "g1"}])[0]))

    def test_livre_em_duas_conferencias_seguidas_procura_outro(self) -> None:
        ponte, rede = self.ponte([])
        esperas: list[int] = []

        with contextlib.redirect_stdout(io.StringIO()):
            vigiar(ponte, esperas.append, range(3))

        self.assertEqual(esperas, [60, 60, 60])
        self.assertEqual(rede.postados(), [("/api/challenge/perto", CORPO_DO_DESAFIO)] * 2)

    def test_jogando_nao_procura(self) -> None:
        ponte, rede = self.ponte([{"gameId": "g1"}])

        vigiar(ponte, lambda segundos: None, range(3))

        self.assertEqual(rede.postados(), [])

    def test_o_vigia_roda_ao_lado_sem_segurar_o_programa(self) -> None:
        ponte, _ = self.ponte([])

        iniciar_vigia(ponte, LinhaDeMentira)

        linha = LinhaDeMentira.criadas[-1]
        self.assertTrue(linha.comecou)
        self.assertTrue(linha.kwargs["daemon"])
        self.assertEqual(linha.kwargs["args"], (ponte,))


class TestPrincipal(unittest.TestCase):
    def test_le_a_chave_do_arquivo_e_atende_com_a_versao_pedida(self) -> None:
        rede = RedeDeMentira({"/api/account": [CONTA], "/api/stream/event": []})
        lancador = LancadorDeMentira()
        vigias: list = []
        with tempfile.TemporaryDirectory() as pasta:
            chave = Path(pasta) / "lichess-token"
            chave.write_text("segredo\n")
            saida = io.StringIO()

            with contextlib.redirect_stdout(saida):
                codigo = principal(["v37"], rede, lancador, chave, vigias.append)

        self.assertEqual(codigo, 0)
        self.assertEqual(lancador.chamadas[0][0], ("v37",))
        self.assertEqual(len(vigias), 1)
        self.assertEqual(rede.pedidos[0].get_header("Authorization"), "Bearer segredo")
        self.assertIn("Peao_IA", saida.getvalue())
        self.assertNotIn("segredo", saida.getvalue())

    def test_sem_versao_joga_a_mais_forte(self) -> None:
        lancador = LancadorDeMentira()
        vigias: list = []
        with tempfile.TemporaryDirectory() as pasta:
            chave = Path(pasta) / "lichess-token"
            chave.write_text("segredo")

            with contextlib.redirect_stdout(io.StringIO()):
                principal([], RedeDeMentira({"/api/account": [CONTA]}), lancador, chave, vigias.append)

        self.assertEqual(lancador.chamadas[0][0], ("v38",))


if __name__ == "__main__":
    unittest.main()
