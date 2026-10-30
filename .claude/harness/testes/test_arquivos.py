"""Testes das utilidades de arquivo usadas pelas guardas."""

from guardiao.arquivos import casa_algum, existe_no_projeto, ler
from testes.apoio import TesteComProjeto


class TestArquivos(TesteComProjeto):
    def test_ler_arquivo_inexistente_devolve_texto_vazio(self):
        self.assertEqual(ler(self.raiz / "nada.txt"), "")

    def test_ler_devolve_o_conteudo(self):
        self.assertEqual(ler(self.criar("a.txt", "oi")), "oi")

    def test_casa_algum_aceita_curingas(self):
        self.assertTrue(casa_algum("versoes/v3/manifesto.json", ("versoes/*/manifesto.json",)))
        self.assertFalse(casa_algum("docs/ROTEIRO.md", ("versoes/*",)))

    def test_encontra_arquivo_em_qualquer_subpasta(self):
        self.criar("motor/tests/lances.rs")

        self.assertTrue(existe_no_projeto(self.raiz, "tests/lances.rs"))

    def test_ignora_pastas_geradas(self):
        self.criar("target/debug/test_x.py")
        self.criar(".venv/lib/test_x.py")

        self.assertFalse(existe_no_projeto(self.raiz, "test_x.py"))
