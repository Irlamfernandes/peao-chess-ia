"""A parte dos duelos no relatório: cada versão contra a anterior, da v15 em diante.

Lê `relatorios/duelos.jsonl` (um duelo rápido por linha, com a conferência do Stockfish) e
desenha, em SVG sem nada de fora: a diferença em pontos Elo com a margem, a força acumulada, os
centipeões perdidos por lance e os erros graves por partida.
"""

from __future__ import annotations

import json
import math
from collections.abc import Callable
from functools import reduce

ARQUIVO_DOS_DUELOS = "relatorios/duelos.jsonl"

# Geometria dos gráficos, em pixels.
ALTURA = 220
TOPO = 28
BASE = TOPO + ALTURA
FOLGA_EMBAIXO = 40
MARGEM = 56
PASSO = 64
LARGURA_DA_BARRA = 24
RAIO_DA_PONTA = 4
RAIO_DO_PONTO = 4
TAMANHO_DO_BIGODE = 6

# A folga, em fração da altura, acima e abaixo das barras do gráfico de diferenças.
FOLGA_DOS_VALORES = 0.1

# Quantos intervalos de grade, mais ou menos, no gráfico de linha.
LINHAS_DE_GRADE = 4

# Os passos redondos da grade, antes de multiplicar por uma potência de dez.
PASSOS_REDONDOS = (1, 2, 5, 10)

# A folga, em fração da faixa, para os pontos não encostarem na borda da grade.
FOLGA_DA_LINHA = 0.05

VEREDITOS = {1: "mais forte", -1: "mais fraca", 0: "pode ser sorte"}

# A virada (pedido do usuário em 2026-12-02, "deixar esse bot uma IA de verdade"): até a v16, tudo
# o que o Peão sabe foi escrito à mão a partir dos livros (o bot); a v17 foi a primeira com números
# vindos da experiência dela mesma, nas partidas contra si (a IA).
VERSAO_DA_VIRADA = 17
FASES = {False: "bot", True: "ia"}
TEXTO_DA_VIRADA = "A virada: de bot para IA"

LEGENDA = (
    '<p class="legenda"><span class="amostra bot"></span>Bot: regras dos livros, escritas à mão (até a v16)'
    '<span class="amostra ia"></span>IA: aprende jogando contra si mesma (da v17 em diante)</p>'
)

ESTILO_DOS_DUELOS = """
:root { --bot: #f47230; --ia: #257de0; }
@media (prefers-color-scheme: dark) { :root { --bot: #e76624; --ia: #338ced; } }
.marca.bot path, .ponto.bot circle, .amostra.bot { fill: var(--bot); background: var(--bot); }
.marca.ia path, .ponto.ia circle, .amostra.ia { fill: var(--ia); background: var(--ia); }
.serie.bot { stroke: var(--bot); } .serie.ia { stroke: var(--ia); }
.sorte path.barra { opacity: .45; }
.marca path.bigode { stroke: var(--texto-2); stroke-width: 1.5; fill: none; }
.serie { stroke-width: 2; fill: none; }
.ponto circle { stroke: var(--fundo); stroke-width: 2; }
.virada { stroke: var(--texto-2); stroke-width: 1; stroke-dasharray: 4 4; }
.rotulo-da-virada { fill: var(--texto-2); font-size: 11px; }
.legenda { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 8px; font-size: 13px; }
.amostra { display: inline-block; width: 12px; height: 12px; border-radius: 3px; margin-left: 8px; }
.amostra:first-child { margin-left: 0; }
.ponto:hover circle { r: 6; }
.grade { stroke: var(--linha); stroke-width: 1; }
.destaques { display: grid; grid-template-columns: repeat(auto-fit, minmax(160px, 1fr)); gap: 12px;
              margin: 24px 0; }
.destaque { border: 1px solid var(--linha); border-radius: 8px; padding: 12px 16px; display: flex;
            flex-direction: column; gap: 2px; color: var(--texto-2); font-size: 14px; }
.destaque strong { color: var(--texto); font-size: 32px; font-weight: 600; }
.destaque .rotulo { font-weight: 600; }
.rotulo-y { fill: var(--texto-2); font-size: 11px; text-anchor: end; }
"""


