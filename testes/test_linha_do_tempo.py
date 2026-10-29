"""Testes da linha do tempo: junta o que foi aprendido com o quanto rendeu."""

import pytest

from peao.arena.elo import Confronto, Placar
from peao.arena.historico import Avaliacao
from peao.conhecimento.manifesto import Manifesto
from peao.relatorio.linha_do_tempo import montar_linha_do_tempo


def _manifesto(versao: str, descricao: str) -> Manifesto:
    return Manifesto(versao=versao, descricao=descricao, criado_em="2026-10-29")


def _avaliacao(versao: str, elo: float, margem: float, data="2026-10-29") -> Avaliacao:
    confronto = Confronto("sf", 1350, Placar(1, 0, 1))
    return Avaliacao(versao, data, (confronto,), elo=elo, margem=margem)


def test_versao_sem_avaliacao_aparece_sem_elo():
    linhas = montar_linha_do_tempo([_manifesto("v0", "Regras")], [])

    assert linhas[0].versao == "v0"
    assert linhas[0].elo is None
    assert linhas[0].ganho is None


def test_ganho_e_a_diferenca_para_a_versao_avaliada_anterior():
    manifestos = [_manifesto("v0", "Regras"), _manifesto("v1", "Material")]
    avaliacoes = [_avaliacao("v0", 400, 50), _avaliacao("v1", 900, 50)]

    linhas = montar_linha_do_tempo(manifestos, avaliacoes)

    assert linhas[1].ganho == pytest.approx(500)


def test_ganho_maior_que_as_margens_somadas_e_confirmado():
    manifestos = [_manifesto("v0", "Regras"), _manifesto("v1", "Material")]
    avaliacoes = [_avaliacao("v0", 400, 50), _avaliacao("v1", 900, 50)]

    assert montar_linha_do_tempo(manifestos, avaliacoes)[1].ganho_confirmado


def test_ganho_dentro_da_margem_pode_ser_sorte():
    manifestos = [_manifesto("v0", "Regras"), _manifesto("v1", "Material")]
    avaliacoes = [_avaliacao("v0", 400, 80), _avaliacao("v1", 450, 80)]

    assert not montar_linha_do_tempo(manifestos, avaliacoes)[1].ganho_confirmado


def test_usa_a_avaliacao_mais_recente_de_cada_versao():
    avaliacoes = [_avaliacao("v0", 300, 90, "2026-10-01"), _avaliacao("v0", 420, 40, "2026-10-20")]

    linha = montar_linha_do_tempo([_manifesto("v0", "Regras")], avaliacoes)[0]

    assert linha.elo == 420


def test_versao_sem_avaliacao_no_meio_nao_quebra_o_calculo_do_ganho():
    manifestos = [_manifesto("v0", "a"), _manifesto("v1", "b"), _manifesto("v2", "c")]
    avaliacoes = [_avaliacao("v0", 400, 30), _avaliacao("v2", 700, 30)]

    linhas = montar_linha_do_tempo(manifestos, avaliacoes)

    assert linhas[2].ganho == pytest.approx(300)
