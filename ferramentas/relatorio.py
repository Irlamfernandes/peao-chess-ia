"""O relatório da régua, que também é o site do projeto (decisão 0025): o nível vencido de cada versão e quanto duram as partidas (REGUA R11),
e os duelos de cada versão contra a anterior.

Lê `relatorios/historico.jsonl` (e `relatorios/duelos.jsonl`, se existir) e grava `relatorios/relatorio.html`, uma página sem nada de fora,
com os gráficos em SVG, a tabela com os números e o modo escuro.
"""

from __future__ import annotations

import json
import math
from itertools import takewhile
from pathlib import Path

from ferramentas.duelos import ARQUIVO_DOS_DUELOS, ESTILO_DOS_DUELOS, LEGENDA, fase, ler_duelos, secao

ARQUIVO_DO_HISTORICO = "relatorios/historico.jsonl"
ARQUIVO_DO_RELATORIO = "relatorios/relatorio.html"

# Geometria dos gráficos de colunas, em pixels.
ALTURA_DO_GRAFICO = 180
TOPO = 24
BASE = TOPO + ALTURA_DO_GRAFICO
LARGURA_DA_COLUNA = 24
PASSO_ENTRE_COLUNAS = 64
MARGEM = 32
RAIO_DA_PONTA = 4


def ler_historico(texto: str) -> list[dict]:
    """Uma medição por linha; as linhas vazias não contam."""
    return list(map(json.loads, filter(str.strip, texto.splitlines())))


def nivel_pela_regra_antiga(niveis: list[dict]) -> int:
    """O maior nível com pelo menos uma vitória (até a v7, decisão 0014)."""
    com_vitoria = filter(lambda nivel: nivel["vitorias"] > 0, niveis)
    return max(map(lambda nivel: nivel["nivel"], com_vitoria), default=0)


def nivel_pela_regra_nova(niveis: list[dict]) -> int:
    """Quantos níveis seguidos, a partir do 1, com todas as partidas vencidas (decisão 0017)."""
    perfeitos = takewhile(lambda nivel: nivel["empates"] + nivel["derrotas"] == 0 < nivel["vitorias"], niveis)
    return len(list(perfeitos))


def duracao_media(niveis: list[dict]) -> float:
    """A média de lances por partida, somando todos os níveis da medição."""
    partidas = list(map(lambda nivel: nivel["vitorias"] + nivel["empates"] + nivel["derrotas"], niveis))
    lances = sum(map(lambda nivel, quantas: nivel["media_de_lances"] * quantas, niveis, partidas))
    return lances / max(sum(partidas), 1)


def com_virgula(numero: float) -> str:
    """`28,9`: uma casa depois da vírgula, como no caderno."""
    return f"{numero:.1f}".replace(".", ",")


def ultima_de_cada_versao(medicoes: list[dict]) -> list[dict]:
    """Se uma versão foi medida mais de uma vez, vale a última, em ordem de versão."""
    ultimas = dict(map(lambda medicao: (medicao["versao"], medicao), medicoes))
    return sorted(ultimas.values(), key=lambda medicao: int(medicao["versao"][1:]))


def coluna(indice: int, valor: float, maximo: float, rotulo: str, dica: str, versao: str) -> str:
    """Uma coluna com a ponta arredondada, o valor em cima, a versão embaixo e a dica do mouse."""
    x = MARGEM + indice * PASSO_ENTRE_COLUNAS
    altura = ALTURA_DO_GRAFICO * valor / max(maximo, 1)
    raio = min(RAIO_DA_PONTA, altura)
    topo = BASE - altura
    direita = x + LARGURA_DA_COLUNA
    ponta = (
        f"M{x},{BASE} V{topo + raio} Q{x},{topo} {x + raio},{topo} H{direita - raio} "
        f"Q{direita},{topo} {direita},{topo + raio} V{BASE} Z"
    )
    meio = x + LARGURA_DA_COLUNA / 2
    return (
        f'<g class="marca {fase(versao)}"><title>{dica}</title><path d="{ponta}"/>'
        f'<text class="valor" x="{meio}" y="{topo - 6}">{rotulo}</text></g>'
    )