def ler_duelos(texto: str) -> list[dict]:
    """Um duelo por linha; as linhas vazias não contam."""
    return list(map(json.loads, filter(str.strip, texto.splitlines())))


def veredito(duelo: dict) -> str:
    """Mais forte ou mais fraca só quando a diferença passa da margem; se não, pode ser sorte."""
    sinal = int(duelo["elo"] > duelo["margem"]) - int(duelo["elo"] < -duelo["margem"])
    return VEREDITOS[sinal]


def fase(versao: str) -> str:
    """`bot` até a v16, `ia` da v17 em diante."""
    return FASES[int(versao[1:]) >= VERSAO_DA_VIRADA]


def marca_da_virada(versoes: list[str]) -> str:
    """A linha tracejada antes da v17, se ela estiver no gráfico."""
    indices = list(map(lambda par: par[0], filter(lambda par: par[1] == f"v{VERSAO_DA_VIRADA}", enumerate(versoes))))
    return "".join(
        map(
            lambda indice: (
                f'<line class="virada" x1="{centro(indice) - PASSO / 2}" y1="{TOPO - 14}" '
                f'x2="{centro(indice) - PASSO / 2}" y2="{BASE}"/>'
                f'<text class="rotulo-da-virada" x="{centro(indice) - PASSO / 2 + 4}" y="{TOPO - 4}">'
                f"{TEXTO_DA_VIRADA}</text>"
            ),
            indices,
        )
    )


def com_sinal(numero: int) -> str:
    """`+50`, `−68`: o sinal sempre aparece, com o menos tipográfico."""
    return f"{numero:+d}".replace("-", "−")


def com_virgula(numero: float) -> str:
    """`34,2`: uma casa depois da vírgula."""
    return f"{numero:.1f}".replace(".", ",").replace("-", "−")


def forca_acumulada(duelos: list[dict]) -> list[tuple[str, int]]:
    """A força de cada versão somando as diferenças desde a primeira, seguindo contra quem cada
    uma jogou (a v18, por exemplo, jogou contra a v16)."""
    base = next(map(lambda duelo: duelo["contra"], duelos), "v14")
    acumulada = reduce(
        lambda conta, duelo: {**conta, duelo["versao"]: conta.get(duelo["contra"], 0) + duelo["elo"]},
        duelos,
        {base: 0},
    )
    return list(acumulada.items())


def escala(minimo: float, maximo: float) -> Callable[[float], float]:
    """Do valor para a altura em pixels: o máximo no topo, o mínimo na base."""
    return lambda valor: TOPO + ALTURA * (maximo - valor) / max(maximo - minimo, 1e-9)


def centro(indice: int) -> float:
    """O meio da coluna da versão."""
    return MARGEM + indice * PASSO + LARGURA_DA_BARRA / 2


def rotulos_das_versoes(versoes: list[str]) -> str:
    """O nome de cada versão embaixo do gráfico."""
    return "".join(
        map(
            lambda indice, versao: f'<text class="eixo" x="{centro(indice)}" y="{BASE + 18}">{versao}</text>',
            range(len(versoes)),
            versoes,
        )
    )


def figura(titulo: str, nota: str, largura: float, conteudo: str) -> str:
    """O gráfico com o título, uma nota embaixo do título e o SVG."""
    return (
        f"<figure><figcaption>{titulo}</figcaption><p>{nota}</p>{LEGENDA}"
        f'<svg viewBox="0 0 {largura} {BASE + FOLGA_EMBAIXO}" role="img" aria-label="{titulo}">'
        f"{conteudo}</svg></figure>"
    )


