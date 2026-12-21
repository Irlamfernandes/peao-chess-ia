//! v8 · Pensar melhor: a nota da v7 com uma busca mais rápida e mais funda (decisão 0016).
//! Não vem de livro: é técnica de busca. Ficha: `docs/ENSINAMENTOS.md`, v8.

use crate::conhecimento::ataque_duplo::{
    INFINITO, Janela, comentario_da_sequencia, somar_aos_melhores,
};
use crate::conhecimento::busca_melhor::troca;
use crate::conhecimento::capturas::{e_captura, em_ordem, em_ordem_de_uma_vez, ordem_da_captura};
use crate::conhecimento::desenvolvimento::{descrever_desenvolvimento, que_mais_desenvolvem};
use crate::conhecimento::mate::material_ou_mate;
use crate::conhecimento::material::{descrever_material, saldo, valor};
use crate::conhecimento::pacote::{CRITERIO_DA_V7, PERTO_DO_MATE, VALOR_DO_MATE, nota_escrita};
use crate::conhecimento::posicional::nota;
use crate::conhecimento::resposta::{Avaliacao, comentario_da_resposta};
use crate::conhecimento::tabela::{Guardada, Limite, Tabela};
use crate::conhecimento::trocas::aviso_de_trocas;
use crate::jogador::{Aleatorio, Jogador, Prazo};
use crate::narracao::descrever;
use crate::regras::lance::Lance;
use crate::regras::movimento::casa_atacada;
use crate::regras::peca::TipoDePeca;
use crate::regras::posicao::Posicao;
use std::cell::Cell;
use std::cmp::Reverse;
use std::ops::ControlFlow;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

/// O quanto a busca pode pensar em cada lance.
#[derive(Debug, Clone, Copy)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "cada chave liga uma técnica da busca, e os testes desligam uma de cada vez"
)]
pub struct Ajustes {
    /// Quantas posições a busca pode visitar (v8 R3).
    pub orcamento: u64,
    /// Até que rodada aprofundar (v8 R2).
    pub rodadas: u8,
    /// Quantos meios-lances a mais uma sequência de xeques pode ganhar (v8 R5).
    pub extensoes: u8,
    /// Se guarda as posições já calculadas (v8 R4).
    pub tabela: bool,
    /// Se aceita podar por aproximação: passar a vez e olhar menos os lances tardios (v8 R9).
    pub poda: bool,
    /// Se conhece a partida: repetir a posição e os 50 lances empatam (v9 R1 e R2).
    pub repeticao: bool,
    /// A nota da posição, para quem tem a vez: a da v7, ou outra (v10 R5).
    pub avaliacao: Avaliacao,
    /// Se obedece ao relógio do jogo, quando ele informa o tempo (v11 R1).
    pub relogio: bool,
    /// Se avalia a troca antes de olhar uma captura (v11 R4).
    pub troca: bool,
    /// Se olha a raiz com uma janela estreita em volta do valor da rodada anterior (v11 R5).
    pub aspiracao: bool,
    /// Se lembra o lance que respondeu a cada lance do adversário (v11 R6).
    pub contra_ataque: bool,
    /// A partir de quantos meios-lances restantes ela pode passar a vez (v8 R9 e v12 R1).
    pub passe_a_partir_de: u8,
    /// Se aproveita da tabela o valor calculado com mais meios-lances que os pedidos (v14 R3).
    pub tabela_funda: bool,
    /// Quantas linhas de execução pensam no lance: a principal e os ajudantes (v14 R4).
    pub nucleos: u8,
    /// Como gerar os lances: pelas regras, ou pelos mapas de bits (v20 R4).
    pub geracao: Geracao,
    /// Quantos lugares tem a tabela das notas já calculadas; com zero, não guarda (v22 R1).
    pub notas_guardadas: usize,
    /// Como pôr os lances em ordem: em dois passos, ou de uma vez (v23 R2).
    pub ordem: Ordem,
    /// Se guarda, enquanto pensa, a sequência esperada depois de cada lance, em vez de relê-la
    /// da tabela no fim (v29 R1 e R2).
    pub sequencia_guardada: bool,
    /// Se, quando o tempo acaba no meio de uma rodada, valem os lances da raiz que ela já
    /// terminou (v42 R1).
    pub rodada_incompleta: bool,
    /// Se a tabela de posições passa de um lance para o seguinte da partida (v43 R1).
    pub tabela_entre_lances: bool,
    /// Se só olha de novo um lance quando a nova conta pode dar outro resultado (v43 R2).
    pub sem_repetir_a_conta: bool,
    /// Se, ao passar a vez, olha um meio-lance a menos para cada 4 que faltavam (v43 R3).
    pub passe_maior: bool,
    /// Se, nas capturas até o fim, deixa de conferir se ainda há lance legal (v43 R4).
    pub capturas_sem_afogamento: bool,
    /// Se escolhe o próximo lance da fila a cada passo, em vez de ordenar todos antes (v44 R1).
    pub ordem_aos_poucos: bool,
}

/// Como a busca põe os lances em ordem antes de olhar (v23 R2).
#[derive(Debug, Clone, Copy)]
pub struct Ordem {
    /// A primeira arrumação de todos os lances: pela captura mais valiosa, ou nenhuma.
    pub antes: fn(&Posicao, Vec<Lance>) -> Vec<Lance>,
    /// O último critério da ordem, depois do grupo e do histórico: nenhum, ou a captura mais
    /// valiosa.
    pub desempate: fn(&Posicao, Lance) -> (Reverse<u32>, u32),
    /// A ordem das capturas e das respostas ao xeque, quando os meios-lances acabam.
    pub capturas: fn(&Posicao, Vec<Lance>) -> Vec<Lance>,
}

/// A ordem das versões até a v22: os lances arrumados pela captura mais valiosa e, depois, de
/// novo pelo grupo e pelo histórico, mantendo a primeira arrumação nos empates.
pub const ORDEM_EM_DOIS_PASSOS: Ordem = Ordem {
    antes: em_ordem,
    desempate: |_, _| (Reverse(0), 0),
    capturas: em_ordem,
};

/// A mesma ordem, numa ordenação só: o grupo, o histórico e, por fim, a captura mais valiosa,
/// cada critério calculado uma vez por lance (v23 R2).
pub const ORDEM_DE_UMA_VEZ: Ordem = Ordem {
    antes: |_, lances| lances,
    desempate: ordem_da_captura,
    capturas: em_ordem_de_uma_vez,
};

/// Como a busca gera os lances de cada posição (v20 R4).
#[derive(Debug, Clone, Copy)]
pub struct Geracao {
    /// Todos os lances legais.
    pub lances: fn(&Posicao) -> Vec<Lance>,
    /// Os lances legais que capturam ou promovem.
    pub capturas: fn(&Posicao) -> Vec<Lance>,
    /// Existe algum lance legal?
    pub tem_lance: fn(&Posicao) -> bool,
    /// A chave da posição, para as tabelas: a das regras, ou a rápida (v22 R1).
    pub chave: fn(&Posicao) -> u64,
}

/// A geração das regras, com que jogam as versões até a v19.
pub const GERACAO_DAS_REGRAS: Geracao = Geracao {
    lances: Posicao::lances_legais,
    capturas: |posicao| posicao.lances_legais_que(|lance| e_captura(posicao, lance)),
    tem_lance: Posicao::tem_lance_legal,
    chave: Posicao::chave,
};

/// A geração rápida, pelos mapas de bits (v20 R1 e R2).
pub const GERACAO_RAPIDA: Geracao = Geracao {
    lances: Posicao::lances_rapidos,
    capturas: Posicao::capturas_rapidas,
    tem_lance: Posicao::tem_lance_rapido,
    chave: Posicao::chave,
};

/// A geração rápida com a chave rápida, das tabelas prontas (v22 R1).
pub const GERACAO_DA_V22: Geracao = Geracao {
    chave: Posicao::chave_rapida,
    ..GERACAO_RAPIDA
};

/// Os ajustes com que a v20 joga: os da v19, com a geração rápida (v20 R4).
pub const AJUSTES_DA_V20: Ajustes = Ajustes {
    geracao: GERACAO_RAPIDA,
    ..crate::conhecimento::nota_rapida::AJUSTES_DA_V19
};

/// Os lugares da tabela de notas da v22: 262.144, com 24 bytes cada (6 MB por núcleo).
pub const LUGARES_DAS_NOTAS: usize = 1 << 18;

/// Os ajustes com que a v22 joga: os da v21, guardando as notas já calculadas (v22 R4).
pub const AJUSTES_DA_V22: Ajustes = Ajustes {
    notas_guardadas: LUGARES_DAS_NOTAS,
    geracao: GERACAO_DA_V22,
    ..crate::conhecimento::nota_em_bloco::AJUSTES_DA_V21
};

/// A geração da v23: os lances e as capturas conferidos sem jogar (v23 R1).
pub const GERACAO_DA_V23: Geracao = Geracao {
    lances: Posicao::lances_conferidos,
    capturas: Posicao::capturas_conferidas,
    ..GERACAO_DA_V22
};

/// Os ajustes com que a v23 joga: os da v22, com a geração conferida e a ordem de uma vez
/// (v23 R4).
pub const AJUSTES_DA_V23: Ajustes = Ajustes {
    geracao: GERACAO_DA_V23,
    ordem: ORDEM_DE_UMA_VEZ,
    ..AJUSTES_DA_V22
};

/// Os ajustes com que a v8 joga.
pub const AJUSTES_DA_V8: Ajustes = Ajustes {
    orcamento: 200_000,
    rodadas: 40,
    extensoes: 8,
    tabela: true,
    poda: true,
    repeticao: false,
    avaliacao: nota,
    relogio: false,
    troca: false,
    aspiracao: false,
    contra_ataque: false,
    passe_a_partir_de: RESTANTES_PARA_PODAR,
    tabela_funda: false,
    nucleos: 1,
    geracao: GERACAO_DAS_REGRAS,
    notas_guardadas: 0,
    ordem: ORDEM_EM_DOIS_PASSOS,
    sequencia_guardada: false,
    rodada_incompleta: false,
    tabela_entre_lances: false,
    sem_repetir_a_conta: false,
    passe_maior: false,
    capturas_sem_afogamento: false,
    ordem_aos_poucos: false,
};

/// Os ajustes com que a v9 joga: a busca da v8, conhecendo a partida.
pub const AJUSTES_DA_V9: Ajustes = Ajustes {
    repeticao: true,
    ..AJUSTES_DA_V8
};

/// De quantas em quantas posições a busca olha o relógio: olhar sempre custaria caro.
const POSICOES_ENTRE_OLHADAS: u64 = 1_024;

/// Meios-lances sem captura nem lance de peão que empatam a partida (v9 R2).
const MEIOS_LANCES_DA_REGRA_DOS_50: u32 = 100;

/// O aviso de que ela busca trocas, quando a sequência termina à frente (v9 R4).
const AVISO_DE_TROCAS: &str = " · À frente: busco trocas";

/// A captura perde material na troca? `[não olhar, olhar]`: só se olha quando vale (v11 R4).
const PERDE_NA_TROCA: [fn(&Posicao, Lance) -> bool; 2] =
    [|_, _| false, |posicao, lance| troca(posicao, lance) < 0];

/// Onde fica, na ordem dos lances, a captura que perde material: depois dos lances calmos.
const ULTIMO_GRUPO: u32 = 4;

/// Quantos meios-lances da sequência o painel conta (v9 R4).
const LANCES_CONTADOS: usize = 3;

/// Como o painel apresenta cada meio-lance da sequência (v9 R4).
const ROTULOS: [&str; LANCES_CONTADOS] = ["Espero", "depois eu", "e ele"];

/// Quantos meios-lances a menos a busca olha depois de passar a vez, além do próprio passe.
const REDUCAO_DO_PASSE: u8 = 2;

/// Com o passe maior, um meio-lance a menos para cada tantos que faltavam (v43 R3).
const MEIOS_LANCES_POR_CORTE_DO_PASSE: u8 = 4;

/// A partir de quantos meios-lances restantes vale podar por aproximação.
const RESTANTES_PARA_PODAR: u8 = 3;

/// Até quantos meios-lances restantes a nota parada já decide, por meio-lance de margem.
const RESTANTES_DA_MARGEM: u8 = 3;
const MARGEM_POR_MEIO_LANCE: i32 = 120;

/// Nas capturas até o fim: quanto além do ganho uma captura ainda pode render.
const MARGEM_DA_CAPTURA: i32 = 200;

/// Quanto abaixo do valor da rodada anterior começa a janela estreita da raiz (v11 R5).
const JANELA_DA_RAIZ: i32 = 50;

/// A partir de que posição na ordem um lance calmo é tardio.
const LANCE_TARDIO: usize = 3;

/// A partir de que posição na ordem ele é muito tardio, e perde mais um meio-lance.
const LANCE_MUITO_TARDIO: usize = 10;

