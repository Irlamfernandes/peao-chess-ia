"""Testes da cobertura do motor com cada teste num processo próprio."""

import io
import json
import os
import subprocess
import sys
import unittest
from pathlib import Path

from guardiao.cobertura_do_motor import (
    COMANDO_DO_RELATORIO,
    executar_de_verdade,
    executaveis_de_teste,
    ler_ambiente,
    medir,
    principal,
    testes_listados,
)


def _feito(codigo: int = 0, saida: str = "", erro: str = "") -> subprocess.CompletedProcess:
    return subprocess.CompletedProcess((), codigo, saida, erro)


def _mensagem(executavel: str | None, teste: bool, manifesto: str = "/p/motor/Cargo.toml") -> str:
    return json.dumps({
        "reason": "compiler-artifact",
        "executable": executavel,
        "manifest_path": manifesto,
        "profile": {"test": teste},
    })


class TestLeituras(unittest.TestCase):
    def test_le_as_variaveis_do_show_env(self):
        texto = "export LLVM_PROFILE_FILE='/a/b-%p.profraw'\nexport CARGO_LLVM_COV=1\n"

        self.assertEqual(ler_ambiente(texto), {"LLVM_PROFILE_FILE": "/a/b-%p.profraw", "CARGO_LLVM_COV": "1"})

    def test_so_os_executaveis_de_teste_com_a_pasta_do_pacote(self):
        mensagens = "\n".join([
            _mensagem("/t/motor-1", True),
            _mensagem("/t/peao", False),
            _mensagem(None, True),
            json.dumps({"reason": "build-finished", "success": True}),
        ])

        self.assertEqual(executaveis_de_teste(mensagens), [("/t/motor-1", Path("/p/motor"))])

    def test_le_os_nomes_dos_testes_da_listagem(self):
        listagem = "a::testes::um: test\nb::dois: test\n\n2 tests, 0 benchmarks\n"

        self.assertEqual(testes_listados(listagem), ["a::testes::um", "b::dois"])


class FalsoCargo:
    """Responde aos comandos do cargo e dos testes como se rodassem de verdade."""

    def __init__(self, compila: bool = True, reprovados: tuple[str, ...] = (), relatorio: int = 0):
        self.compila = compila
        self.reprovados = reprovados
        self.relatorio = relatorio
        self.chamadas: list[tuple[tuple[str, ...], dict[str, str], Path]] = []

    def __call__(self, comando: tuple[str, ...], ambiente: dict[str, str], pasta: Path):
        self.chamadas.append((comando, ambiente, pasta))
        respostas = {
            "show-env": lambda: _feito(saida="export LLVM_PROFILE_FILE='/r/target/cobertura/x.profraw'\n"),
            "clean": _feito,
            "test": lambda: _feito(0 if self.compila else 101, _mensagem("/t/motor-1", True), "erro de compilação"),
            "report": lambda: _feito(self.relatorio, "TOTAL 100.00%"),
            "--list": lambda: _feito(saida="um: test\ndois: test\n"),
            "--exact": lambda: _feito(int(comando[-1] in self.reprovados), "", f"saída de {comando[-1]}"),
        }
        chave = next(filter(respostas.__contains__, comando))
        return respostas[chave]()


class TestMedir(unittest.TestCase):
    def _medir(self, cargo: FalsoCargo) -> tuple[int, str]:
        saida = io.StringIO()
        codigo = medir(Path("/r"), cargo, saida, cargo_do_sistema="cargo")
        return codigo, saida.getvalue()

    def test_roda_cada_teste_num_processo_com_o_ambiente_da_cobertura(self):
        cargo = FalsoCargo()

        codigo, saida = self._medir(cargo)

        testes = [(comando, ambiente, pasta) for comando, ambiente, pasta in cargo.chamadas if "--exact" in comando]
        self.assertEqual(codigo, 0)
        self.assertEqual(sorted(comando[-1] for comando, _, _ in testes), ["dois", "um"])
        self.assertTrue(all(a["LLVM_PROFILE_FILE"] == "/r/target/cobertura/x.profraw" for _, a, _ in testes))
        self.assertTrue(all(pasta == Path("/p/motor") for _, _, pasta in testes))
        self.assertIn("TOTAL 100.00%", saida)

    def test_usa_uma_pasta_propria_para_nao_recompilar_o_motor_normal(self):
        cargo = FalsoCargo()

        self._medir(cargo)

        self.assertEqual(cargo.chamadas[0][1]["CARGO_TARGET_DIR"], str(Path("/r/target/cobertura")))

    def test_apaga_so_as_medicoes_antigas_antes_de_rodar(self):
        cargo = FalsoCargo()

        self._medir(cargo)

        self.assertIn(("cargo", "llvm-cov", "clean", "--profraw-only"), [c for c, _, _ in cargo.chamadas])

    def test_o_relatorio_exige_cem_por_cento_sem_o_main(self):
        cargo = FalsoCargo()

        self._medir(cargo)

        self.assertEqual(cargo.chamadas[-1][0], ("cargo", *COMANDO_DO_RELATORIO))
        self.assertIn("--fail-under-lines=100", COMANDO_DO_RELATORIO)
        regra = COMANDO_DO_RELATORIO[COMANDO_DO_RELATORIO.index("--ignore-filename-regex") + 1]
        self.assertRegex("motor/src/main.rs", regra)
        self.assertNotRegex("motor/src/principal.rs", regra)

    def test_falta_de_cobertura_reprova(self):
        codigo, _ = self._medir(FalsoCargo(relatorio=1))

        self.assertEqual(codigo, 1)

    def test_teste_que_falha_reprova_com_o_nome_e_a_saida(self):
        codigo, saida = self._medir(FalsoCargo(reprovados=("dois",)))

        self.assertEqual(codigo, 1)
        self.assertIn("dois", saida)
        self.assertIn("saída de dois", saida)

    def test_erro_de_compilacao_reprova_com_a_mensagem(self):
        codigo, saida = self._medir(FalsoCargo(compila=False))

        self.assertEqual(codigo, 1)
        self.assertIn("erro de compilação", saida)


class TestPontaReal(unittest.TestCase):
    def test_executa_de_verdade_na_pasta_e_com_o_ambiente(self):
        comando = (sys.executable, "-c", "import os; print(os.getcwd(), os.environ['PEAO_TESTE'])")

        processo = executar_de_verdade(comando, {**os.environ, "PEAO_TESTE": "sim"}, Path("/"))

        self.assertEqual(processo.stdout.strip(), "/ sim")

    def test_principal_mede_com_o_cargo_do_sistema(self):
        cargo = FalsoCargo()
        saida = io.StringIO()

        codigo = principal(Path("/r"), cargo, saida)

        self.assertEqual(codigo, 0)
        self.assertTrue(cargo.chamadas[0][0][0].endswith("cargo"))
