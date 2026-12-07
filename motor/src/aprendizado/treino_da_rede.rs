//! O treino da rede pequena (v26 R4): a nota de base mais a correção da rede deve prever o
//! resultado de cada partida de autojogo. Os números da rede mudam pela descida do gradiente
//! (Adam), em lotes, e fica a rede com o menor erro nas partidas separadas para a validação.
//!
//! As contas usam os números da rede numa lista só, na ordem do arquivo (`Rede::numeros`).

use std::f32::consts::LN_10;

pub use crate::aprendizado::ajuste::Limites;
use crate::aprendizado::autojogo::Amostra;
use crate::conhecimento::rede::{
    CENTIPEOES_POR_UNIDADE, ENTRADAS, ESCONDIDOS, NUMEROS, Rede, entradas_ligadas, espelhada,
};
use crate::regras::cor::Cor;
use crate::regras::posicao::Posicao;

/// Uma posição pronta para o treino: as entradas ligadas, a nota de base e o resultado.
#[derive(Debug, Clone, PartialEq)]
pub struct Exemplo {
    /// As entradas que as peças ligam (v26 R1).
    pub ligadas: Vec<u16>,
    /// A nota de base, em centipeões para as brancas.
    pub base: f32,
    /// 1 se as brancas venceram, ½ no empate, 0 se as pretas venceram.
    pub resultado: f32,
}

/// O que o treino achou (v26 R4).
#[derive(Debug, Clone, PartialEq)]
pub struct Treino {
    /// A rede com o menor erro na validação.
    pub rede: Rede,
    /// O erro `[no treino, na validação]` com a rede inicial.
    pub antes: [f64; 2],
    /// O erro `[no treino, na validação]` com a rede achada.
    pub depois: [f64; 2],
    /// Quantas rodadas (passadas por todos os exemplos) foram feitas.
    pub rodadas: usize,
}

/// Uma partida em cada tantas fica para a validação, como no ajuste dos pesos.
const UMA_EM: usize = 5;

/// Os pesos das entradas começam sorteados entre −0,05 e 0,05; os da saída, zerados.
const MEIA_LARGURA_INICIAL: f32 = 0.05;

/// Quantos exemplos em cada passo do gradiente.
const LOTE: usize = 1_024;

/// O passo de Adam e as médias que ele guarda.
const PASSO: f32 = 0.000_1;
const BETA_1: f32 = 0.9;
const BETA_2: f32 = 0.999;
const EPSILON: f32 = 1e-8;

/// As escalas K experimentadas, de 0,05 em 0,05, até 3.
const ESCALAS: u8 = 60;
const PASSO_DA_ESCALA: f32 = 0.05;

/// Onde cada parte da rede começa na lista de números.
const VIES: usize = ENTRADAS * ESCONDIDOS;
const SAIDA: usize = VIES + ESCONDIDOS;
const VIES_DA_SAIDA: usize = SAIDA + ESCONDIDOS;

/// Os 24 bits de cima de um sorteio, para virar um número entre 0 e 1.
const BITS_DO_SORTEIO: u32 = 24;

