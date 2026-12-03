//! O ajuste dos pesos (v16 R5): a nota de cada posição de autojogo deve prever o resultado
//! final da partida. Os pesos mudam pela descida do gradiente (Adam) até a previsão melhorar
//! nas partidas separadas para a validação.
//!
//! A previsão é `1 / (1 + 10^(−K·nota/400))`: a nota em centipeões vira a chance de as brancas
//! vencerem. O erro é a média de `(resultado − previsão)²`.

use crate::aprendizado::autojogo::Amostra;
use crate::conhecimento::pesos::{ESCALA, Pesos, QUANTAS, caracteristicas};

/// Uma posição pronta para o ajuste: as características (calculadas uma vez só) e o resultado.
#[derive(Debug, Clone, PartialEq)]
pub struct Exemplo {
    /// As características da posição, das brancas menos as das pretas.
    pub caracteristicas: [f64; QUANTAS],
    /// 1 se as brancas venceram, ½ no empate, 0 se as pretas venceram.
    pub resultado: f64,
}

/// Uma partida em cada tantas fica para a validação (v16 R5).
const UMA_EM: usize = 5;

/// As escalas K experimentadas, de 0,05 em 0,05, até 3.
const ESCALAS: usize = 60;
const PASSO_DA_ESCALA: f64 = 0.05;

/// As primeiras características são o material (peão, cavalo, bispo, torre e dama): os valores
/// do livro são a régua e não mudam; a experiência ajusta o resto (v16 R5). Com só o peão fixo,
/// o ajuste encolhia o material, e a v17 entregava peças.
const MATERIAL: usize = 5;

/// O passo de Adam, em centipeões, e as médias que ele guarda.
const PASSO: f64 = 0.5;
const BETA_1: f64 = 0.9;
const BETA_2: f64 = 0.999;
const EPSILON: f64 = 1e-8;

/// As posições separadas em `[ajuste, validação]`, pelo número da partida.
#[must_use]
pub fn separar(amostras: &[Amostra]) -> [Vec<Exemplo>; 2] {
    amostras
        .iter()
        .fold([Vec::new(), Vec::new()], |mut grupos, amostra| {
            let validacao = usize::from(amostra.partida % UMA_EM == UMA_EM - 1);
            grupos[validacao].push(Exemplo {
                caracteristicas: caracteristicas(&amostra.posicao).map(f64::from),
                resultado: amostra.resultado,
            });
            grupos
        })
}

/// Os pesos em centipeões, para as contas.
#[must_use]
pub fn em_centipeoes(pesos: &Pesos) -> [f64; QUANTAS] {
    pesos.map(|peso| f64::from(peso) / f64::from(ESCALA))
}

/// Os pesos de volta para [`ESCALA`] avos de centipeão, arredondados.
#[must_use]
pub fn em_escala(pesos: &[f64; QUANTAS]) -> Pesos {
    // Os pesos ficam muito longe dos limites de um i32: arredondar e converter é seguro.
    #[expect(clippy::cast_possible_truncation)]
    pesos.map(|peso| (peso * f64::from(ESCALA)).round() as i32)
}

/// A nota das brancas, em centipeões.
fn nota(pesos: &[f64; QUANTAS], exemplo: &Exemplo) -> f64 {
    pesos
        .iter()
        .zip(&exemplo.caracteristicas)
        .map(|(peso, caracteristica)| peso * caracteristica)
        .sum()
}

/// A chance de as brancas vencerem, pela nota.
fn previsao(escala: f64, nota: f64) -> f64 {
    1.0 / (1.0 + 10_f64.powf(-escala * nota / 400.0))
}

/// O erro quadrático médio da previsão.
#[must_use]
pub fn erro(pesos: &[f64; QUANTAS], escala: f64, exemplos: &[Exemplo]) -> f64 {
    let soma: f64 = exemplos
        .iter()
        .map(|exemplo| (exemplo.resultado - previsao(escala, nota(pesos, exemplo))).powi(2))
        .sum();
    soma / quantos(exemplos)
}

/// Quantos exemplos, como divisor (pelo menos 1).
fn quantos(exemplos: &[Exemplo]) -> f64 {
    f64::from(u32::try_from(exemplos.len().max(1)).unwrap_or(u32::MAX))
}

