"""O caderno de ensinamentos: toda versão nova é registrada nele antes de virar código.

O caderno (`docs/ENSINAMENTOS.md`) mostra, sem precisar ler o código, até onde a IA
já aprendeu: que livros e capítulos foram lidos, que ensinamento entrou em cada
versão e de que página ele veio. Para ele nunca ficar para trás, o conhecimento
(`motor/src/conhecimento/`) só pode mudar se cada versão pendente já estiver no caderno.
"""

from __future__ import annotations

import re
from functools import partial
from itertools import chain, filterfalse

from guardiao.achado import Achado, negar_se
from guardiao.arquivos import casa_algum, ler
from guardiao.evento import Evento
from guardiao.guarda_conhecimento import PASTA_DO_CONHECIMENTO, versoes_pendentes

CADERNO = "docs/ENSINAMENTOS.md"

MOTIVO = (
    f"Registre a ficha completa da versão nova no caderno {CADERNO} antes de mudar o "
    "conhecimento: um título '### vN · nome' seguido dos campos do modelo de ficha "
    "(veja /nova-versao-conhecimento). Faltando: "
)

# Os campos que toda ficha de versão precisa ter, com o nome que aparece no aviso.
CAMPOS_DA_FICHA = (
    ("Fonte", re.compile(r"\*\*Fonte:\*\*")),
    ("Citação", re.compile(r"\*\*Citação:\*\*")),
    ("Ensinamento", re.compile(r"\*\*Ensinamento:\*\*")),
    ("Por quê", re.compile(r"\*\*Por quê:\*\*")),
    ("Requisitos", re.compile(r"\*\*Requisitos:\*\*")),
    ("um requisito numerado (R1:)", re.compile(r"\bR\d+:")),
    ("Como verificar (em cada requisito)", re.compile(r"Como verificar:")),
    ("Limites", re.compile(r"\*\*Limites:\*\*")),
    ("Hipótese", re.compile(r"\*\*Hipótese:\*\*")),
    ("Medição", re.compile(r"\*\*Medição:\*\*")),
    ("Situação", re.compile(r"\*\*Situação:\*\*")),
)


def verificar_caderno(evento: Evento) -> list[Achado]:
    """Bloqueia o conhecimento enquanto alguma versão pendente não tiver a ficha completa."""
    no_conhecimento = casa_algum(evento.caminho_relativo, PASTA_DO_CONHECIMENTO)
    faltas = ANALISES[no_conhecimento](evento)
    return negar_se(bool(faltas), MOTIVO + "; ".join(faltas))


def _faltas(evento: Evento) -> list[str]:
    """`vN: campo` para cada campo que falta na ficha de cada versão pendente."""
    caderno = ler(evento.raiz / CADERNO)
    por_versao = map(partial(_faltas_da_versao, caderno=caderno), versoes_pendentes(evento))
    return list(chain.from_iterable(por_versao))


def _faltas_da_versao(versao: str, caderno: str) -> list[str]:
    ficha = _ficha(versao, caderno)
    ausentes = filterfalse(lambda campo: campo[1].search(ficha), CAMPOS_DA_FICHA)
    return list(map(lambda campo: f"{versao}: {campo[0]}", ausentes))


def _sem_faltas(_: Evento) -> list[str]:
    """Fora do conhecimento não há ficha a conferir (e nem é preciso consultar o git)."""
    return []


# Tabela de despacho: o arquivo é do conhecimento? (False/True) → como procurar as faltas.
ANALISES = (_sem_faltas, _faltas)


def _ficha(versao: str, caderno: str) -> str:
    """O texto da ficha da versão (`v1` não conta como `v10`), até o próximo título."""
    padrao = rf"^### {re.escape(versao)}\b(.*?)(?=^##|\Z)"
    fichas = re.finditer(padrao, caderno, re.MULTILINE | re.DOTALL)
    return next(map(lambda ficha: ficha.group(1), fichas), "")
