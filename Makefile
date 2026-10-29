# Atalhos do dia a dia. Use `make ajuda` para ver os comandos.
PY := .venv/bin

.PHONY: ajuda instalar testar verificar formatar relatorio

ajuda:
	@echo "instalar   cria o ambiente e instala o harness"
	@echo "testar     roda todos os testes"
	@echo "verificar  testes + lint + complexidade ciclomática"
	@echo "formatar   formata o código Python"
	@echo "relatorio  gera relatorios/relatorio.html"

instalar:
	python3 -m venv .venv
	$(PY)/pip install -q -e ".[dev]"

testar:
	$(PY)/pytest -q

verificar: testar
	$(PY)/ruff check .
	$(PY)/ruff format --check .

formatar:
	$(PY)/ruff format .
	$(PY)/ruff check --fix .

relatorio:
	$(PY)/peao relatorio
