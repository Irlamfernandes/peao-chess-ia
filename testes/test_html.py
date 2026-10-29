"""Testes da página HTML do relatório."""

from peao.relatorio.html import gerar_html
from peao.relatorio.linha_do_tempo import LinhaDaEvolucao


def _linha(versao="v1", descricao="Valor das peças", elo=900.0, ganho=500.0) -> LinhaDaEvolucao:
    return LinhaDaEvolucao(
        versao=versao,
        descricao=descricao,
        criado_em="2026-10-29T12:00:00+00:00",
        quantidade_de_fontes=2,
        elo=elo,
        margem=40.0,
        ganho=ganho,
        ganho_confirmado=True,
    )


def test_relatorio_mostra_versao_descricao_e_elo():
    pagina = gerar_html([_linha()])

    assert "v1" in pagina
    assert "Valor das peças" in pagina
    assert "900 ± 40" in pagina
    assert "+500" in pagina


def test_versao_sem_avaliacao_mostra_tracinho():
    pagina = gerar_html([_linha(elo=None, ganho=None)])

    assert "—" in pagina


def test_descricao_com_html_e_escapada():
    pagina = gerar_html([_linha(descricao="<script>alert(1)</script>")])

    assert "<script>alert(1)</script>" not in pagina
    assert "&lt;script&gt;" in pagina


def test_relatorio_vazio_orienta_o_proximo_passo():
    assert "peao versao nova" in gerar_html([])
