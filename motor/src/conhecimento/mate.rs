//! v3 · Nenhum material vale o mate.
//!
//! Fonte: *Xadrez Vitorioso: Estratégias*, Seirawan e Silman, cap. 1 p. 14: "O que há de bom
//! em ter uma peça a mais quando tudo que você pode fazer é assistir de forma passiva ao
//! xeque-mate imposto pelo adversário?" Ficha: `docs/ENSINAMENTOS.md`, v3.
//!
//! A v3 pensa na resposta como a v2 (`resposta.rs`), mas avalia a posição depois da
//! resposta de outro jeito: levar mate vale menos que qualquer saldo.
//!
//! Limite conhecido: vê só o mate no lance seguinte, não as ameaças de mate em dois lances.

use crate::conhecimento::resposta::{PensaNaResposta, VALOR_DO_MATE, saldo_de_material};
use crate::regras::cor::Cor;
use crate::regras::posicao::Posicao;

/// A avaliação da v3: o saldo de material, ou menos que qualquer saldo se `eu` levou mate (v3 R1).
#[must_use]
pub fn material_ou_mate(depois_da_resposta: &Posicao, eu: Cor) -> i32 {
    // Depois da resposta, a vez é de `eu`: levou mate se está em xeque e sem lance legal.
    // O xeque vem primeiro porque é barato; os lances legais só são gerados se for preciso.
    let levou_mate = Some(depois_da_resposta)
        .filter(|posicao| posicao.em_xeque())
        .is_some_and(|posicao| posicao.lances_legais().is_empty());
    [saldo_de_material(depois_da_resposta, eu), -VALOR_DO_MATE][usize::from(levou_mate)]
}

/// A v3: pensa na resposta do adversário, sem nunca deixar que ela seja mate.
#[must_use]
pub const fn nao_deixa_levar_mate(semente: u64) -> PensaNaResposta {
    PensaNaResposta::com_avaliacao(semente, material_ou_mate)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::conhecimento::resposta::pior_caso_com;
    use crate::jogador::Jogador;
    use crate::regras::lance::Lance;

    type Erro = Box<dyn std::error::Error>;

    fn lance(texto: &str) -> Result<Lance, Erro> {
        Ok(Lance::de_texto(texto)?)
    }

    /// Depois de 1.f3 e5: se as brancas jogarem g4, a dama preta dá mate em h4 (mate do louco).
    const ANTES_DO_MATE_DO_LOUCO: &str =
        "rnbqkbnr/pppp1ppp/8/4p3/8/5P2/PPPPP1PP/RNBQKBNR w KQkq e6 0 2";

    /// A dama preta em e4 está de graça para o cavalo de d2, mas o cavalo é quem guarda a
    /// primeira fileira: se ele capturar, a torre preta dá mate em a1.
    const DAMA_ENVENENADA: &str = "r6k/6pp/8/8/4q3/8/3N1PPP/6K1 w - - 0 1";

    // v3 R1: levar mate vale menos que qualquer saldo; um lance tranquilo vale o material.
    #[test]
    fn levar_mate_vale_menos_que_qualquer_saldo() -> Result<(), Erro> {
        let posicao = Posicao::de_fen(ANTES_DO_MATE_DO_LOUCO)?;

        assert_eq!(
            pior_caso_com(&posicao, lance("g2g4")?, material_ou_mate),
            -VALOR_DO_MATE
        );
        assert_eq!(pior_caso_com(&posicao, lance("e2e3")?, material_ou_mate), 0);
        Ok(())
    }

    // v3 R2: ela nunca joga g4 ali, qualquer que seja o sorteio.
    #[test]
    fn nunca_permite_o_mate_do_louco() -> Result<(), Erro> {
        let posicao = Posicao::de_fen(ANTES_DO_MATE_DO_LOUCO)?;
        let g4 = lance("g2g4")?;

        let escolhas: Vec<_> = (0..40)
            .map(|semente| nao_deixa_levar_mate(semente).escolher(&posicao))
            .collect();

        assert!(
            escolhas
                .iter()
                .all(|escolha| escolha.is_some_and(|lance| lance != g4))
        );
        Ok(())
    }

    // v3 R2, exemplo 2: a v2 captura a dama envenenada; a v3 recusa, porque viria o mate.
    #[test]
    fn recusa_a_dama_que_custaria_o_mate() -> Result<(), Erro> {
        let posicao = Posicao::de_fen(DAMA_ENVENENADA)?;
        let captura = lance("d2e4")?;

        let da_v2 = PensaNaResposta::com_semente(1).escolher(&posicao);
        let da_v3 = nao_deixa_levar_mate(1).escolher(&posicao);

        assert_eq!(da_v2, Some(captura));
        assert_ne!(da_v3, Some(captura));
        assert_eq!(
            pior_caso_com(&posicao, captura, material_ou_mate),
            -VALOR_DO_MATE
        );
        Ok(())
    }

    // v3 R3: o que a v2 sabe continua valendo na v3.
    #[test]
    fn continua_sabendo_o_que_a_v2_sabia() -> Result<(), Erro> {
        let casos = [
            // Captura o que está de graça.
            ("4k3/8/8/3r4/8/8/3Q4/4K3 w - - 0 1", "d2d5"),
            // Dá o mate quando pode.
            ("7k/8/6K1/8/8/8/8/Q7 w - - 0 1", "a1a8"),
        ];

        let escolhidos: Vec<Option<String>> = casos
            .iter()
            .map(|(fen, _)| {
                Posicao::de_fen(fen).map(|posicao| {
                    nao_deixa_levar_mate(1)
                        .escolher(&posicao)
                        .map(|lance| lance.to_string())
                })
            })
            .collect::<Result<_, _>>()?;
        let esperados: Vec<Option<String>> = casos
            .iter()
            .map(|(_, esperado)| Some((*esperado).to_owned()))
            .collect();

        assert_eq!(escolhidos, esperados);
        let defendido = Posicao::de_fen("4k3/8/4p3/3p4/8/8/3Q4/4K3 w - - 0 1")?;
        assert_ne!(
            nao_deixa_levar_mate(1).escolher(&defendido),
            Some(lance("d2d5")?)
        );
        Ok(())
    }

    // v3 R1: sem mate, a avaliação é o saldo de material, como na v2.
    #[test]
    fn sem_mate_a_avaliacao_e_o_material() -> Result<(), Erro> {
        let posicao = Posicao::de_fen("4k3/8/8/8/8/8/3Q4/4K3 b - - 0 1")?;

        assert_eq!(material_ou_mate(&posicao, Cor::Brancas), 9);
        assert_eq!(material_ou_mate(&posicao, Cor::Pretas), -9);
        Ok(())
    }
}