def grafico(titulo: str, pontos: list[tuple[str, float, str, str]]) -> str:
    """Um gráfico de colunas, uma por versão: (versão, valor, rótulo, dica)."""
    maximo = max(map(lambda ponto: ponto[1], pontos), default=1)
    largura = 2 * MARGEM + PASSO_ENTRE_COLUNAS * max(len(pontos), 1)
    colunas = "".join(
        map(lambda indice, ponto: coluna(indice, ponto[1], maximo, ponto[2], ponto[3], ponto[0]), range(len(pontos)), pontos)
    )
    versoes = "".join(
        map(
            lambda indice, ponto: (
                f'<text class="eixo" x="{MARGEM + indice * PASSO_ENTRE_COLUNAS + LARGURA_DA_COLUNA / 2}" '
                f'y="{BASE + 18}">{ponto[0]}</text>'
            ),
            range(len(pontos)),
            pontos,
        )
    )
    return (
        f"<figure><figcaption>{titulo}</figcaption>{LEGENDA}"
        f'<svg viewBox="0 0 {largura} {BASE + 28}" role="img" aria-label="{titulo}">'
        f'<line class="base" x1="{MARGEM / 2}" y1="{BASE}" x2="{largura - MARGEM / 2}" y2="{BASE}"/>'
        f"{colunas}{versoes}</svg></figure>"
    )


def linha_da_tabela(medicao: dict) -> str:
    """Uma linha da tabela com os números de uma medição."""
    niveis = medicao["niveis"]
    return (
        f"<tr><td>{medicao['versao']}</td><td>{medicao['data']}</td>"
        f"<td>{nivel_pela_regra_nova(niveis)}</td><td>{nivel_pela_regra_antiga(niveis)}</td>"
        f"<td>{com_virgula(duracao_media(niveis))}</td><td>{len(niveis)}</td></tr>"
    )


ESTILO = """
:root { --fundo: #fcfcfb; --texto: #0b0b0b; --texto-2: #52514e; --serie: #2a78d6; --linha: #d9d8d3; }
@media (prefers-color-scheme: dark) {
  :root { --fundo: #1a1a19; --texto: #f0efec; --texto-2: #c3c2b7; --serie: #3987e5; --linha: #3a3a37; }
}
body { background: var(--fundo); color: var(--texto); font-family: system-ui, sans-serif;
       max-width: 960px; margin: 0 auto; padding: 16px; }
figure { margin: 24px 0; } figcaption { font-weight: 600; margin-bottom: 8px; }
svg { width: 100%; height: auto; max-width: 100%; }
.marca path { fill: var(--serie); } .marca:hover path { opacity: .8; }
.valor, .eixo { fill: var(--texto-2); font-size: 12px; text-anchor: middle; }
.base { stroke: var(--linha); }
table { border-collapse: collapse; width: 100%; } td, th { padding: 4px 8px; text-align: left;
       border-bottom: 1px solid var(--linha); } p { color: var(--texto-2); }
"""


# Sem duelos, a página não tem a parte deles.
PARTE_DOS_DUELOS = {True: secao, False: lambda _: ""}

# Sem o arquivo dos duelos, não há duelos.
LER_SE_EXISTIR = {True: lambda caminho: caminho.read_text(encoding="utf-8"), False: lambda _: ""}


def numero_da_versao(versao: str) -> int:
    """`v25` → 25."""
    return int(versao[1:])


def versoes_criadas(raiz: Path) -> list[int]:
    """Os números das versões com pasta em `versoes/`."""
    return list(map(lambda pasta: numero_da_versao(pasta.name), (raiz / "versoes").glob("v*")))


def versao_em_ajuste(raiz: Path) -> float:
    """A versão mais nova em `versoes/`, que ainda está sendo ajustada; sem versões, nenhuma
    está em ajuste (infinito) e tudo aparece."""
    return max(versoes_criadas(raiz), default=math.inf)


def ultima_fechada(raiz: Path) -> int:
    """A versão criada mais nova antes da que está em ajuste."""
    em_ajuste = versao_em_ajuste(raiz)
    return max(filter(lambda numero: numero < em_ajuste, versoes_criadas(raiz)), default=0)


