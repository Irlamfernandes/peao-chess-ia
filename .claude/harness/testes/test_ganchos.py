"""Testes das respostas de cada hook (o que o Claude Code recebe de volta)."""

import sys

from guardiao.evento import Evento
from guardiao.ganchos import criar_ganchos
from guardiao.verificacao import Suite
from testes.apoio import TesteComProjeto

FUNCAO_COMPLEXA = "def f(x):\n    if x:\n        return 1\n    elif x is None:\n        return 2\n"


def _ganchos(passa: bool) -> dict:
    """Ganchos com uma suíte falsa que passa ou falha, sem rodar os testes reais."""
    codigo = "pass" if passa else "print('teste vermelho'); raise SystemExit(1)"
    return criar_ganchos((Suite("falsa", ".", (sys.executable, "-c", codigo)),))


def _decisao(resposta: dict) -> str:
    return resposta["hookSpecificOutput"]["permissionDecision"]


class TestPreEdicao(TesteComProjeto):
    def test_nega_codigo_sem_teste(self):
        resposta = _ganchos(True)["pre-edicao"](self.edicao("peao/lances.py"))

        self.assertEqual(_decisao(resposta), "deny")

    def test_pergunta_ao_usuario_antes_de_apagar_teste(self):
        self.criar("testes/test_lances.py", "def test_a(): pass\ndef test_b(): pass\n")

        evento = self.edicao("testes/test_lances.py", "def test_a(): pass\n")

        self.assertEqual(_decisao(_ganchos(True)["pre-edicao"](evento)), "ask")

    def test_libera_quando_tudo_esta_certo(self):
        self.criar("testes/test_lances.py")

        self.assertEqual(_ganchos(True)["pre-edicao"](self.edicao("peao/lances.py")), {})


class TestPreComando(TesteComProjeto):
    def test_nega_instalar_dependencia_externa(self):
        resposta = _ganchos(True)["pre-comando"](self.comando("pip install numpy"))

        self.assertEqual(_decisao(resposta), "deny")

    def test_libera_comandos_comuns(self):
        self.assertEqual(_ganchos(True)["pre-comando"](self.comando("ls")), {})


class TestPosEdicao(TesteComProjeto):
    def test_avisa_funcoes_acima_da_meta_de_complexidade(self):
        self.criar("peao/lances.py", FUNCAO_COMPLEXA)

        resposta = _ganchos(True)["pos-edicao"](self.edicao("peao/lances.py"))

        self.assertIn("f (linha 1) = 3", resposta["hookSpecificOutput"]["additionalContext"])

    def test_avisa_funcoes_rust_acima_da_meta(self):
        self.criar("motor/src/lances.rs", "fn f(x: bool) -> u8 {\n    if x { 1 } else { 2 }\n}\n")

        resposta = _ganchos(True)["pos-edicao"](self.edicao("motor/src/lances.rs"))

        self.assertIn("f (linha 1) = 2", resposta["hookSpecificOutput"]["additionalContext"])

    def test_fica_em_silencio_quando_tudo_vale_um(self):
        self.criar("peao/lances.py", "def f():\n    return 1\n")

        self.assertEqual(_ganchos(True)["pos-edicao"](self.edicao("peao/lances.py")), {})

    def test_ignora_arquivos_que_nao_sao_python(self):
        self.criar("docs/ROTEIRO.md", "if x:")

        self.assertEqual(_ganchos(True)["pos-edicao"](self.edicao("docs/ROTEIRO.md")), {})


class TestPreCommit(TesteComProjeto):
    def test_comando_que_nao_e_commit_nem_roda_os_testes(self):
        for texto in ("cargo test", "ls", "echo git commit", "grep commit docs"):
            with self.subTest(texto):
                self.assertEqual(_ganchos(False)["pre-commit"](self.comando(texto)), {})

    def test_reconhece_commit_depois_de_outro_comando_ou_com_opcoes(self):
        for texto in ("git add -A && git commit -m x", "git -C motor commit -q -m x"):
            with self.subTest(texto):
                self.assertEqual(_decisao(_ganchos(False)["pre-commit"](self.comando(texto))), "deny")

    def test_nega_commit_com_teste_falhando(self):
        resposta = _ganchos(False)["pre-commit"](self.comando("git commit -m x"))

        self.assertEqual(_decisao(resposta), "deny")
        self.assertIn("teste vermelho", resposta["hookSpecificOutput"]["permissionDecisionReason"])

    def test_libera_commit_com_testes_passando(self):
        self.assertEqual(_ganchos(True)["pre-commit"](self.comando("git commit -m x")), {})


class TestParada(TesteComProjeto):
    def setUp(self) -> None:
        super().setUp()
        self.iniciar_git()

    def test_sem_alteracoes_nao_roda_testes(self):
        self.assertEqual(_ganchos(False)["parada"](Evento(raiz=self.raiz)), {})

    def test_sem_alteracoes_na_segunda_tentativa_tambem_libera(self):
        evento = Evento(raiz=self.raiz, parada_ja_bloqueada=True)

        self.assertEqual(_ganchos(False)["parada"](evento), {})

    def test_bloqueia_a_parada_com_testes_falhando(self):
        self.criar("alterado.txt")

        resposta = _ganchos(False)["parada"](Evento(raiz=self.raiz))

        self.assertEqual(resposta["decision"], "block")

    def test_na_segunda_tentativa_so_avisa_para_nao_entrar_em_laco(self):
        self.criar("alterado.txt")

        resposta = _ganchos(False)["parada"](Evento(raiz=self.raiz, parada_ja_bloqueada=True))

        self.assertIn("systemMessage", resposta)
        self.assertNotIn("decision", resposta)

    def test_libera_a_parada_com_testes_passando(self):
        self.criar("alterado.txt")

        self.assertEqual(_ganchos(True)["parada"](Evento(raiz=self.raiz)), {})


class TestInicioSessao(TesteComProjeto):
    def test_entrega_o_roteiro_como_contexto(self):
        self.criar("docs/ROTEIRO.md", "Fase atual: harness")

        resposta = _ganchos(True)["inicio-sessao"](Evento(raiz=self.raiz))

        self.assertIn("Fase atual: harness", resposta["hookSpecificOutput"]["additionalContext"])
