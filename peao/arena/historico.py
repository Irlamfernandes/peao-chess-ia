"""Histórico de avaliações: o diário de bordo da evolução da IA.

Cada avaliação vira uma linha num arquivo JSONL (um JSON por linha). O arquivo
só cresce, nunca é reescrito, e fica versionado no git junto com o código.
"""

from __future__ import annotations

import json
from dataclasses import asdict, dataclass, field, replace
from pathlib import Path

from peao.arena.elo import Confronto, Placar, estimar_elo


@dataclass(frozen=True)
class Avaliacao:
    """Resultado de medir uma versão de conhecimento numa data."""

    versao: str
    data: str
    confrontos: tuple[Confronto, ...]
    elo: float
    margem: float
    # Métricas livres (ex.: acerto de previsão, perda média por lance).
    metricas: dict[str, float] = field(default_factory=dict)

    @classmethod
    def calcular(cls, versao: str, data: str, confrontos: list[Confronto]) -> Avaliacao:
        """Monta a avaliação já com o Elo estimado a partir dos confrontos."""
        estimativa = estimar_elo(confrontos)
        return cls(versao, data, tuple(confrontos), estimativa.elo, estimativa.margem)

    def com_metricas(self, metricas: dict[str, float]) -> Avaliacao:
        """Cópia da avaliação acrescida de métricas extras."""
        return replace(self, metricas={**self.metricas, **metricas})

    def para_json(self) -> str:
        return json.dumps(asdict(self), ensure_ascii=False)

    @classmethod
    def de_json(cls, linha: str) -> Avaliacao:
        dados = json.loads(linha)
        confrontos = tuple(_confronto_de_dict(item) for item in dados.pop("confrontos"))
        return cls(**dados, confrontos=confrontos)


def _confronto_de_dict(dados: dict) -> Confronto:
    return Confronto(dados["adversario"], dados["elo_adversario"], Placar(**dados["placar"]))


class Historico:
    """Arquivo JSONL só de acréscimo com todas as avaliações."""

    def __init__(self, caminho: Path) -> None:
        self._caminho = caminho

    def adicionar(self, avaliacao: Avaliacao) -> None:
        self._caminho.parent.mkdir(parents=True, exist_ok=True)
        with self._caminho.open("a", encoding="utf-8") as arquivo:
            arquivo.write(avaliacao.para_json() + "\n")

    def ler(self) -> list[Avaliacao]:
        if not self._caminho.exists():
            return []
        linhas = self._caminho.read_text("utf-8").splitlines()
        return [Avaliacao.de_json(linha) for linha in linhas if linha.strip()]
