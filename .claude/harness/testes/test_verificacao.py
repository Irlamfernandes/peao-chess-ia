"""Testes da execução das suítes de teste do projeto."""

import subprocess
import sys

from guardiao.verificacao import Suite, executar_suites, ha_alteracoes
from testes.apoio import TesteComProjeto


def _suite(codigo_python: str) -> Suite:
    """Suíte falsa do 'Rust' que só roda se existir Cargo.toml."""
    return Suite("rust", "Cargo.toml", (sys.executable, "-c", codigo_python))


class TestExecutarSuites(TesteComProjeto):
    def test_suite_sem_seu_marcador_no_projeto_nao_roda(self):
        self.assertEqual(executar_suites(self.raiz, (_suite("raise SystemExit(1)"),)), [])

    def test_suite_que_passa_nao_gera_falha(self):
        self.criar("Cargo.toml")

        self.assertEqual(executar_suites(self.raiz, (_suite("pass"),)), [])

    def test_suite_que_falha_e_relatada_com_a_saida(self):
        self.criar("Cargo.toml")

        falhas = executar_suites(self.raiz, (_suite("print('quebrou'); raise SystemExit(1)"),))

        self.assertEqual(falhas[0].nome, "rust")
        self.assertIn("quebrou", falhas[0].saida)


class TestHaAlteracoes(TesteComProjeto):
    def test_detecta_arquivos_alterados_no_git(self):
        subprocess.run(["git", "init", "-q"], cwd=self.raiz, check=True)
        self.assertFalse(ha_alteracoes(self.raiz))

        self.criar("novo.txt", "oi")

        self.assertTrue(ha_alteracoes(self.raiz))