/// O próximo número da sequência sorteada (splitmix64): a mesma semente dá a mesma sequência.
const fn misturar(numero: u64) -> u64 {
    let mut mistura = numero.wrapping_add(0x9E37_79B9_7F4A_7C15);
    mistura = (mistura ^ (mistura >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    mistura = (mistura ^ (mistura >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    mistura ^ (mistura >> 31)
}

/// Um número sorteado entre −[`MEIA_LARGURA_INICIAL`] e +[`MEIA_LARGURA_INICIAL`].
#[expect(clippy::cast_precision_loss, reason = "24 bits cabem exatos num f32")]
fn sorteado(estado: &mut u64) -> f32 {
    *estado = misturar(*estado);
    let entre_0_e_1 =
        (*estado >> (64 - BITS_DO_SORTEIO)) as f32 / (1_u32 << BITS_DO_SORTEIO) as f32;
    (entre_0_e_1 * 2.0 - 1.0) * MEIA_LARGURA_INICIAL
}

/// A rede de partida: as entradas sorteadas pela semente e a saída zerada, para a nota começar
/// igual à de base (v26 R4).
#[must_use]
pub fn rede_nova(semente: u64) -> Rede {
    let mut estado = semente;
    let entradas = (0..ENTRADAS)
        .map(|_| std::array::from_fn(|_| sorteado(&mut estado)))
        .collect();
    Rede {
        entradas,
        ..Rede::default()
    }
}

/// A entrada como guardada no exemplo (as 768 cabem em 16 bits).
fn curta(entrada: usize) -> u16 {
    u16::try_from(entrada).unwrap_or_default()
}

/// As posições separadas em `[treino, validação]`, pelo número da partida; cada uma entra também
/// espelhada, com a nota e o resultado do outro lado (v26 R4).
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    reason = "notas e resultados pequenos cabem num f32"
)]
pub fn separar(amostras: &[Amostra], nota_base: fn(&Posicao, Cor) -> i32) -> [Vec<Exemplo>; 2] {
    amostras
        .iter()
        .fold([Vec::new(), Vec::new()], |mut grupos, amostra| {
            let validacao = usize::from(amostra.partida % UMA_EM == UMA_EM - 1);
            let ligadas: Vec<u16> = entradas_ligadas(&amostra.posicao.tabuleiro)
                .map(curta)
                .collect();
            let base = nota_base(&amostra.posicao, Cor::Brancas) as f32;
            let resultado = amostra.resultado as f32;
            let espelho = Exemplo {
                ligadas: ligadas
                    .iter()
                    .map(|&entrada| curta(espelhada(usize::from(entrada))))
                    .collect(),
                base: -base,
                resultado: 1.0 - resultado,
            };
            grupos[validacao].push(Exemplo {
                ligadas,
                base,
                resultado,
            });
            grupos[validacao].push(espelho);
            grupos
        })
}

/// Cada escondido antes de zerar os negativos.
fn somas(numeros: &[f32], ligadas: &[u16]) -> [f32; ESCONDIDOS] {
    let vies: [f32; ESCONDIDOS] = std::array::from_fn(|indice| numeros[VIES + indice]);
    ligadas.iter().fold(vies, |mut somas, &entrada| {
        let linha = &numeros[usize::from(entrada) * ESCONDIDOS..][..ESCONDIDOS];
        somas
            .iter_mut()
            .zip(linha)
            .for_each(|(soma, peso)| *soma += peso);
        somas
    })
}

/// A correção da rede, em centipeões, dadas as somas dos escondidos.
fn correcao(numeros: &[f32], somas: &[f32; ESCONDIDOS]) -> f32 {
    let saida: f32 = somas
        .iter()
        .zip(&numeros[SAIDA..VIES_DA_SAIDA])
        .map(|(soma, peso)| soma.max(0.0) * peso)
        .sum();
    (saida + numeros[VIES_DA_SAIDA]) * CENTIPEOES_POR_UNIDADE
}

/// A chance de as brancas vencerem, pela nota.
fn previsao(escala: f32, nota: f32) -> f32 {
    1.0 / (1.0 + 10_f32.powf(-escala * nota / 400.0))
}

/// O erro quadrático médio da previsão, com a nota de base mais a correção.
fn erro(numeros: &[f32], escala: f32, exemplos: &[Exemplo]) -> f64 {
    let soma: f64 = exemplos
        .iter()
        .map(|exemplo| {
            let nota = exemplo.base + correcao(numeros, &somas(numeros, &exemplo.ligadas));
            f64::from((exemplo.resultado - previsao(escala, nota)).powi(2))
        })
        .sum();
    soma / quantos(exemplos.len())
}

/// Quantos, como divisor (pelo menos 1).
fn quantos(numero: usize) -> f64 {
    f64::from(u32::try_from(numero.max(1)).unwrap_or(u32::MAX))
}

/// A escala K com o menor erro só com a nota de base.
#[must_use]
pub fn melhor_escala(exemplos: &[Exemplo]) -> f32 {
    let zerada = Rede::default().numeros();
    (1..=ESCALAS)
        .map(|passo| PASSO_DA_ESCALA * f32::from(passo))
        .map(|escala| (escala, erro(&zerada, escala, exemplos)))
        .fold((0.0, f64::INFINITY), |melhor, atual| {
            [melhor, atual][usize::from(atual.1 < melhor.1)]
        })
        .0
}

/// Soma em `gradiente` o gradiente do erro de um exemplo.
fn acumular(numeros: &[f32], gradiente: &mut [f32], escala: f32, exemplo: &Exemplo) {
    let somas = somas(numeros, &exemplo.ligadas);
    let chance = previsao(escala, exemplo.base + correcao(numeros, &somas));
    let quanto = -2.0 * (exemplo.resultado - chance) * chance * (1.0 - chance) * escala * LN_10
        / 400.0
        * CENTIPEOES_POR_UNIDADE;
    gradiente[VIES_DA_SAIDA] += quanto;
    let dos_escondidos: [f32; ESCONDIDOS] = std::array::from_fn(|indice| {
        let ativo = f32::from(u8::from(somas[indice] > 0.0));
        gradiente[SAIDA + indice] += quanto * somas[indice].max(0.0);
        quanto * numeros[SAIDA + indice] * ativo
    });
    let linhas = exemplo
        .ligadas
        .iter()
        .map(|&entrada| usize::from(entrada) * ESCONDIDOS)
        .chain(std::iter::once(VIES));
    linhas.for_each(|inicio| {
        gradiente[inicio..inicio + ESCONDIDOS]
            .iter_mut()
            .zip(&dos_escondidos)
            .for_each(|(parcela, quanto)| *parcela += quanto);
    });
}

/// O passo de Adam: as médias do gradiente e do quadrado dele, corrigidas pelo número do passo.
struct Adam {
    media: Vec<f32>,
    quadrados: Vec<f32>,
    passo: i32,
}

impl Adam {
    fn novo() -> Self {
        Self {
            media: vec![0.0; NUMEROS],
            quadrados: vec![0.0; NUMEROS],
            passo: 0,
        }
    }

    /// Anda os números contra a média do gradiente do lote.
    #[expect(
        clippy::cast_precision_loss,
        reason = "um lote tem no máximo LOTE exemplos"
    )]
    fn andar(&mut self, numeros: &mut [f32], gradiente: &[f32], tamanho: usize) {
        self.passo += 1;
        let correcao_1 = 1.0 - BETA_1.powi(self.passo);
        let correcao_2 = 1.0 - BETA_2.powi(self.passo);
        let divisor = tamanho as f32;
        numeros
            .iter_mut()
            .zip(gradiente)
            .zip(self.media.iter_mut().zip(self.quadrados.iter_mut()))
            .for_each(|((numero, parcela), (media, quadrados))| {
                let parcela = parcela / divisor;
                *media = BETA_1 * *media + (1.0 - BETA_1) * parcela;
                *quadrados = BETA_2 * *quadrados + (1.0 - BETA_2) * parcela * parcela;
                *numero -=
                    PASSO * (*media / correcao_1) / ((*quadrados / correcao_2).sqrt() + EPSILON);
            });
    }
}

