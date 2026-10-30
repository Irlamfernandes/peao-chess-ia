"""Guarda de dependências: tudo do zero (decisão 0005).

Bloqueia crates externos no Cargo.toml e a instalação de pacotes pelo terminal.
Uma dependência só entra se estiver listada em `docs/DEPENDENCIAS.md`, o que
exige uma decisão registrada e a aprovação do usuário.
"""

from __future__ import annotations

import re
import tomllib
from collections.abc import Callable
from itertools import chain
from pathlib import Path

from guardiao.achado import Achado, negar_se
from guardiao.arquivos import ler
from guardiao.evento import Evento

ARQUIVO_DE_APROVADAS = "docs/DEPENDENCIAS.md"
SECOES_DO_CARGO = ("dependencies", "dev-dependencies", "build-dependencies")

# Dependência interna: aponta para uma pasta do projeto ou herda do workspace.
CHAVES_INTERNAS = frozenset({"path", "workspace"})

# Linha de aprovação no DEPENDENCIAS.md: "- `nome`: decisão NNNN".
PADRAO_DE_APROVADA = re.compile(r"^- `([^`]+)`", re.MULTILINE)

# Só conta na posição de comando (início, ou depois de ; & | ou parêntese), com `sudo` e
# `python -m` opcionais. Assim um texto que apenas menciona "pip install" (num grep,
# num echo) não é confundido com uma instalação.
PADRAO_DE_INSTALACAO = re.compile(
    r"(?:^|[;&|(])\s*(?:sudo\s+)?(?:\S*python[\d.]*\s+-m\s+)?"
    r"(?:pip3?|pipx|uv|poetry|conda|cargo|npm|yarn|pnpm)\s+(?:install|add)\b",
    re.MULTILINE,
)


def verificar_dependencias(evento: Evento) -> list[Achado]:
    """Bloqueia dependências externas não aprovadas num arquivo de manifesto."""
    analisar = ANALISADORES.get(evento.arquivo.name, lambda _: set())
    externas = analisar(evento.conteudo_final()) - aprovadas(evento.raiz)
    motivo = (
        f"Dependência externa não aprovada: {', '.join(sorted(externas))}. "
        "O projeto é feito do zero. Para abrir uma exceção, registre a decisão (/nova-decisao), "
        f"peça a aprovação do usuário e liste a dependência em {ARQUIVO_DE_APROVADAS}."
    )
    return negar_se(bool(externas), motivo)


def verificar_instalacao(evento: Evento) -> list[Achado]:
    """Bloqueia a instalação de pacotes pelo terminal."""
    motivo = (
        "Instalar pacotes vai contra o 'tudo do zero' (decisão 0005). "
        "Se for uma ferramenta de desenvolvimento aprovada, peça ao usuário para rodar o comando."
    )
    return negar_se(bool(PADRAO_DE_INSTALACAO.search(evento.comando)), motivo)


def aprovadas(raiz: Path) -> set[str]:
    """Nomes das dependências aprovadas por decisão registrada."""
    return set(PADRAO_DE_APROVADA.findall(ler(raiz / ARQUIVO_DE_APROVADAS)))


def _dependencias_do_cargo(texto: str) -> set[str]:
    dados = _ler_toml(texto)
    tabelas = [*map(lambda secao: dados.get(secao, {}), SECOES_DO_CARGO),
               dados.get("workspace", {}).get("dependencies", {})]
    itens = chain.from_iterable(map(dict.items, tabelas))
    return {nome for nome, especificacao in itens if not _interna(especificacao)}


def _interna(especificacao: object) -> bool:
    return isinstance(especificacao, dict) and not CHAVES_INTERNAS.isdisjoint(especificacao)


def _ler_toml(texto: str) -> dict:
    """TOML inválido vira vazio: quem reclama é o próprio cargo, com mensagem melhor."""
    try:
        return tomllib.loads(texto)
    except tomllib.TOMLDecodeError:
        return {}


# Tabela de despacho: nome do arquivo de manifesto → como extrair as dependências.
ANALISADORES: dict[str, Callable[[str], set[str]]] = {"Cargo.toml": _dependencias_do_cargo}
