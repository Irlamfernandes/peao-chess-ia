"""Testes do caderno: toda versão nova de conhecimento é registrada no caderno antes do código."""

from guardiao.achado import Nivel
from guardiao.ganchos import GUARDAS_DE_EDICAO
from guardiao.guarda_caderno import verificar_caderno
from testes.apoio import TesteComProjeto

ARQUIVO_DE_CONHECIMENTO = "motor/src/conhecimento/material.rs"
CADERNO = "docs/ENSINAMENTOS.md"

FICHA_COMPLETA = """# Caderno

### v1 · Valor das peças

- **Fonte:** Estratégias, cap. 2, p. 15
- **Citação:** "peão – 1 ponto"
- **Ensinamento:** cada peça vale pontos
- **Por quê:** para não entregar peças de graça
- **Requisitos:**
  - R1: o peão vale 1 ponto
    - Como verificar: teste `valor_do_peao`
- **Limites:** não olha a resposta do adversário
- **Hipótese:** ganha mais partidas que a v0
- **Medição:** pendente
- **Situação:** proposta

### v2 · Outra
"""


class TestGuardaCaderno(TesteComProjeto):
    def setUp(self) -> None:
        super().setUp()
        self.iniciar_git()
        self.criar("versoes/v1/manifesto.json", "{}")

    def test_bloqueia_o_conhecimento_quando_a_versao_nova_nao_esta_no_caderno(self):
        self.criar(CADERNO, "# Caderno\nnada ainda")

        achados = verificar_caderno(self.edicao(ARQUIVO_DE_CONHECIMENTO))

        self.assertEqual(achados[0].nivel, Nivel.NEGAR)
        self.assertIn(CADERNO, achados[0].motivo)

    def test_bloqueia_quando_o_caderno_nem_existe(self):
        self.assertNotEqual(verificar_caderno(self.edicao(ARQUIVO_DE_CONHECIMENTO)), [])

    def test_libera_quando_a_ficha_da_versao_tem_requisitos(self):
        self.criar(CADERNO, FICHA_COMPLETA)

        self.assertEqual(verificar_caderno(self.edicao(ARQUIVO_DE_CONHECIMENTO)), [])

    def test_so_mencionar_a_versao_nao_basta(self):
        self.criar(CADERNO, "| v1 | Valor das peças | Estratégias, cap. 2, p. 15 |")

        self.assertNotEqual(verificar_caderno(self.edicao(ARQUIVO_DE_CONHECIMENTO)), [])

    def test_a_ficha_sem_requisitos_nao_libera(self):
        self.criar(CADERNO, "### v1 · Valor das peças\n\n- **Fonte:** Estratégias\n\n### v2\n- **Requisitos:** de outra")

        achados = verificar_caderno(self.edicao(ARQUIVO_DE_CONHECIMENTO))

        self.assertIn("Requisitos", achados[0].motivo)

    def test_a_ficha_incompleta_diz_que_campos_faltam(self):
        sem_limites = FICHA_COMPLETA.replace("- **Limites:** não olha a resposta do adversário\n", "")
        self.criar(CADERNO, sem_limites.replace("- **Hipótese:** ganha mais partidas que a v0\n", ""))

        achados = verificar_caderno(self.edicao(ARQUIVO_DE_CONHECIMENTO))

        self.assertIn("Limites", achados[0].motivo)
        self.assertIn("Hipótese", achados[0].motivo)
        self.assertNotIn("Citação", achados[0].motivo)

    def test_requisito_sem_como_verificar_nao_libera(self):
        self.criar(CADERNO, FICHA_COMPLETA.replace("    - Como verificar: teste `valor_do_peao`\n", ""))

        self.assertNotEqual(verificar_caderno(self.edicao(ARQUIVO_DE_CONHECIMENTO)), [])

    def test_a_ficha_de_outra_versao_parecida_nao_conta(self):
        self.criar(CADERNO, FICHA_COMPLETA.replace("### v1 ", "### v10 "))

        self.assertNotEqual(verificar_caderno(self.edicao(ARQUIVO_DE_CONHECIMENTO)), [])

    def test_codigo_fora_do_conhecimento_nao_exige_caderno(self):
        self.assertEqual(verificar_caderno(self.edicao("motor/src/busca.rs")), [])


class TestCadernoNosGanchos(TesteComProjeto):
    def test_a_guarda_do_caderno_roda_em_toda_edicao(self):
        self.assertIn(verificar_caderno, GUARDAS_DE_EDICAO)
