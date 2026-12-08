"""Testes do relatório da régua (REGUA R11)."""

from __future__ import annotations

import json
import tempfile
import unittest
from pathlib import Path

from ferramentas.relatorio import (
    gerar,
    ler_historico,
    nivel_pela_regra_antiga,
    nivel_pela_regra_nova,
    pagina,
)


def nivel(numero: int, vitorias: int, media: float = 30.0) -> dict:
    """Um nível do histórico, com as outras partidas perdidas."""
    return {
        "nivel": numero,
        "vitorias": vitorias,
        "empates": 0,
        "derrotas": 10 - vitorias,
        "media_de_lances": media,
    }


def medicao(versao: str, niveis: list[dict]) -> dict:
    """Uma linha do histórico."""
    return {"versao": versao, "data": "2026-11-14", "commit": "abc1234", "niveis": niveis}


HISTORICO = [
    medicao("v6", [nivel(1, 1, 57.9), nivel(2, 4), nivel(3, 0)]),
    medicao("v7", [nivel(1, 10, 37.3), nivel(2, 6), nivel(3, 8), nivel(4, 0)]),
    medicao("v9", [nivel(1, 10, 26.6), nivel(2, 10), nivel(3, 9)]),
]


class TestRegras(unittest.TestCase):
    """O nível vencido de cada medição, pelas duas regras de subida."""

    def test_regra_antiga_e_o_maior_nivel_com_alguma_vitoria(self) -> None:
        self.assertEqual(nivel_pela_regra_antiga(HISTORICO[0]["niveis"]), 2)
        self.assertEqual(nivel_pela_regra_antiga([nivel(1, 0)]), 0)

    def test_regra_nova_exige_todas_as_vitorias_desde_o_nivel_1(self) -> None:
        self.assertEqual(nivel_pela_regra_nova(HISTORICO[1]["niveis"]), 1)
        self.assertEqual(nivel_pela_regra_nova(HISTORICO[2]["niveis"]), 2)
        self.assertEqual(nivel_pela_regra_nova(HISTORICO[0]["niveis"]), 0)


class TestHistorico(unittest.TestCase):
    """A leitura do arquivo de histórico."""

    def test_le_uma_medicao_por_linha_e_ignora_as_vazias(self) -> None:
        texto = "\n".join(json.dumps(linha) for linha in HISTORICO) + "\n\n"

        self.assertEqual([m["versao"] for m in ler_historico(texto)], ["v6", "v7", "v9"])


class TestPagina(unittest.TestCase):
    """A página com os gráficos e a tabela."""

    def setUp(self) -> None:
        self.pagina = pagina(HISTORICO)

    def test_tem_um_grafico_por_pergunta_e_a_tabela(self) -> None:
        self.assertEqual(self.pagina.count("<svg"), 3)
        self.assertIn("<table", self.pagina)

    def test_cada_versao_aparece_com_o_nivel_e_a_duracao(self) -> None:
        # A duração é a média de todas as partidas da medição, de todos os níveis.
        for texto in ("v6", "v7", "v9", "39,3", "28,9"):
            self.assertIn(texto, self.pagina)

    def test_cada_coluna_diz_o_valor_ao_passar_o_mouse(self) -> None:
        self.assertIn("<title>v9: nível 2</title>", self.pagina)

    def test_as_versoes_do_bot_tem_a_cor_do_bot(self) -> None:
        self.assertEqual(self.pagina.count('class="marca bot"'), 9)
        self.assertIn("Bot: regras dos livros", self.pagina)

    def test_tem_modo_escuro(self) -> None:
        self.assertIn("prefers-color-scheme: dark", self.pagina)


class TestGerar(unittest.TestCase):
    """O relatório lido do histórico e gravado em relatorios/."""

    def test_le_o_historico_e_grava_a_pagina(self) -> None:
        with tempfile.TemporaryDirectory() as pasta:
            raiz = Path(pasta)
            (raiz / "relatorios").mkdir()
            (raiz / "relatorios/historico.jsonl").write_text(
                json.dumps(HISTORICO[2]) + "\n", encoding="utf-8"
            )

            destino = gerar(raiz)

            self.assertEqual(destino, raiz / "relatorios/relatorio.html")
            self.assertIn("v9", destino.read_text(encoding="utf-8"))


class TestComOsDuelos(unittest.TestCase):
    """A página com a parte dos duelos, quando o arquivo deles existe."""

    def test_sem_duelos_a_pagina_nao_tem_a_parte_deles(self) -> None:
        self.assertNotIn("Duelos:", pagina(HISTORICO))

    def test_com_o_arquivo_dos_duelos_a_pagina_mostra_os_duelos(self) -> None:
        duelo = {
            "versao": "v24", "contra": "v23", "data": "2026-12-05", "vitorias": 161, "empates": 76,
            "derrotas": 111, "elo": 50, "margem": 33, "centipeoes_por_lance": 33.1,
            "erros_graves_por_partida": 0.5, "regua": "fina",
        }
        with tempfile.TemporaryDirectory() as pasta:
            raiz = Path(pasta)
            (raiz / "relatorios").mkdir()
            (raiz / "relatorios/historico.jsonl").write_text(json.dumps(HISTORICO[2]) + "\n", encoding="utf-8")
            (raiz / "relatorios/duelos.jsonl").write_text(json.dumps(duelo) + "\n", encoding="utf-8")

            texto = gerar(raiz).read_text(encoding="utf-8")

            self.assertIn("Duelos: cada versão contra a anterior", texto)
            self.assertIn("v24 contra v23: +50 ± 33, mais forte", texto)
            self.assertIn("--ia", texto)


class TestSoAsFechadas(unittest.TestCase):
    """O site mostra só as versões fechadas: a mais nova de versoes/ ainda está em ajuste."""

    def test_a_versao_em_ajuste_nao_aparece(self) -> None:
        duelos = [
            {"versao": "v7", "contra": "v6", "data": "2026-12-05", "vitorias": 161, "empates": 76,
             "derrotas": 111, "elo": 50, "margem": 33, "centipeoes_por_lance": 33.1,
             "erros_graves_por_partida": 0.5, "regua": "fina"},
            {"versao": "v9", "contra": "v7", "data": "2026-12-06", "vitorias": 100, "empates": 50,
             "derrotas": 200, "elo": -68, "margem": 34, "centipeoes_por_lance": 35.9,
             "erros_graves_por_partida": 0.5, "regua": "fina"},
        ]
        with tempfile.TemporaryDirectory() as pasta:
            raiz = Path(pasta)
            (raiz / "relatorios").mkdir()
            list(map(lambda versao: (raiz / "versoes" / versao).mkdir(parents=True), ["v6", "v7", "v9"]))
            (raiz / "relatorios/historico.jsonl").write_text(
                "\n".join(map(json.dumps, HISTORICO)) + "\n", encoding="utf-8"
            )
            (raiz / "relatorios/duelos.jsonl").write_text("\n".join(map(json.dumps, duelos)) + "\n", encoding="utf-8")

            texto = gerar(raiz).read_text(encoding="utf-8")

            self.assertIn("v7 contra v6", texto)
            self.assertNotIn(">v9<", texto)
            self.assertNotIn("v9 contra", texto)
            self.assertIn("Até a v7", texto)
            self.assertIn("Em ajuste: v9", texto)
