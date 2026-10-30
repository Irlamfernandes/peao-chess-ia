"""Respostas JSON que os hooks devolvem ao Claude Code.

Um dicionário vazio significa "nada a dizer": a ação segue normalmente.
Concentrar aqui a decisão "tem algo a dizer?" evita repetir o mesmo `if`
em cada hook.
"""

from __future__ import annotations

from operator import attrgetter

from guardiao.achado import Achado, Nivel

# Tabela de despacho: gravidade do achado → decisão de permissão do Claude Code.
DECISOES = {Nivel.NEGAR: "deny", Nivel.PERGUNTAR: "ask"}


def decidir(achados: list[Achado]) -> dict:
    """Resposta de um PreToolUse: o achado mais grave decide, e todos os motivos aparecem."""
    return _decisao(achados) if achados else {}


def _decisao(achados: list[Achado]) -> dict:
    nivel = max(map(attrgetter("nivel"), achados))
    saida = {
        "hookEventName": "PreToolUse",
        "permissionDecision": DECISOES[nivel],
        "permissionDecisionReason": "\n\n".join(map(attrgetter("motivo"), achados)),
    }
    return {"hookSpecificOutput": saida}


def contexto(nome_do_evento: str, linhas: list[str]) -> dict:
    """Acrescenta texto ao contexto do Claude sem bloquear nada."""
    saida = {"hookEventName": nome_do_evento, "additionalContext": "\n".join(linhas)}
    return {"hookSpecificOutput": saida} if linhas else {}


def bloquear_parada(motivo: str) -> dict:
    """Impede o Claude de encerrar a tarefa até resolver o motivo."""
    return {"decision": "block", "reason": motivo}


def avisar(texto: str) -> dict:
    """Mostra uma mensagem para o usuário na interface."""
    return {"systemMessage": texto}
