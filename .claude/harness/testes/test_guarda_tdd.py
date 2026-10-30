"""Testes da guarda do TDD: sem teste, não tem código."""

import unittest

from guardiao.achado import Nivel
from guardiao.guarda_tdd import SemExigencia, verificar_tdd
from testes.apoio import TesteComProjeto


class TestGuardaTddPython(TesteComProjeto):
    def test_bloqueia_codigo_python_sem_teste(self):
        achados = verificar_tdd(self.edicao("peao/tabuleiro.py"))

        self.assertEqual(achados[0].nivel, Nivel.NEGAR)
        self.assertIn("test_tabuleiro.py", achados[0].motivo)

    def test_libera_codigo_python_que_ja_tem_teste(self):
        self.criar("testes/test_tabuleiro.py")

        self.assertEqual(verificar_tdd(self.edicao("peao/tabuleiro.py")), [])

    def test_o_proprio_teste_sempre_pode_ser_escrito_primeiro(self):
        self.assertEqual(verificar_tdd(self.edicao("testes/test_tabuleiro.py")), [])

    def test_codigo_de_apoio_dentro_da_pasta_de_testes_e_codigo_de_teste(self):
        self.assertEqual(verificar_tdd(self.edicao("projeto/testes/apoio.py")), [])

    def test_arquivos_de_pacote_e_de_entrada_sao_isentos(self):
        self.assertEqual(verificar_tdd(self.edicao("peao/__init__.py")), [])
        self.assertEqual(verificar_tdd(self.edicao("peao/__main__.py")), [])

    def test_teste_dentro_de_ambiente_virtual_nao_conta(self):
        self.criar(".venv/lib/test_tabuleiro.py")

        self.assertNotEqual(verificar_tdd(self.edicao("peao/tabuleiro.py")), [])


class TestGuardaTddRust(TesteComProjeto):
    def test_bloqueia_codigo_rust_sem_modulo_de_testes(self):
        achados = verificar_tdd(self.edicao("motor/src/lances.rs", "pub fn gerar() {}"))

        self.assertIn("#[cfg(test)]", achados[0].motivo)

    def test_libera_rust_com_testes_no_conteudo_novo(self):
        conteudo = "pub fn gerar() {}\n#[cfg(test)]\nmod testes {}"

        self.assertEqual(verificar_tdd(self.edicao("motor/src/lances.rs", conteudo)), [])

    def test_libera_troca_de_trecho_em_rust_que_ja_tem_testes(self):
        self.criar("motor/src/lances.rs", "pub fn x() {}\n#[cfg(test)]\nmod testes {}")

        evento = self.edicao_parcial("motor/src/lances.rs", "pub fn x() {}", "pub fn y() {}")

        self.assertEqual(verificar_tdd(evento), [])

    def test_bloqueia_reescrever_rust_apagando_os_testes(self):
        self.criar("motor/src/lances.rs", "#[cfg(test)]\nmod testes {}")

        self.assertNotEqual(verificar_tdd(self.edicao("motor/src/lances.rs", "pub fn x() {}")), [])

    def test_libera_rust_com_teste_de_integracao(self):
        self.criar("motor/tests/lances.rs")

        self.assertEqual(verificar_tdd(self.edicao("motor/src/lances.rs", "pub fn x() {}")), [])

    def test_pontos_de_entrada_rust_sao_isentos(self):
        self.assertEqual(verificar_tdd(self.edicao("motor/src/main.rs", "fn main() {}")), [])


class TestGuardaTddOutrosArquivos(TesteComProjeto):
    def test_documentacao_e_configuracao_nao_exigem_teste(self):
        self.assertEqual(verificar_tdd(self.edicao("docs/ROTEIRO.md")), [])

    def test_null_object_cumpre_o_contrato_sem_exigir_nada(self):
        evento = self.edicao("docs/ROTEIRO.md")
        sem_exigencia = SemExigencia()

        self.assertTrue(sem_exigencia.dispensa_teste(evento))
        self.assertTrue(sem_exigencia.tem_teste(evento))
        self.assertEqual(sem_exigencia.orientacao(evento), "")


if __name__ == "__main__":
    unittest.main()
