"""Testes da leitura do JSON que o Claude Code envia para os hooks."""

import unittest
from pathlib import Path

from guardiao.evento import Evento
from testes.apoio import TesteComProjeto

RAIZ = Path("/projeto")


class TestEvento(unittest.TestCase):
    def test_edicao_traz_ferramenta_caminho_e_trecho_novo(self):
        evento = Evento.de_json(
            {"tool_name": "Edit", "tool_input": {"file_path": "/projeto/a/b.py", "new_string": "x"}},
            RAIZ,
        )

        self.assertEqual(evento.ferramenta, "Edit")
        self.assertEqual(evento.caminho_relativo, "a/b.py")
        self.assertEqual(evento.conteudo_novo, "x")

    def test_escrita_usa_o_conteudo_completo(self):
        evento = Evento.de_json(
            {"tool_name": "Write", "tool_input": {"file_path": "/projeto/c.rs", "content": "fn"}},
            RAIZ,
        )

        self.assertEqual(evento.conteudo_novo, "fn")

    def test_bash_traz_o_comando(self):
        evento = Evento.de_json({"tool_input": {"command": "git commit -m x"}}, RAIZ)

        self.assertEqual(evento.comando, "git commit -m x")

    def test_parada_informa_se_ja_foi_bloqueada_antes(self):
        evento = Evento.de_json({"stop_hook_active": True}, RAIZ)

        self.assertTrue(evento.parada_ja_bloqueada)

    def test_json_vazio_gera_evento_neutro(self):
        evento = Evento.de_json({}, RAIZ)

        self.assertEqual(evento.ferramenta, "")
        self.assertEqual(evento.conteudo_novo, "")
        self.assertEqual(evento.edicoes, ())
        self.assertFalse(evento.parada_ja_bloqueada)


class TestConteudoFinal(TesteComProjeto):
    """O conteúdo que o arquivo terá depois da edição, calculado antes dela acontecer."""

    def test_escrita_completa_substitui_tudo(self):
        self.criar("a.py", "velho")

        self.assertEqual(self.edicao("a.py", "novo").conteudo_final(), "novo")

    def test_troca_de_trecho_altera_so_a_primeira_ocorrencia(self):
        self.criar("a.py", "x = 1\nx = 1\n")

        evento = self.edicao_parcial("a.py", "x = 1", "x = 2")

        self.assertEqual(evento.conteudo_final(), "x = 2\nx = 1\n")

    def test_troca_com_substituir_todos_altera_todas_as_ocorrencias(self):
        self.criar("a.py", "x x")
        dados = {
            "tool_name": "Edit",
            "tool_input": {
                "file_path": str(self.raiz / "a.py"),
                "old_string": "x",
                "new_string": "y",
                "replace_all": True,
            },
        }

        self.assertEqual(Evento.de_json(dados, self.raiz).conteudo_final(), "y y")

    def test_varias_trocas_sao_aplicadas_em_sequencia(self):
        self.criar("a.py", "a b")
        dados = {
            "tool_name": "MultiEdit",
            "tool_input": {
                "file_path": str(self.raiz / "a.py"),
                "edits": [{"old_string": "a", "new_string": "b"}, {"old_string": "b b", "new_string": "c"}],
            },
        }

        self.assertEqual(Evento.de_json(dados, self.raiz).conteudo_final(), "c")
