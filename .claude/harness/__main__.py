"""`python3 .claude/harness`: roda os testes do harness medindo a cobertura (precisa ser 100%)."""

import sys
from pathlib import Path

from guardiao.cobertura import principal

sys.exit(principal(Path(__file__).resolve().parent, sys.stdout))
