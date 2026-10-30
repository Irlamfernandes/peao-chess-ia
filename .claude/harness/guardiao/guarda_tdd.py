"""Guarda do TDD: sem teste, não tem código.

Antes de qualquer edição de código de produção, confere se o teste já existe.
Cada linguagem tem sua convenção (padrão Strategy), escolhida pela extensão do
arquivo; arquivos que não são código usam um Null Object que libera tudo.

Convenções:
  Python  →  para `x.py` precisa existir `test_x.py` em algum lugar do projeto.
  Rust    →  o arquivo final precisa ter um módulo `#[cfg(test)]` (ou existir `tests/x.rs`).
Tudo que está dentro de uma pasta `testes/` ou `tests/` já é código de teste.
"""

from __future__ import annotations

from pathlib import PurePath
from typing import Protocol

from guardiao.achado import Achado, negar_se
from guardiao.arquivos import casa_algum, existe_no_projeto
from guardiao.evento import Evento

MARCADOR_DE_TESTE_RUST = "#[cfg(test)]"
PASTAS_DE_TESTE = frozenset({"testes", "tests"})


class Convencao(Protocol):
    """Como uma linguagem organiza seus testes."""

    def dispensa_teste(self, evento: Evento) -> bool: ...
    def tem_teste(self, evento: Evento) -> bool: ...
    def orientacao(self, evento: Evento) -> str: ...


class ConvencaoPython:
    """Testes em arquivos `test_<nome>.py`."""

    # Arquivos de pacote e de entrada só ligam as peças; a lógica fica em módulos testados.
    ISENTOS = ("test_*.py", "__init__.py", "__main__.py", "conftest.py")

    def dispensa_teste(self, evento: Evento) -> bool:
        return casa_algum(evento.arquivo.name, self.ISENTOS) or _em_pasta_de_teste(evento)

    def tem_teste(self, evento: Evento) -> bool:
        return existe_no_projeto(evento.raiz, f"test_{evento.arquivo.stem}.py")

    def orientacao(self, evento: Evento) -> str:
        return f"escreva primeiro o teste em test_{evento.arquivo.stem}.py"


class ConvencaoRust:
    """Testes de unidade no próprio arquivo ou de integração em `tests/`."""

    ISENTOS = ("main.rs", "lib.rs", "mod.rs")

    def dispensa_teste(self, evento: Evento) -> bool:
        return casa_algum(evento.arquivo.name, self.ISENTOS) or _em_pasta_de_teste(evento)

    def tem_teste(self, evento: Evento) -> bool:
        integracao = f"tests/{evento.arquivo.stem}.rs"
        no_arquivo = MARCADOR_DE_TESTE_RUST in evento.conteudo_final()
        return no_arquivo or existe_no_projeto(evento.raiz, integracao)

    def orientacao(self, evento: Evento) -> str:
        return (
            f"escreva primeiro os testes num módulo {MARCADOR_DE_TESTE_RUST} "
            f"em {evento.arquivo.name} (ou em tests/{evento.arquivo.stem}.rs)"
        )


class SemExigencia:
    """Null Object: documentação, configuração e dados não exigem teste."""

    def dispensa_teste(self, evento: Evento) -> bool:
        return True

    def tem_teste(self, evento: Evento) -> bool:
        return True

    def orientacao(self, evento: Evento) -> str:
        return ""


CONVENCOES: dict[str, Convencao] = {".py": ConvencaoPython(), ".rs": ConvencaoRust()}


def verificar_tdd(evento: Evento) -> list[Achado]:
    """Bloqueia a edição de código de produção que ainda não tem teste."""
    convencao = CONVENCOES.get(evento.arquivo.suffix, SemExigencia())
    liberado = convencao.dispensa_teste(evento) or convencao.tem_teste(evento)
    motivo = f"TDD: sem teste, não tem código. {evento.caminho_relativo}: {convencao.orientacao(evento)}."
    return negar_se(not liberado, motivo)


def _em_pasta_de_teste(evento: Evento) -> bool:
    return not PASTAS_DE_TESTE.isdisjoint(PurePath(evento.caminho_relativo).parts)

