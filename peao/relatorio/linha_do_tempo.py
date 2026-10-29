"""Linha do tempo da evolução: cruza versões de conhecimento com avaliações.

Para cada versão responde: o que foi adicionado, qual Elo ela atingiu e quanto
ganhou em relação à última versão avaliada. O ganho só é "confirmado" quando
supera a margem de erro combinada das duas medições.
"""

from __future__ import annotations

import math
from dataclasses import dataclass

from peao.arena.historico import Avaliacao
from peao.conhecimento.manifesto import Manifesto


@dataclass(frozen=True)
class LinhaDaEvolucao:
    """Uma versão na linha do tempo, pronta para virar tabela ou gráfico."""

    versao: str
    descricao: str
    criado_em: str
    quantidade_de_fontes: int
    elo: float | None
    margem: float | None
    ganho: float | None
    ganho_confirmado: bool


def montar_linha_do_tempo(
    manifestos: list[Manifesto], avaliacoes: list[Avaliacao]
) -> list[LinhaDaEvolucao]:
    """Uma linha por versão, na ordem em que as versões foram criadas."""
    recentes = _avaliacao_mais_recente_por_versao(avaliacoes)
    linhas: list[LinhaDaEvolucao] = []
    referencia: Avaliacao | None = None
    for manifesto in manifestos:
        avaliacao = recentes.get(manifesto.versao)
        linhas.append(_montar_linha(manifesto, avaliacao, referencia))
        referencia = avaliacao or referencia
    return linhas


def _avaliacao_mais_recente_por_versao(avaliacoes: list[Avaliacao]) -> dict[str, Avaliacao]:
    recentes: dict[str, Avaliacao] = {}
    for avaliacao in sorted(avaliacoes, key=lambda item: item.data):
        recentes[avaliacao.versao] = avaliacao
    return recentes


def _montar_linha(
    manifesto: Manifesto, avaliacao: Avaliacao | None, referencia: Avaliacao | None
) -> LinhaDaEvolucao:
    ganho = _calcular_ganho(avaliacao, referencia)
    return LinhaDaEvolucao(
        versao=manifesto.versao,
        descricao=manifesto.descricao,
        criado_em=manifesto.criado_em,
        quantidade_de_fontes=len(manifesto.fontes),
        elo=avaliacao.elo if avaliacao else None,
        margem=avaliacao.margem if avaliacao else None,
        ganho=ganho,
        ganho_confirmado=_ganho_confirmado(ganho, avaliacao, referencia),
    )


def _calcular_ganho(avaliacao: Avaliacao | None, referencia: Avaliacao | None) -> float | None:
    if avaliacao is None or referencia is None:
        return None
    return avaliacao.elo - referencia.elo


def _ganho_confirmado(
    ganho: float | None, avaliacao: Avaliacao | None, referencia: Avaliacao | None
) -> bool:
    """Diferença maior que a margem combinada (soma quadrática dos dois erros)."""
    if ganho is None or avaliacao is None or referencia is None:
        return False
    return abs(ganho) > math.hypot(avaliacao.margem, referencia.margem)
