"""Gera a página HTML do relatório de evolução (tabela + gráfico de Elo).

A página é um arquivo único: abre direto no navegador, sem servidor. O gráfico
usa Chart.js (versão fixada) e mostra a faixa de erro em volta de cada medição.
"""

from __future__ import annotations

import json
from html import escape

from peao.relatorio.linha_do_tempo import LinhaDaEvolucao

CHART_JS = "https://cdnjs.cloudflare.com/ajax/libs/Chart.js/4.4.1/chart.umd.min.js"
SEM_VALOR = "—"

ESTILO = """
:root { --fundo:#f7f6f2; --cartao:#ffffff; --texto:#1d1d1b; --suave:#6b6a64;
        --linha:#e4e2db; --destaque:#2f6f4f; --alerta:#a3542a; }
@media (prefers-color-scheme: dark) {
  :root { --fundo:#161614; --cartao:#201f1c; --texto:#ecebe6; --suave:#9c9a92;
          --linha:#34322d; --destaque:#6cc095; --alerta:#e0915f; } }
body { margin:0; background:var(--fundo); color:var(--texto);
       font:15px/1.5 system-ui, sans-serif; }
main { max-width:960px; margin:0 auto; padding:32px 16px; }
h1 { font-size:26px; margin:0 0 4px; } p.sub { color:var(--suave); margin:0 0 24px; }
section { background:var(--cartao); border:1px solid var(--linha); border-radius:10px;
          padding:20px; margin-bottom:20px; overflow-x:auto; }
table { width:100%; border-collapse:collapse; }
th, td { text-align:left; padding:8px 10px; border-bottom:1px solid var(--linha); }
th { color:var(--suave); font-weight:600; font-size:13px; }
td.num { font-variant-numeric:tabular-nums; white-space:nowrap; }
.confirmado { color:var(--destaque); font-weight:600; } .incerto { color:var(--alerta); }
"""


def gerar_html(linhas: list[LinhaDaEvolucao]) -> str:
    """Página completa do relatório para a linha do tempo informada."""
    conteudo = _conteudo(linhas) if linhas else _orientacao_inicial()
    return f"""<!doctype html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Evolução do Peão</title><style>{ESTILO}</style></head>
<body><main>
<h1>Evolução do Peão</h1>
<p class="sub">O que a IA aprendeu em cada versão e quanto isso rendeu em força de jogo.</p>
{conteudo}
</main></body></html>
"""


def _orientacao_inicial() -> str:
    return (
        "<section><p>Nenhuma versão registrada ainda. Crie a primeira com "
        '<code>peao versao nova --descricao "Só as regras"</code>.</p></section>'
    )


def _conteudo(linhas: list[LinhaDaEvolucao]) -> str:
    return f"""<section><canvas id="grafico" height="110"></canvas></section>
<section><table>
<thead><tr><th>Versão</th><th>O que foi adicionado</th><th>Fontes</th>
<th>Elo (95%)</th><th>Ganho</th></tr></thead>
<tbody>{"".join(_linha_da_tabela(linha) for linha in linhas)}</tbody>
</table></section>
<script src="{CHART_JS}"></script>
<script>{_script_do_grafico(linhas)}</script>"""


def _linha_da_tabela(linha: LinhaDaEvolucao) -> str:
    return (
        f"<tr><td>{escape(linha.versao)}</td><td>{escape(linha.descricao)}</td>"
        f'<td class="num">{linha.quantidade_de_fontes}</td>'
        f'<td class="num">{_formatar_elo(linha)}</td>'
        f'<td class="num">{_formatar_ganho(linha)}</td></tr>'
    )


def _formatar_elo(linha: LinhaDaEvolucao) -> str:
    if linha.elo is None or linha.margem is None:
        return SEM_VALOR
    return f"{linha.elo:.0f} ± {linha.margem:.0f}"


def _formatar_ganho(linha: LinhaDaEvolucao) -> str:
    if linha.ganho is None:
        return SEM_VALOR
    classe = "confirmado" if linha.ganho_confirmado else "incerto"
    dica = "acima da margem de erro" if linha.ganho_confirmado else "pode ser sorte"
    return f'<span class="{classe}" title="{dica}">{linha.ganho:+.0f}</span>'


def _script_do_grafico(linhas: list[LinhaDaEvolucao]) -> str:
    """Gráfico de Elo por versão com faixa de erro (mínimo e máximo preenchidos)."""
    avaliadas = [linha for linha in linhas if linha.elo is not None and linha.margem is not None]
    dados = {
        "versoes": [linha.versao for linha in avaliadas],
        "elo": [round(linha.elo) for linha in avaliadas],
        "minimo": [round(linha.elo - linha.margem) for linha in avaliadas],
        "maximo": [round(linha.elo + linha.margem) for linha in avaliadas],
    }
    # Evita que um "</script>" dentro dos dados feche a tag antes da hora.
    json_seguro = json.dumps(dados, ensure_ascii=False).replace("</", "<\\/")
    return f"""
const d = {json_seguro};
const cor = getComputedStyle(document.documentElement).getPropertyValue('--destaque').trim();
const suave = getComputedStyle(document.documentElement).getPropertyValue('--suave').trim();
if (window.Chart && d.versoes.length) new Chart(document.getElementById('grafico'), {{
  type: 'line',
  data: {{ labels: d.versoes, datasets: [
    {{ label: 'mínimo', data: d.minimo, borderWidth: 0, pointRadius: 0 }},
    {{ label: 'faixa de erro', data: d.maximo, borderWidth: 0, pointRadius: 0,
       fill: '-1', backgroundColor: cor + '22' }},
    {{ label: 'Elo', data: d.elo, borderColor: cor, backgroundColor: cor, tension: 0.2 }} ] }},
  options: {{ plugins: {{ legend: {{ display: false }} }},
    scales: {{ x: {{ ticks: {{ color: suave }} }}, y: {{ ticks: {{ color: suave }} }} }} }}
}});"""