/// A escala K com o menor erro, com os pesos dados.
#[must_use]
pub fn melhor_escala(pesos: &[f64; QUANTAS], exemplos: &[Exemplo]) -> f64 {
    (1..=ESCALAS)
        .map(|passo| PASSO_DA_ESCALA * f64::from(u32::try_from(passo).unwrap_or_default()))
        .map(|escala| (escala, erro(pesos, escala, exemplos)))
        .fold((0.0, f64::INFINITY), |melhor, atual| {
            [melhor, atual][usize::from(atual.1 < melhor.1)]
        })
        .0
}

/// O gradiente do erro em relação a cada peso; o do material é zero (v16 R5).
#[must_use]
pub fn gradiente(pesos: &[f64; QUANTAS], escala: f64, exemplos: &[Exemplo]) -> [f64; QUANTAS] {
    let fator = escala * std::f64::consts::LN_10 / 400.0;
    let mut soma = exemplos.iter().fold([0.0; QUANTAS], |mut soma, exemplo| {
        let chance = previsao(escala, nota(pesos, exemplo));
        let quanto = -2.0 * (exemplo.resultado - chance) * chance * (1.0 - chance) * fator;
        soma.iter_mut()
            .zip(&exemplo.caracteristicas)
            .for_each(|(parcela, caracteristica)| *parcela += quanto * caracteristica);
        soma
    });
    soma[..MATERIAL].fill(0.0);
    soma.map(|parcela| parcela / quantos(exemplos))
}

/// O passo de cada peso: [`PASSO`] dividido pelo tamanho típico da característica (a raiz da
/// média dos quadrados), para que cada passo mude a nota mais ou menos o mesmo tanto (v16 R5).
/// Uma característica que nunca aparece fica com o passo inteiro.
#[must_use]
pub fn passos(exemplos: &[Exemplo]) -> [f64; QUANTAS] {
    std::array::from_fn(|indice| {
        let quadrados: f64 = exemplos
            .iter()
            .map(|exemplo| exemplo.caracteristicas[indice].powi(2))
            .sum();
        let tamanho = (quadrados / quantos(exemplos)).sqrt();
        PASSO / [1.0, tamanho][usize::from(tamanho > 0.0)]
    })
}

/// O passo de Adam: as médias do gradiente e do quadrado dele, corrigidas pelo número do passo.
#[derive(Debug, Clone, Copy)]
struct Adam {
    passos: [f64; QUANTAS],
    media: [f64; QUANTAS],
    quadrados: [f64; QUANTAS],
    passo: i32,
}

impl Adam {
    const fn novo(passos: &[f64; QUANTAS]) -> Self {
        Self {
            passos: *passos,
            media: [0.0; QUANTAS],
            quadrados: [0.0; QUANTAS],
            passo: 0,
        }
    }

    /// Os pesos depois de um passo contra o gradiente.
    fn andar(&mut self, pesos: &[f64; QUANTAS], gradiente: &[f64; QUANTAS]) -> [f64; QUANTAS] {
        self.passo += 1;
        let correcao_1 = 1.0 - BETA_1.powi(self.passo);
        let correcao_2 = 1.0 - BETA_2.powi(self.passo);
        std::array::from_fn(|indice| {
            self.media[indice] = BETA_1 * self.media[indice] + (1.0 - BETA_1) * gradiente[indice];
            self.quadrados[indice] =
                BETA_2 * self.quadrados[indice] + (1.0 - BETA_2) * gradiente[indice].powi(2);
            let media = self.media[indice] / correcao_1;
            let quadrados = self.quadrados[indice] / correcao_2;
            pesos[indice] - self.passos[indice] * media / (quadrados.sqrt() + EPSILON)
        })
    }
}

/// Quando parar: pela hora, pelo número de rodadas, ou quando a validação não melhora há
/// `paciencia` rodadas.
#[derive(Debug, Clone, Copy)]
pub struct Limites {
    /// Os milissegundos de agora.
    pub agora: fn() -> u64,
    /// A partir de quando parar.
    pub parar_em: u64,
    /// No máximo tantas rodadas.
    pub rodadas: usize,
    /// Quantas rodadas sem melhorar na validação antes de parar.
    pub paciencia: usize,
}

/// O que o ajuste achou.
#[derive(Debug, Clone, PartialEq)]
pub struct Ajuste {
    /// Os pesos com o menor erro na validação, em centipeões.
    pub pesos: [f64; QUANTAS],
    /// A escala K, achada com os pesos iniciais.
    pub escala: f64,
    /// O erro `[no ajuste, na validação]` com os pesos iniciais.
    pub antes: [f64; 2],
    /// O erro `[no ajuste, na validação]` com os pesos achados.
    pub depois: [f64; 2],
    /// Quantas rodadas foram feitas.
    pub rodadas: usize,
}

