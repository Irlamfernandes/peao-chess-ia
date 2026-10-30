"""Guarda de arquivos imutáveis: podem ser criados, nunca alterados.

Protege a linha do tempo do projeto. Uma versão de conhecimento já criada, uma
avaliação já registrada ou uma decisão já tomada não se reescrevem: cria-se uma
nova (nova versão, nova avaliação, nova decisão que substitui a anterior).
"""

from __future__ import annotations

from guardiao.achado import Achado, negar_se
from guardiao.arquivos import casa_algum
from guardiao.evento import Evento

PROTEGIDOS = (
    "versoes/*/manifesto.json",
    "relatorios/historico.jsonl",
    "docs/decisoes/[0-9]*.md",
)


def verificar_imutavel(evento: Evento) -> list[Achado]:
    """Bloqueia a alteração de um arquivo protegido que já existe."""
    protegido = evento.arquivo.exists() and casa_algum(evento.caminho_relativo, PROTEGIDOS)
    motivo = (
        f"{evento.caminho_relativo} é imutável depois de criado. "
        "Registre a mudança num arquivo novo (nova versão, nova avaliação ou nova decisão)."
    )
    return negar_se(protegido, motivo)
