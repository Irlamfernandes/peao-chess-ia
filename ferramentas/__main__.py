"""`python3 -m ferramentas`: gera o relatório; `python3 -m ferramentas testes`: roda os testes
das ferramentas medindo a cobertura (precisa ser 100%); `python3 -m ferramentas somar
arquivos...`: soma os duelos de uma rodada da nuvem (decisão 0026); `python3 -m ferramentas lichess
[versão]`: põe o Peão para jogar no Lichess (decisão 0028)."""

from __future__ import annotations

import sys
import unittest
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(RAIZ / ".claude/harness"))

from guardiao.cobertura import linhas_faltando, monitorar  # noqa: E402

from ferramentas import duelos, lichess, ponte_lichess, relatorio, somar_duelos  # noqa: E402


def testar() -> int:
    """Roda os testes e confere que toda linha do código das ferramentas rodou."""
    arquivos = sorted((RAIZ / "ferramentas").glob("[!_]*.py"))
    with monitorar(sys.monitoring.COVERAGE_ID) as executadas:
        __import__("importlib").reload(duelos)
        __import__("importlib").reload(somar_duelos)
        __import__("importlib").reload(lichess)
        __import__("importlib").reload(ponte_lichess)
        relatorio_recarregado = __import__("importlib").reload(relatorio)
        suite = unittest.TestLoader().discover(str(RAIZ / "ferramentas/testes"), top_level_dir=str(RAIZ))
        verdes = unittest.TextTestRunner(verbosity=1).run(suite).wasSuccessful()
    faltando = linhas_faltando(arquivos, executadas)
    print(relatorio_recarregado.__name__, "· linhas sem teste:", faltando or "nenhuma")
    return [1, 0][verdes and not faltando]


def gerar() -> int:
    """Grava `relatorios/relatorio.html` a partir do histórico."""
    print("Relatório em", relatorio.gerar(RAIZ))
    return 0


COMANDOS = {
    "testes": testar,
    "somar": lambda: somar_duelos.principal(sys.argv[2:]),
    "lichess": lambda: ponte_lichess.principal(sys.argv[2:]),
}

sys.exit(COMANDOS.get(sys.argv[1] if len(sys.argv) > 1 else "", gerar)())