def barra(indice: int, duelo: dict, para_y: Callable[[float], float]) -> str:
    """Uma barra a partir do zero, com a ponta arredondada, o bigode da margem, o valor e a dica."""
    elo, margem = duelo["elo"], duelo["margem"]
    x = MARGEM + indice * PASSO
    zero, ponta = para_y(0), para_y(elo)
    direcao = [1, -1][elo < 0]
    raio = min(RAIO_DA_PONTA, abs(zero - ponta))
    direita = x + LARGURA_DA_BARRA
    forma = (
        f"M{x},{zero} V{ponta + direcao * raio} Q{x},{ponta} {x + raio},{ponta} H{direita - raio} "
        f"Q{direita},{ponta} {direita},{ponta + direcao * raio} V{zero} Z"
    )
    meio = centro(indice)
    alto, baixo = para_y(elo + margem), para_y(elo - margem)
    bigode = (
        f"M{meio},{alto} V{baixo} M{meio - TAMANHO_DO_BIGODE},{alto} H{meio + TAMANHO_DO_BIGODE} "
        f"M{meio - TAMANHO_DO_BIGODE},{baixo} H{meio + TAMANHO_DO_BIGODE}"
    )
    y_do_valor = [alto - 6, baixo + 14][elo < 0]
    classe = fase(duelo["versao"]) + ["", " sorte"][veredito(duelo) == "pode ser sorte"]
    dica = (
        f"{duelo['versao']} contra {duelo['contra']}: {com_sinal(elo)} ± {margem}, {veredito(duelo)} "
        f"({duelo['vitorias']} vitórias, {duelo['empates']} empates, {duelo['derrotas']} derrotas)"
    )
    return (
        f'<g class="marca {classe}"><title>{dica}</title><path class="barra" d="{forma}"/>'
        f'<path class="bigode" d="{bigode}"/>'
        f'<text class="valor" x="{meio}" y="{y_do_valor}">{com_sinal(elo)}</text></g>'
    )


def largura_para(quantas: int) -> float:
    """A largura do SVG para tantas versões."""
    return 2 * MARGEM + PASSO * max(quantas, 1)


def grafico_de_diferencas(duelos: list[dict]) -> str:
    """Cada versão contra a anterior: barras para cima (ganhou) ou para baixo (perdeu), com a
    margem de cada duelo; as que ficam dentro da margem aparecem mais claras."""
    maximo = max(map(lambda duelo: duelo["elo"] + duelo["margem"], duelos), default=1)
    minimo = min(map(lambda duelo: duelo["elo"] - duelo["margem"], duelos), default=-1)
    baixo, alto = min(minimo, 0), max(maximo, 0)
    # Folga em cima e embaixo para o valor de cada barra não encostar no nome das versões.
    folga = (alto - baixo) * FOLGA_DOS_VALORES
    para_y = escala(baixo - folga, alto + folga)
    largura = largura_para(len(duelos))
    barras = "".join(map(lambda indice, duelo: barra(indice, duelo, para_y), range(len(duelos)), duelos))
    nomes = list(map(lambda duelo: duelo["versao"], duelos))
    zero = f'<line class="base" x1="{MARGEM / 2}" y1="{para_y(0)}" x2="{largura - MARGEM / 2}" y2="{para_y(0)}"/>'
    return figura(
        "Cada versão contra a anterior, em pontos Elo",
        "A barra é a diferença no duelo rápido; o traço é a margem. Barra clara: dentro da margem, "
        "pode ser sorte. Passe o mouse para ver o placar.",
        largura,
        zero + barras + marca_da_virada(nomes) + rotulos_das_versoes(nomes),
    )


def passo_redondo(faixa: float) -> float:
    """O passo 1, 2 ou 5 vezes uma potência de dez mais perto de dividir a faixa em
    LINHAS_DE_GRADE partes (perto na escala logarítmica)."""
    bruto = max(faixa, 1e-9) / LINHAS_DE_GRADE
    potencia = 10 ** math.floor(math.log10(bruto))
    return min(map(lambda base: base * potencia, PASSOS_REDONDOS), key=lambda passo: abs(math.log(passo / bruto)))


