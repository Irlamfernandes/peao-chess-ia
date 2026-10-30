"""Testes do formato JSON das respostas que os hooks devolvem ao Claude Code."""

import unittest

from guardiao.achado import Achado, Nivel
from guardiao.respostas import avisar, bloquear_parada, contexto, decidir

NEGAR = Achado(Nivel.NEGAR, "proibido")
PERGUNTAR = Achado(Nivel.PERGUNTAR, "confirme")


class TestDecidir(unittest.TestCase):
    def test_sem_achados_nao_responde_nada(self):
        self.assertEqual(decidir([]), {})

    def test_achado_de_negacao_nega(self):
        saida = decidir([NEGAR])["hookSpecificOutput"]

        self.assertEqual(saida["hookEventName"], "PreToolUse")
        self.assertEqual(saida["permissionDecision"], "deny")

    def test_achado_de_pergunta_pede_confirmacao_ao_usuario(self):
        self.assertEqual(decidir([PERGUNTAR])["hookSpecificOutput"]["permissionDecision"], "ask")

    def test_o_achado_mais_grave_decide_e_todos_os_motivos_aparecem(self):
        saida = decidir([PERGUNTAR, NEGAR])["hookSpecificOutput"]

        self.assertEqual(saida["permissionDecision"], "deny")
        self.assertEqual(saida["permissionDecisionReason"], "confirme\n\nproibido")


class TestOutrasRespostas(unittest.TestCase):
    def test_contexto_sem_linhas_nao_responde_nada(self):
        self.assertEqual(contexto("PostToolUse", []), {})

    def test_contexto_informa_o_evento(self):
        saida = contexto("SessionStart", ["x"])["hookSpecificOutput"]

        self.assertEqual(saida, {"hookEventName": "SessionStart", "additionalContext": "x"})

    def test_bloquear_parada_explica_o_motivo(self):
        self.assertEqual(bloquear_parada("r"), {"decision": "block", "reason": "r"})

    def test_avisar_mostra_mensagem_ao_usuario(self):
        self.assertEqual(avisar("m"), {"systemMessage": "m"})