/// Uma passada por todos os exemplos, em lotes, numa ordem sorteada pela semente e pela rodada.
fn passada(
    numeros: &mut [f32],
    adam: &mut Adam,
    (exemplos, escala): (&[Exemplo], f32),
    sorteio: u64,
) {
    let mut ordem: Vec<usize> = (0..exemplos.len()).collect();
    ordem.sort_by_cached_key(|&indice| misturar(sorteio ^ misturar(indice as u64)));
    ordem.chunks(LOTE).for_each(|lote| {
        let gradiente = lote
            .iter()
            .fold(vec![0.0; NUMEROS], |mut gradiente, &indice| {
                acumular(numeros, &mut gradiente, escala, &exemplos[indice]);
                gradiente
            });
        adam.andar(numeros, &gradiente, lote.len());
    });
}

/// O estado do treino a cada rodada.
#[derive(Debug, Clone)]
struct Rodada {
    numeros: Vec<f32>,
    melhores: Vec<f32>,
    menor_erro: f64,
    sem_melhorar: usize,
    feitas: usize,
}

/// Treina a rede com os exemplos de `treino` e a escala K, guardando a que vai melhor na
/// `validacao` (v26 R4).
#[must_use]
pub fn treinar(
    inicial: &Rede,
    (treino, validacao): (&[Exemplo], &[Exemplo]),
    escala: f32,
    limites: Limites,
    semente: u64,
) -> Treino {
    let numeros = inicial.numeros();
    let antes = [
        erro(&numeros, escala, treino),
        erro(&numeros, escala, validacao),
    ];
    let mut adam = Adam::novo();
    let inicio = Rodada {
        melhores: numeros.clone(),
        numeros,
        menor_erro: antes[1],
        sem_melhorar: 0,
        feitas: 0,
    };
    let fim = std::iter::successors(Some(inicio.clone()), |rodada| {
        let continuar = [
            (limites.agora)() < limites.parar_em,
            rodada.feitas < limites.rodadas,
            rodada.sem_melhorar < limites.paciencia,
        ] == [true; 3];
        continuar.then(|| {
            let mut numeros = rodada.numeros.clone();
            let sorteio = misturar(semente ^ misturar(rodada.feitas as u64));
            passada(&mut numeros, &mut adam, (treino, escala), sorteio);
            let erro_da_validacao = erro(&numeros, escala, validacao);
            let melhorou = erro_da_validacao < rodada.menor_erro;
            Rodada {
                melhores: [&rodada.melhores, &numeros][usize::from(melhorou)].clone(),
                numeros,
                menor_erro: erro_da_validacao.min(rodada.menor_erro),
                sem_melhorar: [rodada.sem_melhorar + 1, 0][usize::from(melhorou)],
                feitas: rodada.feitas + 1,
            }
        })
    })
    .last()
    .unwrap_or(inicio);
    Treino {
        depois: [
            erro(&fim.melhores, escala, treino),
            erro(&fim.melhores, escala, validacao),
        ],
        rede: Rede::de_numeros(&fim.melhores).unwrap_or_default(),
        antes,
        rodadas: fim.feitas,
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::aprendizado::autojogo::Amostra;
    use crate::regras::posicao::Posicao;

    type Erro = Box<dyn std::error::Error>;

    /// O relógio parado: o treino só para pelas rodadas.
    fn sem_relogio() -> u64 {
        0
    }

    fn limites(rodadas: usize) -> Limites {
        Limites {
            agora: sem_relogio,
            parar_em: u64::MAX,
            rodadas,
            paciencia: rodadas,
        }
    }

    /// Com o cavalo branco em c3 (entrada 4 · 64 + 18), as brancas vencem; sem ele, empatam.
    fn padrao_simples() -> Vec<Exemplo> {
        (0..64)
            .map(|indice| {
                let com_cavalo = indice % 2 == 0;
                let outra = 5 * 64 + 8 + indice % 8;
                let ligadas = [vec![4, outra], vec![4, outra, 4 * 64 + 18]]
                    [usize::from(com_cavalo)]
                .iter()
                .map(|&entrada: &usize| u16::try_from(entrada).unwrap_or_default())
                .collect();
                Exemplo {
                    ligadas,
                    base: 0.0,
                    resultado: [0.5, 1.0][usize::from(com_cavalo)],
                }
            })
            .collect()
    }

    // v26 R4: a rede nova tem a saída zerada: a nota é a de base.
    #[test]
    fn a_rede_nova_nao_muda_a_nota() {
        let rede = rede_nova(7);

        assert!(rede.avaliar([4, 100, 700]).abs() < f32::EPSILON);
        assert!(rede.entradas.iter().flatten().any(|&peso| peso != 0.0));
    }

    // v26 R4: com um padrão simples, o erro cai bastante.
    #[test]
    fn o_treino_aprende_um_padrao_simples() {
        let exemplos = padrao_simples();

        let treino = treinar(
            &rede_nova(7),
            (&exemplos, &exemplos),
            1.0,
            limites(2_000),
            7,
        );

        assert!(treino.depois[1] < treino.antes[1] / 4.0);
        assert!(treino.rodadas > 0);
    }

    // v26 R4: a mesma semente dá a mesma rede.
    #[test]
    fn o_treino_e_repetivel() {
        let exemplos = padrao_simples();

        let primeira = treinar(&rede_nova(3), (&exemplos, &exemplos), 1.0, limites(5), 3);
        let segunda = treinar(&rede_nova(3), (&exemplos, &exemplos), 1.0, limites(5), 3);

        assert_eq!(primeira, segunda);
    }

    // v26 R4: cada posição entra também espelhada, com a nota e o resultado do outro lado, e a
    // validação fica com uma partida em cada cinco.
    #[test]
    fn cada_posicao_entra_tambem_espelhada() -> Result<(), Erro> {
        let posicao = Posicao::de_fen("4k3/8/8/8/8/2N5/1P6/4K3 w - - 0 1")?;
        let amostra = |partida| Amostra {
            partida,
            posicao,
            resultado: 1.0,
        };
        let nota_de_teste = |_: &Posicao, _: crate::regras::cor::Cor| 250;

        let [ajuste, validacao] = separar(&[amostra(0), amostra(4)], nota_de_teste);

        assert_eq!([ajuste.len(), validacao.len()], [2, 2]);
        let [original, espelho] = [&ajuste[0], &ajuste[1]];
        assert_eq!([original.base, espelho.base], [250.0, -250.0]);
        assert_eq!([original.resultado, espelho.resultado], [1.0, 0.0]);
        let espelhadas: Vec<u16> = original
            .ligadas
            .iter()
            .map(|&entrada| u16::try_from(espelhada(usize::from(entrada))).unwrap_or_default())
            .collect();
        assert_eq!(espelho.ligadas, espelhadas);
        Ok(())
    }
}
