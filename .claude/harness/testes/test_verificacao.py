"""Testes da execução das suítes de teste do projeto."""

import subprocess
import sys
import types
from pathlib import Path
from unittest import mock

from guardiao.verificacao import (
    SUITE_DE_FORMATACAO_RUST,
    SUITE_DO_CLIPPY,
    SUITE_DO_MOTOR,
    SUITES,
    Suite,
    executar_suites,
    ha_alteracoes,
    localizar_cargo,
)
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


class TestSuitesDoProjeto(TesteComProjeto):
    def test_suite_do_motor_mede_a_cobertura_com_cada_teste_num_processo(self):
        self.assertIn(SUITE_DO_MOTOR, SUITES)
        self.assertEqual(SUITE_DO_MOTOR.marcador, "Cargo.toml")
        self.assertEqual(SUITE_DO_MOTOR.comando[0], sys.executable)
        self.assertIn("guardiao.cobertura_do_motor", SUITE_DO_MOTOR.comando[-1])

    def test_a_suite_do_motor_chama_a_medicao_de_dentro_do_projeto(self):
        programa = SUITE_DO_MOTOR.comando[-1]
        chamadas = []
        modulo = types.ModuleType("guardiao.cobertura_do_motor")
        modulo.principal = lambda raiz: chamadas.append(raiz) or 0

        with mock.patch.dict(sys.modules, {"guardiao.cobertura_do_motor": modulo}), self.assertRaises(SystemExit):
            exec(programa, {})

        self.assertEqual(chamadas, [Path.cwd()])

    def test_motor_precisa_estar_formatado(self):
        self.assertIn(SUITE_DE_FORMATACAO_RUST, SUITES)
        self.assertEqual(SUITE_DE_FORMATACAO_RUST.marcador, "Cargo.toml")
        self.assertEqual(SUITE_DE_FORMATACAO_RUST.comando[1:], ("fmt", "--all", "--check"))

    def test_motor_nao_pode_ter_aviso_do_clippy(self):
        self.assertIn(SUITE_DO_CLIPPY, SUITES)
        self.assertEqual(SUITE_DO_CLIPPY.marcador, "Cargo.toml")
        self.assertEqual(SUITE_DO_CLIPPY.comando[1], "clippy")
        self.assertEqual(SUITE_DO_CLIPPY.comando[-2:], ("-D", "warnings"))


class TestLocalizarCargo(TesteComProjeto):
    def test_usa_o_cargo_do_path_quando_existe(self):
        self.assertEqual(localizar_cargo(lambda _: "/usr/bin/cargo", self.raiz), "/usr/bin/cargo")

    def test_sem_cargo_no_path_usa_a_instalacao_do_rustup(self):
        esperado = str(self.raiz / ".cargo" / "bin" / "cargo")

        self.assertEqual(localizar_cargo(lambda _: None, self.raiz), esperado)


class TestHaAlteracoes(TesteComProjeto):
    def test_detecta_arquivos_alterados_no_git(self):
        subprocess.run(["git", "init", "-q"], cwd=self.raiz, check=True)
        self.assertFalse(ha_alteracoes(self.raiz))

        self.criar("novo.txt", "oi")

        self.assertTrue(ha_alteracoes(self.raiz))
