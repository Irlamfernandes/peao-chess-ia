"""Testes das regras da ponte com o Lichess (decisão 0028): sem rede e sem motor."""

from __future__ import annotations

import unittest

from ferramentas.lichess import (
    adversarios_proximos,
    nota_de_blitz,
    comando_de_pensar,
    comando_de_posicao,
    desafio_da_propria_conta,
    lance_a_jogar,
    nota_de_desempenho,
    nota_para_procurar,
    resposta_ao_desafio,
)

FEN_COM_PRETAS_NA_VEZ = "7k/8/8/8/8/8/1q6/K6R b - - 0 1"


def desafio(variante: str = "standard", ritmo: str = "blitz") -> dict:
    """Um desafio como o Lichess manda no fluxo de acontecimentos."""
    return {"id": "abc", "variant": {"key": variante}, "speed": ritmo}


def estado(lances: str = "", situacao: str = "started") -> dict:
    """O estado de uma partida como o Lichess manda (tempos em milissegundos)."""
    return {"moves": lances, "wtime": 60000, "btime": 50000, "winc": 1000, "binc": 0, "status": situacao}


class TestDesafios(unittest.TestCase):
    def test_aceita_xadrez_normal_com_relogio(self) -> None:
        self.assertEqual(resposta_ao_desafio(desafio()), ("accept", ""))
        self.assertEqual(resposta_ao_desafio(desafio(ritmo="bullet")), ("accept", ""))
        self.assertEqual(resposta_ao_desafio(desafio(ritmo="classical")), ("accept", ""))

    def test_recusa_outras_variantes(self) -> None:
        self.assertEqual(resposta_ao_desafio(desafio(variante="chess960")), ("decline", "standard"))

    def test_recusa_partida_por_correspondencia_ou_sem_relogio(self) -> None:
        self.assertEqual(resposta_ao_desafio(desafio(ritmo="correspondence")), ("decline", "timeControl"))
        self.assertEqual(resposta_ao_desafio(desafio(ritmo="unlimited")), ("decline", "timeControl"))


class TestDesafioDaPropriaConta(unittest.TestCase):
    def test_o_desafio_criado_pela_conta_do_bot_e_dela(self) -> None:
        self.assertTrue(desafio_da_propria_conta({"challenger": {"id": "peao_ia"}}, "Peao_IA"))

    def test_o_desafio_de_outra_pessoa_nao_e(self) -> None:
        self.assertFalse(desafio_da_propria_conta({"challenger": {"id": "fulano"}}, "Peao_IA"))


def bot(nome: str, nota: int | None) -> dict:
    """Um bot da lista dos que estão online (sem nota de blitz quando `nota` é None)."""
    perfis = {None: {}}.get(nota, {"blitz": {"rating": nota}})
    return {"id": nome.lower(), "username": nome, "perfs": perfis}


class TestProcura(unittest.TestCase):
    def test_a_nota_de_blitz_vem_do_perfil(self) -> None:
        self.assertEqual(nota_de_blitz(bot("A", 1720)), 1720)

    def test_sem_partidas_de_blitz_a_nota_e_a_inicial_do_lichess(self) -> None:
        self.assertEqual(nota_de_blitz(bot("A", None)), 1500)

    def test_a_nota_provisoria_vale_a_inicial(self) -> None:
        # Conta de bot nova começa no Lichess com 3000 provisório, sem partida nenhuma.
        provisoria = {"perfs": {"blitz": {"rating": 3000, "prov": True}}}

        self.assertEqual(nota_de_blitz(provisoria), 1500)

    def test_os_adversarios_sao_os_de_nota_mais_perto(self) -> None:
        bots = [bot("Forte", 2600), bot("Perto", 1550), bot("Meio", 1900), bot("Fraco", 1300)]

        nomes = list(map(lambda bot: bot["username"], adversarios_proximos(bots, "Peao_IA", 1500, 3)))

        self.assertEqual(nomes, ["Perto", "Fraco", "Meio"])

    def test_bot_sem_nota_firme_de_blitz_fica_de_fora(self) -> None:
        provisorio = {"id": "novo", "perfs": {"blitz": {"rating": 3000, "prov": True}}}

        self.assertEqual(adversarios_proximos([provisorio, bot("SemBlitz", None)], "Peao_IA", 1500, 3), [])

    def test_o_bot_nao_desafia_a_si_mesmo(self) -> None:
        self.assertEqual(adversarios_proximos([bot("Peao_IA", 1500)], "Peao_IA", 1500, 3), [])


