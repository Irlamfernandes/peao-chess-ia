"""Fronteira do conhecimento: a IA só aprende algo com uma versão nova registrada.

Todo o conhecimento de xadrez da IA (o que veio dos livros e ensinamentos
fornecidos) vive em `motor/src/conhecimento/`. Mudar essa pasta exige que exista
uma versão nova (`versoes/vN/manifesto.json`) ainda não commitada. Assim nenhuma
melhora acontece sem registro, nem mesmo por iniciativa do Claude.
"""

from __future__ import annotations

from pathlib import PurePosixPath

from guardiao.achado import Achado, negar_se
from guardiao.arquivos import casa_algum
from guardiao.evento import Evento
from guardiao.processos import rodar

PASTA_DO_CONHECIMENTO = ("motor/src/conhecimento/*",)

# Situações do `git status --porcelain` que indicam arquivo novo: não rastreado ou adicionado.
SITUACOES_DE_ARQUIVO_NOVO = frozenset({"??", "A "})

MOTIVO = (
    "O conhecimento da IA só muda com uma versão nova registrada. "
    "Use /nova-versao-conhecimento para criar versoes/vN/manifesto.json "
    "(com a informação aprovada pelo usuário) antes de alterar esta pasta."
)


def verificar_conhecimento(evento: Evento) -> list[Achado]:
    """Bloqueia mudanças no conhecimento quando não há versão nova pendente."""
    no_conhecimento = casa_algum(evento.caminho_relativo, PASTA_DO_CONHECIMENTO)
    return negar_se(no_conhecimento and not ha_versao_pendente(evento), MOTIVO)


def ha_versao_pendente(evento: Evento) -> bool:
    """Verdadeiro se existe um manifesto de versão novo, ainda fora de commit."""
    return bool(versoes_pendentes(evento))


def versoes_pendentes(evento: Evento) -> list[str]:
    """Os nomes (`v1`, `v2`...) das versões com manifesto novo, ainda fora de commit."""
    comando = ("git", "status", "--porcelain", "--untracked-files=all", "--", "versoes")
    linhas = rodar(comando, evento.raiz).stdout.splitlines()
    return list(map(_nome_da_versao, filter(_e_manifesto_novo, linhas)))


def _e_manifesto_novo(linha: str) -> bool:
    return linha[:2] in SITUACOES_DE_ARQUIVO_NOVO and linha.endswith("manifesto.json")


def _nome_da_versao(linha: str) -> str:
    """`?? versoes/v1/manifesto.json` → `v1`."""
    return PurePosixPath(linha[3:]).parent.name
