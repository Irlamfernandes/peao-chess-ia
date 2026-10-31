"""O caderno de ensinamentos: toda versão nova é registrada nele antes de virar código.

O caderno (`docs/ENSINAMENTOS.md`) mostra, sem precisar ler o código, até onde a IA
já aprendeu: que livros e capítulos foram lidos, que ensinamento entrou em cada
versão e de que página ele veio. Para ele nunca ficar para trás, o conhecimento
(`motor/src/conhecimento/`) só pode mudar se cada versão pendente já estiver no caderno.
"""

from __future__ import annotations

import re
from functools import partial
from itertools import filterfalse

from guardiao.achado import Achado, negar_se
from guardiao.arquivos import casa_algum, ler
from guardiao.evento import Evento
from guardiao.guarda_conhecimento import PASTA_DO_CONHECIMENTO, versoes_pendentes

CADERNO = "docs/ENSINAMENTOS.md"

MOTIVO = (
    f"Registre a ficha da versão nova no caderno {CADERNO} antes de mudar o conhecimento: "
    "um título '### vN · nome' com fonte (livro, capítulo, página), o ensinamento e "
    "'**Requisitos:**' numerados (R1:, R2: ...) e verificáveis (veja /nova-versao-conhecimento)."
)

# O que toda ficha de versão precisa ter para contar como registrada.
EXIGENCIAS_DA_FICHA = (
    re.compile(r"\*\*Requisitos:\*\*"),
    re.compile(r"\bR\d+:"),
)


def verificar_caderno(evento: Evento) -> list[Achado]:
    """Bloqueia o conhecimento enquanto alguma versão pendente não estiver no caderno."""
    no_conhecimento = casa_algum(evento.caminho_relativo, PASTA_DO_CONHECIMENTO)
    return negar_se(no_conhecimento and bool(_fora_do_caderno(evento)), MOTIVO)


def _fora_do_caderno(evento: Evento) -> list[str]:
    caderno = ler(evento.raiz / CADERNO)
    return list(filterfalse(partial(_registrada, caderno=caderno), versoes_pendentes(evento)))


def _registrada(versao: str, caderno: str) -> bool:
    """A versão tem ficha própria (`### vN ...`, e `v1` não conta como `v10`) com requisitos."""
    ficha = _ficha(versao, caderno)
    return all(exigencia.search(ficha) for exigencia in EXIGENCIAS_DA_FICHA)


def _ficha(versao: str, caderno: str) -> str:
    """O texto da ficha da versão, até o próximo título; vazio se ela não existir."""
    padrao = rf"^### {re.escape(versao)}\b(.*?)(?=^##|\Z)"
    fichas = re.finditer(padrao, caderno, re.MULTILINE | re.DOTALL)
    return next((ficha.group(1) for ficha in fichas), "")