/// Quantas posições a tabela guarda: uma potência de 2, para a chave virar índice com uma máscara.
const TAMANHO_DA_TABELA: usize = 1 << 19;

/// Até que altura da busca se guardam os lances matadores.
const ALTURAS: usize = 128;

/// Quantos pares de casas de origem e destino existem, para o histórico.
const PARES_DE_CASAS: usize = 64 * 64;

/// O que a busca concluiu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reflexao {
    /// Os lances de maior valor na última rodada completa.
    pub melhores: Vec<Lance>,
    /// O valor deles, para quem tem a vez.
    pub valor: i32,
    /// Quantas rodadas se completaram: é até onde ela olhou, em meios-lances.
    pub rodadas: u8,
}

impl Guardada {
    /// O valor guardado, se ele já resolve esta janela. Só vale com a mesma profundidade, para
    /// a tabela nunca mudar o resultado (v8 R4).
    fn resolve(self, no: No, janela: Janela) -> Option<i32> {
        let valor = valor_na_altura(self.valor, no.altura);
        [valor <= janela.alfa, true, valor >= janela.beta][self.limite as usize].then_some(valor)
    }
}

/// O mate é contado a partir da posição guardada, não da raiz: a mesma posição pode aparecer em
/// alturas diferentes.
const fn valor_para_guardar(valor: i32, altura: i32) -> i32 {
    valor + altura * valor.signum() * (valor.abs() >= PERTO_DO_MATE) as i32
}

/// O inverso de [`valor_para_guardar`].
const fn valor_na_altura(valor: i32, altura: i32) -> i32 {
    valor - altura * valor.signum() * (valor.abs() >= PERTO_DO_MATE) as i32
}

/// Onde a busca está: quantos meios-lances faltam, a distância da raiz e o que resta prolongar.
#[derive(Debug, Clone, Copy)]
struct No {
    restantes: u8,
    altura: i32,
    extensoes: u8,
    pode_passar: bool,
    /// O lance que levou a este nó, para o contra-ataque (v11 R6).
    anterior: Option<Lance>,
}

impl No {
    /// O nó seguinte. Quem está em xeque não gasta meio-lance, enquanto houver extensão (v8 R5).
    fn filho(self, em_xeque: bool) -> Self {
        let prolonga = u8::from(todas([em_xeque, self.extensoes > 0]));
        Self {
            restantes: self.restantes + prolonga - 1,
            altura: self.altura + 1,
            extensoes: self.extensoes - prolonga,
            pode_passar: true,
            anterior: None,
        }
    }

    /// O mesmo nó, sabendo o lance que levou a ele.
    const fn depois_de(self, lance: Lance) -> Self {
        Self {
            anterior: Some(lance),
            ..self
        }
    }

    /// Depois de passar a vez: olha menos, e o outro lado não pode passar também. Com o passe
    /// maior, olha ainda um meio-lance a menos para cada 4 que faltavam (v43 R3).
    const fn depois_do_passe(self, maior: bool) -> Self {
        let a_mais = maior as u8 * (self.restantes / MEIOS_LANCES_POR_CORTE_DO_PASSE);
        Self {
            restantes: self.restantes.saturating_sub(REDUCAO_DO_PASSE + 1 + a_mais),
            altura: self.altura + 1,
            pode_passar: false,
            anterior: None,
            ..self
        }
    }

    /// O mesmo nó, olhando menos meios-lances.
    const fn reduzido(self, reducao: u8) -> Self {
        Self {
            restantes: self.restantes.saturating_sub(reducao),
            ..self
        }
    }
}

/// Um lance que passou do melhor com a janela fechada e talvez precise ser olhado de novo.
struct Conta {
    depois: Posicao,
    filho: No,
    fechada: Janela,
    inteira: Janela,
    reducao: u8,
}

/// A chave com que um lance entra na fila: o grupo, o histórico e o desempate.
type ChaveDaOrdem = (u32, u32, (Reverse<u32>, u32));

/// Os lances da fila, cada um com a sua chave.
type Fila = Vec<(ChaveDaOrdem, Lance)>;

/// A fila dos lances de uma posição, do de menor chave ao de maior; nos empates, o que vinha
/// antes. Até a v43, ordenada toda de uma vez; com a ordem aos poucos, o próximo é escolhido a
/// cada passo entre os que sobraram, porque a busca costuma cortar nos primeiros (v44 R1).
struct EmOrdem {
    /// Os lances com a chave. Ordenada de uma vez, a fila fica de trás para a frente, e o
    /// próximo é o último.
    lances: Fila,
    aos_poucos: bool,
}

impl EmOrdem {
    fn nova(mut lances: Fila, aos_poucos: bool) -> Self {
        // Ordenar e virar mantém os empates na ordem de antes quando a fila sai pelo fim.
        let ordenar: [fn(&mut Fila); 2] = [
            |lances| {
                lances.sort_by_key(|(chave, _)| *chave);
                lances.reverse();
            },
            |_| {},
        ];
        ordenar[usize::from(aos_poucos)](&mut lances);
        Self { lances, aos_poucos }
    }

    /// O último da fila já ordenada.
    fn o_ultimo(&mut self) -> Option<Lance> {
        self.lances.pop().map(|(_, lance)| lance)
    }

    /// O de menor chave entre os que sobraram; nos empates, o primeiro.
    fn o_menor(&mut self) -> Option<Lance> {
        let menor = self
            .lances
            .iter()
            .enumerate()
            .min_by_key(|(_, (chave, _))| *chave)
            .map(|(indice, _)| indice)?;
        Some(self.lances.remove(menor).1)
    }
}

impl Iterator for EmOrdem {
    type Item = Lance;

    fn next(&mut self) -> Option<Lance> {
        const PROXIMOS: [fn(&mut EmOrdem) -> Option<Lance>; 2] =
            [EmOrdem::o_ultimo, EmOrdem::o_menor];
        PROXIMOS[usize::from(self.aos_poucos)](self)
    }
}

/// O melhor até agora num nó.
#[derive(Debug, Clone, Copy)]
struct Melhor {
    valor: i32,
    lance: Option<Lance>,
    alfa: i32,
}

impl Melhor {
    /// Diante de mais um lance, fica com o de maior valor.
    fn com(self, valor: i32, lance: Lance) -> Self {
        let trocou = usize::from(valor > self.valor);
        Self {
            valor: [self.valor, valor][trocou],
            lance: [self.lance, Some(lance)][trocou],
            alfa: self.alfa.max(valor),
        }
    }
}

/// Continuar olhando ou cortar: `[continua, corta]`.
const PASSOS: [fn(Melhor) -> ControlFlow<Melhor, Melhor>; 2] =
    [ControlFlow::Continue, ControlFlow::Break];

/// Uma etapa da busca.
type Etapa = fn(&mut Mente, &Posicao, No, Janela) -> i32;

/// Uma etapa da busca que já sabe a chave da posição.
type EtapaComChave = fn(&mut Mente, &Posicao, No, Janela, u64) -> i32;

/// O que a busca lembra enquanto pensa num lance. Nasce e morre a cada lance, então a escolha
/// só depende da posição (v8 R3).
struct Mente {
    ajustes: Ajustes,
    tabela: Arc<Tabela>,
    visitadas: u64,
    matadores: [[Option<Lance>; 2]; ALTURAS],
    historico: Vec<u32>,
    contra_ataques: Vec<Option<Lance>>,
    caminho: Vec<u64>,
    prazo: Option<Prazo>,
    limite: u64,
    parou: bool,
    /// O aviso, dividido com os ajudantes, de que a busca principal terminou (v14 R4).
    terminou: Arc<AtomicBool>,
    /// Quantas posições os ajudantes visitaram (v14 R4).
    dos_ajudantes: u64,
    /// As notas já calculadas: cada lugar guarda a chave da posição e a nota dela (v22 R1).
    notas: Vec<Cell<Option<(u64, i32)>>>,
    /// A sequência esperada a partir de cada altura da busca: a linha principal (v29 R1).
    linhas: Vec<Vec<Lance>>,
    /// A sequência esperada depois de cada lance da raiz, na rodada em andamento (v29 R1).
    sequencias_da_rodada: Vec<(Lance, Vec<Lance>)>,
    /// A sequência esperada depois de cada lance da raiz, na última rodada completa (v29 R1).
    sequencias: Vec<(Lance, Vec<Lance>)>,
}

impl Mente {
    /// Um ajudante: sem orçamento nem relógio, para quando a principal avisa (v14 R4).
    fn ajudante(
        ajustes: Ajustes,
        caminho: Vec<u64>,
        dividido: (Arc<Tabela>, Arc<AtomicBool>),
    ) -> Self {
        Self {
            limite: u64::MAX,
            ..Self::com_a_tabela(ajustes, caminho, None, dividido)
        }
    }

    /// A mente com a tabela e o aviso de fim que ela divide com as outras.
    fn com_a_tabela(
        ajustes: Ajustes,
        caminho: Vec<u64>,
        prazo: Option<Prazo>,
        (tabela, terminou): (Arc<Tabela>, Arc<AtomicBool>),
    ) -> Self {
        Self {
            ajustes,
            caminho,
            limite: prazo.as_ref().map_or(ajustes.orcamento, |_| u64::MAX),
            prazo,
            parou: false,
            terminou,
            dos_ajudantes: 0,
            tabela,
            visitadas: 0,
            matadores: [[None; 2]; ALTURAS],
            historico: vec![0; PARES_DE_CASAS],
            contra_ataques: vec![None; PARES_DE_CASAS],
            notas: vec![Cell::new(None); ajustes.notas_guardadas],
            linhas: vec![Vec::new(); ALTURAS + 1],
            sequencias_da_rodada: Vec::new(),
            sequencias: Vec::new(),
        }
    }

    /// A nota da posição, para quem tem a vez: da tabela, se a versão guarda as notas (v22 R1).
    fn nota(&self, posicao: &Posicao) -> i32 {
        const JEITOS: [fn(&Mente, &Posicao) -> i32; 2] =
            [Mente::nota_calculada, Mente::nota_guardada];
        JEITOS[usize::from(!self.notas.is_empty())](self, posicao)
    }

    fn nota_calculada(&self, posicao: &Posicao) -> i32 {
        (self.ajustes.avaliacao)(posicao, posicao.vez)
    }

    /// A nota guardada no lugar da chave, se for desta posição; senão, calcula e guarda.
    fn nota_guardada(&self, posicao: &Posicao) -> i32 {
        let chave = (self.ajustes.geracao.chave)(posicao);
        let lugar =
            &self.notas[usize::try_from(chave % self.notas.len() as u64).unwrap_or_default()];
        lugar
            .get()
            .filter(|&(guardada, _)| guardada == chave)
            .map_or_else(
                || {
                    let nota = self.nota_calculada(posicao);
                    lugar.set(Some((chave, nota)));
                    nota
                },
                |(_, nota)| nota,
            )
    }

    fn esgotou(&self) -> bool {
        (self.visitadas >= self.limite) | self.parou | self.terminou.load(Ordering::Relaxed)
    }

    /// De tantas em tantas posições, olha o relógio; passado o prazo, a busca para (v11 R1).
    fn conferir_o_prazo(&mut self) {
        let hora_de_olhar = self.visitadas.is_multiple_of(POSICOES_ENTRE_OLHADAS);
        self.parou |= self
            .prazo
            .as_ref()
            .filter(|_| hora_de_olhar)
            .is_some_and(|prazo| prazo.relogio.milissegundos() >= prazo.ate);
    }

    /// O valor da posição para quem tem a vez. Esgotado o orçamento, a rodada será descartada.
    fn valor(&mut self, posicao: &Posicao, no: No, janela: Janela) -> i32 {
        const ETAPAS: [Etapa; 4] = [
            Mente::pelos_lances,
            Mente::capturas,
            |_, _, _, _| 0,
            |_, _, _, _| 0,
        ];
        self.visitadas += 1;
        self.conferir_o_prazo();
        self.esquecer_a_linha(no.altura);
        let etapa = usize::from(no.restantes == 0) + 2 * usize::from(self.esgotou());
        ETAPAS[etapa](self, posicao, no, janela)
    }

    /// Repetir a posição ou chegar aos 50 lances empata (v9 R1 e R2).
    fn empata(&self, posicao: &Posicao, chave: u64) -> bool {
        let fim_dos_50 = posicao.contador_dos_50_lances >= MEIOS_LANCES_DA_REGRA_DOS_50;
        todas([
            self.ajustes.repeticao,
            [fim_dos_50, self.caminho.contains(&chave)].contains(&true),
        ])
    }

    /// Antes de tudo, o empate: ele depende da partida, não só da posição.
    fn pelos_lances(&mut self, posicao: &Posicao, no: No, janela: Janela) -> i32 {
        const CAMINHOS: [EtapaComChave; 2] = [Mente::sem_empate, |_, _, _, _, _| 0];
        let chave = (self.ajustes.geracao.chave)(posicao);
        CAMINHOS[usize::from(self.empata(posicao, chave))](self, posicao, no, janela, chave)
    }

