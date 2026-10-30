"""Testes da guarda de arquivos que só podem ser criados, nunca alterados."""

from guardiao.achado import Nivel
from guardiao.guarda_imutavel import verificar_imutavel
from testes.apoio import TesteComProjeto


class TestGuardaImutavel(TesteComProjeto):
    def test_bloqueia_alterar_versao_de_conhecimento_existente(self):
        self.criar("versoes/v0/manifesto.json", "{}")

        achados = verificar_imutavel(self.edicao("versoes/v0/manifesto.json"))

        self.assertEqual(achados[0].nivel, Nivel.NEGAR)
        self.assertIn("versoes/v0/manifesto.json", achados[0].motivo)

    def test_libera_criar_versao_nova(self):
        self.assertEqual(verificar_imutavel(self.edicao("versoes/v1/manifesto.json")), [])

    def test_bloqueia_reescrever_o_historico_de_avaliacoes(self):
        self.criar("relatorios/historico.jsonl", "{}\n")

        self.assertNotEqual(verificar_imutavel(self.edicao("relatorios/historico.jsonl")), [])

    def test_bloqueia_alterar_decisao_ja_registrada(self):
        self.criar("docs/decisoes/0001-rust-e-python.md", "# decisão")

        evento = self.edicao("docs/decisoes/0001-rust-e-python.md")

        self.assertNotEqual(verificar_imutavel(evento), [])

    def test_arquivos_comuns_podem_ser_alterados(self):
        self.criar("docs/ROTEIRO.md", "# roteiro")

        self.assertEqual(verificar_imutavel(self.edicao("docs/ROTEIRO.md")), [])
