"""Linha de comando `peao`: a porta de entrada do harness.

Exemplos:
    peao versao nova --descricao "Valor das peças" --fonte dados/mestres.pgn
    peao versao listar
    peao avaliacao registrar --versao v1 --confronto sf-1350:1350:3-2-5
    peao relatorio
"""

from __future__ import annotations

import argparse
import sys
from collections.abc import Callable
from datetime import UTC, datetime
from pathlib import Path
from typing import TextIO

from peao.arena.elo import Confronto, Placar
from peao.arena.historico import Avaliacao, Historico
from peao.conhecimento.registro import Registro, VersaoInexistente
from peao.relatorio.html import gerar_html
from peao.relatorio.linha_do_tempo import montar_linha_do_tempo

PASTA_DE_VERSOES = "versoes"
ARQUIVO_DE_HISTORICO = Path("relatorios") / "historico.jsonl"
ARQUIVO_DE_RELATORIO = Path("relatorios") / "relatorio.html"

Comando = Callable[[argparse.Namespace, TextIO], int]


def ler_confronto(texto: str) -> Confronto:
    """Converte 'nome:elo:V-E-D' (vitórias-empates-derrotas) num Confronto."""
    partes = texto.split(":")
    if len(partes) != 3:
        raise ValueError(f"Confronto '{texto}' deve ser nome:elo:V-E-D")
    nome, elo, placar = partes
    numeros = [int(numero) for numero in placar.split("-")]
    if len(numeros) != 3:
        raise ValueError(f"Placar '{placar}' deve ser vitorias-empates-derrotas")
    return Confronto(nome, float(elo), Placar(*numeros))


def _agora() -> datetime:
    return datetime.now(UTC).replace(microsecond=0)


def _registro(argumentos: argparse.Namespace) -> Registro:
    return Registro(argumentos.raiz / PASTA_DE_VERSOES)


def _historico(argumentos: argparse.Namespace) -> Historico:
    return Historico(argumentos.raiz / ARQUIVO_DE_HISTORICO)


def _versao_nova(argumentos: argparse.Namespace, saida: TextIO) -> int:
    manifesto = _registro(argumentos).criar(argumentos.descricao, argumentos.fonte, _agora())
    quantidade = len(manifesto.fontes)
    print(f"Criada {manifesto.versao}: {manifesto.descricao} ({quantidade} fonte(s))", file=saida)
    return 0


def _versao_listar(argumentos: argparse.Namespace, saida: TextIO) -> int:
    for manifesto in _registro(argumentos).listar():
        print(f"{manifesto.versao:>5}  {manifesto.criado_em}  {manifesto.descricao}", file=saida)
    return 0


def _avaliacao_registrar(argumentos: argparse.Namespace, saida: TextIO) -> int:
    try:
        _registro(argumentos).obter(argumentos.versao)
    except VersaoInexistente as erro:
        print(f"Erro: {erro}", file=saida)
        return 1
    avaliacao = Avaliacao.calcular(argumentos.versao, _agora().isoformat(), argumentos.confronto)
    _historico(argumentos).adicionar(avaliacao)
    print(f"{avaliacao.versao}: Elo {avaliacao.elo:.0f} ± {avaliacao.margem:.0f}", file=saida)
    return 0


def _relatorio(argumentos: argparse.Namespace, saida: TextIO) -> int:
    linhas = montar_linha_do_tempo(_registro(argumentos).listar(), _historico(argumentos).ler())
    destino = argumentos.saida or argumentos.raiz / ARQUIVO_DE_RELATORIO
    destino.parent.mkdir(parents=True, exist_ok=True)
    destino.write_text(gerar_html(linhas), "utf-8")
    print(f"Relatório gerado em {destino}", file=saida)
    return 0


def _tipo_confronto(texto: str) -> Confronto:
    """Adapta ler_confronto para o argparse, que espera ArgumentTypeError."""
    try:
        return ler_confronto(texto)
    except ValueError as erro:
        raise argparse.ArgumentTypeError(str(erro)) from erro


def _montar_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(prog="peao", description="Harness da IA de xadrez Peão")
    parser.add_argument("--raiz", type=Path, default=Path("."), help="pasta do projeto")
    grupos = parser.add_subparsers(dest="grupo", required=True)

    versao = grupos.add_parser("versao", help="versões de conhecimento").add_subparsers(
        dest="acao", required=True
    )
    nova = versao.add_parser("nova", help="cria a próxima versão de conhecimento")
    nova.add_argument("--descricao", required=True, help="o que foi adicionado nesta versão")
    nova.add_argument("--fonte", type=Path, action="append", default=[], help="arquivo de dados")
    nova.set_defaults(comando=_versao_nova)
    versao.add_parser("listar", help="lista as versões").set_defaults(comando=_versao_listar)

    avaliacao = grupos.add_parser("avaliacao", help="medições de força").add_subparsers(
        dest="acao", required=True
    )
    registrar = avaliacao.add_parser("registrar", help="registra resultados de partidas")
    registrar.add_argument("--versao", required=True)
    registrar.add_argument(
        "--confronto",
        type=_tipo_confronto,
        action="append",
        required=True,
        help="nome:elo:V-E-D (pode repetir)",
    )
    registrar.set_defaults(comando=_avaliacao_registrar)

    relatorio = grupos.add_parser("relatorio", help="gera o relatório HTML")
    relatorio.add_argument("--saida", type=Path, default=None)
    relatorio.set_defaults(comando=_relatorio)
    return parser


def principal(argv: list[str] | None = None, saida: TextIO = sys.stdout) -> int:
    """Ponto de entrada: interpreta os argumentos e executa o comando escolhido."""
    argumentos = _montar_parser().parse_args(argv)
    comando: Comando = argumentos.comando
    return comando(argumentos, saida)


if __name__ == "__main__":
    sys.exit(principal())
