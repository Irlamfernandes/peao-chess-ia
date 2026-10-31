"""Os hooks do projeto: cada nome de hook aponta para a função que o atende.

  inicio-sessao  →  entrega roteiro, diário e git como contexto
  pre-edicao     →  guardas de edição (TDD, imutáveis, conhecimento, testes, dependências)
  pre-comando    →  bloqueia instalar pacotes pelo terminal (tudo do zero)
  pos-edicao     →  avisa funções acima da meta de complexidade (sem bloquear)
  pre-commit     →  bloqueia commit com teste falhando ou cobertura abaixo de 100%
  parada         →  impede encerrar a tarefa com teste falhando

As suítes de teste são injetadas (inversão de dependência), o que permite
testar os hooks com suítes falsas em vez de rodar os testes reais.
"""

from __future__ import annotations

import re
from collections.abc import Callable
from functools import partial
from itertools import chain

from guardiao.achado import Achado, negar_se
from guardiao.arquivos import ler
from guardiao.complexidade import META, Medida, acima_da_meta, medir_python
from guardiao.complexidade_rust import medir_rust
from guardiao.contexto import montar_contexto
from guardiao.evento import Evento
from guardiao.guarda_caderno import verificar_caderno
from guardiao.guarda_conhecimento import verificar_conhecimento
from guardiao.guarda_dependencias import verificar_dependencias, verificar_instalacao
from guardiao.guarda_imutavel import verificar_imutavel
from guardiao.guarda_tdd import verificar_tdd
from guardiao.guarda_testes import verificar_testes
from guardiao.respostas import avisar, bloquear_parada, contexto, decidir
from guardiao.verificacao import SUITES, Falha, Suite, executar_suites, ha_alteracoes

Gancho = Callable[[Evento], dict]
Guarda = Callable[[Evento], list[Achado]]

# Todas rodam em toda edição; cada uma decide se o arquivo é da sua conta.
GUARDAS_DE_EDICAO: tuple[Guarda, ...] = (
    verificar_imutavel,
    verificar_tdd,
    verificar_conhecimento,
    verificar_caderno,
    verificar_testes,
    verificar_dependencias,
)

GUARDAS_DE_COMANDO: tuple[Guarda, ...] = (verificar_instalacao,)

# Tabela de despacho: extensão → medidor de complexidade (outras extensões não geram medidas).
MEDIDORES: dict[str, Callable[[str], list[Medida]]] = {".py": medir_python, ".rs": medir_rust}

# `git commit` na posição de comando (início, ou depois de ; & | ou parêntese), aceitando
# opções do git antes do subcomando, como `git -C pasta commit`. Um texto que só menciona
# "git commit" (num echo, num grep) não conta.
PADRAO_DE_COMMIT = re.compile(
    r"(?:^|[;&|(])\s*git\s+(?:-\S+\s+(?:[^-\s]\S*\s+)?)*commit\b", re.MULTILINE
)

DICAS = (
    "Tente reduzir: tabela de despacho no lugar de if/elif, polimorfismo (Strategy), "
    "Null Object no lugar de checar None, extrair funções pequenas."
)


def criar_ganchos(suites: tuple[Suite, ...] = SUITES) -> dict[str, Gancho]:
    """Mapa nome do hook → função que o atende."""
    return {
        "inicio-sessao": _inicio_sessao,
        "pre-edicao": partial(_aplicar_guardas, GUARDAS_DE_EDICAO),
        "pre-comando": partial(_aplicar_guardas, GUARDAS_DE_COMANDO),
        "pos-edicao": _pos_edicao,
        "pre-commit": partial(_pre_commit, suites),
        "parada": partial(_parada, suites),
    }


def _inicio_sessao(evento: Evento) -> dict:
    return contexto("SessionStart", [montar_contexto(evento.raiz)])


def _aplicar_guardas(guardas: tuple[Guarda, ...], evento: Evento) -> dict:
    """Junta os achados de todas as guardas; o mais grave decide a resposta."""
    return decidir(list(chain.from_iterable(map(lambda guarda: guarda(evento), guardas))))


def _pos_edicao(evento: Evento) -> dict:
    medir = MEDIDORES.get(evento.arquivo.suffix, lambda _: [])
    acima = acima_da_meta(medir(ler(evento.arquivo)))
    return contexto("PostToolUse", _relatar_complexidade(evento.caminho_relativo, acima))


def _relatar_complexidade(caminho: str, acima: list[Medida]) -> list[str]:
    cabecalho = f"Complexidade ciclomática acima da meta ({META}) em {caminho}:"
    linhas = list(map(_descrever_medida, acima))
    return [cabecalho, *linhas, DICAS] if linhas else []


def _descrever_medida(medida: Medida) -> str:
    return f"- {medida.nome} (linha {medida.linha}) = {medida.valor}"


def _pre_commit(suites: tuple[Suite, ...], evento: Evento) -> dict:
    """Só roda as suítes quando o comando é mesmo um commit (o hook recebe todo comando do Bash)."""
    falhas = executar_suites(evento.raiz, suites) if PADRAO_DE_COMMIT.search(evento.comando) else []
    return decidir(negar_se(bool(falhas), "Commit bloqueado.\n\n" + _texto_das_falhas(falhas)))


def _parada(suites: tuple[Suite, ...], evento: Evento) -> dict:
    falhas = executar_suites(evento.raiz, suites) if ha_alteracoes(evento.raiz) else []
    responder = RESPOSTAS_DE_PARADA[(bool(falhas), evento.parada_ja_bloqueada)]
    return responder(falhas)


def _descrever_falha(falha: Falha) -> str:
    return f"A suíte '{falha.nome}' está falhando:\n{falha.saida}"


def _texto_das_falhas(falhas: list[Falha]) -> str:
    return "\n\n".join(map(_descrever_falha, falhas))


# Tabela de despacho: (há falhas?, já bloqueou antes?) → resposta.
# Na segunda tentativa só avisa o usuário, para nunca prender o Claude num laço.
RESPOSTAS_DE_PARADA: dict[tuple[bool, bool], Callable[[list[Falha]], dict]] = {
    (False, False): lambda _: {},
    (False, True): lambda _: {},
    (True, False): lambda falhas: bloquear_parada(
        "Sem teste verde, a tarefa não acabou. Corrija antes de parar:\n\n"
        + _texto_das_falhas(falhas)
    ),
    (True, True): lambda falhas: avisar(
        "Atenção: a tarefa terminou com testes falhando.\n\n" + _texto_das_falhas(falhas)
    ),
}
