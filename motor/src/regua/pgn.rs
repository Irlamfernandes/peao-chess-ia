//! A partida em PGN, o formato que o `PyChess` abre, para rever cada partida da régua (REGUA R10).

use crate::regras::cor::Cor;
use crate::regras::posicao::Posicao;
use crate::regua::arbitro::Desfecho;

/// O resultado no PGN, por `[resultado da IA][cor da IA]`.
const RESULTADOS: [[&str; 2]; 3] = [["1-0", "0-1"], ["1/2-1/2", "1/2-1/2"], ["0-1", "1-0"]];

/// De onde a partida veio, para o cabeçalho.
#[derive(Debug, Clone, Copy)]
pub struct Origem<'a> {
    /// A versão da IA (`v10`).
    pub versao: &'a str,
    /// O nível do adversário.
    pub nivel: u8,
    /// O número da partida no nível (1, 2...).
    pub partida: usize,
    /// A data, como `2026-11-14`.
    pub data: &'a str,
}

/// A partida inteira em PGN: o cabeçalho, os lances em SAN e o resultado.
#[must_use]
pub fn pgn(origem: Origem<'_>, desfecho: &Desfecho) -> String {
    let resultado = RESULTADOS[desfecho.resultado as usize][desfecho.cor_da_ia.indice()];
    let ia = format!("Peao {}", origem.versao);
    let adversario = format!("Stockfish (nivel {})", origem.nivel);
    let [brancas, pretas] = [[&ia, &adversario], [&adversario, &ia]][desfecho.cor_da_ia.indice()];
    format!(
        "[Event \"Regua do Peao\"]\n[Date \"{}\"]\n[Round \"{}.{}\"]\n[White \"{brancas}\"]\n\
         [Black \"{pretas}\"]\n[Result \"{resultado}\"]\n\n{} {resultado}\n",
        origem.data.replace('-', "."),
        origem.nivel,
        origem.partida,
        lances(desfecho)
    )
}

/// `1. e4 e5 2. Nf3`: cada lance das brancas leva o número do lance.
fn lances(desfecho: &Desfecho) -> String {
    let (escritos, _) = desfecho.lances.iter().fold(
        (Vec::new(), Posicao::inicial()),
        |(mut escritos, posicao), &lance| {
            let numero = [format!("{}. ", posicao.numero_do_lance), String::new()]
                [usize::from(posicao.vez == Cor::Pretas)]
            .clone();
            escritos.push(format!("{numero}{}", posicao.san(lance)));
            (escritos, posicao.com_lance(lance))
        },
    );
    escritos.join(" ")
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::regras::lance::Lance;
    use crate::regua::arbitro::{Motivo, Resultado};

    type Erro = Box<dyn std::error::Error>;

    const ORIGEM: Origem<'static> = Origem {
        versao: "v10",
        nivel: 3,
        partida: 2,
        data: "2026-11-14",
    };

    fn mate_do_louco(cor_da_ia: Cor, resultado: Resultado) -> Result<Desfecho, Erro> {
        Ok(Desfecho {
            resultado,
            motivo: Motivo::XequeMate,
            cor_da_ia,
            lances: ["f2f3", "e7e5", "g2g4", "d8h4"]
                .iter()
                .map(|texto| Lance::de_texto(texto))
                .collect::<Result<_, _>>()?,
        })
    }

    // REGUA R10: o PGN de uma partida curta conhecida.
    #[test]
    fn escreve_o_mate_do_louco() -> Result<(), Erro> {
        let desfecho = mate_do_louco(Cor::Brancas, Resultado::Derrota)?;

        assert_eq!(
            pgn(ORIGEM, &desfecho),
            "[Event \"Regua do Peao\"]\n[Date \"2026.11.14\"]\n[Round \"3.2\"]\n\
             [White \"Peao v10\"]\n[Black \"Stockfish (nivel 3)\"]\n[Result \"0-1\"]\n\n\
             1. f3 e5 2. g4 Qh4# 0-1\n"
        );
        Ok(())
    }

    // REGUA R10: de pretas, a IA aparece como Black, e o resultado segue o tabuleiro.
    #[test]
    fn de_pretas_e_com_empate() -> Result<(), Erro> {
        let vitoria = pgn(ORIGEM, &mate_do_louco(Cor::Pretas, Resultado::Vitoria)?);
        let empate = pgn(ORIGEM, &mate_do_louco(Cor::Pretas, Resultado::Empate)?);

        assert!(vitoria.contains("[White \"Stockfish (nivel 3)\"]\n[Black \"Peao v10\"]"));
        assert!(vitoria.ends_with(" 0-1\n"));
        assert!(empate.ends_with(" 1/2-1/2\n"));
        Ok(())
    }
}