def limites_redondos(minimo: float, maximo: float) -> tuple[float, float, float]:
    """A grade que cobre os valores: começa e termina em múltiplos de um passo redondo."""
    passo = passo_redondo(maximo - minimo)
    return math.floor(minimo / passo) * passo, math.ceil(maximo / passo) * passo, passo


def grade(minimo: float, maximo: float, passo: float, largura: float, formato: Callable[[float], str]) -> str:
    """Linhas de grade discretas, em cada múltiplo do passo, com o valor de cada uma à esquerda."""
    para_y = escala(minimo, maximo)
    valores = map(lambda indice: minimo + indice * passo, range(round((maximo - minimo) / passo) + 1))
    return "".join(
        map(
            lambda valor: (
                f'<line class="grade" x1="{MARGEM / 2}" y1="{para_y(valor)}" x2="{largura - MARGEM / 2}" '
                f'y2="{para_y(valor)}"/><text class="rotulo-y" x="{MARGEM / 2 - 4}" y="{para_y(valor) + 4}">'
                f"{formato(valor)}</text>"
            ),
            valores,
        )
    )


def grafico_de_linha(
    titulo: str,
    pontos: list[tuple[str, float]],
    unidade: str,
    formato: Callable[[float], str] = com_virgula,
    nota: str = "",
) -> str:
    """Uma série por versão: a linha, um ponto em cada versão com a dica, e a grade."""
    valores = list(map(lambda ponto: ponto[1], pontos))
    menor, maior = min(valores, default=0), max(valores, default=1)
    folga = (maior - menor) * FOLGA_DA_LINHA
    # Sem descer abaixo de zero quando nenhum valor é negativo (erros e centipeões nunca são).
    minimo, maximo, passo = limites_redondos(max(menor - folga, min(menor, 0)), maior + folga)
    para_y = escala(minimo, maximo)
    largura = largura_para(len(pontos))
    coordenadas = list(map(lambda indice, ponto: (centro(indice), para_y(ponto[1])), range(len(pontos)), pontos))
    # Cada trecho tem a cor da versão onde ele chega.
    trechos = "".join(
        map(
            lambda de, ate, ponto: (
                f'<line class="serie {fase(ponto[0])}" x1="{de[0]}" y1="{de[1]}" x2="{ate[0]}" y2="{ate[1]}"/>'
            ),
            coordenadas,
            coordenadas[1:],
            pontos[1:],
        )
    )
    marcas = "".join(
        map(
            lambda xy, ponto: (
                f'<g class="ponto {fase(ponto[0])}"><title>{ponto[0]}: {formato(ponto[1])} {unidade}</title>'
                f'<circle cx="{xy[0]}" cy="{xy[1]}" r="{RAIO_DO_PONTO}"/></g>'
            ),
            coordenadas,
            pontos,
        )
    )
    nomes = list(map(lambda ponto: ponto[0], pontos))
    conteudo = (
        grade(minimo, maximo, passo, largura, formato)
        + marca_da_virada(nomes)
        + trechos
        + marcas
        + rotulos_das_versoes(nomes)
    )
    return figura(titulo, nota, largura, conteudo)


def com_sinal_decimal(numero: float) -> str:
    """O valor da grade da força acumulada, arredondado, com sinal."""
    return com_sinal(round(numero))


NOMES_DAS_FASES = {"bot": "bot", "ia": "IA"}


def linha_da_tabela(duelo: dict) -> str:
    """Uma linha da tabela com os números de um duelo."""
    return (
        f"<tr><td>{duelo['versao']}</td><td>{NOMES_DAS_FASES[fase(duelo['versao'])]}</td><td>{duelo['contra']}</td><td>{duelo['data']}</td>"
        f"<td>{duelo['vitorias']} vitórias, {duelo['empates']} empates, {duelo['derrotas']} derrotas</td>"
        f"<td>{com_sinal(duelo['elo'])} ± {duelo['margem']}</td><td>{veredito(duelo)}</td>"
        f"<td>{com_virgula(duelo['centipeoes_por_lance'])}</td>"
        f"<td>{com_virgula(duelo['erros_graves_por_partida'])}</td><td>{duelo['regua']}</td></tr>"
    )


