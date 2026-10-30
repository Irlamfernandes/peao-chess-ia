"""Testes da fronteira do conhecimento: a IA só aprende algo com uma versão nova registrada."""

from guardiao.achado import Nivel
from guardiao.guarda_conhecimento import verificar_conhecimento
from testes.apoio import TesteComProjeto

ARQUIVO_DE_CONHECIMENTO = "motor/src/conhecimento/material.rs"


class TestGuardaConhecimento(TesteComProjeto):
    def setUp(self) -> None:
        super().setUp()
        self.iniciar_git()

    def test_bloqueia_mudar_o_conhecimento_sem_versao_nova(self):
        achados = verificar_conhecimento(self.edicao(ARQUIVO_DE_CONHECIMENTO))

        self.assertEqual(achados[0].nivel, Nivel.NEGAR)
        self.assertIn("/nova-versao-conhecimento", achados[0].motivo)

    def test_libera_quando_ha_manifesto_novo_ainda_nao_commitado(self):
        self.criar("versoes/v1/manifesto.json", "{}")

        self.assertEqual(verificar_conhecimento(self.edicao(ARQUIVO_DE_CONHECIMENTO)), [])

    def test_versao_ja_commitada_nao_libera_mudanca_nova(self):
        self.criar("versoes/v1/manifesto.json", "{}")
        self.commitar()

        self.assertNotEqual(verificar_conhecimento(self.edicao(ARQUIVO_DE_CONHECIMENTO)), [])

    def test_codigo_fora_do_conhecimento_nao_exige_versao(self):
        self.assertEqual(verificar_conhecimento(self.edicao("motor/src/busca.rs")), [])
