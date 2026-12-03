//! Locação de bens imóveis (subitem 99.03) e móveis (99.04) da NT 009.
//!
//! A tabela de correlação do anexo VIII (`cTribNac` × NBS × `cIndOp` × `cClassTrib`) fica em
//! `dados/correlacao-locacao.tsv`, gerado pelo exemplo `gerar_lista_servicos` a partir da planilha
//! oficial.

use std::sync::OnceLock;

const TSV: &str = include_str!("../dados/correlacao-locacao.tsv");

/// Uma combinação aceita pelo anexo VIII para um subitem de locação.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Combinacao {
    pub codigo_tributacao_nacional: &'static str,
    /// NBS com 9 dígitos, sem pontos.
    pub nbs: &'static str,
    pub indicador_operacao: &'static str,
    pub classificacao_tributaria: &'static str,
}

struct Correlacao {
    fonte: &'static str,
    combinacoes: Vec<Combinacao>,
}

fn correlacao() -> &'static Correlacao {
    static TABELA: OnceLock<Correlacao> = OnceLock::new();
    TABELA.get_or_init(|| {
        let mut fonte = "";
        let mut combinacoes = Vec::new();
        for linha in TSV.lines().map(|l| l.trim_end_matches('\r')) {
            if let Some(f) = linha.strip_prefix("# fonte:") {
                fonte = f.trim();
                continue;
            }
            let campos: Vec<&'static str> = linha.split('\t').collect();
            if let [codigo, nbs, ind_op, class_trib] = campos[..] {
                combinacoes.push(Combinacao {
                    codigo_tributacao_nacional: codigo,
                    nbs,
                    indicador_operacao: ind_op,
                    classificacao_tributaria: class_trib,
                });
            }
        }
        Correlacao { fonte, combinacoes }
    })
}

/// Nome do arquivo oficial de onde a tabela foi gerada.
pub fn fonte() -> &'static str {
    correlacao().fonte
}

/// As combinações aceitas para o subitem (vazio se não for de locação).
pub fn combinacoes(codigo_tributacao_nacional: &str) -> Vec<Combinacao> {
    correlacao()
        .combinacoes
        .iter()
        .filter(|c| c.codigo_tributacao_nacional == codigo_tributacao_nacional)
        .copied()
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn tem(codigo: &str, nbs: &str, ind_op: &str, class_trib: &str) -> bool {
        combinacoes(codigo)
            .iter()
            .any(|c| c.nbs == nbs && c.indicador_operacao == ind_op && c.classificacao_tributaria == class_trib)
    }

    #[test]
    fn tabela_embutida_e_valida() {
        assert!(fonte().contains("anexo_viii"), "fonte: {}", fonte());
        let todas = &correlacao().combinacoes;
        assert!(!todas.is_empty());
        let digitos = |v: &str, n: usize| v.len() == n && v.bytes().all(|b| b.is_ascii_digit());
        for c in todas {
            assert!(
                c.codigo_tributacao_nacional.starts_with("9903") || c.codigo_tributacao_nacional.starts_with("9904"),
                "{c:?}"
            );
            assert!(digitos(c.codigo_tributacao_nacional, 6), "{c:?}");
            assert!(digitos(c.nbs, 9), "{c:?}");
            assert!(digitos(c.indicador_operacao, 6), "{c:?}");
            assert!(digitos(c.classificacao_tributaria, 6), "{c:?}");
        }
    }

    /// A planilha é hierárquica: a célula vazia herda a de cima dentro do bloco do subitem.
    #[test]
    fn locacao_de_imovel_segue_o_anexo_viii() {
        // residencial e não residencial com 020101
        assert!(tem("990301", "110021000", "020101", "200027"));
        assert!(tem("990301", "110022000", "020101", "221001"));
        // 020102 só com imóvel não residencial
        assert!(tem("990301", "110022000", "020102", "200027"));
        assert!(
            !combinacoes("990301")
                .iter()
                .any(|c| c.nbs == "110021000" && c.indicador_operacao == "020102")
        );
        // 200026 (zonas reabilitadas) e 030101/200048 só no 99.03.01
        assert!(tem("990301", "110021000", "020101", "200026"));
        assert!(tem("990301", "110021000", "030101", "200048"));
        assert!(
            !combinacoes("990302")
                .iter()
                .any(|c| c.classificacao_tributaria == "200026")
        );
        // cIndOp herdado na linha da NBS não residencial
        assert!(tem("990302", "110022000", "020101", "200027"));
        // cClassTrib herdado nas linhas de baixo do 99.03.04 e do 99.03.05
        assert!(tem("990304", "110022000", "020102", "200027"));
        assert!(
            combinacoes("990305")
                .iter()
                .all(|c| c.classificacao_tributaria == "200027")
        );
    }

    #[test]
    fn locacao_de_bem_movel_segue_o_anexo_viii() {
        assert!(tem("990401", "111011100", "010101", "000001"));
        // cClassTrib herdado nas linhas de baixo
        assert!(tem("990401", "111029000", "010106", "000001"));
        assert!(
            combinacoes("990401")
                .iter()
                .all(|c| c.classificacao_tributaria == "000001")
        );
        assert!(combinacoes("990101").is_empty());
        assert!(combinacoes("990501").is_empty());
    }
}
