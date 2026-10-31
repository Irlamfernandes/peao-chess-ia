"""Testes da execução das suítes de teste do projeto."""

import subprocess
import sys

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
    def test_suite_do_motor_exige_cobertura_total(self):
        self.assertIn(SUITE_DO_MOTOR, SUITES)
        self.assertEqual(SUITE_DO_MOTOR.marcador, "Cargo.toml")
        self.assertTrue(SUITE_DO_MOTOR.comando[0].endswith("cargo"))
        self.assertEqual(SUITE_DO_MOTOR.comando[1], "llvm-cov")
        self.assertIn("--fail-under-lines=100", SUITE_DO_MOTOR.comando)

    def test_o_main_rs_fica_fora_da_cobertura_porque_so_liga_as_pecas(self):
        regra = SUITE_DO_MOTOR.comando[SUITE_DO_MOTOR.comando.index("--ignore-filename-regex") + 1]

        self.assertRegex("motor/src/main.rs", regra)
        self.assertNotRegex("motor/src/principal.rs", regra)
        self.assertNotRegex("motor/src/regras/casa.rs", regra)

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
