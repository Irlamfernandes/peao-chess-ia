"""Testes do contexto entregue ao Claude no início de cada sessão."""

import unittest

from guardiao.contexto import montar_contexto, ultima_entrada
from testes.apoio import TesteComProjeto

DIARIO = "# Diário\n\n## 2026-10-28\nantiga\n\n## 2026-10-29\nrecente\n"


class TestMontarContexto(TesteComProjeto):
    def test_inclui_o_roteiro_e_so_a_ultima_entrada_do_diario(self):
        self.criar("docs/ROTEIRO.md", "# Roteiro\nFase 1: harness")
        self.criar("docs/DIARIO.md", DIARIO)

        texto = montar_contexto(self.raiz)

        self.assertIn("Fase 1: harness", texto)
        self.assertIn("recente", texto)
        self.assertNotIn("antiga", texto)

    def test_inclui_onde_estamos_no_caderno_de_ensinamentos(self):
        self.criar(
            "docs/ENSINAMENTOS.md",
            "# Caderno\n\n## Onde estamos\n\nv1: valor das peças\n\n## Livros\n\ndetalhe longo\n",
        )

        texto = montar_contexto(self.raiz)

        self.assertIn("v1: valor das peças", texto)
        self.assertNotIn("detalhe longo", texto)

    def test_avisa_quando_um_arquivo_de_memoria_nao_existe(self):
        self.assertIn("arquivo não encontrado: docs/ROTEIRO.md", montar_contexto(self.raiz))


class TestUltimaEntrada(unittest.TestCase):
    def test_pega_a_secao_mais_recente(self):
        self.assertEqual(ultima_entrada(DIARIO), "## 2026-10-29\nrecente")

    def test_diario_sem_entradas_volta_inteiro(self):
        self.assertEqual(ultima_entrada("# Diário"), "# Diário")