    /// Consulta a tabela e, se ela não resolver, olha os lances.
    fn sem_empate(&mut self, posicao: &Posicao, no: No, janela: Janela, chave: u64) -> i32 {
        let guardada = self.consultar(chave);
        guardada
            .filter(|guardada| self.serve(guardada, no))
            .and_then(|guardada| guardada.resolve(no, janela))
            .or_else(|| self.nota_ja_decide(posicao, no, janela))
            .or_else(|| self.passar_a_vez(posicao, no, janela))
            .unwrap_or_else(|| {
                let primeiro = guardada.map(|guardada| guardada.lance);
                self.calcular(posicao, no, janela, (chave, primeiro))
            })
    }

    /// Perto do horizonte, se a nota parada passa de `beta` com folga, não há o que olhar
    /// (v8 R9).
    fn nota_ja_decide(&self, posicao: &Posicao, no: No, janela: Janela) -> Option<i32> {
        let perto = todas([
            self.ajustes.poda,
            no.restantes <= RESTANTES_DA_MARGEM,
            janela.beta < PERTO_DO_MATE,
        ]);
        Some(posicao)
            .filter(|posicao| perto && !posicao.em_xeque())
            .map(|posicao| self.nota(posicao))
            .filter(|parado| parado - margem(no) >= janela.beta)
    }

    /// Se mesmo passando a vez o valor corta a poda, um lance de verdade cortaria também
    /// (v8 R9). Só com peças além dos peões: num final de peões, ter de jogar pode ser ruim.
    fn passar_a_vez(&mut self, posicao: &Posicao, no: No, janela: Janela) -> Option<i32> {
        let vale = todas([
            self.ajustes.poda,
            no.pode_passar,
            no.restantes >= self.ajustes.passe_a_partir_de,
            janela.beta < PERTO_DO_MATE,
        ]);
        Some(posicao)
            .filter(|posicao| vale && !posicao.em_xeque() && tem_pecas(posicao))
            .map(|posicao| {
                let janela_do_passe = Janela {
                    alfa: -janela.beta,
                    beta: 1 - janela.beta,
                };
                -self.valor(
                    &posicao.com_a_vez_passada(),
                    no.depois_do_passe(self.ajustes.passe_maior),
                    janela_do_passe,
                )
            })
            .filter(|&valor| valor >= janela.beta)
    }

    /// A posição guardada serve se foi calculada com os mesmos meios-lances (v8 R4) ou, com a
    /// tabela funda, com mais (v14 R3).
    fn serve(&self, guardada: &Guardada, no: No) -> bool {
        [
            guardada.restantes == no.restantes,
            guardada.restantes >= no.restantes,
        ][usize::from(self.ajustes.tabela_funda)]
    }

    fn consultar(&self, chave: u64) -> Option<Guardada> {
        self.tabela.consultar(chave).filter(|_| self.ajustes.tabela)
    }

    /// Olha os lances ou, sem nenhum, conclui que é mate ou afogamento.
    fn calcular(
        &mut self,
        posicao: &Posicao,
        no: No,
        janela: Janela,
        (chave, primeiro): (u64, Option<Lance>),
    ) -> i32 {
        Some((self.ajustes.geracao.lances)(posicao))
            .filter(|lances| !lances.is_empty())
            .map_or_else(
                || sem_lance(posicao, no),
                |lances| {
                    let (candidatos, piso) = self.sem_os_inuteis(posicao, lances, no, janela);
                    let ordem = self.ordenar(posicao, candidatos, no, primeiro);
                    let filho = no.filho(posicao.em_xeque());
                    self.caminho.push(chave);
                    let melhor = self.melhor_entre(posicao, ordem, filho, janela, piso);
                    self.caminho.pop();
                    self.lembrar(posicao, (chave, no), janela, melhor);
                    melhor.valor
                },
            )
    }

    /// No último meio-lance, se a nota parada nem com folga chega a `alfa`, um lance calmo não
    /// muda nada: sobram as capturas, e o valor parte da nota parada (v8 R9).
    fn sem_os_inuteis(
        &self,
        posicao: &Posicao,
        lances: Vec<Lance>,
        no: No,
        janela: Janela,
    ) -> (Vec<Lance>, i32) {
        let ultimo = todas([
            self.ajustes.poda,
            no.restantes == 1,
            janela.alfa > -PERTO_DO_MATE,
        ]);
        let sem_esperanca = Some(posicao)
            .filter(|posicao| ultimo && !posicao.em_xeque())
            .map(|posicao| self.nota(posicao))
            .filter(|parado| parado + margem(no) <= janela.alfa);
        let candidatos = lances
            .into_iter()
            .filter(|&lance| sem_esperanca.is_none() || e_captura(posicao, lance))
            .collect();
        (candidatos, sem_esperanca.unwrap_or(-INFINITO))
    }

    /// Olha os lances com a janela que vai fechando, e para quando um deles corta a poda.
    fn melhor_entre(
        &mut self,
        posicao: &Posicao,
        lances: impl IntoIterator<Item = Lance>,
        filho: No,
        janela: Janela,
        piso: i32,
    ) -> Melhor {
        let inicio = Melhor {
            valor: piso,
            lance: None,
            alfa: janela.alfa.max(piso),
        };
        let fim = lances
            .into_iter()
            .enumerate()
            .try_fold(inicio, |melhor, (indice, lance)| {
                let valor = self.valor_do_lance(posicao, (indice, lance), filho, janela, melhor);
                let melhorou = todas([
                    self.ajustes.sequencia_guardada,
                    valor > melhor.alfa,
                    valor < janela.beta,
                ]);
                self.anotar(melhorou, filho.altura - 1, lance);
                let novo = melhor.com(valor, lance);
                PASSOS[usize::from(novo.alfa >= janela.beta)](novo)
            });
        let (ControlFlow::Continue(melhor) | ControlFlow::Break(melhor)) = fim;
        melhor
    }

    /// O primeiro lance é olhado por inteiro. Os outros só precisam mostrar que não superam o
    /// melhor, com a janela fechada e, se forem tardios, mais curtos; se superarem, olha de novo.
    fn valor_do_lance(
        &mut self,
        posicao: &Posicao,
        (indice, lance): (usize, Lance),
        filho: No,
        janela: Janela,
        melhor: Melhor,
    ) -> i32 {
        const OLHARES: [fn(&mut Mente, &Conta) -> i32; 2] =
            [Mente::olhar_inteiro, Mente::olhar_fechado];
        let filho = filho.depois_de(lance);
        let depois = posicao.com_lance(lance);
        let fechada = Janela {
            alfa: -melhor.alfa - 1,
            beta: -melhor.alfa,
        };
        let reducao = self.reducao(posicao, (indice, lance), filho, &depois);
        let conta = Conta {
            depois,
            filho,
            fechada,
            inteira: Janela {
                alfa: -janela.beta,
                beta: -melhor.alfa,
            },
            reducao,
        };
        OLHARES[usize::from(indice > 0)](self, &conta)
    }

    /// O primeiro lance é olhado por inteiro, com a janela inteira.
    fn olhar_inteiro(&mut self, conta: &Conta) -> i32 {
        -self.valor(&conta.depois, conta.filho, conta.inteira)
    }

    /// Os outros, com a janela fechada e, se forem tardios, mais curtos; se passarem do
    /// melhor, são olhados de novo.
    fn olhar_fechado(&mut self, conta: &Conta) -> i32 {
        const CONFERENCIAS: [fn(&mut Mente, &Conta, i32) -> i32; 2] =
            [Mente::olhar_de_novo, Mente::olhar_de_novo_sem_repetir];
        let valor = -self.valor(
            &conta.depois,
            conta.filho.reduzido(conta.reducao),
            conta.fechada,
        );
        CONFERENCIAS[usize::from(self.ajustes.sem_repetir_a_conta)](self, conta, valor)
    }

    /// O lance passou do melhor com a janela fechada: olha de novo inteiro, com a janela inteira.
    fn olhar_de_novo(&mut self, conta: &Conta, valor: i32) -> i32 {
        Some(valor)
            .filter(|&valor| valor <= -conta.inteira.beta)
            .unwrap_or_else(|| -self.valor(&conta.depois, conta.filho, conta.inteira))
    }

    /// Como [`Mente::olhar_de_novo`], só quando a nova conta pode dar outro resultado: com menos
    /// meios-lances, olha inteiro com a janela fechada; com a janela inteira igual à fechada, ou
    /// sem passar do melhor, o valor fica (v43 R2).
    fn olhar_de_novo_sem_repetir(&mut self, conta: &Conta, valor: i32) -> i32 {
        /// `[olha inteiro com a janela fechada, o valor fica]`.
        const INTEIROS: [fn(&mut Mente, &Conta, i32) -> i32; 2] = [
            |mente, conta, _| -mente.valor(&conta.depois, conta.filho, conta.fechada),
            |_, _, valor| valor,
        ];
        /// `[olha de novo com a janela inteira, o valor fica]`.
        const FINAIS: [fn(&mut Mente, &Conta, i32) -> i32; 2] = [
            |mente, conta, _| mente.olhar_inteiro(conta),
            |_, _, valor| valor,
        ];
        let alfa = -conta.inteira.beta;
        Some(valor)
            .filter(|&valor| valor <= alfa)
            .unwrap_or_else(|| {
                let inteiro = INTEIROS[usize::from(conta.reducao == 0)](self, conta, valor);
                let resolvido = [
                    inteiro <= alfa,
                    inteiro >= -conta.inteira.alfa,
                    conta.inteira.beta - conta.inteira.alfa <= 1,
                ]
                .contains(&true);
                FINAIS[usize::from(resolvido)](self, conta, inteiro)
            })
    }

    /// Quantos meios-lances a menos olhar: lances calmos e tardios raramente são os melhores
    /// (v8 R9). Capturas, xeques e respostas a xeque ficam inteiros.
    fn reducao(
        &self,
        posicao: &Posicao,
        (indice, lance): (usize, Lance),
        filho: No,
        depois: &Posicao,
    ) -> u8 {
        let tardio = todas([
            self.ajustes.poda,
            indice >= LANCE_TARDIO,
            filho.restantes >= RESTANTES_PARA_PODAR,
        ]);
        let calmo =
            tardio && !e_captura(posicao, lance) && !posicao.em_xeque() && !depois.em_xeque();
        u8::from(calmo) * (1 + u8::from(indice >= LANCE_MUITO_TARDIO))
    }

    /// Guarda o resultado na tabela e premia o lance calmo que cortou a poda.
    fn lembrar(
        &mut self,
        posicao: &Posicao,
        (chave, no): (u64, No),
        janela: Janela,
        melhor: Melhor,
    ) {
        let limite = [Limite::Superior, Limite::Exato, Limite::Inferior]
            [usize::from(melhor.valor > janela.alfa) + usize::from(melhor.valor >= janela.beta)];
        self.tabela.guardar(
            chave,
            melhor.lance.map(|lance| Guardada {
                chave,
                restantes: no.restantes,
                valor: valor_para_guardar(melhor.valor, no.altura),
                limite,
                lance,
            }),
        );
        melhor
            .lance
            .filter(|&lance| (melhor.valor >= janela.beta) & !e_captura(posicao, lance))
            .into_iter()
            .for_each(|lance| self.premiar(lance, no));
    }

    /// O lance calmo que cortou a poda será olhado cedo nas posições parecidas.
    fn premiar(&mut self, lance: Lance, no: No) {
        let matadores = &mut self.matadores[altura_na_tabela(no)];
        *matadores = [
            Some(lance),
            matadores[usize::from(matadores[0] == Some(lance))],
        ];
        self.historico[par_de_casas(lance)] += u32::from(no.restantes).pow(2);
        // Sem lance anterior ou com a chave desligada, a tabela fica como estava (v11 R6).
        let lembrar = todas([self.ajustes.contra_ataque, no.anterior.is_some()]);
        let indice = no.anterior.map_or(0, par_de_casas);
        let guardado = self.contra_ataques[indice];
        self.contra_ataques[indice] = [guardado, Some(lance)][usize::from(lembrar)];
    }

