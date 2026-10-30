"""Utilidades compartilhadas pelos testes: projetos temporários e eventos prontos."""

import subprocess
import tempfile
import unittest
from pathlib import Path

from guardiao.evento import Evento

GIT_SEM_IDENTIDADE = ("git", "-c", "user.name=teste", "-c", "user.email=teste@peao")


class TesteComProjeto(unittest.TestCase):
    """Cada teste ganha uma pasta de projeto vazia, apagada ao final."""

    def setUp(self) -> None:
        pasta = tempfile.TemporaryDirectory()
        self.addCleanup(pasta.cleanup)
        self.raiz = Path(pasta.name)

    def criar(self, relativo: str, conteudo: str = "") -> Path:
        """Cria um arquivo (e as pastas no caminho) dentro do projeto."""
        caminho = self.raiz / relativo
        caminho.parent.mkdir(parents=True, exist_ok=True)
        caminho.write_text(conteudo, "utf-8")
        return caminho

    def iniciar_git(self) -> None:
        """Transforma o projeto temporário num repositório git com um commit inicial."""
        subprocess.run(["git", "init", "-q"], cwd=self.raiz, check=True)
        subprocess.run([*GIT_SEM_IDENTIDADE, "commit", "-q", "--allow-empty", "-m", "início"],
                       cwd=self.raiz, check=True)

    def commitar(self) -> None:
        """Commita tudo o que existe no projeto temporário."""
        subprocess.run(["git", "add", "-A"], cwd=self.raiz, check=True)
        subprocess.run([*GIT_SEM_IDENTIDADE, "commit", "-q", "-m", "x"], cwd=self.raiz, check=True)

    def edicao(self, relativo: str, conteudo_novo: str = "") -> Evento:
        """Evento de escrita completa (Write) de um arquivo do projeto."""
        dados = {
            "tool_name": "Write",
            "tool_input": {"file_path": str(self.raiz / relativo), "content": conteudo_novo},
        }
        return Evento.de_json(dados, self.raiz)

    def edicao_parcial(self, relativo: str, antigo: str, novo: str) -> Evento:
        """Evento de troca de trecho (Edit) num arquivo do projeto."""
        dados = {
            "tool_name": "Edit",
            "tool_input": {
                "file_path": str(self.raiz / relativo),
                "old_string": antigo,
                "new_string": novo,
            },
        }
        return Evento.de_json(dados, self.raiz)

    def comando(self, texto: str) -> Evento:
        """Evento de comando no terminal (Bash)."""
        return Evento.de_json({"tool_name": "Bash", "tool_input": {"command": texto}}, self.raiz)