def so_as_fechadas(itens: list[dict], em_ajuste: float) -> list[dict]:
    """As medições ou duelos das versões anteriores à que está em ajuste."""
    return list(filter(lambda item: numero_da_versao(item["versao"]) < em_ajuste, itens))


# A linha que diz até onde o site vai; sem versões em ajuste, não há o que dizer.
AVISO_DAS_FECHADAS = {
    True: lambda fechada, em_ajuste: (
        f"<p class=\"aviso\">Até a v{fechada}, a última versão fechada. Em ajuste: v{em_ajuste}. "
        "Os números de uma versão só aparecem aqui quando a seguinte é criada.</p>"
    ),
    False: lambda _fechada, _em_ajuste: "",
}


def pagina(medicoes: list[dict], duelos: list[dict] | None = None, aviso: str = "") -> str:
    """A página inteira: os destaques e os duelos, depois os níveis contra o Stockfish."""
    duelos = duelos or []
    ultimas = ultima_de_cada_versao(medicoes)
    nova = list(map(lambda m: (m["versao"], nivel_pela_regra_nova(m["niveis"])), ultimas))
    antiga = list(map(lambda m: (m["versao"], nivel_pela_regra_antiga(m["niveis"])), ultimas))
    duracao = list(map(lambda m: (m["versao"], duracao_media(m["niveis"])), ultimas))
    pontos_de_nivel = lambda pares: list(  # noqa: E731
        map(lambda par: (par[0], par[1], str(par[1]), f"{par[0]}: nível {par[1]}"), pares)
    )
    pontos_de_duracao = list(
        map(lambda par: (par[0], par[1], com_virgula(par[1]), f"{par[0]}: {com_virgula(par[1])} lances"), duracao)
    )
    return f"""<!doctype html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Peão: a evolução de cada versão</title><style>{ESTILO}{ESTILO_DOS_DUELOS}</style></head><body>
<h1>Peão: a evolução de cada versão</h1>
<p>Uma IA de xadrez feita do zero, que aprende aos poucos. Cada versão é medida antes da próxima.</p>
{aviso}
{PARTE_DOS_DUELOS[bool(duelos)](duelos)}
<h2>Níveis contra o Stockfish</h2>
<p>Cada versão contra o Stockfish 16, 10 partidas por nível. Desde a decisão 0017, só sobe de nível
quem vence todas as partidas; as versões até a v7 foram medidas pela regra antiga (pelo menos uma
vitória), e o nível pela regra nova foi recalculado dos placares.</p>
{grafico("Nível vencido pela regra nova (10 vitórias em 10)", pontos_de_nivel(nova))}
{grafico("Nível vencido pela regra antiga (pelo menos uma vitória)", pontos_de_nivel(antiga))}
{grafico("Duração média das partidas, em lances", pontos_de_duracao)}
<table><thead><tr><th>Versão</th><th>Data</th><th>Nível (regra nova)</th><th>Nível (regra antiga)</th>
<th>Lances por partida</th><th>Níveis jogados</th></tr></thead>
<tbody>{"".join(map(linha_da_tabela, medicoes))}</tbody></table>
</body></html>
"""


def gerar(raiz: Path) -> Path:
    """Lê o histórico e os duelos da raiz do projeto e grava o relatório ao lado deles."""
    medicoes = ler_historico((raiz / ARQUIVO_DO_HISTORICO).read_text(encoding="utf-8"))
    caminho_dos_duelos = raiz / ARQUIVO_DOS_DUELOS
    duelos = ler_duelos(LER_SE_EXISTIR[caminho_dos_duelos.exists()](caminho_dos_duelos))
    em_ajuste = versao_em_ajuste(raiz)
    aviso = AVISO_DAS_FECHADAS[em_ajuste < math.inf](ultima_fechada(raiz), em_ajuste)
    destino = raiz / ARQUIVO_DO_RELATORIO
    destino.write_text(
        pagina(so_as_fechadas(medicoes, em_ajuste), so_as_fechadas(duelos, em_ajuste), aviso), encoding="utf-8"
    )
    return destino
