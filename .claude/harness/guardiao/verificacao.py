"""Execução das suítes de teste do projeto.

Cada suíte só roda se o seu marcador existir (ex.: Cargo.toml para o Rust),
então novas partes do projeto entram na verificação apenas registrando uma
nova `Suite` em SUITES.
"""

from __future__ import annotations

import sys
from dataclasses import dataclass
from functools import partial
from itertools import chain
from pathlib import Path

from guardiao.processos import rodar

# Só o final da saída interessa: é onde ficam o resumo e o erro.
LIMITE_DA_SAIDA = 4000


@dataclass(frozen=True)
class Suite:
    """Um conjunto de testes, o arquivo que indica que ele existe e como rodá-lo."""

    nome: str
    marcador: str
    comando: tuple[str, ...]


@dataclass(frozen=True)
class Falha:
    """Uma suíte que não passou, com o final da saída para diagnóstico."""

    nome: str
    saida: str


SUITES = (
    # Roda os testes do harness medindo a cobertura: falha se algum teste falhar ou se faltar linha.
    Suite("harness (testes + cobertura 100%)", ".claude/harness/testes", (sys.executable, ".claude/harness")),
    Suite("motor (Rust)", "Cargo.toml", ("cargo", "test", "--quiet")),
)


def executar_suites(raiz: Path, suites: tuple[Suite, ...] = SUITES) -> list[Falha]:
    """Roda as suítes presentes no projeto e devolve só as que falharam."""
    presentes = filter(lambda suite: (raiz / suite.marcador).exists(), suites)
    return list(chain.from_iterable(map(partial(_executar, raiz), presentes)))


def ha_alteracoes(raiz: Path) -> bool:
    """Verdadeiro se o git tem algo modificado, novo ou apagado."""
    status = rodar(("git", "status", "--porcelain"), raiz)
    return bool(status.stdout.strip())


def _executar(raiz: Path, suite: Suite) -> list[Falha]:
    processo = rodar(suite.comando, raiz)
    saida = (processo.stdout + processo.stderr)[-LIMITE_DA_SAIDA:]
    return [Falha(suite.nome, saida)] if processo.returncode else []
