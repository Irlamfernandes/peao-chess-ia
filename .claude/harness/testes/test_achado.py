"""Testes dos achados: o que uma guarda encontrou e quão grave é."""

import unittest

from guardiao.achado import Achado, Nivel, negar_se, perguntar_se


class TestAchado(unittest.TestCase):
    def test_negar_se_a_condicao_for_verdadeira(self):
        self.assertEqual(negar_se(True, "m"), [Achado(Nivel.NEGAR, "m")])

    def test_nao_negar_se_a_condicao_for_falsa(self):
        self.assertEqual(negar_se(False, "m"), [])

    def test_perguntar_se_a_condicao_for_verdadeira(self):
        self.assertEqual(perguntar_se(True, "m"), [Achado(Nivel.PERGUNTAR, "m")])

    def test_negar_e_mais_grave_que_perguntar(self):
        self.assertGreater(Nivel.NEGAR, Nivel.PERGUNTAR)
