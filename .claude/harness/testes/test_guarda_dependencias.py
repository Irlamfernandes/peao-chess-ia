"""Testes da guarda de dependências: tudo do zero, salvo decisão registrada."""

from guardiao.achado import Nivel
from guardiao.guarda_dependencias import verificar_dependencias, verificar_instalacao
from testes.apoio import TesteComProjeto

CARGO_COM_EXTERNA = '[package]\nname = "motor"\n\n[dependencies]\nrand = "0.8"\n'
CARGO_INTERNA = '[dependencies]\nregras = { path = "../regras" }\ncomum = { workspace = true }\n'


class TestDependenciasNoCargo(TesteComProjeto):
    def test_bloqueia_crate_externo(self):
        achados = verificar_dependencias(self.edicao("motor/Cargo.toml", CARGO_COM_EXTERNA))

        self.assertEqual(achados[0].nivel, Nivel.NEGAR)
        self.assertIn("rand", achados[0].motivo)

    def test_bloqueia_crate_externo_so_para_testes(self):
        cargo = '[dev-dependencies]\nproptest = "1"\n'

        self.assertNotEqual(verificar_dependencias(self.edicao("Cargo.toml", cargo)), [])

    def test_libera_crates_internos_do_proprio_projeto(self):
        self.assertEqual(verificar_dependencias(self.edicao("motor/Cargo.toml", CARGO_INTERNA)), [])

    def test_libera_crate_aprovado_em_decisao_registrada(self):
        self.criar("docs/DEPENDENCIAS.md", "# Aprovadas\n\n- `rand`: decisão 0042\n")

        self.assertEqual(verificar_dependencias(self.edicao("motor/Cargo.toml", CARGO_COM_EXTERNA)), [])

    def test_toml_invalido_fica_para_o_cargo_reclamar(self):
        self.assertEqual(verificar_dependencias(self.edicao("Cargo.toml", "[[[")), [])

    def test_outros_arquivos_sao_ignorados(self):
        self.assertEqual(verificar_dependencias(self.edicao("docs/a.md", CARGO_COM_EXTERNA)), [])


class TestInstalacaoPeloTerminal(TesteComProjeto):
    def test_bloqueia_instalar_pacotes(self):
        comandos = ("pip install numpy", "python3 -m pip install torch", "cargo add rand", "uv add x")
        for texto in comandos:
            with self.subTest(texto):
                self.assertEqual(verificar_instalacao(self.comando(texto))[0].nivel, Nivel.NEGAR)

    def test_bloqueia_instalar_depois_de_outro_comando(self):
        comandos = ("cd motor && cargo add rand", "ls; pip install x", "sudo pip3 install x")
        for texto in comandos:
            with self.subTest(texto):
                self.assertNotEqual(verificar_instalacao(self.comando(texto)), [])

    def test_texto_que_so_menciona_instalacao_e_livre(self):
        comandos = ('pgrep -af "cargo install|rustc"', "grep -rn 'pip install' docs", "echo cargo add")
        for texto in comandos:
            with self.subTest(texto):
                self.assertEqual(verificar_instalacao(self.comando(texto)), [])

    def test_comandos_comuns_sao_livres(self):
        for texto in ("cargo test", "git commit -m 'x'", "python3 -m unittest"):
            with self.subTest(texto):
                self.assertEqual(verificar_instalacao(self.comando(texto)), [])
