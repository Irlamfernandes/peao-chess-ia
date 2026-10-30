"""Evento recebido de um hook do Claude Code, já convertido em objeto imutável.

O Claude Code envia um JSON pela entrada padrão. Cada tipo de hook usa campos
diferentes (arquivo editado, comando do Bash, se a parada já foi bloqueada);
aqui todos viram um único objeto com valores neutros para o que faltar.
"""

from __future__ import annotations

import os
from dataclasses import dataclass
from functools import reduce
from pathlib import Path, PurePath

from guardiao.arquivos import ler

# Uma troca de trecho: (texto antigo, texto novo, substituir todas as ocorrências?).
Troca = tuple[str, str, bool]

# str.replace usa -1 para "todas as ocorrências".
OCORRENCIAS = {True: -1, False: 1}


@dataclass(frozen=True)
class Evento:
    """O que aconteceu, do ponto de vista das guardas."""

    raiz: Path
    ferramenta: str = ""
    caminho: str = ""
    conteudo_novo: str = ""
    edicoes: tuple[Troca, ...] = ()
    comando: str = ""
    parada_ja_bloqueada: bool = False

    @classmethod
    def de_json(cls, dados: dict, raiz: Path) -> Evento:
        """Lê o JSON do hook: Write traz `content`, Edit traz um trecho e MultiEdit vários."""
        entrada = dados.get("tool_input", {})
        return cls(
            raiz=raiz,
            ferramenta=dados.get("tool_name", ""),
            caminho=entrada.get("file_path", ""),
            conteudo_novo=entrada.get("content", entrada.get("new_string", "")),
            edicoes=_ler_trocas(entrada),
            comando=entrada.get("command", ""),
            parada_ja_bloqueada=dados.get("stop_hook_active", False),
        )

    @property
    def arquivo(self) -> Path:
        """Caminho absoluto do arquivo sendo editado."""
        return Path(self.caminho)

    @property
    def caminho_relativo(self) -> str:
        """Caminho a partir da raiz do projeto, sempre com barras normais."""
        return PurePath(os.path.relpath(self.caminho, self.raiz)).as_posix()

    def conteudo_final(self) -> str:
        """Como o arquivo ficará depois da edição (calculado antes de ela acontecer)."""
        return CONTEUDO_FINAL.get(self.ferramenta, _aplicar_trocas)(self)


def _ler_trocas(entrada: dict) -> tuple[Troca, ...]:
    """Edit traz uma troca solta; MultiEdit traz a lista `edits`; Write não traz nenhuma."""
    trocas = filter(lambda troca: "old_string" in troca, entrada.get("edits", [entrada]))
    return tuple(map(_ler_troca, trocas))


def _ler_troca(troca: dict) -> Troca:
    return (troca["old_string"], troca.get("new_string", ""), troca.get("replace_all", False))


def _aplicar_trocas(evento: Evento) -> str:
    return reduce(_aplicar_troca, evento.edicoes, ler(evento.arquivo))


def _aplicar_troca(texto: str, troca: Troca) -> str:
    antigo, novo, todas = troca
    return texto.replace(antigo, novo, OCORRENCIAS[todas])


# Tabela de despacho: ferramenta → como calcular o conteúdo final.
CONTEUDO_FINAL = {"Write": lambda evento: evento.conteudo_novo}
