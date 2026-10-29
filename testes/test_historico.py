"""Testes do histórico de avaliações (diário de bordo da evolução da IA)."""

from peao.arena.elo import Confronto, Placar
from peao.arena.historico import Avaliacao, Historico


def _avaliacao(versao: str, vitorias: int) -> Avaliacao:
    confronto = Confronto("sf-1350", 1350, Placar(vitorias, 0, 10 - vitorias))
    return Avaliacao.calcular(versao, "2026-10-29T12:00:00+00:00", [confronto])


def test_historico_novo_esta_vazio(tmp_path):
    assert Historico(tmp_path / "historico.jsonl").ler() == []


def test_avaliacao_ja_traz_o_elo_calculado():
    avaliacao = _avaliacao("v1", vitorias=5)

    assert round(avaliacao.elo) == 1350
    assert avaliacao.margem > 0


def test_avaliacoes_sao_lidas_na_ordem_em_que_foram_registradas(tmp_path):
    historico = Historico(tmp_path / "relatorios" / "historico.jsonl")

    historico.adicionar(_avaliacao("v0", vitorias=0))
    historico.adicionar(_avaliacao("v1", vitorias=6))

    assert [avaliacao.versao for avaliacao in historico.ler()] == ["v0", "v1"]


def test_avaliacao_sobrevive_ida_e_volta_com_metricas_extras(tmp_path):
    historico = Historico(tmp_path / "historico.jsonl")
    original = _avaliacao("v2", vitorias=4).com_metricas({"acerto_de_previsao": 0.31})

    historico.adicionar(original)

    assert historico.ler() == [original]
