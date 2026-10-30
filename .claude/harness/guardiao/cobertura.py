"""Medidor de cobertura de linhas, feito do zero com `sys.monitoring` (Python 3.12+).

Roda os testes do harness observando cada linha executada e compara com as
linhas que têm código. A regra do projeto é 100%: TDD bem feito leva a isso, e
esta medição garante que nenhum esquecimento passe despercebido.

Linhas com código vêm dos próprios objetos de código compilados (`co_lines`),
as mesmas que o interpretador consegue reportar como executadas. Corpos de
assinatura (`...` em Protocols) não são código de verdade e ficam de fora.
"""

from __future__ import annotations

import ast
import importlib
import sys
import unittest
from collections.abc import Callable, Iterator
from contextlib import contextmanager
from functools import partial
from itertools import chain
from operator import itemgetter
from pathlib import Path
from types import CodeType
from typing import TextIO

from guardiao.arquivos import ler
from guardiao.complexidade import FUNCOES

FERRAMENTA_PADRAO = sys.monitoring.COVERAGE_ID
NOME_DA_FERRAMENTA = "peao-cobertura"

Executadas = set[tuple[str, int]]

# Tabela de despacho: tudo verde e 100%? → código de saída do processo.
CODIGOS_DE_SAIDA = {True: 0, False: 1}


@contextmanager
def monitorar(ferramenta: int = FERRAMENTA_PADRAO) -> Iterator[Executadas]:
    """Enquanto ativo, registra cada (arquivo, linha) executado pela primeira vez."""
    monitoramento = sys.monitoring
    executadas: Executadas = set()
    monitoramento.use_tool_id(ferramenta, NOME_DA_FERRAMENTA)
    monitoramento.register_callback(
        ferramenta, monitoramento.events.LINE, partial(registrar_linha, executadas)
    )
    monitoramento.restart_events()
    monitoramento.set_events(ferramenta, monitoramento.events.LINE)
    try:
        yield executadas
    finally:
        monitoramento.set_events(ferramenta, monitoramento.events.NO_EVENTS)
        monitoramento.register_callback(ferramenta, monitoramento.events.LINE, None)
        monitoramento.free_tool_id(ferramenta)


def registrar_linha(executadas: Executadas, codigo: CodeType, linha: int) -> object:
    """Callback do monitoramento: anota a linha e desliga o evento repetido (fica rápido)."""
    executadas.add((codigo.co_filename, linha))
    return sys.monitoring.DISABLE


def linhas_executaveis(arquivo: Path) -> set[int]:
    """Linhas do arquivo que têm código, sem os corpos de assinatura `...`."""
    fonte = ler(arquivo)
    objetos = _objetos_de_codigo(compile(fonte, str(arquivo), "exec"))
    linhas = set(chain.from_iterable(map(_linhas_do_objeto, objetos)))
    return linhas - _linhas_de_assinatura(fonte)


def linhas_faltando(arquivos: list[Path], executadas: Executadas) -> dict[Path, list[int]]:
    """Para cada arquivo com linha não executada, a lista dessas linhas."""
    return dict(filter(itemgetter(1), map(partial(_faltando_em, executadas), arquivos)))


def arquivos_medidos(raiz: Path) -> list[Path]:
    """O código de produção do harness: o pacote guardiao e o ponto de entrada dos hooks."""
    return sorted(raiz.glob("guardiao/*.py")) + sorted(raiz.glob("gancho.py"))


def principal(
    raiz: Path,
    saida: TextIO,
    rodar_testes: Callable[[Path], bool] | None = None,
    ferramenta: int = FERRAMENTA_PADRAO,
) -> int:
    """Roda os testes medindo a cobertura; sai com 0 só se tudo passar e a cobertura for 100%."""
    arquivos = arquivos_medidos(raiz)
    with monitorar(ferramenta) as executadas:
        _recarregar(arquivos)
        verdes = (rodar_testes or rodar_testes_do_harness)(raiz)
    faltando = linhas_faltando(arquivos, executadas)
    saida.write(_relatorio(raiz, faltando) + "\n")
    return CODIGOS_DE_SAIDA[all((verdes, not faltando))]


def rodar_testes_do_harness(raiz: Path) -> bool:
    """Descobre e roda todos os testes em `testes/`; verdadeiro se todos passarem."""
    suite = unittest.TestLoader().discover(start_dir=str(raiz / "testes"), top_level_dir=str(raiz))
    return unittest.TextTestRunner(stream=sys.stderr, verbosity=0).run(suite).wasSuccessful()


def _objetos_de_codigo(codigo: CodeType) -> list[CodeType]:
    """O objeto de código e todos os que estão dentro dele (funções, classes, lambdas)."""
    internos = filter(lambda constante: isinstance(constante, CodeType), codigo.co_consts)
    return [codigo, *chain.from_iterable(map(_objetos_de_codigo, internos))]


def _linhas_do_objeto(codigo: CodeType) -> set[int]:
    """Linhas reportáveis do objeto (a linha 0 e None são internas do interpretador)."""
    return set(filter(None, map(itemgetter(2), codigo.co_lines())))


def _linhas_de_assinatura(fonte: str) -> set[int]:
    funcoes = filter(lambda no: isinstance(no, FUNCOES), ast.walk(ast.parse(fonte)))
    return set(map(lambda funcao: funcao.body[0].lineno, filter(_so_reticencias, funcoes)))


def _so_reticencias(funcao: ast.FunctionDef) -> bool:
    return list(map(ast.unparse, funcao.body)) == ["..."]


def _faltando_em(executadas: Executadas, arquivo: Path) -> tuple[Path, list[int]]:
    nome = str(arquivo)
    nao_executadas = filter(lambda linha: (nome, linha) not in executadas, linhas_executaveis(arquivo))
    return arquivo, sorted(nao_executadas)


def _recarregar(arquivos: list[Path]) -> None:
    """Reexecuta módulos medidos que já estavam carregados antes do monitoramento começar.

    O próprio medidor (e o que ele importa) é carregado antes de a medição ligar;
    recarregá-lo faz suas linhas de nível de módulo serem vistas também.
    """
    nomes = set(map(str, arquivos))
    carregados = filter(lambda modulo: getattr(modulo, "__file__", None) in nomes, list(sys.modules.values()))
    list(map(importlib.reload, carregados))


def _relatorio(raiz: Path, faltando: dict[Path, list[int]]) -> str:
    return RELATORIOS[not faltando](raiz, faltando)


def _descrever_falta(raiz: Path, arquivo: Path, linhas: list[int]) -> str:
    return f"- {arquivo.relative_to(raiz)}: linhas {', '.join(map(str, linhas))}"


# Tabela de despacho: cobertura completa? → texto do relatório.
RELATORIOS: dict[bool, Callable[[Path, dict[Path, list[int]]], str]] = {
    True: lambda _raiz, _faltando: "Cobertura do harness: 100%.",
    False: lambda raiz, faltando: "\n".join(
        ["Cobertura do harness abaixo de 100%. Linhas sem teste:",
         *(_descrever_falta(raiz, arquivo, linhas) for arquivo, linhas in faltando.items())]
    ),
}
