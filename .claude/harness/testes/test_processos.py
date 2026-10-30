"""Testes da execução de comandos externos (git, testes)."""

import sys

from guardiao.processos import CODIGO_COMANDO_NAO_ENCONTRADO, rodar
from testes.apoio import TesteComProjeto


class TestRodar(TesteComProjeto):
    def test_captura_a_saida_do_comando(self):
        processo = rodar((sys.executable, "-c", "print('ola')"), self.raiz)

        self.assertEqual(processo.returncode, 0)
        self.assertEqual(processo.stdout.strip(), "ola")

    def test_programa_inexistente_vira_falha_em_vez_de_excecao(self):
        processo = rodar(("programa-que-nao-existe-peao",), self.raiz)

        self.assertEqual(processo.returncode, CODIGO_COMANDO_NAO_ENCONTRADO)
        self.assertIn("programa-que-nao-existe-peao", processo.stderr)
