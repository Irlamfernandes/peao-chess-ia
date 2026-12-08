"""A soma dos duelos de uma rodada da nuvem (decisão 0026, REGUA R22).

Cada duelo rápido termina com uma linha como `v27 contra v26: 192 vitórias, 55 empates, 96
derrotas · ...`. Somando os placares de vários duelos entre as mesmas versões, a margem encolhe:
com umas 3.000 partidas, fica perto de ±12 pontos. A conta da diferença e da margem é a mesma do
motor (`motor/src/regua/duelo.rs`, `Veredito::de`).
"""

from __future__ import annotations

import math
import re
from dataclasses import dataclass
from functools import reduce
from pathlib import Path

# Quantos desvios padrão cobrem 95% do acaso (igual ao motor).
DESVIOS_PARA_95 = 1.96

# Quanto a pontuação pode chegar perto de 0 ou de 1 na conta da diferença (igual ao motor).
PONTUACAO_MINIMA = 0.001

PADRAO_DO_PLACAR = re.compile(r"^(\S+) contra (\S+): (\d+) vitórias, (\d+) empates, (\d+) derrotas", re.M)

CONCLUSOES = {-1: "A é mais fraca", 0: "pode ser sorte", 1: "A é mais forte"}


@dataclass(frozen=True)
class Placar:
    """O placar da versão A contra a B."""

    versao_a: str
    versao_b: str
    vitorias: int
    empates: int
    derrotas: int

    def mais(self, outro: Placar) -> Placar:
        """Os dois placares somados (das mesmas versões)."""
        return Placar(
            self.versao_a,
            self.versao_b,
            self.vitorias + outro.vitorias,
            self.empates + outro.empates,
            self.derrotas + outro.derrotas,
        )


def ler_placares(texto: str) -> list[Placar]:
    """Os placares das linhas finais de cada duelo no texto."""
    return list(
        map(
            lambda achado: Placar(achado[0], achado[1], int(achado[2]), int(achado[3]), int(achado[4])),
            PADRAO_DO_PLACAR.findall(texto),
        )
    )


def somar(placares: list[Placar]) -> list[Placar]:
    """Um placar por par de versões, na ordem em que o par aparece pela primeira vez."""
    somas = reduce(
        lambda conta, placar: {
            **conta,
            (placar.versao_a, placar.versao_b): conta.get((placar.versao_a, placar.versao_b), Placar(
                placar.versao_a, placar.versao_b, 0, 0, 0
            )).mais(placar),
        },
        placares,
        {},
    )
    return list(somas.values())


def elo(pontos: float) -> float:
    """A diferença de força, em pontos Elo, que dá essa fração de pontos."""
    limitada = min(max(pontos, PONTUACAO_MINIMA), 1 - PONTUACAO_MINIMA)
    return -400 * math.log10(1 / limitada - 1)


def veredito(placar: Placar) -> tuple[float, int, int, str]:
    """A fração dos pontos, a diferença e a margem (95%) arredondadas e a conclusão."""
    partidas = max(placar.vitorias + placar.empates + placar.derrotas, 1)
    pontos = (placar.vitorias + placar.empates / 2) / partidas
    variancia = (
        placar.vitorias * (1 - pontos) ** 2
        + placar.empates * (0.5 - pontos) ** 2
        + placar.derrotas * (0 - pontos) ** 2
    ) / partidas
    erro = DESVIOS_PARA_95 * math.sqrt(variancia / partidas)
    diferenca = elo(pontos)
    margem = (elo(pontos + erro) - elo(pontos - erro)) / 2
    sinal = int(diferenca - margem > 0) - int(diferenca + margem < 0)
    return round(pontos, 3), int(f"{diferenca:.0f}"), int(f"{margem:.0f}"), CONCLUSOES[sinal]


def linha_da_soma(placar: Placar) -> str:
    """`v27 contra v26: 768 vitórias, ... · diferença: +100 ± 17 · A é mais forte`."""
    pontos, diferenca, margem, conclusao = veredito(placar)
    return (
        f"{placar.versao_a} contra {placar.versao_b}: {placar.vitorias} vitórias, {placar.empates} "
        f"empates, {placar.derrotas} derrotas · {100 * pontos:.1f}% dos pontos · ".replace(".", ",")
        + f"diferença: {diferenca:+d} ± {margem} · {conclusao}"
    )


# Sem duelos, não há o que somar.
RELATOS = {
    True: lambda duelos, somas: f"Soma de {duelos} duelos:\n" + "\n".join(map(linha_da_soma, somas)),
    False: lambda _duelos, _somas: "Nenhum duelo para somar.",
}


def relato_da_soma(textos: list[str]) -> str:
    """O relato da soma de todos os duelos dos textos."""
    placares = ler_placares("\n".join(textos))
    return RELATOS[bool(placares)](len(placares), somar(placares))


def principal(caminhos: list[str]) -> int:
    """`python3 -m ferramentas somar dados/evolucao/duelo-*.txt`: imprime a soma dos duelos."""
    print(relato_da_soma(list(map(lambda caminho: Path(caminho).read_text(encoding="utf-8"), caminhos))))
    return 0
