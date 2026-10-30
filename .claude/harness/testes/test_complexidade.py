"""Testes da medição de complexidade ciclomática (meta: 1 por função)."""

import textwrap
import unittest

from guardiao.complexidade import medir_python


def _medir(codigo: str) -> dict[str, int]:
    return {medida.nome: medida.valor for medida in medir_python(textwrap.dedent(codigo))}


class TestComplexidade(unittest.TestCase):
    def test_funcao_sem_decisoes_vale_um(self):
        self.assertEqual(_medir("def f():\n    return 1\n"), {"f": 1})

    def test_cada_if_e_elif_soma_um(self):
        codigo = """
        def f(x):
            if x > 0:
                return 1
            elif x < 0:
                return -1
            return 0
        """
        self.assertEqual(_medir(codigo)["f"], 3)

    def test_lacos_e_tratamento_de_erro_somam_um_cada(self):
        codigo = """
        def f(itens):
            for item in itens:
                while item:
                    item -= 1
            try:
                pass
            except ValueError:
                pass
        """
        self.assertEqual(_medir(codigo)["f"], 4)

    def test_operadores_logicos_somam_por_operando_extra(self):
        self.assertEqual(_medir("def f(a, b, c):\n    return a and b or c\n")["f"], 3)

    def test_compreensao_soma_o_laco_e_cada_filtro(self):
        self.assertEqual(_medir("def f(xs):\n    return [x for x in xs if x]\n")["f"], 3)

    def test_expressao_condicional_soma_um(self):
        self.assertEqual(_medir("def f(x):\n    return 1 if x else 2\n")["f"], 2)

    def test_funcao_interna_e_medida_separadamente(self):
        codigo = """
        def externa():
            def interna(x):
                if x:
                    return 1
            return interna
        """
        self.assertEqual(_medir(codigo), {"externa": 1, "interna": 2})

    def test_metodos_de_classe_sao_medidos(self):
        codigo = """
        class Peca:
            def mover(self, x):
                if x:
                    return x
        """
        self.assertEqual(_medir(codigo), {"mover": 2})

    def test_codigo_com_erro_de_sintaxe_nao_gera_medidas(self):
        self.assertEqual(medir_python("def f(:\n"), [])
