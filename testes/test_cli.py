"""Testes da linha de comando `peao`, do jeito que você vai usar no terminal."""

import io

import pytest

from peao.cli import ler_confronto, principal


def _rodar(raiz, *argumentos) -> tuple[int, str]:
    saida = io.StringIO()
    codigo = principal(["--raiz", str(raiz), *argumentos], saida=saida)
    return codigo, saida.getvalue()


def test_cria_e_lista_versoes(tmp_path):
    _rodar(tmp_path, "versao", "nova", "--descricao", "Só as regras")

    codigo, texto = _rodar(tmp_path, "versao", "listar")

    assert codigo == 0
    assert "v0" in texto
    assert "Só as regras" in texto


def test_nova_versao_registra_as_fontes(tmp_path):
    pgn = tmp_path / "mestres.pgn"
    pgn.write_text("1. e4 e5")

    _, texto = _rodar(tmp_path, "versao", "nova", "--descricao", "Aberturas", "--fonte", str(pgn))

    assert "1 fonte" in texto


def test_registra_avaliacao_e_mostra_o_elo(tmp_path):
    _rodar(tmp_path, "versao", "nova", "--descricao", "Só as regras")

    codigo, texto = _rodar(
        tmp_path, "avaliacao", "registrar", "--versao", "v0", "--confronto", "sf-1350:1350:5-0-5"
    )

    assert codigo == 0
    assert "1350" in texto
    assert (tmp_path / "relatorios" / "historico.jsonl").exists()


def test_avaliar_versao_inexistente_falha_com_mensagem(tmp_path):
    codigo, texto = _rodar(
        tmp_path, "avaliacao", "registrar", "--versao", "v9", "--confronto", "sf:1350:1-0-0"
    )

    assert codigo == 1
    assert "v9" in texto


def test_gera_o_relatorio_html(tmp_path):
    _rodar(tmp_path, "versao", "nova", "--descricao", "Só as regras")

    codigo, _ = _rodar(tmp_path, "relatorio")

    assert codigo == 0
    assert "Só as regras" in (tmp_path / "relatorios" / "relatorio.html").read_text("utf-8")


def test_le_confronto_no_formato_nome_elo_placar():
    confronto = ler_confronto("stockfish-1500:1500:3-2-5")

    assert confronto.adversario == "stockfish-1500"
    assert confronto.elo_adversario == 1500
    assert confronto.placar.pontos == 4.0


@pytest.mark.parametrize("texto", ["sf:1350", "sf:mil:1-0-0", "sf:1350:1-0", "sf:1350:a-b-c"])
def test_confronto_mal_formatado_e_rejeitado(texto):
    with pytest.raises(ValueError):
        ler_confronto(texto)