    /// Primeiro o lance guardado, depois as capturas, os matadores e os calmos pelo histórico.
    /// Só muda a velocidade da poda, nunca o valor.
    fn ordenar(
        &self,
        posicao: &Posicao,
        lances: Vec<Lance>,
        no: No,
        primeiro: Option<Lance>,
    ) -> EmOrdem {
        let matadores = self.matadores[altura_na_tabela(no)];
        let contra_ataque = no
            .anterior
            .and_then(|anterior| self.contra_ataques[par_de_casas(anterior)]);
        let ordem = (self.ajustes.ordem.antes)(posicao, lances);
        let chave_de = |lance: Lance| {
            let lembrado = [
                matadores.contains(&Some(lance)),
                contra_ataque == Some(lance),
            ]
            .contains(&true);
            let grupo = [3, 2 * u32::from(!lembrado), 1, 0];
            let calmo =
                usize::from(e_captura(posicao, lance)) + 2 * usize::from(primeiro == Some(lance));
            // Com a troca avaliada, a captura que perde material vai para o fim da fila (v11 R4).
            let olhar_a_troca = todas([self.ajustes.troca, e_captura(posicao, lance)]);
            let perde = PERDE_NA_TROCA[usize::from(olhar_a_troca)](posicao, lance);
            (
                [grupo[calmo.min(2) + usize::from(calmo >= 2)], ULTIMO_GRUPO][usize::from(perde)],
                u32::MAX - self.historico[par_de_casas(lance)],
                (self.ajustes.ordem.desempate)(posicao, lance),
            )
        };
        EmOrdem::nova(
            ordem
                .into_iter()
                .map(|lance| (chave_de(lance), lance))
                .collect(),
            self.ajustes.ordem_aos_poucos,
        )
    }

    /// Quando os meios-lances acabam, as capturas seguem até o fim, como na v7 (v7 R11).
    fn capturas(&mut self, posicao: &Posicao, no: No, janela: Janela) -> i32 {
        const CASOS: [Etapa; 2] = [Mente::fora_do_xeque, Mente::em_xeque];
        CASOS[usize::from(posicao.em_xeque())](self, posicao, no, janela)
    }

    /// Em xeque, não dá para parar: todas as respostas; sem nenhuma, é mate.
    fn em_xeque(&mut self, posicao: &Posicao, no: No, janela: Janela) -> i32 {
        Some((self.ajustes.geracao.lances)(posicao))
            .filter(|lances| !lances.is_empty())
            .map_or_else(
                || sem_lance(posicao, no),
                |lances| {
                    let ordem = (self.ajustes.ordem.capturas)(posicao, lances);
                    self.melhor_entre(posicao, ordem, no.nas_capturas(), janela, -INFINITO)
                        .valor
                },
            )
    }

    /// Fora do xeque: parar ou capturar; sem nenhum lance legal, é afogamento.
    fn fora_do_xeque(&mut self, posicao: &Posicao, no: No, janela: Janela) -> i32 {
        Some(posicao)
            .filter(|&posicao| {
                // Sem conferir, o afogado vale a nota parada (v43 R4).
                let conferir: [fn(&Posicao) -> bool; 2] =
                    [self.ajustes.geracao.tem_lance, |_| true];
                conferir[usize::from(self.ajustes.capturas_sem_afogamento)](posicao)
            })
            .map_or_else(
                || sem_lance(posicao, no),
                |posicao| {
                    let parado = self.nota(posicao);
                    let gerar = [self.ajustes.geracao.capturas, |_| Vec::new()];
                    let capturas = gerar[usize::from(parado >= janela.beta)](posicao);
                    let capturas = (self.ajustes.ordem.capturas)(posicao, capturas);
                    let capturas = self.so_as_que_rendem(posicao, capturas, parado, janela);
                    self.melhor_entre(posicao, capturas, no.nas_capturas(), janela, parado)
                        .valor
                },
            )
    }

    /// Fora as capturas que não alcançam `alfa` nem com folga e as que entregam uma peça maior
    /// por uma menor defendida (v8 R9).
    fn so_as_que_rendem(
        &self,
        posicao: &Posicao,
        capturas: Vec<Lance>,
        parado: i32,
        janela: Janela,
    ) -> Vec<Lance> {
        const PODAS: [PodaDasCapturas; 3] = [
            |_, capturas, _, _| capturas,
            sem_as_que_nao_rendem,
            sem_as_que_perdem,
        ];
        let qual = usize::from(self.ajustes.poda) * (1 + usize::from(self.ajustes.troca));
        PODAS[qual](posicao, capturas, parado, janela)
    }

    /// Uma rodada na raiz. Cada lance é olhado com a janela logo abaixo do melhor até agora,
    /// para a poda não esconder os empates, que o desenvolvimento desempata depois.
    fn rodada(
        &mut self,
        posicao: &Posicao,
        lances: &[Lance],
        rodada: u8,
        piso: i32,
    ) -> (i32, Vec<Lance>) {
        let filho = No {
            restantes: rodada - 1,
            altura: 1,
            extensoes: self.ajustes.extensoes,
            pode_passar: true,
            anterior: None,
        };
        self.sequencias_da_rodada.clear();
        lances
            .iter()
            .fold((piso, Vec::new()), |(melhor, melhores), &lance| {
                let janela = Janela {
                    alfa: -INFINITO,
                    beta: 1 - melhor,
                };
                let valor = -self.valor(&posicao.com_lance(lance), filho.depois_de(lance), janela);
                self.guardar_a_sequencia_da_raiz(lance, filho.altura);
                // O lance interrompido pelo fim do tempo não conta (v42 R1).
                let somar = [somar_aos_melhores, |anterior, _, _| anterior];
                somar[usize::from(self.esgotou())]((melhor, melhores), valor, lance)
            })
    }

    /// A rodada com a janela estreita: só valem os lances a partir de um pouco abaixo do valor
    /// da rodada anterior. Se nenhum chegar lá, a rodada é refeita com a janela inteira, então
    /// a escolha é a mesma, só mais barata (v11 R5).
    fn rodada_com_janela(
        &mut self,
        posicao: &Posicao,
        lances: &[Lance],
        rodada: u8,
        anterior: i32,
    ) -> (i32, Vec<Lance>) {
        let estreita = todas([
            self.ajustes.aspiracao,
            rodada > 2,
            anterior.abs() < PERTO_DO_MATE,
        ]);
        let piso = [-INFINITO, anterior - JANELA_DA_RAIZ][usize::from(estreita)];
        Some(self.rodada(posicao, lances, rodada, piso))
            .filter(|(_, melhores)| !melhores.is_empty())
            .unwrap_or_else(|| self.rodada(posicao, lances, rodada, -INFINITO))
    }
}

/// Como tirar as capturas que não rendem.
type PodaDasCapturas = fn(&Posicao, Vec<Lance>, i32, Janela) -> Vec<Lance>;

/// Todas as condições valem? Olha todas, sem desviar o caminho da execução.
fn todas<const N: usize>(condicoes: [bool; N]) -> bool {
    condicoes == [true; N]
}

impl No {
    /// Nas capturas até o fim, não há meios-lances por gastar.
    const fn nas_capturas(self) -> Self {
        Self {
            altura: self.altura + 1,
            ..self
        }
    }
}

fn altura_na_tabela(no: No) -> usize {
    usize::try_from(no.altura)
        .unwrap_or_default()
        .min(ALTURAS - 1)
}

fn par_de_casas(lance: Lance) -> usize {
    lance.origem.indice() * 64 + lance.destino.indice()
}

/// A folga da poda perto do horizonte.
fn margem(no: No) -> i32 {
    MARGEM_POR_MEIO_LANCE * i32::from(no.restantes)
}

/// Em centipeões, a peça que a captura ganha e a que se arrisca.
fn ganho_e_risco(posicao: &Posicao, lance: Lance) -> (i32, i32) {
    let em_centipeoes = |casa| {
        posicao.tabuleiro.peca_em(casa).map_or(0, |peca| {
            100 * i32::try_from(valor(peca.tipo)).unwrap_or_default()
        })
    };
    let promovida = lance.promocao.map_or(0, |tipo| {
        100 * i32::try_from(valor(tipo)).unwrap_or_default()
    });
    (
        em_centipeoes(lance.destino) + promovida,
        em_centipeoes(lance.origem),
    )
}

/// Tira as capturas que não têm como render (v8 R9).
fn sem_as_que_nao_rendem(
    posicao: &Posicao,
    capturas: Vec<Lance>,
    parado: i32,
    janela: Janela,
) -> Vec<Lance> {
    capturas
        .into_iter()
        .filter(|&lance| {
            let (ganho, risco) = ganho_e_risco(posicao, lance);
            let alcanca = parado + ganho + MARGEM_DA_CAPTURA > janela.alfa;
            let defendida = casa_atacada(&posicao.tabuleiro, lance.destino, posicao.vez.oposta());
            todas([alcanca, !todas([risco > ganho, defendida])])
        })
        .collect()
}

/// Com a troca avaliada: fora as que não alcançam `alfa` nem com folga e as que perdem
/// material contando todas as recapturas na casa (v11 R4).
fn sem_as_que_perdem(
    posicao: &Posicao,
    capturas: Vec<Lance>,
    parado: i32,
    janela: Janela,
) -> Vec<Lance> {
    capturas
        .into_iter()
        .filter(|&lance| {
            let (ganho, _) = ganho_e_risco(posicao, lance);
            let alcanca = parado + ganho + MARGEM_DA_CAPTURA > janela.alfa;
            todas([alcanca, troca(posicao, lance) >= 0])
        })
        .collect()
}

/// Quem tem a vez tem alguma peça além do rei e dos peões?
fn tem_pecas(posicao: &Posicao) -> bool {
    posicao.tabuleiro.pecas().any(|(_, peca)| {
        (peca.cor == posicao.vez) & !matches!(peca.tipo, TipoDePeca::Rei | TipoDePeca::Peao)
    })
}

/// Sem lance legal: em xeque é mate, e o mais próximo vale mais; senão, afogamento vale zero.
fn sem_lance(posicao: &Posicao, no: No) -> i32 {
    (no.altura - VALOR_DO_MATE) * i32::from(posicao.em_xeque())
}

/// Aprofunda aos poucos até o orçamento acabar, e vale a última rodada completa (v8 R2 e R3).
#[must_use]
pub fn refletir(posicao: &Posicao, ajustes: Ajustes) -> Reflexao {
    refletir_na_partida(posicao, &[], ajustes)
}

/// Como [`refletir`], conhecendo as posições anteriores da partida (v9 R1).
#[must_use]
pub fn refletir_na_partida(
    posicao: &Posicao,
    anteriores: &[Posicao],
    ajustes: Ajustes,
) -> Reflexao {
    pensar(posicao, anteriores, ajustes, None).0
}

/// Como [`refletir_na_partida`], parando pelo relógio quando há prazo (v11 R1).
#[must_use]
pub fn refletir_no_prazo(
    posicao: &Posicao,
    anteriores: &[Posicao],
    ajustes: Ajustes,
    prazo: Option<Prazo>,
) -> Reflexao {
    pensar(posicao, anteriores, ajustes, prazo).0
}

/// As chaves que contam para a repetição: uma captura ou um lance de peão não voltam atrás,
/// então só as posições desde o último deles podem se repetir.
fn caminho_da_partida(posicao: &Posicao, anteriores: &[Posicao]) -> Vec<u64> {
    let reversiveis = usize::try_from(posicao.contador_dos_50_lances).unwrap_or_default();
    anteriores
        .iter()
        .rev()
        .take(reversiveis)
        .chain(std::iter::once(posicao))
        .map(Posicao::chave)
        .collect()
}

/// A busca inteira: a conclusão e a mente, que ainda sabe contar a sequência prevista.
fn pensar(
    posicao: &Posicao,
    anteriores: &[Posicao],
    ajustes: Ajustes,
    prazo: Option<Prazo>,
) -> (Reflexao, Mente) {
    pensar_com_a_tabela(posicao, anteriores, ajustes, prazo, tabela_nova())
}

/// Uma tabela de posições vazia.
fn tabela_nova() -> Arc<Tabela> {
    Arc::new(Tabela::nova(TAMANHO_DA_TABELA))
}

/// A busca inteira, com a tabela de posições dada: nova, ou a do lance anterior (v43 R1). Com
/// prazo, quem manda é o relógio, e o orçamento não corta (v11 R1).
fn pensar_com_a_tabela(
    posicao: &Posicao,
    anteriores: &[Posicao],
    ajustes: Ajustes,
    prazo: Option<Prazo>,
    tabela: Arc<Tabela>,
) -> (Reflexao, Mente) {
    let mut mente = Mente::com_a_tabela(
        ajustes,
        caminho_da_partida(posicao, anteriores),
        prazo,
        (tabela, Arc::new(AtomicBool::new(false))),
    );
    let dividido = (Arc::clone(&mente.tabela), Arc::clone(&mente.terminou));
    let (reflexao, dos_ajudantes) = thread::scope(|escopo| {
        let ajudantes: Vec<_> = (1..ajustes.nucleos)
            .map(|numero| {
                let caminho = mente.caminho.clone();
                let dividido = (Arc::clone(&dividido.0), Arc::clone(&dividido.1));
                escopo.spawn(move || {
                    let mut ajudante = Mente::ajudante(ajustes, caminho, dividido);
                    aprofundar(&mut ajudante, posicao, numero % 2);
                    ajudante.visitadas
                })
            })
            .collect();
        let reflexao = aprofundar(&mut mente, posicao, 0);
        dividido.1.store(true, Ordering::Relaxed);
        let visitadas = ajudantes
            .into_iter()
            .map(|ajudante| ajudante.join().unwrap_or_default())
            .sum::<u64>();
        (reflexao, visitadas)
    });
    mente.dos_ajudantes = dos_ajudantes;
    (reflexao, mente)
}

