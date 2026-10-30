"""Utilidades de arquivo compartilhadas pelas guardas."""

from __future__ import annotations

import os
from collections.abc import Iterator
from fnmatch import fnmatch
from functools import partial
from operator import methodcaller
from pathlib import Path

# Pastas geradas por ferramentas: nunca contêm código ou testes do projeto.
PASTAS_IGNORADAS = frozenset({".git", ".venv", "venv", "target", "node_modules", "__pycache__"})


def ler(caminho: Path) -> str:
    """Conteúdo do arquivo, ou texto vazio se ele ainda não existir."""
    try:
        return caminho.read_text("utf-8")
    except FileNotFoundError:
        return ""


def casa_algum(caminho: str, padroes: tuple[str, ...]) -> bool:
    """Verdadeiro se o caminho casar com algum padrão (curingas como `*`)."""
    return any(map(partial(fnmatch, caminho), padroes))


def existe_no_projeto(raiz: Path, padrao: str) -> bool:
    """Procura um arquivo pelo final do caminho (ex.: 'tests/x.rs') em todo o projeto."""
    return any(map(methodcaller("match", padrao), _arquivos_do_projeto(raiz)))


def _arquivos_do_projeto(raiz: Path) -> Iterator[Path]:
    for pasta, subpastas, arquivos in os.walk(raiz):
        _podar(subpastas)
        yield from map(Path(pasta).joinpath, arquivos)


def _podar(subpastas: list[str]) -> None:
    """Remove as pastas ignoradas no lugar, para o os.walk nem entrar nelas."""
    subpastas[:] = sorted(set(subpastas) - PASTAS_IGNORADAS)
