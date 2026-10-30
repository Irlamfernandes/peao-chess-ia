"""Guarda contra enfraquecer testes: apagar ou pular um teste exige a palavra do usuário.

Às vezes apagar um teste é correto (comportamento removido, teste duplicado).
Por isso esta guarda não bloqueia: ela **pergunta ao usuário**, que decide.
"""

from __future__ import annotations

from collections.abc import Callable

from guardiao.achado import Achado, perguntar_se
from guardiao.arquivos import ler
from guardiao.evento import Evento

# Tabela de despacho: extensão → como contar os testes de um arquivo.
CONTADORES: dict[str, Callable[[str], int]] = {
    ".py": lambda texto: texto.count("def test_"),
    ".rs": lambda texto: texto.count("#[test]"),
}

# Formas de pular um teste sem apagá-lo.
MARCAS_DE_PULO: dict[str, tuple[str, ...]] = {
    ".py": ("@unittest.skip", "@skip", ".skipTest(", "@unittest.expectedFailure"),
    ".rs": ("#[ignore",),
}


def verificar_testes(evento: Evento) -> list[Achado]:
    """Pergunta ao usuário antes de diminuir ou pular testes."""
    extensao = evento.arquivo.suffix
    antes, depois = ler(evento.arquivo), evento.conteudo_final()
    contar = CONTADORES.get(extensao, lambda _: 0)
    pulos_antes, pulos_depois = _pulos(extensao, antes), _pulos(extensao, depois)
    return perguntar_se(
        contar(depois) < contar(antes),
        f"{evento.caminho_relativo}: a quantidade de testes cai ({contar(antes)} → {contar(depois)}). "
        "Apagar teste só com a confirmação do usuário.",
    ) + perguntar_se(
        pulos_depois > pulos_antes,
        f"{evento.caminho_relativo}: um teste está sendo pulado ou ignorado. "
        "Pular teste só com a confirmação do usuário.",
    )


def _pulos(extensao: str, texto: str) -> int:
    return sum(map(texto.count, MARCAS_DE_PULO.get(extensao, ())))