/// Aprofunda rodada a rodada; os ajudantes de número ímpar olham um meio-lance a mais (v14 R4).
fn aprofundar(mente: &mut Mente, posicao: &Posicao, a_mais: u8) -> Reflexao {
    let ajustes = mente.ajustes;
    let legais = (ajustes.geracao.lances)(posicao);
    let inicio = (
        legais.clone(),
        Reflexao {
            melhores: legais,
            valor: 0,
            rodadas: 0,
        },
    );
    let fim = (1..=ajustes.rodadas).try_fold(inicio, |(lances, feita), rodada| {
        let (valor, melhores) =
            mente.rodada_com_janela(posicao, &lances, rodada + a_mais, feita.valor);
        let nova = Reflexao {
            melhores,
            valor,
            rodadas: rodada,
        };
        let completa = !mente.esgotou();
        // A rodada interrompida vale se terminou algum lance; o primeiro olhado é sempre o
        // melhor da rodada anterior (v42 R1). Sem nenhum, vale a anterior (v42 R2).
        let aproveitada = todas([ajustes.rodada_incompleta, !nova.melhores.is_empty()]);
        let vale = completa | aproveitada;
        mente.firmar_as_sequencias(vale);
        let resultado = [feita, nova][usize::from(vale)].clone();
        let ordem = primeiro_os_melhores(lances, &resultado.melhores);
        let acabou = !completa | (valor.abs() >= PERTO_DO_MATE);
        [ControlFlow::Continue, ControlFlow::Break][usize::from(acabou)]((ordem, resultado))
    });
    let (ControlFlow::Continue((_, reflexao)) | ControlFlow::Break((_, reflexao))) = fim;
    reflexao
}

impl Mente {
    /// Os lances que a busca espera a partir da posição, seguindo a tabela (até a v28).
    fn sequencia_relida(&self, depois: &Posicao, quantos: usize) -> Vec<Lance> {
        (0..quantos)
            .scan(*depois, |posicao, _| {
                let lance = self.consultar((self.ajustes.geracao.chave)(posicao))?.lance;
                *posicao = posicao.com_lance(lance);
                Some(lance)
            })
            .collect()
    }

    /// A sequência guardada depois do lance da raiz, completada pela tabela se for curta
    /// (v29 R2).
    fn sequencia_guardada(&self, lance: Lance, depois: &Posicao) -> Vec<Lance> {
        let guardada: Vec<Lance> = self
            .sequencias
            .iter()
            .find(|(da_raiz, _)| *da_raiz == lance)
            .map(|(_, sequencia)| sequencia.iter().copied().take(LANCES_CONTADOS).collect())
            .unwrap_or_default();
        let fim = guardada
            .iter()
            .fold(*depois, |posicao, &lance| posicao.com_lance(lance));
        let falta = LANCES_CONTADOS - guardada.len();
        guardada
            .into_iter()
            .chain(self.sequencia_relida(&fim, falta))
            .collect()
    }

    /// A sequência que o painel conta depois do lance escolhido: guardada desde a v29, relida
    /// da tabela antes (v29 R4).
    fn sequencia_do_lance(&self, lance: Lance, depois: &Posicao) -> Vec<Lance> {
        [
            self.sequencia_relida(depois, LANCES_CONTADOS),
            self.sequencia_guardada(lance, depois),
        ][usize::from(self.ajustes.sequencia_guardada)]
        .clone()
    }

    /// Começa uma linha nova nesta altura: a posição ainda não tem sequência (v29 R1).
    fn esquecer_a_linha(&mut self, altura: i32) {
        let lugar = usize::try_from(altura).unwrap_or_default();
        self.linhas.get_mut(lugar).into_iter().for_each(Vec::clear);
    }

    /// O lance melhorou o valor da posição nesta altura: a sequência dela passa a ser ele e a
    /// da posição seguinte (v29 R1).
    fn anotar(&mut self, melhorou: bool, altura: i32, lance: Lance) {
        let lugar = usize::try_from(altura).unwrap_or_default();
        let seguinte = self
            .linhas
            .get(lugar + 1)
            .filter(|_| melhorou)
            .cloned()
            .unwrap_or_default();
        self.linhas
            .get_mut(lugar)
            .filter(|_| melhorou)
            .into_iter()
            .for_each(|linha| *linha = std::iter::once(lance).chain(seguinte.clone()).collect());
    }

    /// Guarda a sequência esperada depois do lance da raiz (v29 R1).
    fn guardar_a_sequencia_da_raiz(&mut self, lance: Lance, altura_do_filho: i32) {
        let lugar = usize::try_from(altura_do_filho).unwrap_or_default();
        let sequencia = self.linhas.get(lugar).cloned().unwrap_or_default();
        self.sequencias_da_rodada.push((lance, sequencia));
    }

    /// Ao fim de uma rodada completa, as sequências dela passam a valer (v29 R1).
    fn firmar_as_sequencias(&mut self, completa: bool) {
        let da_rodada = std::mem::take(&mut self.sequencias_da_rodada);
        let anteriores = std::mem::take(&mut self.sequencias);
        self.sequencias = [anteriores, da_rodada]
            .into_iter()
            .nth(usize::from(completa))
            .unwrap_or_default();
    }
}

/// A rodada seguinte olha primeiro os melhores da anterior (v8 R2).
fn primeiro_os_melhores(mut lances: Vec<Lance>, melhores: &[Lance]) -> Vec<Lance> {
    lances.sort_by_key(|lance| !melhores.contains(lance));
    lances
}

/// A v8: a nota da v7, pensando mais longe.
#[derive(Debug, Clone)]
pub struct PensaMelhor {
    sorteio: Aleatorio,
    olhou: u8,
    valor: i32,
}

impl PensaMelhor {
    /// O jogador, com a semente do sorteio entre lances igualmente bons.
    #[must_use]
    pub const fn com_semente(semente: u64) -> Self {
        Self {
            sorteio: Aleatorio::com_semente(semente),
            olhou: 0,
            valor: 0,
        }
    }
}

impl Jogador for PensaMelhor {
    /// Os lances de maior valor; entre eles, os que mais desenvolvem; o resto é sorteado.
    fn escolher(&mut self, posicao: &Posicao) -> Option<Lance> {
        let reflexao = refletir(posicao, AJUSTES_DA_V8);
        self.olhou = reflexao.rodadas;
        self.valor = reflexao.valor;
        self.sorteio
            .sortear_entre(&que_mais_desenvolvem(posicao, reflexao.melhores))
    }

    /// O que a v7 contava, com até onde ela olhou e a nota dessa busca (v8 R8).
    fn comentar(&self, depois: &Posicao) -> Option<String> {
        Some(format!(
            "{} · {}{} · Olhei {} meios-lances: {}",
            comentario_da_sequencia(depois, CRITERIO_DA_V7),
            descrever_desenvolvimento(depois),
            aviso_de_trocas(depois),
            self.olhou,
            nota_escrita(self.valor)
        ))
    }
}

/// A v9: a busca da v8, conhecendo a partida, e o painel contando essa mesma busca.
#[derive(Debug, Clone)]
pub struct NaoJogaForaAVitoria {
    sorteio: Aleatorio,
    ajustes: Ajustes,
    prazo: Option<Prazo>,
    partida: Vec<Posicao>,
    olhou: u8,
    valor: i32,
    sequencia: Vec<Lance>,
    /// A tabela do lance anterior, com a tabela entre lances (v43 R1).
    tabela: Option<Arc<Tabela>>,
}

impl NaoJogaForaAVitoria {
    /// O jogador, com a semente do sorteio entre lances igualmente bons.
    #[must_use]
    pub const fn com_semente(semente: u64) -> Self {
        Self::com_ajustes(semente, AJUSTES_DA_V9)
    }

    /// O jogador com outra busca ou outra nota, como a da v10.
    #[must_use]
    pub const fn com_ajustes(semente: u64, ajustes: Ajustes) -> Self {
        Self {
            sorteio: Aleatorio::com_semente(semente),
            ajustes,
            prazo: None,
            partida: Vec::new(),
            olhou: 0,
            valor: 0,
            sequencia: Vec::new(),
            tabela: None,
        }
    }

    /// A sequência contada, com o material no fim dela, e a posição final (v9 R4).
    fn sequencia_contada(&self, depois: &Posicao) -> (String, Posicao) {
        let eu = depois.vez.oposta();
        let (narrados, fim) = ROTULOS.iter().zip(&self.sequencia).fold(
            (Vec::new(), *depois),
            |(mut narrados, posicao), (rotulo, &lance)| {
                narrados.push(format!("{rotulo}: {}", descrever(&posicao, lance)));
                (narrados, posicao.com_lance(lance))
            },
        );
        let sequencia = format!(
            "{} · {}",
            narrados.join(" · "),
            descrever_material(&fim.tabuleiro, eu)
        );
        let sem_sequencia = comentario_da_resposta(depois, material_ou_mate);
        (
            [sem_sequencia, sequencia][usize::from(!narrados.is_empty())].clone(),
            fim,
        )
    }
}

impl Jogador for NaoJogaForaAVitoria {
    fn nucleos(&self) -> usize {
        usize::from(self.ajustes.nucleos)
    }

    fn ver_a_partida(&mut self, anteriores: &[Posicao]) {
        self.partida = anteriores.to_vec();
    }

    /// Só quem obedece ao relógio guarda o prazo (v11 R1 e R3).
    fn pensar_ate(&mut self, prazo: Option<Prazo>) {
        self.prazo = prazo.filter(|_| self.ajustes.relogio);
    }

    /// Os lances de maior valor; entre eles, os que mais desenvolvem; o resto é sorteado.
    fn escolher(&mut self, posicao: &Posicao) -> Option<Lance> {
        let tabela = self.tabela.take().unwrap_or_else(tabela_nova);
        self.tabela = self
            .ajustes
            .tabela_entre_lances
            .then(|| Arc::clone(&tabela));
        let (reflexao, mente) = pensar_com_a_tabela(
            posicao,
            &self.partida,
            self.ajustes,
            self.prazo.take(),
            tabela,
        );
        let candidatos = que_mais_desenvolvem(posicao, reflexao.melhores);
        let escolhido = self.sorteio.sortear_entre(&candidatos);
        self.olhou = reflexao.rodadas;
        self.valor = reflexao.valor;
        self.sequencia = escolhido.map_or_else(Vec::new, |lance| {
            mente.sequencia_do_lance(lance, &posicao.com_lance(lance))
        });
        escolhido
    }

