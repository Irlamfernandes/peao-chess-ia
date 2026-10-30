"""Testes do medidor de cobertura de linhas, feito do zero com sys.monitoring."""

import io
import sys
import textwrap

from guardiao.cobertura import (
    linhas_executaveis,
    linhas_faltando,
    monitorar,
    principal,
    registrar_linha,
)
from testes.apoio import TesteComProjeto

# Ferramenta diferente da usada pela medição real, que pode estar rodando por fora.
FERRAMENTA_DE_TESTE = sys.monitoring.PROFILER_ID

MODULO = textwrap.dedent(
    """\
    def usada():
        return 1


    def esquecida():
        return 2


    class Contrato:
        def assinatura(self):
            ...
    """
)


def _funcao_observada() -> int:
    total = 1
    return total


class TestLinhasExecutaveis(TesteComProjeto):
    def test_lista_as_linhas_com_codigo(self):
        linhas = linhas_executaveis(self.criar("m.py", MODULO))

        self.assertTrue({1, 2, 5, 6}.issubset(linhas))

    def test_corpo_de_assinatura_com_reticencias_nao_conta(self):
        self.assertNotIn(11, linhas_executaveis(self.criar("m.py", MODULO)))


class TestMonitorar(TesteComProjeto):
    def test_registra_as_linhas_executadas(self):
        with monitorar(FERRAMENTA_DE_TESTE) as executadas:
            _funcao_observada()

        linha_do_corpo = _funcao_observada.__code__.co_firstlineno + 1
        self.assertIn((__file__, linha_do_corpo), executadas)


class TestRegistrarLinha(TesteComProjeto):
    def test_guarda_arquivo_e_linha_e_desliga_o_evento_repetido(self):
        executadas = set()

        resposta = registrar_linha(executadas, _funcao_observada.__code__, 7)

        self.assertEqual(executadas, {(__file__, 7)})
        self.assertIs(resposta, sys.monitoring.DISABLE)


class TestLinhasFaltando(TesteComProjeto):
    def test_aponta_as_linhas_que_nenhum_teste_executou(self):
        arquivo = self.criar("m.py", MODULO)
        nome = str(arquivo)
        executadas = {(nome, 1), (nome, 2), (nome, 5), (nome, 9), (nome, 10)}

        self.assertEqual(linhas_faltando([arquivo], executadas), {arquivo: [6]})

    def test_tudo_executado_nao_falta_nada(self):
        arquivo = self.criar("m.py", "x = 1\n")

        self.assertEqual(linhas_faltando([arquivo], {(str(arquivo), 1)}), {})


class TestPrincipal(TesteComProjeto):
    """A medição completa, com um 'rodador de testes' falso no lugar da suíte real."""

    def _medir(self, codigo_do_teste: str, testes_passam: bool = True) -> tuple[int, str]:
        modulo = self.criar("guardiao/m.py", "def f():\n    return 1\n")
        saida = io.StringIO()

        def rodar_testes(_raiz) -> bool:
            exec(compile(codigo_do_teste, str(modulo), "exec"), {})
            return testes_passam

        codigo = principal(self.raiz, saida, rodar_testes, FERRAMENTA_DE_TESTE)
        return codigo, saida.getvalue()

    def test_cem_por_cento_e_testes_verdes_passa(self):
        codigo, texto = self._medir("def f():\n    return 1\nf()\n")

        self.assertEqual(codigo, 0)
        self.assertIn("100%", texto)

    def test_linha_sem_teste_reprova_e_aponta_onde(self):
        codigo, texto = self._medir("def f():\n    return 1\n")

        self.assertEqual(codigo, 1)
        self.assertIn("m.py: linhas 2", texto)

    def test_teste_vermelho_reprova_mesmo_com_cobertura_total(self):
        codigo, _ = self._medir("def f():\n    return 1\nf()\n", testes_passam=False)

        self.assertEqual(codigo, 1)
