"""Cobertura do motor com cada teste num processo próprio (cabe no ciclo de 10 minutos).

Com o `cargo llvm-cov` comum, os testes de um binário rodam como threads do mesmo processo
e todos incrementam os mesmos contadores da cobertura nas funções quentes da busca: a
disputa por esses contadores levava a medição a 28 minutos, para 21 segundos de testes.
Aqui cada teste roda no seu processo, com os seus contadores, e o relatório junta todos.
A compilação instrumentada fica em `target/cobertura`, para não trocar de lugar com a
compilação normal e não ser refeita a cada medição.
"""

from __future__ import annotations

import json
import os
import shlex
import subprocess
import sys
from collections.abc import Callable
from concurrent.futures import ThreadPoolExecutor
from functools import partial
from itertools import chain, starmap
from pathlib import Path
from typing import TextIO

from guardiao.verificacao import localizar_cargo

# Quantos testes rodam ao mesmo tempo: um por núcleo do notebook.
PARALELOS = os.cpu_count() or 1

# O relatório só passa com 100% das linhas. O `main.rs` fica de fora: ele só liga a entrada,
# a saída e os arquivos reais às peças, que têm teste (decisões 0011 e 0012).
COMANDO_DO_RELATORIO = (
    "llvm-cov",
    "report",
    "--fail-under-lines=100",
    "--ignore-filename-regex",
    r"(^|/)main\.rs$",
    "--summary-only",
)

Executar = Callable[[tuple[str, ...], dict[str, str], Path], subprocess.CompletedProcess]


def ler_ambiente(texto: str) -> dict[str, str]:
    """As variáveis das linhas `export NOME='valor'` que o `cargo llvm-cov show-env --sh` escreve."""
    atribuicoes = map(lambda linha: shlex.split(linha)[1], filter(str.strip, texto.splitlines()))
    return dict(map(lambda atribuicao: tuple(atribuicao.split("=", 1)), atribuicoes))


def executaveis_de_teste(mensagens: str) -> list[tuple[str, Path]]:
    """Os binários de teste compilados pelo cargo, com a pasta do pacote de cada um."""
    artefatos = map(json.loads, filter(str.strip, mensagens.splitlines()))
    de_teste = filter(lambda m: all((m.get("executable"), m.get("profile", {}).get("test"))), artefatos)
    return list(map(lambda m: (m["executable"], Path(m["manifest_path"]).parent), de_teste))


def testes_listados(listagem: str) -> list[str]:
    """Os nomes dos testes na saída de `<binário> --list`."""
    sufixo = ": test"
    testes = filter(lambda linha: linha.endswith(sufixo), listagem.splitlines())
    return list(map(lambda linha: linha.removesuffix(sufixo), testes))


def medir(
    raiz: Path,
    executar: Executar,
    saida: TextIO,
    cargo_do_sistema: str = "cargo",
    paralelos: int = PARALELOS,
) -> int:
    """Compila, roda cada teste num processo e confere a cobertura; devolve o código de saída."""
    ambiente = {**os.environ, "CARGO_TARGET_DIR": str(raiz / "target" / "cobertura")}
    mostrado = executar((cargo_do_sistema, "llvm-cov", "show-env", "--sh"), ambiente, raiz)
    ambiente = {**ambiente, **ler_ambiente(mostrado.stdout)}
    executar((cargo_do_sistema, "llvm-cov", "clean", "--profraw-only"), ambiente, raiz)
    compilado = executar(
        (cargo_do_sistema, "test", "--workspace", "--no-run", "--message-format=json", "--quiet"),
        ambiente,
        raiz,
    )
    tarefas = _tarefas(executaveis_de_teste(compilado.stdout), executar, ambiente)
    with ThreadPoolExecutor(paralelos) as grupo:
        falhas = [compilado.stderr] * bool(compilado.returncode) + list(
            filter(None, grupo.map(lambda tarefa: tarefa(), tarefas))
        )
    relatorio = executar((cargo_do_sistema, *COMANDO_DO_RELATORIO), ambiente, raiz)
    saida.write("".join(falhas) + relatorio.stdout + relatorio.stderr)
    return int(any((falhas, relatorio.returncode)))


def _tarefas(
    executaveis: list[tuple[str, Path]], executar: Executar, ambiente: dict[str, str]
) -> list[Callable[[], str]]:
    """Um teste por tarefa; cada tarefa devolve vazio se passou ou o relato da falha."""

    def listar(executavel: str, pasta: Path) -> list[Callable[[], str]]:
        listagem = executar((executavel, "--list"), ambiente, pasta).stdout
        rodar = partial(_rodar_um, executar, ambiente, executavel, pasta)
        return list(map(lambda teste: partial(rodar, teste), testes_listados(listagem)))

    return list(chain.from_iterable(starmap(listar, executaveis)))


def _rodar_um(
    executar: Executar, ambiente: dict[str, str], executavel: str, pasta: Path, teste: str
) -> str:
    processo = executar((executavel, "--quiet", "--exact", teste), ambiente, pasta)
    return f"FALHOU: {teste}\n{processo.stdout}{processo.stderr}\n" * bool(processo.returncode)


def executar_de_verdade(comando: tuple[str, ...], ambiente: dict[str, str], pasta: Path) -> subprocess.CompletedProcess:
    """Roda o comando na pasta, com o ambiente dado, guardando a saída."""
    return subprocess.run(comando, cwd=pasta, env=ambiente, capture_output=True, text=True)


def principal(raiz: Path, executar: Executar = executar_de_verdade, saida: TextIO = sys.stdout) -> int:
    """Mede a cobertura do motor do projeto em `raiz` com o cargo do sistema."""
    return medir(raiz, executar, saida, localizar_cargo())
