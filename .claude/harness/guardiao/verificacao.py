"""Execução das suítes de teste do projeto.

Cada suíte só roda se o seu marcador existir (ex.: Cargo.toml para o Rust),
então novas partes do projeto entram na verificação apenas registrando uma
nova `Suite` em SUITES.
"""

from __future__ import annotations

import shutil
import sys
from collections.abc import Callable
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


# Roda os testes do harness medindo a cobertura: falha se algum teste falhar ou se faltar linha.
SUITE_DO_HARNESS = Suite(
    "harness (testes + cobertura 100%)", ".claude/harness/testes", (sys.executable, ".claude/harness")
)


def localizar_cargo(procurar: Callable[[str], str | None] = shutil.which, casa: Path = Path.home()) -> str:
    """O cargo do PATH ou, se o PATH ainda não o conhece, o instalado pelo rustup em ~/.cargo/bin."""
    return procurar("cargo") or str(casa / ".cargo" / "bin" / "cargo")


# Roda os testes do motor com o cargo-llvm-cov (decisão 0011): mesma regra dos 100%, sem o
# `main.rs` (decisão 0012). Cada teste roda no seu processo, para caber no ciclo de 10 minutos
# (decisão 0019): veja `guardiao/cobertura_do_motor.py`.
PASTA_DO_HARNESS = Path(__file__).resolve().parent.parent
SUITE_DO_MOTOR = Suite(
    "motor (testes + cobertura 100%)",
    "Cargo.toml",
    (
        sys.executable,
        "-c",
        f"import sys; from pathlib import Path; sys.path.insert(0, {str(PASTA_DO_HARNESS)!r}); "
        "from guardiao.cobertura_do_motor import principal; sys.exit(principal(Path.cwd()))",
    ),
)

# Código fora do padrão do `cargo fmt` não entra.
SUITE_DE_FORMATACAO_RUST = Suite(
    "motor (formatação)", "Cargo.toml", (localizar_cargo(), "fmt", "--all", "--check")
)

# Nenhum aviso do clippy (em modo pedante, configurado no Cargo.toml) é tolerado.
SUITE_DO_CLIPPY = Suite(
    "motor (clippy sem avisos)",
    "Cargo.toml",
    (localizar_cargo(), "clippy", "--workspace", "--all-targets", "--quiet", "--", "-D", "warnings"),
)

SUITES = (SUITE_DO_HARNESS, SUITE_DE_FORMATACAO_RUST, SUITE_DO_CLIPPY, SUITE_DO_MOTOR)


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
