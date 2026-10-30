"""Testes da guarda contra enfraquecer testes (apagar ou pular).

As marcas de pulo são montadas por concatenação para que este próprio arquivo
não seja confundido com um teste sendo pulado.
"""

from guardiao.achado import Nivel
from guardiao.guarda_testes import verificar_testes
from testes.apoio import TesteComProjeto

DOIS_TESTES_PY = "def test_a():\n    pass\n\ndef test_b():\n    pass\n"
UM_TESTE_PY = "def test_a():\n    pass\n"
PULO_PY = "@unittest." + "skip('depois')\n"
DOIS_TESTES_RS = "#[test]\nfn a() {}\n#[test]\nfn b() {}\n"
IGNORAR_RS = "#[" + "ignore]\n"


class TestGuardaTestes(TesteComProjeto):
    def test_apagar_teste_python_pede_confirmacao_ao_usuario(self):
        self.criar("testes/test_x.py", DOIS_TESTES_PY)

        achados = verificar_testes(self.edicao("testes/test_x.py", UM_TESTE_PY))

        self.assertEqual(achados[0].nivel, Nivel.PERGUNTAR)
        self.assertIn("2 → 1", achados[0].motivo)

    def test_manter_ou_aumentar_os_testes_e_livre(self):
        self.criar("testes/test_x.py", UM_TESTE_PY)

        self.assertEqual(verificar_testes(self.edicao("testes/test_x.py", DOIS_TESTES_PY)), [])

    def test_pular_teste_python_pede_confirmacao(self):
        self.criar("testes/test_x.py", UM_TESTE_PY)

        achados = verificar_testes(self.edicao("testes/test_x.py", PULO_PY + UM_TESTE_PY))

        self.assertIn("pulado", achados[0].motivo)

    def test_apagar_teste_rust_pede_confirmacao(self):
        self.criar("motor/src/lances.rs", DOIS_TESTES_RS)

        evento = self.edicao_parcial("motor/src/lances.rs", "#[test]\nfn b() {}\n", "")

        self.assertEqual(verificar_testes(evento)[0].nivel, Nivel.PERGUNTAR)

    def test_ignorar_teste_rust_pede_confirmacao(self):
        self.criar("motor/src/lances.rs", DOIS_TESTES_RS)

        evento = self.edicao_parcial("motor/src/lances.rs", "#[test]\nfn b", IGNORAR_RS + "#[test]\nfn b")

        self.assertNotEqual(verificar_testes(evento), [])

    def test_arquivo_novo_nunca_enfraquece_nada(self):
        self.assertEqual(verificar_testes(self.edicao("testes/test_novo.py", UM_TESTE_PY)), [])

    def test_arquivos_que_nao_sao_codigo_sao_ignorados(self):
        self.criar("docs/a.md", PULO_PY)

        self.assertEqual(verificar_testes(self.edicao("docs/a.md", "")), [])
