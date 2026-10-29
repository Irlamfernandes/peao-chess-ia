"""Estimativa de Elo a partir de resultados contra adversários de Elo conhecido.

Usa o "rating de desempenho": procura o Elo R tal que a soma dos pontos
esperados de R contra cada adversário seja igual aos pontos realmente feitos.
A margem de erro (intervalo de 95%) mostra quanto do resultado pode ser sorte:
uma melhora menor que a margem ainda não é progresso confirmado.
"""

from __future__ import annotations

import math
from dataclasses import dataclass

# 1,96 desvios-padrão cobrem 95% de uma distribuição normal.
Z_95 = 1.96

# Intervalo onde o Elo é procurado (de "pior que aleatório" a "acima de qualquer motor").
ELO_MINIMO = -1000.0
ELO_MAXIMO = 4500.0
ITERACOES_DA_BISSECCAO = 60

# Meio ponto de "folga" evita Elo infinito quando a IA vence (ou perde) todas.
FOLGA_EM_PONTOS = 0.5


@dataclass(frozen=True)
class Placar:
    """Resultado de uma série de partidas, do ponto de vista da IA."""

    vitorias: int
    empates: int
    derrotas: int

    def __post_init__(self) -> None:
        if min(self.vitorias, self.empates, self.derrotas) < 0:
            raise ValueError("O placar não pode ter números negativos")

    @property
    def partidas(self) -> int:
        return self.vitorias + self.empates + self.derrotas

    @property
    def pontos(self) -> float:
        return self.vitorias + 0.5 * self.empates


@dataclass(frozen=True)
class Confronto:
    """Série de partidas contra um adversário de Elo conhecido."""

    adversario: str
    elo_adversario: float
    placar: Placar


@dataclass(frozen=True)
class EstimativaElo:
    """Elo estimado e a margem de erro de 95% (elo ± margem)."""

    elo: float
    margem: float


def pontuacao_esperada(elo: float, elo_adversario: float) -> float:
    """Fração de pontos que `elo` deve fazer contra `elo_adversario` (fórmula logística do Elo)."""
    return 1.0 / (1.0 + 10.0 ** ((elo_adversario - elo) / 400.0))


def estimar_elo(confrontos: list[Confronto]) -> EstimativaElo:
    """Elo de desempenho combinando todos os confrontos, com margem de erro."""
    partidas = sum(confronto.placar.partidas for confronto in confrontos)
    if partidas == 0:
        raise ValueError("É preciso ao menos uma partida para estimar o Elo")
    pontos = sum(confronto.placar.pontos for confronto in confrontos)
    desvio = Z_95 * _desvio_padrao_dos_pontos(confrontos, partidas)
    elo = _resolver_elo(pontos, confrontos)
    margem = _resolver_elo(pontos + desvio, confrontos) - _resolver_elo(pontos - desvio, confrontos)
    return EstimativaElo(elo=elo, margem=margem / 2)


def _pontos_esperados(elo: float, confrontos: list[Confronto]) -> float:
    return sum(
        confronto.placar.partidas * pontuacao_esperada(elo, confronto.elo_adversario)
        for confronto in confrontos
    )


def _limitar_pontos(pontos: float, partidas: int) -> float:
    """Mantém os pontos longe de 0% e 100%, onde o Elo iria ao infinito."""
    return min(max(pontos, FOLGA_EM_PONTOS), partidas - FOLGA_EM_PONTOS)


def _resolver_elo(pontos: float, confrontos: list[Confronto]) -> float:
    """Bissecção: os pontos esperados crescem com o Elo, então basta ir cortando o intervalo."""
    partidas = sum(confronto.placar.partidas for confronto in confrontos)
    alvo = _limitar_pontos(pontos, partidas)
    baixo, alto = ELO_MINIMO, ELO_MAXIMO
    for _ in range(ITERACOES_DA_BISSECCAO):
        meio = (baixo + alto) / 2
        if _pontos_esperados(meio, confrontos) < alvo:
            baixo = meio
        else:
            alto = meio
    return (baixo + alto) / 2


def _desvio_padrao_dos_pontos(confrontos: list[Confronto], partidas: int) -> float:
    """Desvio-padrão do total de pontos, a partir da variação partida a partida.

    Quando todos os resultados são iguais (ex.: 10 vitórias), a variância observada
    é zero, o que daria uma falsa certeza. Por isso há um piso conservador baseado
    na média já afastada dos extremos.
    """
    placar = _somar_placares(confrontos)
    media = placar.pontos / partidas
    observada = (
        placar.vitorias * (1 - media) ** 2
        + placar.empates * (0.5 - media) ** 2
        + placar.derrotas * media**2
    ) / partidas
    media_segura = _limitar_pontos(placar.pontos, partidas) / partidas
    piso = media_segura * (1 - media_segura) / 2
    return math.sqrt(partidas * max(observada, piso))


def _somar_placares(confrontos: list[Confronto]) -> Placar:
    return Placar(
        vitorias=sum(confronto.placar.vitorias for confronto in confrontos),
        empates=sum(confronto.placar.empates for confronto in confrontos),
        derrotas=sum(confronto.placar.derrotas for confronto in confrontos),
    )
