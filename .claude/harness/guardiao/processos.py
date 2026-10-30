"""Execução de comandos externos (git, suítes de teste) sem nunca quebrar o hook."""

from __future__ import annotations

import subprocess
from pathlib import Path

# Mesmo código que o shell usa para "comando não encontrado".
CODIGO_COMANDO_NAO_ENCONTRADO = 127


def rodar(comando: tuple[str, ...], raiz: Path) -> subprocess.CompletedProcess:
    """Roda o comando na raiz do projeto; programa ausente vira falha em vez de exceção."""
    try:
        return subprocess.run(comando, cwd=raiz, capture_output=True, text=True)
    except FileNotFoundError:
        erro = f"comando não encontrado: {comando[0]}"
        return subprocess.CompletedProcess(comando, CODIGO_COMANDO_NAO_ENCONTRADO, "", erro)