    /// A sequência da busca, o material e o aviso de trocas no fim dela, e a nota (v9 R4).
    fn comentar(&self, depois: &Posicao) -> Option<String> {
        let (sequencia, fim) = self.sequencia_contada(depois);
        let a_frente = saldo(&fim.tabuleiro, depois.vez.oposta()) > 0;
        Some(format!(
            "{sequencia} · {}{} · Olhei {} meios-lances: {}",
            descrever_desenvolvimento(depois),
            ["", AVISO_DE_TROCAS][usize::from(a_frente)],
            self.olhou,
            nota_escrita(self.valor)
        ))
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::conhecimento::ataque_duplo::valor_do_lance_com;
    use crate::conhecimento::pacote::{CRITERIO_DA_V7, PERTO_DO_MATE};
    use crate::jogador::Relogio;
    use crate::regras::cor::Cor;

    type Erro = Box<dyn std::error::Error>;

    // v20 R4: a v20 gera os lances pelo gerador rápido; a v19 e as anteriores, pelo das regras.
    // Os dois dão os mesmos lances, em ordens diferentes, e a ordem mostra quem gerou.
    #[test]
    fn cada_versao_gera_os_lances_do_seu_jeito() {
        let inicial = Posicao::inicial();
        let gerados = |ajustes: Ajustes| {
            let geracao = ajustes.geracao;
            [(geracao.lances)(&inicial), (geracao.capturas)(&inicial)]
        };
        let tem_lance = |ajustes: Ajustes| (ajustes.geracao.tem_lance)(&inicial);

        let da_v20 = gerados(AJUSTES_DA_V20);
        let das_regras = gerados(crate::conhecimento::nota_rapida::AJUSTES_DA_V19);

        assert_eq!(da_v20, [inicial.lances_rapidos(), Vec::new()]);
        assert_eq!(das_regras, [inicial.lances_legais(), Vec::new()]);
        assert_ne!(da_v20[0], das_regras[0]);
        assert_eq!(gerados(AJUSTES_DA_V8), das_regras);
        assert!(tem_lance(AJUSTES_DA_V20) && tem_lance(AJUSTES_DA_V8));
    }

    /// A v22 com um núcleo e um orçamento pequeno, para a busca ser sempre a mesma.
    const V22_DE_UM_NUCLEO: Ajustes = Ajustes {
        orcamento: 30_000,
        nucleos: 1,
        ..AJUSTES_DA_V22
    };

    /// As posições calmas, o lance 9 da v7 e uma posição cheia de táticas.
    fn posicoes_variadas() -> Result<Vec<Posicao>, Erro> {
        let kiwipete = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
        POSICOES
            .iter()
            .chain([&LANCE_9, &kiwipete])
            .map(|fen| Ok(Posicao::de_fen(fen)?))
            .collect()
    }

    /// A busca de um núcleo da v22, guardando a sequência de cada lance (v29).
    const COM_A_SEQUENCIA: Ajustes = Ajustes {
        sequencia_guardada: true,
        ..V22_DE_UM_NUCLEO
    };

    /// Cada lance da sequência é legal na posição em que é jogado.
    fn sequencia_legal(inicio: &Posicao, sequencia: &[Lance]) -> bool {
        sequencia
            .iter()
            .try_fold(*inicio, |posicao, &lance| {
                (COM_A_SEQUENCIA.geracao.lances)(&posicao)
                    .contains(&lance)
                    .then(|| posicao.com_lance(lance))
            })
            .is_some()
    }

    // v29 R1: depois da busca, cada um dos melhores lances tem a sequência que ela espera
    // depois dele, com os 3 meios-lances que o painel conta, todos legais.
    #[test]
    fn a_busca_guarda_a_sequencia_de_cada_lance() -> Result<(), Erro> {
        let posicao = Posicao::de_fen(POSICOES[0])?;

        let (reflexao, mente) = pensar(&posicao, &[], COM_A_SEQUENCIA, None);

        assert_ne!(reflexao.melhores, Vec::<Lance>::new());
        assert!(reflexao.melhores.iter().all(|&lance| {
            let depois = posicao.com_lance(lance);
            let sequencia = mente.sequencia_guardada(lance, &depois);
            sequencia.len() == LANCES_CONTADOS && sequencia_legal(&depois, &sequencia)
        }));
        Ok(())
    }

    // v29 R2: com a tabela apagada depois da busca, a sequência guardada continua inteira; a
    // relida da tabela (o jeito até a v28) some, que era o defeito da issue #50.
    #[test]
    fn a_sequencia_guardada_nao_depende_da_tabela() -> Result<(), Erro> {
        let posicao = Posicao::de_fen(POSICOES[0])?;
        let (reflexao, mut mente) = pensar(&posicao, &[], COM_A_SEQUENCIA, None);
        let lance = *reflexao.melhores.first().ok_or("sem lance")?;
        let depois = posicao.com_lance(lance);
        let antes = mente.sequencia_do_lance(lance, &depois);

        mente.tabela = Arc::new(Tabela::nova(TAMANHO_DA_TABELA));

        assert_eq!(mente.sequencia_do_lance(lance, &depois), antes);
        assert_eq!(antes.len(), LANCES_CONTADOS);
        mente.ajustes.sequencia_guardada = false;
        assert_eq!(
            mente.sequencia_do_lance(lance, &depois),
            Vec::<Lance>::new()
        );
        Ok(())
    }

    // v29 R2: uma sequência guardada curta é completada pela tabela até os 3 meios-lances.
    #[test]
    fn a_sequencia_curta_e_completada_pela_tabela() -> Result<(), Erro> {
        let posicao = Posicao::de_fen(POSICOES[0])?;
        let (reflexao, mut mente) = pensar(&posicao, &[], COM_A_SEQUENCIA, None);
        let lance = *reflexao.melhores.first().ok_or("sem lance")?;
        let depois = posicao.com_lance(lance);
        let inteira = mente.sequencia_guardada(lance, &depois);
        let primeiro = *inteira.first().ok_or("sem sequência")?;

        mente.sequencias = vec![(lance, vec![primeiro])];
        let completada = mente.sequencia_guardada(lance, &depois);

        assert_eq!(completada.len(), LANCES_CONTADOS);
        assert_eq!(completada.first(), Some(&primeiro));
        assert!(sequencia_legal(&depois, &completada));
        Ok(())
    }

    // v29 R3: guardar a sequência não muda nenhuma escolha, valor ou rodada.
    #[test]
    fn guardar_a_sequencia_nao_muda_a_escolha() -> Result<(), Erro> {
        let posicoes = posicoes_variadas()?;

        let com: Vec<_> = posicoes
            .iter()
            .map(|posicao| refletir(posicao, COM_A_SEQUENCIA))
            .collect();
        let sem: Vec<_> = posicoes
            .iter()
            .map(|posicao| refletir(posicao, V22_DE_UM_NUCLEO))
            .collect();

        assert_eq!(com, sem);
        Ok(())
    }

    // v22 R1: com as notas guardadas, a busca dá o mesmo valor e o mesmo lance.
    #[test]
    fn guardar_as_notas_nao_muda_a_escolha() -> Result<(), Erro> {
        let sem_guardar = Ajustes {
            notas_guardadas: 0,
            ..V22_DE_UM_NUCLEO
        };
        let posicoes = posicoes_variadas()?;

        let com: Vec<_> = posicoes
            .iter()
            .map(|posicao| refletir(posicao, V22_DE_UM_NUCLEO))
            .collect();
        let sem: Vec<_> = posicoes
            .iter()
            .map(|posicao| refletir(posicao, sem_guardar))
            .collect();

        assert_eq!(com, sem);
        Ok(())
    }

    // v23 R2: com a geração conferida e a ordenação de uma vez, a busca dá o mesmo valor e o
    // mesmo lance que a da v22.
    #[test]
    fn ordenar_de_uma_vez_nao_muda_a_escolha() -> Result<(), Erro> {
        let v23 = Ajustes {
            orcamento: V22_DE_UM_NUCLEO.orcamento,
            nucleos: 1,
            ..AJUSTES_DA_V23
        };
        let em_xeque = "r1bqkb1r/pppp1Bpp/2n2n2/4p3/4P3/5N2/PPPP1PPP/RNBQK2R b KQkq - 0 4";
        let mut posicoes = posicoes_variadas()?;
        posicoes.push(Posicao::de_fen(em_xeque)?);

        let da_v23: Vec<_> = posicoes
            .iter()
            .map(|posicao| refletir(posicao, v23))
            .collect();
        let da_v22: Vec<_> = posicoes
            .iter()
            .map(|posicao| refletir(posicao, V22_DE_UM_NUCLEO))
            .collect();

        assert_eq!(da_v23, da_v22);
        Ok(())
    }

    /// Quantas notas a nota contada calculou: só o teste da v22 R2 a usa.
    static NOTAS_CONTADAS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

    /// A nota da v21, contando cada vez que é calculada.
    fn nota_contada(posicao: &Posicao, eu: Cor) -> i32 {
        NOTAS_CONTADAS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        crate::conhecimento::nota_em_bloco::nota_da_v21(posicao, eu)
    }

    // v22 R2: com as notas guardadas, a mesma busca calcula menos notas.
    #[test]
    fn guardar_as_notas_evita_contas_repetidas() -> Result<(), Erro> {
        let contando = Ajustes {
            avaliacao: nota_contada,
            ..V22_DE_UM_NUCLEO
        };
        let sem_guardar = Ajustes {
            notas_guardadas: 0,
            ..contando
        };
        let posicoes = posicoes_variadas()?;
        let contar = |ajustes: Ajustes| {
            NOTAS_CONTADAS.store(0, std::sync::atomic::Ordering::Relaxed);
            let reflexoes: Vec<Reflexao> = posicoes
                .iter()
                .map(|posicao| refletir(posicao, ajustes))
                .collect();
            assert_eq!(reflexoes.len(), posicoes.len());
            NOTAS_CONTADAS.load(std::sync::atomic::Ordering::Relaxed)
        };

        let com = contar(contando);
        let sem = contar(sem_guardar);

        assert!(com * 10 < sem * 9, "{com} notas com a tabela, {sem} sem");
        Ok(())
    }

    /// Busca completa até a rodada dada, sem limite de posições, sem prolongar e sem podar.
    const ATE_A_RODADA_4: Ajustes = Ajustes {
        orcamento: u64::MAX,
        rodadas: 4,
        extensoes: 0,
        tabela: true,
        poda: false,
        repeticao: false,
        avaliacao: nota,
        relogio: false,
        troca: false,
        aspiracao: false,
        contra_ataque: false,
        passe_a_partir_de: RESTANTES_PARA_PODAR,
        tabela_funda: false,
        nucleos: 1,
        geracao: GERACAO_DAS_REGRAS,
        notas_guardadas: 0,
        ordem: ORDEM_EM_DOIS_PASSOS,
        sequencia_guardada: false,
        rodada_incompleta: false,
        tabela_entre_lances: false,
        sem_repetir_a_conta: false,
        passe_maior: false,
        capturas_sem_afogamento: false,
        ordem_aos_poucos: false,
    };

    /// Posições calmas e com trocas, sem mate à vista.
    const POSICOES: [&str; 3] = [
        "r1bqkbnr/pppp1ppp/2n5/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq - 2 3",
        "r3k3/5ppp/5n2/1N6/8/8/5PPP/5RK1 w - - 0 1",
        "4k3/pp3ppp/8/3n4/3P4/2N5/PP3PPP/4K3 b - - 0 1",
    ];

    /// A posição do lance 9 da partida da v7 contra o nível 20.
    const LANCE_9: &str = "r1bq1rk1/pp3ppp/n3pb2/2Pp4/8/2NQ1N2/PPP1PPPP/2KR1B1R w - - 3 9";

    /// Duas torres em escada: mate em 3 lances, todos de xeque.
    const ESCADA: &str = "8/8/6k1/R7/8/8/8/1R2K3 w - - 0 1";

    fn lance(texto: &str) -> Result<Lance, Erro> {
        Ok(Lance::de_texto(texto)?)
    }

    fn valor_da_v7(posicao: &Posicao) -> Option<i32> {
        posicao
            .lances_legais()
            .into_iter()
            .map(|lance| valor_do_lance_com(posicao, lance, CRITERIO_DA_V7))
            .max()
    }

    // v8 R2: aprofundar aos poucos chega ao mesmo valor da busca direta da v7.
    #[test]
    fn aprofundar_aos_poucos_nao_muda_o_valor() -> Result<(), Erro> {
        let posicoes = POSICOES
            .iter()
            .map(|fen| Posicao::de_fen(fen))
            .collect::<Result<Vec<_>, _>>()?;

        let valores: Vec<_> = posicoes
            .iter()
            .map(|posicao| Some(refletir(posicao, ATE_A_RODADA_4).valor))
            .collect();

        let da_v7: Vec<_> = posicoes.iter().map(valor_da_v7).collect();
        assert_eq!(valores, da_v7);
        Ok(())
    }

    // v8 R3: sem relógio, a mesma busca dá sempre o mesmo lance.
    #[test]
    fn o_mesmo_orcamento_da_o_mesmo_lance() -> Result<(), Erro> {
        let posicao = Posicao::de_fen(POSICOES[0])?;
        let ajustes = Ajustes {
            orcamento: 20_000,
            ..AJUSTES_DA_V8
        };

        let primeira = refletir(&posicao, ajustes);
        let segunda = refletir(&posicao, ajustes);

        assert_eq!(primeira.melhores, segunda.melhores);
        assert_eq!(primeira.rodadas, segunda.rodadas);
        Ok(())
    }

    // v8 R3: mesmo sem completar nenhuma rodada, ela tem um lance para jogar.
    #[test]
    fn com_orcamento_minimo_ainda_joga() {
        let posicao = Posicao::inicial();
        let ajustes = Ajustes {
            orcamento: 1,
            ..AJUSTES_DA_V8
        };

        let reflexao = refletir(&posicao, ajustes);

        assert_eq!(reflexao.melhores, posicao.lances_legais());
        assert_eq!(reflexao.rodadas, 0);
    }

    // v8 R4: guardar o que já foi calculado não muda o resultado.
    #[test]
    fn a_tabela_nao_muda_o_valor() -> Result<(), Erro> {
        let sem_tabela = Ajustes {
            tabela: false,
            ..ATE_A_RODADA_4
        };

        let posicoes = POSICOES
            .iter()
            .map(|fen| Posicao::de_fen(fen))
            .collect::<Result<Vec<_>, _>>()?;

        let com: Vec<_> = posicoes
            .iter()
            .map(|posicao| refletir(posicao, ATE_A_RODADA_4))
            .collect();
        let sem: Vec<_> = posicoes
            .iter()
            .map(|posicao| refletir(posicao, sem_tabela))
            .collect();

        assert_eq!(com, sem);
        Ok(())
    }

    // v8 R5: em xeque, a busca olha um meio-lance a mais e acha o mate além do horizonte.
    #[test]
    fn o_xeque_prolonga_a_busca() -> Result<(), Erro> {
        let posicao = Posicao::de_fen(ESCADA)?;
        let prolongando = Ajustes {
            extensoes: 4,
            ..ATE_A_RODADA_4
        };

        assert!(refletir(&posicao, ATE_A_RODADA_4).valor < PERTO_DO_MATE);
        assert!(refletir(&posicao, prolongando).valor >= PERTO_DO_MATE);
        Ok(())
    }

    // v8 R9: com o mesmo orçamento, podar deixa olhar mais longe.
    #[test]
    fn podar_olha_mais_longe() -> Result<(), Erro> {
        let posicao = Posicao::de_fen(LANCE_9)?;
        let com_poda = Ajustes {
            orcamento: 100_000,
            ..AJUSTES_DA_V8
        };
        let sem_poda = Ajustes {
            poda: false,
            ..com_poda
        };

        assert!(refletir(&posicao, com_poda).rodadas > refletir(&posicao, sem_poda).rodadas);
        Ok(())
    }

    // v8 R9: sem peças além dos peões, passar a vez engana (zugzwang): ela não passa.
    #[test]
    fn so_com_peoes_nao_passa_a_vez() -> Result<(), Erro> {
        // Quem joga precisa sair da frente do peão: as pretas perdem por ter de jogar.
        let oposicao = Posicao::de_fen("8/8/8/3k4/3P4/3K4/8/8 b - - 0 1")?;
        let ajustes = Ajustes {
            rodadas: 8,
            orcamento: u64::MAX,
            ..AJUSTES_DA_V8
        };
        let exata = Ajustes {
            poda: false,
            ..ajustes
        };

        assert_eq!(
            refletir(&oposicao, ajustes).valor.signum(),
            refletir(&oposicao, exata).valor.signum()
        );
        Ok(())
    }

    // v8 R6: com o orçamento padrão, olha 6 meios-lances e não repete o Db5 da partida.
    #[test]
    fn nao_repete_a_dama_em_b5() -> Result<(), Erro> {
        let posicao = Posicao::de_fen(LANCE_9)?;

        let reflexao = refletir(&posicao, AJUSTES_DA_V8);

        assert!(reflexao.rodadas >= 6, "{}", reflexao.rodadas);
        assert!(!reflexao.melhores.contains(&lance("d3b5")?));
        Ok(())
    }

    fn escolha(fen: &str) -> Result<Option<Lance>, Erro> {
        Ok(PensaMelhor::com_semente(1).escolher(&Posicao::de_fen(fen)?))
    }

    // v8 R7: o que a v7 sabia continua valendo.
    #[test]
    fn continua_sabendo_o_que_a_v7_sabia() -> Result<(), Erro> {
        let diagrama_10 = "r3k3/5ppp/5n2/1N6/8/8/5PPP/5RK1 w - - 0 1";
        let mate_em_um = "7k/8/6K1/8/8/8/8/Q7 w - - 0 1";
        let antes_do_mate_do_louco =
            "rnbqkbnr/pppp1ppp/8/4p3/8/5P2/PPPPP1PP/RNBQKBNR w KQkq e6 0 2";
        let depois_de_cf3_cf6 = "rnbqkb1r/pppppppp/5n2/8/8/5N2/PPPPPPPP/RNBQKB1R w KQkq - 2 2";
        let sem_plano = [Some(lance("b1a3")?), Some(lance("h1g1")?)];

        assert_eq!(escolha(diagrama_10)?, Some(lance("b5c7")?));
        assert_eq!(escolha(mate_em_um)?, Some(lance("a1a8")?));
        assert_ne!(escolha(antes_do_mate_do_louco)?, Some(lance("g2g4")?));
        assert!(!sem_plano.contains(&escolha(depois_de_cf3_cf6)?));
        Ok(())
    }

    #[test]
    fn sem_lance_legal_nao_joga() -> Result<(), Erro> {
        assert_eq!(escolha("7k/6Q1/6K1/8/8/8/8/8 b - - 0 1")?, None);
        assert_eq!(escolha("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1")?, None);
        Ok(())
    }

    // Afogar não é mate: vale zero, dentro da busca e nas capturas até o fim.
    #[test]
    fn nao_afoga_quem_esta_perdendo() -> Result<(), Erro> {
        let quase_afogado = Posicao::de_fen("7k/8/5K2/6Q1/8/8/8/8 w - - 0 1")?;

        let reflexao = refletir(&quase_afogado, AJUSTES_DA_V8);

        assert!(reflexao.valor >= PERTO_DO_MATE, "{}", reflexao.valor);
        assert!(!reflexao.melhores.contains(&lance("g5g6")?));
        Ok(())
    }

    /// Como a v9 busca, até a rodada dada.
    const COM_A_PARTIDA: Ajustes = Ajustes {
        rodadas: 5,
        repeticao: true,
        ..ATE_A_RODADA_4
    };

    // v9 R1: à frente, ela troca o lance que repetiria a posição.
    #[test]
    fn a_frente_nao_repete_a_posicao() -> Result<(), Erro> {
        let posicao = Posicao::de_fen("7k/8/8/8/8/8/8/KQ6 w - - 10 40")?;
        let sem_partida = refletir(&posicao, COM_A_PARTIDA);
        let preferido = *sem_partida.melhores.first().ok_or("sem lance")?;
        let ja_vista = [posicao.com_lance(preferido)];

        let reflexao = refletir_na_partida(&posicao, &ja_vista, COM_A_PARTIDA);

        assert!(!reflexao.melhores.contains(&preferido));
        assert!(reflexao.valor > 0);
        Ok(())
    }

    // v9 R1: atrás, repetir é o melhor que ela tem.
    #[test]
    fn atras_aceita_repetir_a_posicao() -> Result<(), Erro> {
        let posicao = Posicao::de_fen("2q4k/8/8/8/8/8/8/KR6 w - - 10 40")?;
        let repete = lance("b1b2")?;
        let ja_vista = [posicao.com_lance(repete)];

        let reflexao = refletir_na_partida(&posicao, &ja_vista, COM_A_PARTIDA);

        assert_eq!(reflexao.valor, 0);
        assert_eq!(reflexao.melhores, [repete]);
        Ok(())
    }

    // v9 R2: com o contador no fim, a vantagem não vale nada.
    #[test]
    fn a_regra_dos_50_lances_empata() -> Result<(), Erro> {
        let posicao = Posicao::de_fen("7k/8/8/8/8/8/8/KQ6 w - - 99 90")?;

        assert_eq!(refletir(&posicao, COM_A_PARTIDA).valor, 0);
        Ok(())
    }

    // v9 R5: o que a v8 sabia continua valendo.
    #[test]
    fn continua_sabendo_o_que_a_v8_sabia() -> Result<(), Erro> {
        let diagrama_10 = Posicao::de_fen("r3k3/5ppp/5n2/1N6/8/8/5PPP/5RK1 w - - 0 1")?;
        let mate_em_um = Posicao::de_fen("7k/8/6K1/8/8/8/8/Q7 w - - 0 1")?;
        let mut jogador = NaoJogaForaAVitoria::com_semente(1);

        assert_eq!(jogador.escolher(&diagrama_10), Some(lance("b5c7")?));
        assert_eq!(jogador.escolher(&mate_em_um), Some(lance("a1a8")?));
        Ok(())
    }

    // v9 R1 e R3: o jogador usa a partida que recebeu.
    #[test]
    fn o_jogador_evita_a_posicao_que_viu_na_partida() -> Result<(), Erro> {
        let posicao = Posicao::de_fen("7k/8/8/8/8/8/8/KQ6 w - - 10 40")?;
        let mut sem_partida = NaoJogaForaAVitoria::com_semente(1);
        let preferido = sem_partida.escolher(&posicao).ok_or("sem lance")?;
        let mut jogador = NaoJogaForaAVitoria::com_semente(1);

        jogador.ver_a_partida(&[posicao.com_lance(preferido)]);

        assert_ne!(jogador.escolher(&posicao), Some(preferido));
        Ok(())
    }

    // v9 R4: a sequência contada é a da busca que escolheu o lance.
    #[test]
    fn comenta_a_sequencia_da_busca() -> Result<(), Erro> {
        let posicao = Posicao::de_fen(POSICOES[0])?;
        let mut jogador = NaoJogaForaAVitoria::com_semente(1);

        let escolhido = jogador.escolher(&posicao).ok_or("sem lance")?;
        let comentario = jogador
            .comentar(&posicao.com_lance(escolhido))
            .ok_or("sem comentário")?;

        assert!(comentario.starts_with("Espero: "), "{comentario}");
        assert!(comentario.contains(" · Material: eu "), "{comentario}");
        assert!(comentario.contains(" · Olhei "), "{comentario}");
        Ok(())
    }

    // v9 R4: o aviso de trocas depende do material no fim da sequência.
    #[test]
    fn so_avisa_as_trocas_se_termina_a_frente() -> Result<(), Erro> {
        let a_frente = Posicao::de_fen("4k3/8/8/8/8/8/P7/4K3 w - - 0 1")?;
        let atras = Posicao::de_fen("4k3/p7/8/8/8/8/8/4K3 w - - 0 1")?;
        let comentario = |posicao: &Posicao| {
            let mut jogador = NaoJogaForaAVitoria::com_semente(1);
            let escolhido = jogador.escolher(posicao)?;
            jogador.comentar(&posicao.com_lance(escolhido))
        };

        assert!(comentario(&a_frente).is_some_and(|texto| texto.contains("À frente")));
        assert!(comentario(&atras).is_some_and(|texto| !texto.contains("À frente")));
        Ok(())
    }

    // Sem nada calculado, ela só diz por que não há resposta.
    #[test]
    fn sem_sequencia_comenta_a_posicao() -> Result<(), Erro> {
        let mate = Posicao::de_fen("Q6k/8/6K1/8/8/8/8/8 b - - 0 1")?;

        let comentario = NaoJogaForaAVitoria::com_semente(1).comentar(&mate);

        assert!(comentario.is_some_and(|texto| texto.starts_with("Xeque-mate")));
        Ok(())
    }

    /// Um relógio de mentira: cada consulta adianta um milissegundo.
    struct RelogioDeMentira(std::cell::Cell<u64>);

    impl Relogio for RelogioDeMentira {
        fn milissegundos(&self) -> u64 {
            let agora = self.0.get();
            self.0.set(agora + 1);
            agora
        }
    }

    fn prazo_de(milissegundos: u64) -> Prazo {
        Prazo {
            relogio: std::rc::Rc::new(RelogioDeMentira(std::cell::Cell::new(0))),
            ate: milissegundos,
        }
    }

    // v11 R1 e R2: com prazo, ela para quando o relógio passa dele, com a última rodada completa.
    #[test]
    fn para_quando_o_prazo_acaba() -> Result<(), Erro> {
        let posicao = Posicao::de_fen(POSICOES[0])?;

        let com_prazo = refletir_no_prazo(&posicao, &[], AJUSTES_DA_V9, Some(prazo_de(3)));
        let sem_prazo = refletir(&posicao, AJUSTES_DA_V9);

        assert!(
            com_prazo.rodadas < sem_prazo.rodadas,
            "{}",
            com_prazo.rodadas
        );
        assert_ne!(com_prazo.melhores.len(), 0);
        Ok(())
    }

    // v11 R1: sem prazo, vale o orçamento de posições, como na régua.
    #[test]
    fn sem_prazo_vale_o_orcamento() -> Result<(), Erro> {
        let posicao = Posicao::de_fen(POSICOES[1])?;
        let ajustes = Ajustes {
            orcamento: 30_000,
            ..AJUSTES_DA_V9
        };

        assert_eq!(
            refletir_no_prazo(&posicao, &[], ajustes, None),
            refletir(&posicao, ajustes)
        );
        Ok(())
    }

    // v11 R1: com prazo e tempo de sobra, o orçamento não corta a busca.
    #[test]
    fn com_prazo_o_orcamento_nao_corta() -> Result<(), Erro> {
        let posicao = Posicao::de_fen(POSICOES[1])?;
        let pouco = Ajustes {
            orcamento: 1,
            ..AJUSTES_DA_V9
        };

        let reflexao = refletir_no_prazo(&posicao, &[], pouco, Some(prazo_de(2)));

        assert!(reflexao.rodadas >= 1);
        Ok(())
    }

    // v11 R3: o jogador da v10 ignora o relógio; o da v11 obedece.
    #[test]
    fn a_v10_nao_obedece_ao_relogio() -> Result<(), Erro> {
        let posicao = Posicao::de_fen(POSICOES[0])?;
        let olhou = |ajustes: Ajustes| {
            let mut jogador = NaoJogaForaAVitoria::com_ajustes(1, ajustes);
            jogador.pensar_ate(Some(prazo_de(3)));
            jogador.escolher(&posicao);
            jogador.olhou
        };
        let obediente = Ajustes {
            relogio: true,
            ..AJUSTES_DA_V9
        };

        assert!(olhou(obediente) < olhou(AJUSTES_DA_V9));
        Ok(())
    }

    // v11 R5 e R6: a janela estreita e o contra-ataque só mudam a velocidade, nunca a escolha.
    #[test]
    fn a_janela_e_o_contra_ataque_nao_mudam_a_escolha() -> Result<(), Erro> {
        let com_tudo = Ajustes {
            aspiracao: true,
            contra_ataque: true,
            ..ATE_A_RODADA_4
        };
        let posicoes = POSICOES
            .iter()
            .map(|fen| Posicao::de_fen(fen))
            .collect::<Result<Vec<_>, _>>()?;

        let exatas: Vec<_> = posicoes
            .iter()
            .map(|p| refletir(p, ATE_A_RODADA_4))
            .collect();
        let mais_rapidas: Vec<_> = posicoes.iter().map(|p| refletir(p, com_tudo)).collect();

        assert_eq!(exatas, mais_rapidas);
        Ok(())
    }

    // v8 R8: o painel conta até onde ela olhou e a nota dessa busca.
    #[test]
    fn comenta_ate_onde_olhou() -> Result<(), Erro> {
        let posicao = Posicao::de_fen(POSICOES[0])?;
        let mut jogador = PensaMelhor::com_semente(1);

        let escolhido = jogador.escolher(&posicao).ok_or("sem lance")?;
        let comentario = jogador
            .comentar(&posicao.com_lance(escolhido))
            .ok_or("sem comentário")?;

        assert!(comentario.contains(" · Olhei "), "{comentario}");
        assert!(comentario.contains(" meios-lances: Nota: "), "{comentario}");
        Ok(())
    }

    // v14 R3: com a tabela funda, a mesma rodada custa menos posições.
    #[test]
    fn a_tabela_funda_economiza_posicoes() -> Result<(), Erro> {
        let ate_a_rodada_6 = |tabela_funda| Ajustes {
            orcamento: u64::MAX,
            rodadas: 6,
            tabela_funda,
            nucleos: 1,
            ..crate::conhecimento::rei_seguro::AJUSTES_DA_V13
        };
        let visitadas = |fen, tabela_funda| -> Result<u64, Erro> {
            let posicao = Posicao::de_fen(fen)?;
            Ok(pensar(&posicao, &[], ate_a_rodada_6(tabela_funda), None)
                .1
                .visitadas)
        };

        let rasa = (visitadas(LANCE_9, false)?, visitadas(POSICOES[0], false)?);
        let funda = (visitadas(LANCE_9, true)?, visitadas(POSICOES[0], true)?);

        assert!(
            funda.0 < rasa.0 && funda.1 < rasa.1,
            "rasa {rasa:?}, funda {funda:?}"
        );
        Ok(())
    }

    // v14 R4: com quatro núcleos, os ajudantes também pensam; com um, não há ajudante.
    #[test]
    fn os_ajudantes_pensam_junto() -> Result<(), Erro> {
        let posicao = Posicao::de_fen(LANCE_9)?;
        let com = |nucleos| Ajustes {
            orcamento: 20_000,
            nucleos,
            ..crate::conhecimento::nucleos::AJUSTES_DA_V14
        };

        let sozinha = pensar(&posicao, &[], com(1), None).1.dos_ajudantes;
        let com_ajudantes = pensar(&posicao, &[], com(4), None).1.dos_ajudantes;

        assert_eq!(sozinha, 0);
        assert!(com_ajudantes > 0);
        Ok(())
    }

    /// A v22 de um núcleo aproveitando a rodada incompleta (v42 R1).
    const COM_A_RODADA_INCOMPLETA: Ajustes = Ajustes {
        rodada_incompleta: true,
        ..V22_DE_UM_NUCLEO
    };

    // v42 R1: com o mesmo orçamento, a rodada interrompida vale quando já terminou algum lance;
    // então a busca conclui na rodada seguinte à última completa, nunca além dela.
    #[test]
    fn a_rodada_incompleta_vale_com_algum_lance_terminado() -> Result<(), Erro> {
        let posicao = Posicao::de_fen(POSICOES[0])?;
        let com = |orcamento| Ajustes {
            orcamento,
            ..COM_A_RODADA_INCOMPLETA
        };
        let sem = |orcamento| Ajustes {
            rodada_incompleta: false,
            ..com(orcamento)
        };

        let rodadas: Vec<[u8; 2]> = (1..=12)
            .map(|passo| passo * 2_500)
            .map(|orcamento| {
                [
                    refletir(&posicao, com(orcamento)).rodadas,
                    refletir(&posicao, sem(orcamento)).rodadas,
                ]
            })
            .collect();

        assert!(
            rodadas
                .iter()
                .all(|&[com, sem]| com == sem || com == sem + 1)
        );
        assert!(rodadas.iter().any(|&[com, sem]| com == sem + 1));
        Ok(())
    }

    // v42 R1: um lance interrompido não conta. Aqui as pretas só têm o rei contra dama e torre:
    // todo lance terminado vale muito pouco, e um interrompido valeria zero.
    #[test]
    fn o_lance_interrompido_nao_conta() -> Result<(), Erro> {
        let posicao = Posicao::de_fen("4k3/8/8/8/8/8/3QR3/4K3 b - - 0 1")?;

        let reflexoes: Vec<Reflexao> = (1..=60)
            .map(|passo| Ajustes {
                orcamento: passo * 50,
                ..COM_A_RODADA_INCOMPLETA
            })
            .map(|ajustes| refletir(&posicao, ajustes))
            .collect();

        assert!(reflexoes.iter().any(|reflexao| reflexao.rodadas > 0));
        assert!(
            reflexoes
                .iter()
                .all(|reflexao| reflexao.rodadas == 0 || reflexao.valor < -500)
        );
        Ok(())
    }

    // v42 R2: sem nenhum lance terminado, vale a última rodada completa: aqui, nenhuma.
    #[test]
    fn sem_nenhum_lance_terminado_vale_a_rodada_anterior() {
        let posicao = Posicao::inicial();
        let ajustes = Ajustes {
            orcamento: 1,
            ..COM_A_RODADA_INCOMPLETA
        };

        let reflexao = refletir(&posicao, ajustes);

        assert_eq!(
            reflexao.melhores,
            (COM_A_RODADA_INCOMPLETA.geracao.lances)(&posicao)
        );
        assert_eq!(reflexao.rodadas, 0);
    }

    // v43 R1: com a tabela entre lances, pensar de novo na mesma posição, com o mesmo
    // orçamento, chega mais fundo; sem ela, chega ao mesmo lugar.
    #[test]
    fn a_tabela_passa_de_um_lance_para_o_seguinte() -> Result<(), Erro> {
        let posicao = Posicao::de_fen(POSICOES[0])?;
        let duas_vezes = |tabela_entre_lances| {
            let mut jogador = NaoJogaForaAVitoria::com_ajustes(
                0,
                Ajustes {
                    tabela_entre_lances,
                    ..V22_DE_UM_NUCLEO
                },
            );
            jogador.escolher(&posicao);
            let primeira = jogador.olhou;
            jogador.escolher(&posicao);
            [primeira, jogador.olhou]
        };

        let [primeira, segunda] = duas_vezes(true);
        let [sem_primeira, sem_segunda] = duas_vezes(false);

        assert!(segunda > primeira);
        assert_eq!(sem_segunda, sem_primeira);
        Ok(())
    }

    // v43 R2: sem as podas, não repetir a conta dá o mesmo valor e os mesmos melhores lances,
    // visitando menos posições.
    #[test]
    fn nao_repetir_a_conta_da_o_mesmo_valor_com_menos_posicoes() -> Result<(), Erro> {
        let posicoes = POSICOES
            .iter()
            .chain([&LANCE_9])
            .map(|fen| Posicao::de_fen(fen))
            .collect::<Result<Vec<_>, _>>()?;
        let pensar_com = |sem_repetir_a_conta| {
            let ajustes = Ajustes {
                sem_repetir_a_conta,
                ..ATE_A_RODADA_4
            };
            posicoes
                .iter()
                .map(|posicao| {
                    let (reflexao, mente) = pensar(posicao, &[], ajustes, None);
                    (reflexao, mente.visitadas)
                })
                .unzip::<_, _, Vec<_>, Vec<_>>()
        };

        let (com, visitadas_com) = pensar_com(true);
        let (sem, visitadas_sem) = pensar_com(false);

        assert_eq!(com, sem);
        assert!(visitadas_com.iter().sum::<u64>() < visitadas_sem.iter().sum::<u64>());
        Ok(())
    }

    // v43 R3: o passe maior olha um meio-lance a menos para cada 4 que faltavam.
    #[test]
    fn o_passe_maior_corta_mais_quando_falta_muito() {
        let no = |restantes| No {
            restantes,
            altura: 1,
            extensoes: 0,
            pode_passar: true,
            anterior: None,
        };
        let depois = |restantes, maior| no(restantes).depois_do_passe(maior).restantes;

        assert_eq!([depois(8, false), depois(8, true)], [5, 3]);
        assert_eq!([depois(12, false), depois(12, true)], [9, 6]);
        assert_eq!([depois(3, false), depois(3, true)], [0, 0]);
    }

    // v43 R4: nas capturas até o fim, o afogado vale a nota parada, e não zero.
    #[test]
    fn nas_capturas_o_afogamento_nao_e_conferido() -> Result<(), Erro> {
        let afogado = Posicao::de_fen("k7/2Q5/1K6/8/8/8/8/8 b - - 0 1")?;
        let no = No {
            restantes: 0,
            altura: 1,
            extensoes: 0,
            pode_passar: false,
            anterior: None,
        };
        let janela = Janela {
            alfa: -INFINITO,
            beta: INFINITO,
        };
        let nas_capturas = |capturas_sem_afogamento| {
            let ajustes = Ajustes {
                capturas_sem_afogamento,
                ..V22_DE_UM_NUCLEO
            };
            let mut mente = Mente::com_a_tabela(
                ajustes,
                Vec::new(),
                None,
                (
                    Arc::new(Tabela::nova(LUGARES_DE_TESTE)),
                    Arc::new(AtomicBool::new(false)),
                ),
            );
            (mente.capturas(&afogado, no, janela), mente.nota(&afogado))
        };

        let (sem_conferir, nota) = nas_capturas(true);
        let (conferindo, _) = nas_capturas(false);

        assert_eq!(sem_conferir, nota);
        assert_ne!(nota, 0);
        assert_eq!(conferindo, 0);
        Ok(())
    }

    /// Uma tabela pequena para os testes.
    const LUGARES_DE_TESTE: usize = 1 << 10;

    /// Uma mente da v22 de um núcleo, com ou sem a ordem aos poucos, e uma tabela pequena.
    fn mente_de_teste(ordem_aos_poucos: bool) -> Mente {
        Mente::com_a_tabela(
            Ajustes {
                ordem_aos_poucos,
                ..V22_DE_UM_NUCLEO
            },
            Vec::new(),
            None,
            (
                Arc::new(Tabela::nova(LUGARES_DE_TESTE)),
                Arc::new(AtomicBool::new(false)),
            ),
        )
    }

    // v44 R1: escolhidos aos poucos, os lances saem na mesma ordem da ordenação completa, com
    // matadores, histórico e lance guardado em jogo.
    #[test]
    fn a_ordem_aos_poucos_e_a_mesma_da_ordenacao() -> Result<(), Erro> {
        let posicao = Posicao::de_fen(LANCE_9)?;
        let lances = (V22_DE_UM_NUCLEO.geracao.lances)(&posicao);
        let no = No {
            restantes: 4,
            altura: 2,
            extensoes: 0,
            pode_passar: true,
            anterior: None,
        };
        let em_ordem = |ordem_aos_poucos| {
            let mut mente = mente_de_teste(ordem_aos_poucos);
            mente.premiar(lances[7], no);
            mente.premiar(lances[3], no);
            mente.historico[par_de_casas(lances[11])] += 50;
            mente
                .ordenar(&posicao, lances.clone(), no, Some(lances[20]))
                .collect::<Vec<_>>()
        };

        let aos_poucos = em_ordem(true);
        let completa = em_ordem(false);

        assert_eq!(aos_poucos, completa);
        assert_eq!(aos_poucos.len(), lances.len());
        assert_eq!(aos_poucos[0], lances[20]);
        Ok(())
    }

    // v44 R2: com o mesmo orçamento, a ordem aos poucos dá a mesma busca: os mesmos lances, o
    // mesmo valor, as mesmas rodadas e as mesmas posições visitadas.
    #[test]
    fn a_ordem_aos_poucos_nao_muda_a_busca() -> Result<(), Erro> {
        let posicoes = posicoes_variadas()?;
        let buscar = |ordem_aos_poucos| {
            let ajustes = Ajustes {
                ordem_aos_poucos,
                ..V22_DE_UM_NUCLEO
            };
            posicoes
                .iter()
                .map(|posicao| {
                    let (reflexao, mente) = pensar(posicao, &[], ajustes, None);
                    (reflexao, mente.visitadas)
                })
                .collect::<Vec<_>>()
        };

        assert_eq!(buscar(true), buscar(false));
        Ok(())
    }
}