def jogo(brancas: str, nota_brancas: int, pretas: str, nota_pretas: int, vencedor: str | None) -> dict:
    """Uma partida como o Lichess exporta (sem `winner` quando empata)."""
    jogadores = {
        "white": {"user": {"id": brancas.lower()}, "rating": nota_brancas},
        "black": {"user": {"id": pretas.lower()}, "rating": nota_pretas},
    }
    return {"players": jogadores, **{None: {}}.get(vencedor, {"winner": vencedor})}


class TestDesempenho(unittest.TestCase):
    def test_sem_partidas_o_desempenho_e_a_nota_inicial(self) -> None:
        self.assertEqual(nota_de_desempenho([], "Peao_IA"), 1500)

    def test_so_vitorias_vale_a_media_dos_adversarios_mais_400(self) -> None:
        partidas = [jogo("Peao_IA", 3000, "A", 1400, "white"), jogo("B", 1600, "Peao_IA", 3000, "black")]

        self.assertEqual(nota_de_desempenho(partidas, "Peao_IA"), 1900)

    def test_derrota_e_empate_contam(self) -> None:
        partidas = [
            jogo("Peao_IA", 3000, "A", 2000, "black"),
            jogo("B", 2000, "Peao_IA", 3000, None),
            jogo("C", 2000, "Peao_IA", 3000, "black"),
            jogo("Peao_IA", 3000, "D", 2000, "white"),
        ]

        self.assertEqual(nota_de_desempenho(partidas, "Peao_IA"), 2100)

    def test_nota_firme_do_lichess_vale_mais_que_o_desempenho(self) -> None:
        firme = {"perfs": {"blitz": {"rating": 1800, "prov": False}}}
        provisoria = {"perfs": {"blitz": {"rating": 3000, "prov": True}}}
        partidas = [jogo("Peao_IA", 3000, "A", 1400, "white")]

        self.assertEqual(nota_para_procurar(firme, partidas, "Peao_IA"), 1800)
        self.assertEqual(nota_para_procurar(provisoria, partidas, "Peao_IA"), 1800)
        self.assertEqual(nota_para_procurar(provisoria, [], "Peao_IA"), 1500)


class TestPartida(unittest.TestCase):
    def test_a_posicao_inicial_vira_startpos_com_os_lances(self) -> None:
        self.assertEqual(comando_de_posicao("startpos", ""), "position startpos")
        self.assertEqual(comando_de_posicao("startpos", "e2e4 e7e5"), "position startpos moves e2e4 e7e5")

    def test_outra_posicao_vai_pela_fen(self) -> None:
        self.assertEqual(
            comando_de_posicao(FEN_COM_PRETAS_NA_VEZ, "b2a1"),
            f"position fen {FEN_COM_PRETAS_NA_VEZ} moves b2a1",
        )

    def test_o_relogio_vai_para_o_go(self) -> None:
        self.assertEqual(comando_de_pensar(estado()), "go wtime 60000 btime 50000 winc 1000 binc 0")


class TestLanceAJogar(unittest.TestCase):
    def test_as_brancas_jogam_quando_o_numero_de_lances_e_par(self) -> None:
        self.assertTrue(lance_a_jogar("white", "startpos", estado()))
        self.assertTrue(lance_a_jogar("white", "startpos", estado("e2e4 e7e5")))
        self.assertFalse(lance_a_jogar("black", "startpos", estado("e2e4 e7e5")))

    def test_as_pretas_jogam_quando_o_numero_de_lances_e_impar(self) -> None:
        self.assertTrue(lance_a_jogar("black", "startpos", estado("e2e4")))
        self.assertFalse(lance_a_jogar("white", "startpos", estado("e2e4")))

    def test_a_fen_diz_quem_comeca(self) -> None:
        self.assertTrue(lance_a_jogar("black", FEN_COM_PRETAS_NA_VEZ, estado()))
        self.assertTrue(lance_a_jogar("white", FEN_COM_PRETAS_NA_VEZ, estado("b2a1")))

    def test_partida_terminada_nao_tem_lance(self) -> None:
        self.assertFalse(lance_a_jogar("white", "startpos", estado(situacao="mate")))


if __name__ == "__main__":
    unittest.main()
