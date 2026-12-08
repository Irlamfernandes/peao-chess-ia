"""Testes da soma dos duelos de uma rodada da nuvem (decisão 0026, REGUA R22)."""

from __future__ import annotations

import contextlib
import io
import tempfile
import unittest
from pathlib import Path

from ferramentas.somar_duelos import Placar, ler_placares, principal, relato_da_soma, somar, veredito

RELATO_DA_V27 = (
    "Duelo rápido: v27 (A) contra v26 (B), 100 ms por lance\n"
    "Partida 3 de 2000 · A de brancas: vitória em 40 lances\n"
    "v27 contra v26: 192 vitórias, 55 empates, 96 derrotas · 64,0% dos pontos · "
    "diferença: +100 ± 35 · A é mais forte\n"
)
RELATO_DA_V26 = (
    "v26 contra v25: 116 vitórias, 50 empates, 183 derrotas · 40,4% dos pontos · "
    "diferença: -68 ± 34 · A é mais fraca\n"
)


class TestSomarDuelos(unittest.TestCase):
    def test_le_o_placar_do_relato_do_duelo(self) -> None:
        self.assertEqual(ler_placares(RELATO_DA_V27), [Placar("v27", "v26", 192, 55, 96)])

    def test_a_conta_e_a_mesma_do_motor(self) -> None:
        # Os números que o motor relatou nos duelos oficiais da v27 e da v26.
        self.assertEqual(veredito(Placar("v27", "v26", 192, 55, 96)), (0.64, 100, 35, "A é mais forte"))
        self.assertEqual(veredito(Placar("v26", "v25", 116, 50, 183))[1:], (-68, 34, "A é mais fraca"))
        self.assertEqual(veredito(Placar("v29", "v28", 122, 89, 127))[1:], (-5, 32, "pode ser sorte"))

    def test_soma_os_duelos_entre_as_mesmas_versoes(self) -> None:
        placares = ler_placares(RELATO_DA_V27 * 3)

        self.assertEqual(somar(placares), [Placar("v27", "v26", 576, 165, 288)])

    def test_cada_par_de_versoes_tem_a_sua_soma(self) -> None:
        somas = somar(ler_placares(RELATO_DA_V27 + RELATO_DA_V26 + RELATO_DA_V27))

        self.assertEqual(
            somas, [Placar("v27", "v26", 384, 110, 192), Placar("v26", "v25", 116, 50, 183)]
        )

    def test_o_relato_diz_quantos_duelos_e_a_margem_menor(self) -> None:
        relato = relato_da_soma([RELATO_DA_V27, RELATO_DA_V27, RELATO_DA_V27, RELATO_DA_V27])

        self.assertIn("Soma de 4 duelos", relato)
        self.assertIn("v27 contra v26: 768 vitórias, 220 empates, 384 derrotas", relato)
        self.assertIn("diferença: +100 ± 17 · A é mais forte", relato)

    def test_arquivo_sem_quebra_de_linha_no_fim_nao_esconde_o_seguinte(self) -> None:
        placar = "v29 contra v28: 122 vitórias, 89 empates, 127 derrotas"

        relato = relato_da_soma([placar, placar])

        self.assertIn("Soma de 2 duelos", relato)

    def test_sem_duelos_diz_que_nao_ha_o_que_somar(self) -> None:
        self.assertEqual(relato_da_soma(["nada aqui\n"]), "Nenhum duelo para somar.")

    def test_le_os_arquivos_e_imprime_a_soma(self) -> None:
        with tempfile.TemporaryDirectory() as pasta:
            caminhos = list(map(lambda numero: Path(pasta) / f"duelo-{numero}.txt", [1, 2]))
            list(map(lambda caminho: caminho.write_text(RELATO_DA_V27, encoding="utf-8"), caminhos))
            saida = io.StringIO()

            with contextlib.redirect_stdout(saida):
                codigo = principal(list(map(str, caminhos)))

        self.assertEqual(codigo, 0)
        self.assertIn("Soma de 2 duelos", saida.getvalue())


if __name__ == "__main__":
    unittest.main()
