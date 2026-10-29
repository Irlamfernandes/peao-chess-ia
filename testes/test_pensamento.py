"""Testes do pensamento comentado: prever, explicar, jogar e conferir."""

import pytest

from peao.pensamento.lance_comentado import LanceComentado, Veredito, resumir


def _lance(prevista="e7e5", real=None, esperada=30, obtida=None) -> LanceComentado:
    return LanceComentado(
        lance="e2e4",
        motivo="Ocupar o centro e liberar o bispo",
        plano_suposto_do_adversario="Desenvolver as peças da ala do rei",
        resposta_prevista=prevista,
        avaliacao_esperada=esperada,
        resposta_real=real,
        avaliacao_obtida=obtida,
    )


def test_sem_resposta_do_adversario_ainda_nao_ha_veredito():
    assert _lance().veredito() is None


def test_acertou_quando_o_adversario_joga_o_lance_previsto():
    assert _lance(real="e7e5", obtida=30).veredito() is Veredito.ACERTOU


def test_errou_para_melhor_quando_a_resposta_real_e_mais_fraca():
    assert _lance(real="a7a6", esperada=30, obtida=90).veredito() is Veredito.MELHOR_PARA_MIM


def test_errou_para_pior_quando_o_adversario_achou_algo_mais_forte():
    assert _lance(real="c7c5", esperada=30, obtida=-40).veredito() is Veredito.PIOR_PARA_MIM


def test_diferenca_pequena_conta_como_equivalente():
    assert _lance(real="c7c5", esperada=30, obtida=40).veredito() is Veredito.EQUIVALENTE


def test_conferir_preenche_a_resposta_real_sem_alterar_o_original():
    original = _lance()

    conferido = original.conferir(resposta_real="e7e5", avaliacao_obtida=25)

    assert conferido.veredito() is Veredito.ACERTOU
    assert original.resposta_real is None


def test_resumo_mede_a_taxa_de_acerto_das_previsoes():
    lances = [
        _lance(real="e7e5", obtida=30),
        _lance(real="c7c5", esperada=30, obtida=-40),
        _lance(real="a7a6", esperada=30, obtida=90),
        _lance(real="e7e5", obtida=30),
        _lance(),  # ainda sem resposta: não entra na conta
    ]

    resumo = resumir(lances)

    assert resumo.conferidos == 4
    assert resumo.taxa_de_acerto == pytest.approx(0.5)
    assert resumo.contagem[Veredito.PIOR_PARA_MIM] == 1
    assert resumo.contagem[Veredito.MELHOR_PARA_MIM] == 1


def test_resumo_vazio_tem_taxa_zero():
    assert resumir([]).taxa_de_acerto == 0.0
