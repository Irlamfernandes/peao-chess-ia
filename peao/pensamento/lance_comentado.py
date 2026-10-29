"""Lance comentado: o ciclo "prever → explicar → jogar → conferir".

A cada lance a IA registra:
  1. qual plano ela acha que o adversário tem;
  2. o lance que vai jogar e o motivo;
  3. a resposta que espera do adversário e a avaliação esperada depois dela.
Quando o adversário responde, o lance é conferido: ela acertou a previsão? Se
não, a resposta real foi melhor ou pior para ela do que o esperado?

Avaliações estão em centipeões (100 = um peão de vantagem), sempre do ponto
de vista da IA: positivo é bom para ela.
"""

from __future__ import annotations

from collections import Counter
from dataclasses import dataclass, replace
from enum import Enum

# Diferenças de até 20 centipeões são ruído de avaliação, não surpresa real.
TOLERANCIA_EM_CENTIPEOES = 20


class Veredito(Enum):
    """Como a previsão da IA se comparou com o que o adversário fez."""

    ACERTOU = "acertou"
    EQUIVALENTE = "equivalente"
    MELHOR_PARA_MIM = "melhor_para_mim"
    PIOR_PARA_MIM = "pior_para_mim"


@dataclass(frozen=True)
class LanceComentado:
    """Um lance da IA com o raciocínio por trás e, depois, a conferência."""

    lance: str
    motivo: str
    plano_suposto_do_adversario: str
    resposta_prevista: str | None
    avaliacao_esperada: int
    resposta_real: str | None = None
    avaliacao_obtida: int | None = None

    def conferir(self, resposta_real: str, avaliacao_obtida: int) -> LanceComentado:
        """Nova cópia com o que o adversário realmente jogou."""
        return replace(self, resposta_real=resposta_real, avaliacao_obtida=avaliacao_obtida)

    def veredito(self) -> Veredito | None:
        """None enquanto o adversário não respondeu."""
        if self.resposta_real is None or self.avaliacao_obtida is None:
            return None
        if self.resposta_real == self.resposta_prevista:
            return Veredito.ACERTOU
        return _comparar_avaliacoes(self.avaliacao_esperada, self.avaliacao_obtida)


def _comparar_avaliacoes(esperada: int, obtida: int) -> Veredito:
    diferenca = obtida - esperada
    if abs(diferenca) <= TOLERANCIA_EM_CENTIPEOES:
        return Veredito.EQUIVALENTE
    return Veredito.MELHOR_PARA_MIM if diferenca > 0 else Veredito.PIOR_PARA_MIM


@dataclass(frozen=True)
class ResumoDoPensamento:
    """Números de uma partida (ou várias) para os relatórios."""

    conferidos: int
    contagem: Counter[Veredito]

    @property
    def taxa_de_acerto(self) -> float:
        """Fração de previsões exatas entre os lances já conferidos."""
        if self.conferidos == 0:
            return 0.0
        return self.contagem[Veredito.ACERTOU] / self.conferidos


def resumir(lances: list[LanceComentado]) -> ResumoDoPensamento:
    """Conta os vereditos, ignorando lances que ainda não foram conferidos."""
    vereditos = [lance.veredito() for lance in lances]
    contagem = Counter(veredito for veredito in vereditos if veredito is not None)
    return ResumoDoPensamento(conferidos=sum(contagem.values()), contagem=contagem)
