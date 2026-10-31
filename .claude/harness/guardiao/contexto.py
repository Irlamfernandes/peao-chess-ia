"""Contexto entregue ao Claude no início de cada sessão.

É o "onde paramos?": a fase atual do roteiro, a última entrada do diário e o
estado do git. Assim nenhuma sessão começa às cegas.
"""

from __future__ import annotations

from pathlib import Path

from guardiao.arquivos import ler
from guardiao.processos import rodar

ROTEIRO = "docs/ROTEIRO.md"
DIARIO = "docs/DIARIO.md"
CADERNO = "docs/ENSINAMENTOS.md"

# O título da seção do caderno que resume até onde a IA já aprendeu.
ONDE_ESTAMOS = "## Onde estamos"

MODELO = """# Estado do projeto Peão (injetado pelo hook de início de sessão)

Siga o CLAUDE.md e as regras em .claude/rules/. Sem teste, não tem código.

## Roteiro
{roteiro}

## Caderno de ensinamentos ({caderno_arquivo})
{caderno}

## Última entrada do diário
{diario}

## Git
{git}"""


def montar_contexto(raiz: Path) -> str:
    """Texto completo do contexto inicial."""
    return MODELO.format(
        roteiro=_ler_memoria(raiz, ROTEIRO),
        caderno_arquivo=CADERNO,
        caderno=onde_estamos(_ler_memoria(raiz, CADERNO)),
        diario=ultima_entrada(_ler_memoria(raiz, DIARIO)),
        git=_estado_do_git(raiz),
    )


def ultima_entrada(diario: str) -> str:
    """A última seção '## ...' do diário (ou o texto inteiro se não houver seções)."""
    _, separador, ultima = diario.rpartition("\n## ")
    return (separador.lstrip("\n") + ultima).strip()


def onde_estamos(caderno: str) -> str:
    """A seção 'Onde estamos' do caderno (até a próxima seção), ou o texto inteiro se não houver."""
    _, titulo, resto = caderno.partition(ONDE_ESTAMOS)
    secao, _, _ = resto.partition("\n## ")
    return (titulo + secao).strip() or caderno


def _ler_memoria(raiz: Path, relativo: str) -> str:
    return ler(raiz / relativo) or f"(arquivo não encontrado: {relativo})"


def _estado_do_git(raiz: Path) -> str:
    status = rodar(("git", "status", "--short", "--branch"), raiz)
    historico = rodar(("git", "log", "--oneline", "-5"), raiz)
    return (status.stdout + historico.stdout + status.stderr).strip()
