"""Achados: o que uma guarda encontrou e quão grave é.

Toda guarda devolve uma lista de achados (vazia = tudo certo). Assim as guardas
se combinam simplesmente concatenando listas, sem `if` para juntar resultados.
"""

from __future__ import annotations

from dataclasses import dataclass
from enum import IntEnum


class Nivel(IntEnum):
    """Gravidade de um achado; o mais grave decide a resposta do hook."""

    PERGUNTAR = 1
    NEGAR = 2


@dataclass(frozen=True)
class Achado:
    """Um problema encontrado por uma guarda, com a explicação para o Claude."""

    nivel: Nivel
    motivo: str


# Tabela de despacho: a condição decide se o achado entra na lista.
_SE = {True: lambda achado: [achado], False: lambda _: []}


def negar_se(condicao: bool, motivo: str) -> list[Achado]:
    """Um achado que bloqueia, se a condição for verdadeira."""
    return _SE[bool(condicao)](Achado(Nivel.NEGAR, motivo))


def perguntar_se(condicao: bool, motivo: str) -> list[Achado]:
    """Um achado que pede a confirmação do usuário, se a condição for verdadeira."""
    return _SE[bool(condicao)](Achado(Nivel.PERGUNTAR, motivo))
