"""Testes da parte dos duelos no relatório: cada versão contra a anterior."""

from __future__ import annotations

import unittest

from ferramentas.duelos import (
    fase,
    destaques,
    forca_acumulada,
    grafico_de_diferencas,
    grafico_de_linha,
    ler_duelos,
    limites_redondos,
    secao,
    veredito,
)


def duelo(versao: str, contra: str, elo: int, margem: int = 33, **outros) -> dict:
    """Uma linha de `relatorios/duelos.jsonl`."""
    return {
        "versao": versao,
        "contra": contra,
        "data": "2026-12-07",
        "vitorias": 150,
        "empates": 70,
        "derrotas": 130,
        "elo": elo,
        "margem": margem,
        "centipeoes_por_lance": 38.5,
        "erros_graves_por_partida": 0.6,
        "regua": "fina",
        **outros,
    }


DUELOS = [
    duelo("v16", "v15", -27, 69, regua="antiga"),
    duelo("v17", "v16", -280, 101, regua="antiga"),
    duelo("v18", "v16", 5, 75, regua="antiga"),
    duelo("v19", "v18", 129, 76, regua="antiga"),
]


class TestDuelos(unittest.TestCase):
    def test_le_uma_linha_por_duelo(self) -> None:
        texto = '{"versao": "v24", "elo": 50}\n\n{"versao": "v25", "elo": 17}\n'

        self.assertEqual(list(map(lambda d: d["versao"], ler_duelos(texto))), ["v24", "v25"])

    def test_o_veredito_sai_da_margem(self) -> None:
        self.assertEqual(veredito(duelo("v24", "v23", 50, 33)), "mais forte")
        self.assertEqual(veredito(duelo("v26", "v25", -68, 34)), "mais fraca")
        self.assertEqual(veredito(duelo("v25", "v24", 17, 32)), "pode ser sorte")

    def test_a_forca_acumulada_segue_contra_quem_jogou(self) -> None:
        # A v18 jogou contra a v16, não contra a v17: a perda da v17 não entra na conta dela.
        acumulada = forca_acumulada(DUELOS)

        self.assertEqual(acumulada, [("v15", 0), ("v16", -27), ("v17", -307), ("v18", -22), ("v19", 107)])

    def test_ate_a_v16_e_o_bot_e_da_v17_em_diante_e_a_ia(self) -> None:
        # A v17 foi a primeira com números vindos da experiência dela, não dos livros.
        self.assertEqual(list(map(fase, ["v0", "v16", "v17", "v26"])), ["bot", "bot", "ia", "ia"])

    def test_o_grafico_de_diferencas_pinta_cada_fase(self) -> None:
        svg = grafico_de_diferencas(DUELOS)

        self.assertEqual(svg.count('class="marca bot'), 1)
        self.assertEqual(svg.count('class="marca ia'), 3)
        self.assertIn("A virada: de bot para IA", svg)
        self.assertIn("sorte", svg)
        self.assertIn(">+129<", svg)
        self.assertIn(">−280<", svg)
        self.assertIn("v19 contra v18: +129 ± 76, mais forte", svg)
        self.assertEqual(svg.count('class="bigode"'), 4)

    def test_o_grafico_de_linha_marca_cada_versao(self) -> None:
        svg = grafico_de_linha("Centipeões", [("v24", 33.1), ("v25", 34.2), ("v26", 35.9)], "centipeões")

        self.assertEqual(svg.count("<circle"), 3)
        self.assertIn("v25: 34,2 centipeões", svg)
        self.assertNotIn("A virada", svg)

    def test_a_linha_muda_de_cor_na_virada(self) -> None:
        # Cada trecho tem a cor da versão onde ele chega: v15→v16 é do bot, v16→v17 já é da IA.
        svg = grafico_de_linha("Erros", [("v15", 1.0), ("v16", 1.0), ("v17", 1.0), ("v18", 0.9)], "erros")

        self.assertEqual(svg.count('class="serie bot"'), 1)
        self.assertEqual(svg.count('class="serie ia"'), 2)
        self.assertEqual(svg.count('class="ponto bot"'), 2)
        self.assertIn("A virada: de bot para IA", svg)
        self.assertIn("Bot: regras dos livros", svg)

    def test_a_grade_usa_passos_redondos(self) -> None:
        # O passo é 1, 2 ou 5 vezes uma potência de dez, e os limites caem em múltiplos dele.
        self.assertEqual(limites_redondos(-307, 563), (-400, 600, 200))
        self.assertEqual(limites_redondos(32.4, 51.0), (30, 55, 5))

    def test_o_grafico_de_linha_nao_mostra_valores_fora_dos_dados(self) -> None:
        # Erros graves nunca são negativos: a grade não pode descer abaixo de zero.
        svg = grafico_de_linha("Erros", [("v24", 0.5), ("v25", 0.6), ("v26", 1.0)], "erros")

        self.assertNotIn(">−", svg)
        self.assertIn(">1,0<", svg)

    def test_os_destaques_mostram_a_ultima_versao_fechada(self) -> None:
        html = destaques(DUELOS)

        self.assertIn("v19", html)
        self.assertIn("+107", html)
        self.assertIn("+129 ± 76", html)
        self.assertIn("mais forte", html)
        self.assertIn("38,5", html)
        # Da v16 (−27, a última do bot) à v19 (+107): a IA ganhou 134 pontos.
        self.assertIn("+134", html)

    def test_a_secao_tem_os_graficos_e_a_tabela(self) -> None:
        html = secao(DUELOS)

        self.assertEqual(html.count("<figure>"), 4)
        self.assertEqual(html.count("<tr><td>v"), 4)
        self.assertIn("130 derrotas", html)
        self.assertIn("<td>IA</td>", html)
        self.assertIn("38,5", html)


if __name__ == "__main__":
    unittest.main()
