//! O autojogo (v16 R4): a versão joga contra ela mesma, e as posições calmas de cada partida
//! ficam guardadas com o resultado final, para o ajuste dos pesos aprender com elas.
//!
//! Nenhuma nota de motor de fora entra aqui (decisão 0018): o único professor é o resultado.

use crate::conhecimento::capturas::e_captura;
use crate::regras::posicao::Posicao;
use crate::regua::arbitro::Desfecho;
use crate::regua::duelo::MEIOS_LANCES_DA_ABERTURA;

/// Uma posição calma de uma partida de autojogo, com o resultado final para as brancas.
#[derive(Debug, Clone, PartialEq)]
pub struct Amostra {
    /// O número da partida, para separar a validação por partida (v16 R5).
    pub partida: usize,
    /// A posição.
    pub posicao: Posicao,
    /// 1 se as brancas venceram, ½ no empate, 0 se as pretas venceram.
    pub resultado: f64,
}

/// O que vale cada resultado para quem tem o placar (vitória, empate, derrota).
const PONTOS_DO_RESULTADO: [f64; 3] = [1.0, 0.5, 0.0];

/// O resultado da partida para as brancas: 1, ½ ou 0.
fn resultado_das_brancas(desfecho: &Desfecho) -> f64 {
    let de_quem_jogou = PONTOS_DO_RESULTADO[desfecho.resultado as usize];
    [de_quem_jogou, 1.0 - de_quem_jogou][desfecho.cor_da_ia.indice()]
}

/// As posições calmas da partida: depois da abertura sorteada, sem xeque e com o lance seguinte
/// sem captura (v16 R4).
#[must_use]
pub fn amostras_da_partida(partida: usize, desfecho: &Desfecho) -> Vec<Amostra> {
    let resultado = resultado_das_brancas(desfecho);
    desfecho
        .lances
        .iter()
        .scan(Posicao::inicial(), |posicao, &lance| {
            let antes = *posicao;
            *posicao = posicao.com_lance(lance);
            Some((antes, lance))
        })
        .skip(MEIOS_LANCES_DA_ABERTURA)
        .filter(|(posicao, lance)| [posicao.em_xeque(), e_captura(posicao, *lance)] == [false; 2])
        .map(|(posicao, _)| Amostra {
            partida,
            posicao,
            resultado,
        })
        .collect()
}

/// A linha guardada: `partida resultado fen`.
#[must_use]
pub fn linha_da_amostra(amostra: &Amostra) -> String {
    format!(
        "{} {} {}",
        amostra.partida,
        amostra.resultado,
        amostra.posicao.para_fen()
    )
}

/// As amostras de um arquivo de autojogo; as linhas estragadas não contam.
#[must_use]
pub fn ler_amostras(texto: &str) -> Vec<Amostra> {
    texto.lines().filter_map(ler_amostra).collect()
}

fn ler_amostra(linha: &str) -> Option<Amostra> {
    let mut campos = linha.splitn(3, ' ');
    Some(Amostra {
        partida: campos.next()?.parse().ok()?,
        resultado: campos.next()?.parse().ok()?,
        posicao: Posicao::de_fen(campos.next()?).ok()?,
    })
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::regras::cor::Cor;
    use crate::regras::lance::Lance;
    use crate::regua::arbitro::{Motivo, Resultado};

    type Erro = Box<dyn std::error::Error>;

    /// 1.e4 e5 2.Cf3 Cc6 3.Bb5 a6 4.Bxc6 dxc6 5.O-O: a abertura são os 4 primeiros
    /// meios-lances; depois, 3.Bb5 e 3...a6 são calmos, 4.Bxc6 e 4...dxc6 são capturas, e o roque
    /// é calmo.
    fn partida(resultado: Resultado, cor_de_quem_jogou: Cor) -> Result<Desfecho, Erro> {
        let lances = [
            "e2e4", "e7e5", "g1f3", "b8c6", "f1b5", "a7a6", "b5c6", "d7c6", "e1g1",
        ]
        .iter()
        .map(|texto| Lance::de_texto(texto))
        .collect::<Result<_, _>>()?;
        Ok(Desfecho {
            resultado,
            motivo: Motivo::XequeMate,
            cor_da_ia: cor_de_quem_jogou,
            lances,
        })
    }

    // v16 R4: só as posições calmas depois da abertura: antes de 3.Bb5, de 3...a6 e do roque.
    #[test]
    fn guarda_so_as_posicoes_calmas() -> Result<(), Erro> {
        let amostras = amostras_da_partida(7, &partida(Resultado::Vitoria, Cor::Brancas)?);

        let vezes: Vec<Cor> = amostras.iter().map(|amostra| amostra.posicao.vez).collect();

        assert_eq!(vezes, [Cor::Brancas, Cor::Pretas, Cor::Brancas]);
        assert!(amostras.iter().all(|amostra| amostra.partida == 7));
        Ok(())
    }

    // v16 R4: o resultado guardado é sempre o das brancas.
    #[test]
    fn o_resultado_e_o_das_brancas() -> Result<(), Erro> {
        let resultado = |desfecho: &Desfecho| amostras_da_partida(0, desfecho)[0].resultado;

        let brancas_vencem = resultado(&partida(Resultado::Vitoria, Cor::Brancas)?);
        let pretas_vencem = resultado(&partida(Resultado::Vitoria, Cor::Pretas)?);
        let empate = resultado(&partida(Resultado::Empate, Cor::Pretas)?);

        assert_eq!([brancas_vencem, pretas_vencem, empate], [1.0, 0.0, 0.5]);
        Ok(())
    }

    // v16 R4: o que se guarda volta igual; as linhas estragadas não contam.
    #[test]
    fn le_de_volta_as_posicoes() -> Result<(), Erro> {
        let amostras = amostras_da_partida(3, &partida(Resultado::Empate, Cor::Brancas)?);
        let texto: String = amostras
            .iter()
            .map(|amostra| linha_da_amostra(amostra) + "\n")
            .chain(["estragada\n".to_owned(), "1 x fen\n".to_owned()])
            .collect();

        assert_eq!(ler_amostras(&texto), amostras);
        Ok(())
    }
}
