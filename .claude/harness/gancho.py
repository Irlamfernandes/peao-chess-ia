"""Ponto de entrada de todos os hooks: `python3 gancho.py <nome-do-hook>`.

Lê o JSON que o Claude Code envia pela entrada padrão, chama o hook pedido e
escreve a resposta em JSON na saída padrão.
"""

from __future__ import annotations

import json
import os
import sys
from functools import partial
from pathlib import Path
from typing import TextIO

from guardiao.evento import Evento
from guardiao.ganchos import criar_ganchos
from guardiao.respostas import avisar

GANCHOS = criar_ganchos()


def principal(argv: list[str], entrada: TextIO, saida: TextIO, ambiente=os.environ) -> int:
    """Executa o hook nomeado em argv[1]."""
    dados = json.loads(entrada.read() or "{}")
    raiz = Path(ambiente.get("CLAUDE_PROJECT_DIR", dados.get("cwd", ".")))
    gancho = GANCHOS.get(argv[1], partial(_desconhecido, argv[1]))
    json.dump(gancho(Evento.de_json(dados, raiz)), saida, ensure_ascii=False)
    return 0


def _desconhecido(nome: str, _: Evento) -> dict:
    return avisar(f"Hook desconhecido: '{nome}'. Veja os nomes em guardiao/ganchos.py.")


if __name__ == "__main__":
    sys.exit(principal(sys.argv, sys.stdin, sys.stdout))