/// O estado do ajuste a cada rodada.
#[derive(Debug, Clone, Copy)]
struct Rodada {
    pesos: [f64; QUANTAS],
    melhores: [f64; QUANTAS],
    menor_erro: f64,
    sem_melhorar: usize,
    feitas: usize,
}

/// Ajusta os pesos com os exemplos de `ajuste`, guardando os que vão melhor na `validacao`
/// (v16 R5).
#[must_use]
pub fn ajustar(
    iniciais: &Pesos,
    ajuste: &[Exemplo],
    validacao: &[Exemplo],
    limites: Limites,
) -> Ajuste {
    let pesos = em_centipeoes(iniciais);
    let escala = melhor_escala(&pesos, ajuste);
    let antes = [
        erro(&pesos, escala, ajuste),
        erro(&pesos, escala, validacao),
    ];
    let mut adam = Adam::novo(&passos(ajuste));
    let inicio = Rodada {
        pesos,
        melhores: pesos,
        menor_erro: antes[1],
        sem_melhorar: 0,
        feitas: 0,
    };
    let fim = std::iter::successors(Some(inicio), |rodada| {
        let continuar = [
            (limites.agora)() < limites.parar_em,
            rodada.feitas < limites.rodadas,
            rodada.sem_melhorar < limites.paciencia,
        ] == [true; 3];
        continuar.then(|| {
            let pesos = adam.andar(&rodada.pesos, &gradiente(&rodada.pesos, escala, ajuste));
            let erro_da_validacao = erro(&pesos, escala, validacao);
            let melhorou = erro_da_validacao < rodada.menor_erro;
            Rodada {
                pesos,
                melhores: [rodada.melhores, pesos][usize::from(melhorou)],
                menor_erro: erro_da_validacao.min(rodada.menor_erro),
                sem_melhorar: [rodada.sem_melhorar + 1, 0][usize::from(melhorou)],
                feitas: rodada.feitas + 1,
            }
        })
    })
    .last()
    .unwrap_or(inicio);
    Ajuste {
        pesos: fim.melhores,
        escala,
        antes,
        depois: [
            erro(&fim.melhores, escala, ajuste),
            erro(&fim.melhores, escala, validacao),
        ],
        rodadas: fim.feitas,
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::conhecimento::pesos::PESOS_DOS_LIVROS;

    /// O peão é a característica 0.
    const PEAO: usize = 0;

    /// O cavalo é a característica 1 (material: fica fixo).
    const CAVALO: usize = 1;

    /// As casas alcançadas pelos bispos: a característica 9, que vale 2 no livro (livre).
    const BISPO_ATIVO: usize = 9;

    /// Um exemplo só com uma característica, e o resultado dado.
    fn so_com(indice: usize, valor: f64, resultado: f64) -> Exemplo {
        let mut caracteristicas = [0.0; QUANTAS];
        caracteristicas[indice] = valor;
        Exemplo {
            caracteristicas,
            resultado,
        }
    }

    /// Exemplos em que o resultado é exatamente a previsão na escala 1, com o peão valendo 100
    /// (ele ancora a escala) e a característica valendo `vale` por unidade, com diferenças de
    /// `unidade` a 3 × `unidade`.
    fn que_vale(indice: usize, vale: f64, unidade: f64) -> Vec<Exemplo> {
        let diferencas = [-3.0, -2.0, -1.0, 1.0, 2.0, 3.0];
        let peoes = diferencas
            .iter()
            .map(|&peoes| so_com(PEAO, peoes, previsao(1.0, 100.0 * peoes)));
        let outra = diferencas.iter().map(|&diferenca| {
            let valor = diferenca * unidade;
            so_com(indice, valor, previsao(1.0, vale * valor))
        });
        peoes.chain(outra).collect()
    }

    /// Exemplos em que cada casa alcançada pelo bispo vale `vale`.
    fn bispo_ativo_vale(vale: f64) -> Vec<Exemplo> {
        que_vale(BISPO_ATIVO, vale, 10.0)
    }

    fn sem_pressa() -> Limites {
        Limites {
            agora: || 0,
            parar_em: 1,
            rodadas: 3_000,
            paciencia: 3_000,
        }
    }

    // v16 R5: uma característica 10 vezes maior anda 10 vezes menos por passo.
    #[test]
    fn o_passo_segue_o_tamanho_da_caracteristica() {
        let exemplos = vec![so_com(PEAO, 1.0, 1.0), so_com(BISPO_ATIVO, 10.0, 1.0)];

        let passos = passos(&exemplos);

        assert!((passos[PEAO] / passos[BISPO_ATIVO] - 10.0).abs() < 1e-9);
        assert!((passos[2] - PASSO).abs() < 1e-9);
    }

    // v16 R5: se os resultados seguem a previsão com K = 1, a escala achada é 1.
    #[test]
    fn acha_a_escala_que_melhor_preve() {
        let pesos = em_centipeoes(&PESOS_DOS_LIVROS);

        let escala = melhor_escala(&pesos, &bispo_ativo_vale(2.0));

        assert!((escala - 1.0).abs() < 1e-9);
    }

    // v16 R5: um passo contra o gradiente diminui o erro.
    #[test]
    fn o_gradiente_diminui_o_erro() {
        let exemplos = bispo_ativo_vale(6.0);
        let pesos = em_centipeoes(&PESOS_DOS_LIVROS);
        let gradiente = gradiente(&pesos, 1.0, &exemplos);
        let mut depois = pesos;
        depois[BISPO_ATIVO] -= 10.0 * gradiente[BISPO_ATIVO];

        assert!(gradiente[BISPO_ATIVO] < 0.0);
        assert!(erro(&depois, 1.0, &exemplos) < erro(&pesos, 1.0, &exemplos));
    }

    // v16 R5: se o bispo ativo decide as partidas como se cada casa valesse 6, o ajuste leva o
    // peso de 2 para perto disso (a escala K é a achada com os pesos iniciais, por isso não chega
    // exatamente).
    #[test]
    fn aprende_o_peso_que_decide_as_partidas() {
        let exemplos = bispo_ativo_vale(6.0);

        let ajuste = ajustar(&PESOS_DOS_LIVROS, &exemplos, &exemplos, sem_pressa());

        let bispo_ativo = ajuste.pesos[BISPO_ATIVO];
        assert!(bispo_ativo > 4.5, "{bispo_ativo}");
        assert!(ajuste.depois[1] < ajuste.antes[1]);
    }

    // v16 R5: o valor das peças fica no do livro, mesmo que as partidas digam outra coisa.
    #[test]
    fn o_material_fica_fixo() {
        let exemplos = que_vale(CAVALO, 600.0, 1.0);

        let ajuste = ajustar(&PESOS_DOS_LIVROS, &exemplos, &exemplos, sem_pressa());

        let livro = em_centipeoes(&PESOS_DOS_LIVROS);
        assert_eq!(ajuste.pesos[..MATERIAL], livro[..MATERIAL]);
        assert_eq!(gradiente(&livro, 1.0, &exemplos)[CAVALO], 0.0);
        assert_eq!(em_escala(&ajuste.pesos)[PEAO], 100 * ESCALA);
    }

    // v16 R5: se a validação desmente o ajuste, os melhores pesos continuam os iniciais.
    #[test]
    fn guarda_os_melhores_pesos_da_validacao() {
        let ajuste_diz = bispo_ativo_vale(6.0);
        let validacao_desmente = bispo_ativo_vale(0.5);
        let paciente = Limites {
            paciencia: 100,
            ..sem_pressa()
        };

        let ajuste = ajustar(
            &PESOS_DOS_LIVROS,
            &ajuste_diz,
            &validacao_desmente,
            paciente,
        );

        assert_eq!(ajuste.pesos, em_centipeoes(&PESOS_DOS_LIVROS));
        assert_eq!(ajuste.rodadas, 100);
    }

    // v16 R5: na hora marcada, o ajuste para sem rodar.
    #[test]
    fn para_na_hora_marcada() {
        let exemplos = bispo_ativo_vale(6.0);
        let sem_tempo = Limites {
            parar_em: 0,
            ..sem_pressa()
        };

        let ajuste = ajustar(&PESOS_DOS_LIVROS, &exemplos, &exemplos, sem_tempo);

        assert_eq!(ajuste.rodadas, 0);
    }

    // v16 R5: uma partida em cada cinco vai para a validação.
    #[test]
    fn separa_uma_partida_em_cada_cinco() {
        let amostras: Vec<Amostra> = (0..10)
            .map(|partida| Amostra {
                partida,
                posicao: crate::regras::posicao::Posicao::inicial(),
                resultado: 0.5,
            })
            .collect();

        let [ajuste, validacao] = separar(&amostras);

        assert_eq!((ajuste.len(), validacao.len()), (8, 2));
    }
}