def destaque(rotulo: str, valor: str, detalhe: str) -> str:
    """Um número grande, com o que ele é em cima e o contexto embaixo."""
    return (
        f'<div class="destaque"><span class="rotulo">{rotulo}</span><strong>{valor}</strong>'
        f"<span>{detalhe}</span></div>"
    )


def destaques(duelos: list[dict]) -> str:
    """O topo do site: a última versão fechada, a força acumulada, o último duelo e a qualidade."""
    ultimo = duelos[-1]
    acumulada = dict(forca_acumulada(duelos))
    primeira, forca = forca_acumulada(duelos)[0][0], forca_acumulada(duelos)[-1][1]
    ultima_do_bot = f"v{VERSAO_DA_VIRADA - 1}"
    desde_a_virada = forca - acumulada.get(ultima_do_bot, forca)
    return '<div class="destaques">{}</div>'.format(
        destaque("Última versão fechada", ultimo["versao"], f"medida em {ultimo['data']}")
        + destaque("Força acumulada", com_sinal(forca), f"pontos Elo desde a {primeira}")
        + destaque("A IA desde a virada", com_sinal(desde_a_virada), f"pontos Elo desde a {ultima_do_bot}, a última do bot")
        + destaque(
            f"Contra a {ultimo['contra']}",
            f"{com_sinal(ultimo['elo'])} ± {ultimo['margem']}",
            veredito(ultimo),
        )
        + destaque(
            "Centipeões por lance",
            com_virgula(ultimo["centipeoes_por_lance"]),
            f"{com_virgula(ultimo['erros_graves_por_partida'])} erros graves por partida",
        )
    )


def secao(duelos: list[dict]) -> str:
    """A parte dos duelos: os destaques, os quatro gráficos e a tabela."""
    acumulada = forca_acumulada(duelos)
    centipeoes = list(map(lambda duelo: (duelo["versao"], duelo["centipeoes_por_lance"]), duelos))
    erros = list(map(lambda duelo: (duelo["versao"], duelo["erros_graves_por_partida"]), duelos))
    return f"""{destaques(duelos)}
<h2>Duelos: cada versão contra a anterior</h2>
<p>Da v15 em diante, cada versão é medida no duelo rápido contra a anterior (100 ms por lance, 10
minutos). Até a v23, a régua jogava 2 partidas ao mesmo tempo com 4 núcleos por versão (margem de
uns ±70 pontos); desde a v24 (decisão 0021), 8 partidas com um núcleo cada (margem de uns ±33). O
Stockfish só confere os lances: centipeões perdidos por lance e erros graves (perda de 300 ou mais).</p>
{grafico_de_diferencas(duelos)}
{grafico_de_linha(
    "Força acumulada desde a primeira, em pontos Elo",
    acumulada,
    "pontos Elo",
    com_sinal_decimal,
    "A soma das diferenças, seguindo contra quem cada versão jogou. Cada duelo tem a sua margem, "
    "e as margens se somam: a forma da curva vale mais que o número exato.",
)}
{grafico_de_linha(
    "Centipeões perdidos por lance (menos é melhor)", centipeoes, "centipeões",
    nota="Média da versão nova no duelo, conferida pelo Stockfish na profundidade 10.",
)}
{grafico_de_linha(
    "Erros graves por partida (menos é melhor)", erros, "erros graves por partida",
    nota="Lances que perdem 300 centipeões ou mais.",
)}
<table><thead><tr><th>Versão</th><th>Fase</th><th>Contra</th><th>Data</th><th>Placar</th><th>Diferença (Elo)</th>
<th>Veredito</th><th>Centipeões por lance</th><th>Erros graves por partida</th><th>Régua</th></tr></thead>
<tbody>{"".join(map(linha_da_tabela, duelos))}</tbody></table>
"""
