"""Manifesto de uma versão de conhecimento.

Cada versão do conhecimento da IA é descrita por um manifesto: o que foi
adicionado, quando, qual versão veio antes e a impressão digital (SHA-256)
de cada arquivo de dados usado. Assim qualquer resultado pode ser reproduzido
e auditado depois, mesmo que os dados brutos fiquem fora do git.
"""

from __future__ import annotations

import hashlib
import json
import re
from dataclasses import asdict, dataclass
from pathlib import Path

# Lê arquivos grandes (PGNs de vários GB) em blocos de 1 MiB para não estourar a memória.
TAMANHO_DO_BLOCO = 1 << 20

# Versões seguem o formato v0, v1, v2... (número inteiro e crescente).
PADRAO_DE_VERSAO = re.compile(r"v(\d+)")


class VersaoInvalida(ValueError):
    """O nome não segue o padrão vN."""


def numero_da_versao(nome: str) -> int:
    """Converte 'v7' em 7, rejeitando qualquer nome fora do padrão."""
    correspondencia = PADRAO_DE_VERSAO.fullmatch(nome)
    if correspondencia is None:
        raise VersaoInvalida(f"Versão '{nome}' fora do padrão vN (ex.: v0, v1, v2)")
    return int(correspondencia.group(1))


def calcular_sha256(caminho: Path) -> str:
    """Calcula o hash SHA-256 do arquivo, que muda se um único byte mudar."""
    resumo = hashlib.sha256()
    with caminho.open("rb") as arquivo:
        for bloco in iter(lambda: arquivo.read(TAMANHO_DO_BLOCO), b""):
            resumo.update(bloco)
    return resumo.hexdigest()


@dataclass(frozen=True)
class Fonte:
    """Um arquivo de dados que alimentou a versão (ex.: um PGN de partidas)."""

    nome: str
    sha256: str
    bytes: int

    @classmethod
    def de_arquivo(cls, caminho: Path) -> Fonte:
        """Cria a fonte lendo o arquivo do disco."""
        return cls(nome=caminho.name, sha256=calcular_sha256(caminho), bytes=caminho.stat().st_size)


@dataclass(frozen=True)
class Manifesto:
    """Descrição imutável de uma versão de conhecimento."""

    versao: str
    descricao: str
    criado_em: str
    anterior: str | None = None
    fontes: tuple[Fonte, ...] = ()

    def para_json(self) -> str:
        """Serializa em JSON legível (com acentos) para guardar no git."""
        return json.dumps(asdict(self), ensure_ascii=False, indent=2) + "\n"

    @classmethod
    def de_json(cls, texto: str) -> Manifesto:
        """Reconstrói o manifesto a partir do JSON gravado."""
        dados = json.loads(texto)
        fontes = tuple(Fonte(**fonte) for fonte in dados.pop("fontes", []))
        return cls(**dados, fontes=fontes)
