"""Testes do manifesto: a "certidão de nascimento" de cada versão de conhecimento."""

import hashlib

import pytest

from peao.conhecimento.manifesto import (
    Fonte,
    Manifesto,
    VersaoInvalida,
    calcular_sha256,
    numero_da_versao,
)


def test_sha256_identifica_o_conteudo_do_arquivo(tmp_path):
    arquivo = tmp_path / "partidas.pgn"
    arquivo.write_bytes(b"1. e4 e5")

    assert calcular_sha256(arquivo) == hashlib.sha256(b"1. e4 e5").hexdigest()


def test_fonte_registra_nome_hash_e_tamanho(tmp_path):
    arquivo = tmp_path / "partidas.pgn"
    arquivo.write_bytes(b"1. d4 d5")

    fonte = Fonte.de_arquivo(arquivo)

    assert fonte.nome == "partidas.pgn"
    assert fonte.sha256 == hashlib.sha256(b"1. d4 d5").hexdigest()
    assert fonte.bytes == 8


def test_manifesto_sobrevive_ida_e_volta_em_json():
    original = Manifesto(
        versao="v1",
        descricao="Valor das peças",
        criado_em="2026-10-29T12:00:00+00:00",
        anterior="v0",
        fontes=(Fonte(nome="a.pgn", sha256="abc", bytes=3),),
    )

    assert Manifesto.de_json(original.para_json()) == original


def test_manifesto_mantem_acentos_legiveis_no_json():
    manifesto = Manifesto(versao="v0", descricao="Só as regras", criado_em="agora")

    assert "Só as regras" in manifesto.para_json()


@pytest.mark.parametrize(("nome", "numero"), [("v0", 0), ("v7", 7), ("v42", 42)])
def test_numero_da_versao_extrai_o_inteiro(nome, numero):
    assert numero_da_versao(nome) == numero


@pytest.mark.parametrize("nome", ["1", "v", "versao1", "v1.2", "V1"])
def test_numero_da_versao_rejeita_nomes_fora_do_padrao(nome):
    with pytest.raises(VersaoInvalida):
        numero_da_versao(nome)
