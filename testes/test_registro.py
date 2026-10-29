"""Testes do registro: o "cartório" que guarda todas as versões de conhecimento."""

from datetime import UTC, datetime

import pytest

from peao.conhecimento.registro import Registro, VersaoInexistente

AGORA = datetime(2026, 10, 29, 12, 0, tzinfo=UTC)


@pytest.fixture
def registro(tmp_path):
    return Registro(tmp_path / "versoes")


def test_registro_novo_nao_tem_versoes(registro):
    assert registro.listar() == []
    assert registro.ultima() is None


def test_primeira_versao_e_v0_sem_anterior(registro):
    manifesto = registro.criar("Só as regras", fontes=[], agora=AGORA)

    assert manifesto.versao == "v0"
    assert manifesto.anterior is None
    assert manifesto.criado_em == "2026-10-29T12:00:00+00:00"


def test_cada_nova_versao_aponta_para_a_anterior(registro):
    registro.criar("Só as regras", fontes=[], agora=AGORA)
    segunda = registro.criar("Valor das peças", fontes=[], agora=AGORA)

    assert segunda.versao == "v1"
    assert segunda.anterior == "v0"


def test_versao_criada_fica_gravada_em_disco(tmp_path):
    Registro(tmp_path).criar("Só as regras", fontes=[], agora=AGORA)

    reaberto = Registro(tmp_path)

    assert reaberto.obter("v0").descricao == "Só as regras"


def test_versao_guarda_hash_das_fontes(registro, tmp_path):
    pgn = tmp_path / "mestres.pgn"
    pgn.write_text("1. e4 c5")

    manifesto = registro.criar("Aberturas", fontes=[pgn], agora=AGORA)

    assert [fonte.nome for fonte in manifesto.fontes] == ["mestres.pgn"]


def test_listar_ordena_numericamente_e_nao_alfabeticamente(registro):
    for indice in range(11):
        registro.criar(f"passo {indice}", fontes=[], agora=AGORA)

    versoes = [manifesto.versao for manifesto in registro.listar()]

    assert versoes[-2:] == ["v9", "v10"]


def test_obter_versao_inexistente_gera_erro_claro(registro):
    with pytest.raises(VersaoInexistente, match="v3"):
        registro.obter("v3")


def test_criar_com_fonte_inexistente_nao_deixa_versao_pela_metade(registro, tmp_path):
    with pytest.raises(FileNotFoundError):
        registro.criar("Quebrada", fontes=[tmp_path / "nao-existe.pgn"], agora=AGORA)

    assert registro.listar() == []
