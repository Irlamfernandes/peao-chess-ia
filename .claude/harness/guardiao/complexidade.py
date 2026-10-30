"""Complexidade ciclomática de funções Python, medida do zero com o módulo `ast`.

Complexidade = 1 + número de pontos de decisão da função. A meta do projeto é 1
(nenhuma decisão). Não há teto que bloqueie: acima da meta o Claude é avisado
para tentar reduzir.

Pontos de decisão (mesmas regras do radon):
  if/elif, expressão condicional, for, while, except, assert, case  → +1 cada
  and/or                                                            → +1 por operando extra
  compreensão                                                       → +1 pelo laço e +1 por filtro
Funções internas e classes são medidas à parte, não somam na função de fora.
"""

from __future__ import annotations

import ast
from collections.abc import Callable
from dataclasses import dataclass
from itertools import chain

META = 1

FUNCOES = (ast.FunctionDef, ast.AsyncFunctionDef)
ESCOPOS_PROPRIOS = (*FUNCOES, ast.ClassDef)


def _um(_: ast.AST) -> int:
    return 1


def _zero(_: ast.AST) -> int:
    return 0


# Tabela de despacho: tipo do nó → quanto ele soma. Substitui uma cadeia de ifs.
PESOS: dict[type, Callable[[ast.AST], int]] = {
    ast.If: _um,
    ast.IfExp: _um,
    ast.For: _um,
    ast.AsyncFor: _um,
    ast.While: _um,
    ast.ExceptHandler: _um,
    ast.Assert: _um,
    ast.match_case: _um,
    ast.BoolOp: lambda no: len(no.values) - 1,
    ast.comprehension: lambda no: 1 + len(no.ifs),
}


@dataclass(frozen=True)
class Medida:
    """Complexidade de uma função."""

    nome: str
    linha: int
    valor: int


def medir_python(codigo: str) -> list[Medida]:
    """Mede todas as funções e métodos do código, em ordem de linha."""
    funcoes = filter(_e_funcao, ast.walk(_analisar(codigo)))
    return sorted(map(_medir_funcao, funcoes), key=lambda medida: medida.linha)


def acima_da_meta(medidas: list[Medida]) -> list[Medida]:
    """Só as funções que passaram da meta."""
    return list(filter(lambda medida: medida.valor > META, medidas))


def _analisar(codigo: str) -> ast.Module:
    """Árvore do código; código com erro de sintaxe vira um módulo vazio."""
    try:
        return ast.parse(codigo)
    except SyntaxError:
        return ast.Module(body=[], type_ignores=[])


def _e_funcao(no: ast.AST) -> bool:
    return isinstance(no, FUNCOES)


def _medir_funcao(funcao: ast.FunctionDef) -> Medida:
    decisoes = sum(map(_peso, _descendentes(funcao)))
    return Medida(nome=funcao.name, linha=funcao.lineno, valor=1 + decisoes)


def _peso(no: ast.AST) -> int:
    return PESOS.get(type(no), _zero)(no)


def _descendentes(no: ast.AST) -> list[ast.AST]:
    """Todos os nós abaixo deste, sem entrar em funções e classes internas."""
    filhos = list(ast.iter_child_nodes(no))
    mesmos_escopo = filter(_mesmo_escopo, filhos)
    return filhos + list(chain.from_iterable(map(_descendentes, mesmos_escopo)))


def _mesmo_escopo(no: ast.AST) -> bool:
    return not isinstance(no, ESCOPOS_PROPRIOS)
