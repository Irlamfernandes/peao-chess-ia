"""Testes da estimativa de Elo a partir de confrontos contra adversários de força conhecida."""

import pytest

from peao.arena.elo import Confronto, Placar, estimar_elo, pontuacao_esperada


def test_placar_conta_empate_como_meio_ponto():
    placar = Placar(vitorias=3, empates=2, derrotas=5)

    assert placar.partidas == 10
    assert placar.pontos == 4.0


def test_placar_nao_aceita_numeros_negativos():
    with pytest.raises(ValueError):
        Placar(vitorias=-1, empates=0, derrotas=0)


def test_jogadores_iguais_esperam_metade_dos_pontos():
    assert pontuacao_esperada(1500, 1500) == pytest.approx(0.5)


def test_400_pontos_de_diferenca_significa_dez_para_um():
    assert pontuacao_esperada(1900, 1500) == pytest.approx(10 / 11)


def test_meio_a_meio_contra_um_adversario_da_o_elo_dele():
    estimativa = estimar_elo([Confronto("sf-1500", 1500, Placar(5, 0, 5))])

    assert estimativa.elo == pytest.approx(1500, abs=1)


def test_vencer_mais_do_que_perde_da_elo_acima_do_adversario():
    estimativa = estimar_elo([Confronto("sf-1500", 1500, Placar(7, 2, 1))])

    assert estimativa.elo > 1600


def test_combina_varios_adversarios_numa_unica_estimativa():
    confrontos = [
        Confronto("sf-1350", 1350, Placar(8, 1, 1)),
        Confronto("sf-1700", 1700, Placar(1, 1, 8)),
    ]

    estimativa = estimar_elo(confrontos)

    assert 1350 < estimativa.elo < 1700


def test_vitoria_total_tem_estimativa_finita():
    estimativa = estimar_elo([Confronto("sf-1350", 1350, Placar(10, 0, 0))])

    assert 1350 < estimativa.elo < 2500


def test_mais_partidas_reduzem_a_margem_de_erro():
    poucas = estimar_elo([Confronto("sf", 1500, Placar(6, 0, 4))])
    muitas = estimar_elo([Confronto("sf", 1500, Placar(60, 0, 40))])

    assert muitas.margem < poucas.margem


def test_sem_partidas_nao_ha_como_estimar():
    with pytest.raises(ValueError):
        estimar_elo([])
