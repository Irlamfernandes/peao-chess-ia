"""Registro das versões de conhecimento guardadas em disco.

Cada versão vive em sua própria pasta (versoes/v0, versoes/v1, ...) com um
manifesto.json. O registro só acrescenta: versões antigas nunca são alteradas,
para que a linha do tempo da evolução da IA seja confiável.
"""

from __future__ import annotations

from datetime import datetime
from pathlib import Path

from peao.conhecimento.manifesto import Fonte, Manifesto, numero_da_versao

NOME_DO_MANIFESTO = "manifesto.json"


class VersaoInexistente(LookupError):
    """A versão pedida não está no registro."""


class Registro:
    """Cria, lista e lê versões de conhecimento dentro de uma pasta raiz."""

    def __init__(self, raiz: Path) -> None:
        self._raiz = raiz

    def listar(self) -> list[Manifesto]:
        """Todas as versões em ordem numérica (v2 antes de v10)."""
        if not self._raiz.exists():
            return []
        arquivos = self._raiz.glob(f"v*/{NOME_DO_MANIFESTO}")
        manifestos = [Manifesto.de_json(arquivo.read_text("utf-8")) for arquivo in arquivos]
        return sorted(manifestos, key=lambda manifesto: numero_da_versao(manifesto.versao))

    def ultima(self) -> Manifesto | None:
        """A versão mais recente, ou None se ainda não houver nenhuma."""
        versoes = self.listar()
        return versoes[-1] if versoes else None

    def obter(self, versao: str) -> Manifesto:
        """Lê uma versão específica pelo nome (ex.: 'v3')."""
        arquivo = self._raiz / versao / NOME_DO_MANIFESTO
        if not arquivo.exists():
            raise VersaoInexistente(f"A versão {versao} não existe em {self._raiz}")
        return Manifesto.de_json(arquivo.read_text("utf-8"))

    def criar(self, descricao: str, fontes: list[Path], agora: datetime) -> Manifesto:
        """Cria a próxima versão, ligada à anterior.

        As fontes são lidas antes de qualquer gravação: se algum arquivo faltar,
        nada é escrito e o registro continua consistente.
        """
        anterior = self.ultima()
        manifesto = Manifesto(
            versao=self._proximo_nome(anterior),
            descricao=descricao,
            criado_em=agora.isoformat(),
            anterior=anterior.versao if anterior else None,
            fontes=tuple(Fonte.de_arquivo(caminho) for caminho in fontes),
        )
        self._gravar(manifesto)
        return manifesto

    @staticmethod
    def _proximo_nome(anterior: Manifesto | None) -> str:
        """v0 se for a primeira; senão o número seguinte ao da anterior."""
        if anterior is None:
            return "v0"
        return f"v{numero_da_versao(anterior.versao) + 1}"

    def _gravar(self, manifesto: Manifesto) -> None:
        pasta = self._raiz / manifesto.versao
        pasta.mkdir(parents=True)
        (pasta / NOME_DO_MANIFESTO).write_text(manifesto.para_json(), "utf-8")
