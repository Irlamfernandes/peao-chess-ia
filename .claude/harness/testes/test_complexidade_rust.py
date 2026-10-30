"""Testes da medição de complexidade ciclomática de funções Rust (meta: 1 por função)."""

import textwrap
import unittest

from guardiao.complexidade_rust import medir_rust


def _medir(codigo: str) -> dict[str, int]:
    return {medida.nome: medida.valor for medida in medir_rust(textwrap.dedent(codigo))}


class TestComplexidadeRust(unittest.TestCase):
    def test_funcao_sem_decisoes_vale_um(self):
        self.assertEqual(_medir("fn f() -> u8 { 1 }"), {"f": 1})

    def test_if_e_else_if_somam_um_cada(self):
        codigo = """
        fn f(x: i32) -> i32 {
            if x > 0 { 1 } else if x < 0 { -1 } else { 0 }
        }
        """
        self.assertEqual(_medir(codigo)["f"], 3)

    def test_match_soma_um_por_braco_alem_do_primeiro(self):
        codigo = """
        fn f(x: u8) -> u8 {
            match x {
                0 => 1,
                1 => 2,
                _ => 3,
            }
        }
        """
        self.assertEqual(_medir(codigo)["f"], 3)

    def test_lacos_somam_um_cada(self):
        codigo = "fn f(v: &[u8]) { for x in v { while *x > 0 {} } }"

        self.assertEqual(_medir(codigo)["f"], 3)

    def test_operadores_logicos_somam_um_cada(self):
        self.assertEqual(_medir("fn f(a: bool, b: bool, c: bool) -> bool { a && b || c }")["f"], 3)

    def test_closure_sem_argumentos_nao_e_operador_logico(self):
        codigo = "fn f() { let g = || 1; let h = move || 2; executar(|| 3); }"

        self.assertEqual(_medir(codigo)["f"], 1)

    def test_propagacao_de_erro_nao_conta(self):
        self.assertEqual(_medir("fn f() -> Result<u8, E> { let x = g()?; Ok(x) }")["f"], 1)

    def test_comentarios_e_textos_sao_ignorados(self):
        codigo = """
        fn f() -> &'static str {
            // if && || match
            /* while for */
            "if x && y || z => w"
        }
        """
        self.assertEqual(_medir(codigo)["f"], 1)

    def test_caractere_de_chave_nao_confunde_os_blocos(self):
        codigo = "fn f() -> char { '{' }\nfn g(x: bool) -> u8 { if x { 1 } else { 2 } }"

        self.assertEqual(_medir(codigo), {"f": 1, "g": 2})

    def test_tempo_de_vida_nao_e_caractere(self):
        self.assertEqual(_medir("fn f<'a>(x: &'a str) -> &'a str { x }"), {"f": 1})

    def test_declaracao_sem_corpo_nao_e_medida(self):
        self.assertEqual(_medir("trait T { fn f(&self) -> u8; }\nfn g() {}"), {"g": 1})

    def test_informa_a_linha_de_cada_funcao(self):
        medidas = medir_rust("fn f() {}\n\nfn g() {}\n")

        self.assertEqual([(medida.nome, medida.linha) for medida in medidas], [("f", 1), ("g", 3)])
