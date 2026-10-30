"""Complexidade ciclomática de funções Rust, medida do zero com um analisador léxico simples.

Complexidade = 1 + pontos de decisão da função (meta do projeto: 1). Não há
teto que bloqueie: acima da meta o Claude é avisado para tentar reduzir.

Pontos de decisão:
  if (inclusive `else if` e `if let`), while, for         → +1 cada
  match                                                   → +1 por braço além do primeiro
  && e || entre dois operandos                            → +1 cada
Não contam: closures sem argumentos (`|| x`) e a propagação de erro com `?`
(equivale ao `raise` do Python, que também não conta).

Comentários, textos e caracteres são reconhecidos antes de tudo, para que um
"if" num comentário ou um '{' num caractere não atrapalhem. Funções internas
são medidas à parte e também somam na função de fora (simplificação aceita).
"""

from __future__ import annotations

import re
from collections.abc import Callable
from dataclasses import dataclass
from functools import partial
from itertools import accumulate

from guardiao.complexidade import Medida

PADRAO_DE_TOKEN = re.compile(
    r"""
      (?P<comentario>//[^\n]*|/\*.*?\*/)
    | (?P<texto>b?r(?P<cercas>\#*)".*?"(?P=cercas)|b?"(?:\\.|[^"\\])*")
    | (?P<caractere>b?'(?:\\.|[^\\'\n])')
    | (?P<palavra>[A-Za-z_]\w*)
    | (?P<numero>\d[\w.]*)
    | (?P<simbolo>=>|&&|\|\||\S)
    """,
    re.VERBOSE | re.DOTALL,
)

# Tabela de despacho: token → quanto ele soma. `match` desconta um porque cada
# braço (`=>`) soma um, e o primeiro braço não é uma decisão a mais.
PESOS = {"if": 1, "while": 1, "for": 1, "match": -1, "=>": 1}

OPERADORES_LOGICOS = frozenset({"&&", "||"})

# Palavras que podem vir logo antes de um closure `|| ...` (aí o `||` não é "ou").
PALAVRAS_RESERVADAS = frozenset(
    {"move", "return", "in", "if", "else", "match", "while", "for", "loop", "let", "mut", "break"}
)

ABERTURAS = {"{": 1, "}": -1}


@dataclass(frozen=True)
class Token:
    """Um pedaço do código: tipo (palavra, símbolo, texto...), o texto e onde começa."""

    tipo: str
    texto: str
    posicao: int


# Null Object: o "token anterior" do primeiro token da função.
NENHUM_TOKEN = Token("", "", 0)

# Tabela de despacho: tipo do token anterior → ele termina um operando?
# Se sim, o `&&`/`||` seguinte é operador lógico; se não, é closure ou referência dupla.
TERMINA_OPERANDO: dict[str, Callable[[Token], bool]] = {
    "numero": lambda _: True,
    "texto": lambda _: True,
    "caractere": lambda _: True,
    "palavra": lambda token: token.texto not in PALAVRAS_RESERVADAS,
    "simbolo": lambda token: token.texto in {")", "]", "?"},
}


def medir_rust(codigo: str) -> list[Medida]:
    """Mede todas as funções com corpo, em ordem de linha."""
    tokens = _tokens(codigo)
    profundidades = list(accumulate(map(lambda token: ABERTURAS.get(token.texto, 0), tokens)))
    inicios = filter(partial(_inicia_funcao, tokens), range(len(tokens) - 1))
    medir = partial(_medir_funcao, codigo, tokens, profundidades)
    return list(filter(None, map(medir, inicios)))


def _tokens(codigo: str) -> list[Token]:
    encontrados = map(_criar_token, PADRAO_DE_TOKEN.finditer(codigo))
    return list(filter(lambda token: token.tipo != "comentario", encontrados))


def _criar_token(achado: re.Match) -> Token:
    return Token(achado.lastgroup or "", achado.group(), achado.start())


def _inicia_funcao(tokens: list[Token], indice: int) -> bool:
    return tokens[indice].texto == "fn" and tokens[indice + 1].tipo == "palavra"


def _medir_funcao(
    codigo: str, tokens: list[Token], profundidades: list[int], inicio: int
) -> Medida | None:
    """Medida da função que começa em `inicio`, ou None se for só uma declaração (`fn f();`)."""
    abertura = _proximo(tokens, inicio, {"{", ";"})
    linha = codigo.count("\n", 0, tokens[inicio].posicao) + 1
    medir = MEDIDAS_POR_CORPO[tokens[abertura].texto]
    return medir(tokens[inicio + 1].texto, linha, tokens, profundidades, abertura)


def _proximo(tokens: list[Token], inicio: int, alvos: set[str]) -> int:
    return next(filter(lambda indice: tokens[indice].texto in alvos, range(inicio, len(tokens))))


def _corpo_entre_chaves(tokens: list[Token], profundidades: list[int], abertura: int) -> list[Token]:
    """Tokens até a chave que fecha a da abertura (quando a profundidade volta ao nível de fora)."""
    nivel_de_fora = profundidades[abertura] - 1
    seguintes = range(abertura + 1, len(tokens))
    fim = next(filter(lambda indice: profundidades[indice] == nivel_de_fora, seguintes), len(tokens))
    return tokens[abertura + 1 : fim]


def _medir_corpo(
    nome: str, linha: int, tokens: list[Token], profundidades: list[int], abertura: int
) -> Medida:
    corpo = _corpo_entre_chaves(tokens, profundidades, abertura)
    return Medida(nome=nome, linha=linha, valor=1 + _decisoes(corpo))


# Tabela de despacho: o que vem depois da assinatura → a medida (None = só declaração, `fn f();`).
MEDIDAS_POR_CORPO: dict[str, Callable[..., Medida | None]] = {
    "{": _medir_corpo,
    ";": lambda *_: None,
}


def _decisoes(corpo: list[Token]) -> int:
    anteriores = [NENHUM_TOKEN, *corpo[:-1]]
    return sum(map(_peso, anteriores, corpo))


def _peso(anterior: Token, token: Token) -> int:
    logico = token.texto in OPERADORES_LOGICOS and TERMINA_OPERANDO.get(anterior.tipo, lambda _: False)(anterior)
    return PESOS.get(token.texto, 0) + int(logico)
