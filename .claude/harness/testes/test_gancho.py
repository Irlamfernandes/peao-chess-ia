"""Testes do ponto de entrada chamado pelo Claude Code."""

import io
import json
import runpy
import sys
from pathlib import Path
from unittest import mock

from gancho import principal
from testes.apoio import TesteComProjeto

ARQUIVO_DO_GANCHO = Path(__file__).resolve().parent.parent / "gancho.py"


class TestPontoDeEntrada(TesteComProjeto):
    def _rodar(self, nome: str, dados: dict) -> dict:
        saida = io.StringIO()
        entrada = io.StringIO(json.dumps({**dados, "cwd": str(self.raiz)}))
        principal(["gancho.py", nome], entrada, saida, ambiente={})
        return json.loads(saida.getvalue())

    def test_responde_em_json_ao_hook_pedido(self):
        dados = {"tool_name": "Write", "tool_input": {"file_path": str(self.raiz / "a.py")}}

        resposta = self._rodar("pre-edicao", dados)

        self.assertEqual(resposta["hookSpecificOutput"]["permissionDecision"], "deny")

    def test_hook_desconhecido_avisa_sem_quebrar(self):
        self.assertIn("desconhecido", self._rodar("inexistente", {})["systemMessage"])

    def test_raiz_do_projeto_vem_do_ambiente_quando_definida(self):
        saida = io.StringIO()
        dados = {"tool_name": "Write", "tool_input": {"file_path": str(self.raiz / "doc.md")}}

        principal(
            ["gancho.py", "pre-edicao"],
            io.StringIO(json.dumps(dados)),
            saida,
            ambiente={"CLAUDE_PROJECT_DIR": str(self.raiz)},
        )

        self.assertEqual(json.loads(saida.getvalue()), {})

    def test_executado_como_programa_le_a_entrada_e_sai_com_sucesso(self):
        entrada = io.StringIO(json.dumps({"cwd": str(self.raiz)}))
        saida = io.StringIO()
        argv = ["gancho.py", "inexistente"]

        with mock.patch.object(sys, "argv", argv), mock.patch.object(sys, "stdin", entrada), \
                mock.patch.object(sys, "stdout", saida), self.assertRaises(SystemExit) as saida_do_programa:
            runpy.run_path(str(ARQUIVO_DO_GANCHO), run_name="__main__")

        self.assertEqual(saida_do_programa.exception.code, 0)
        self.assertIn("desconhecido", saida.getvalue())
