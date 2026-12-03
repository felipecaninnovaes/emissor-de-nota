//! Valores que a Sefin apura na NFS-e (base, ISS, retenções e líquido), estimados a partir da DPS.
//!
//! Uma conta só para a revisão da tela Emitir, a variável `{valor_liquido}` e a prévia em PDF: os
//! mesmos dados mostram os mesmos valores nos três lugares (spec 0006, R9).

use nfse_core::modelo::{RetencaoIssqn, TributacaoIssqn, Valores};
use nfse_core::{Percentual, Valor};

/// Estimativa dos valores da NFS-e. Os definitivos são os que a Sefin devolve na nota autorizada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ValoresEstimados {
    /// Serviço menos o desconto incondicionado.
    pub base_calculo: Valor,
    /// Só com tributação do ISSQN `Tributavel` e alíquota informada na DPS.
    pub aliquota: Option<Percentual>,
    /// Base × alíquota; `None` quando a DPS não traz alíquota (quem calcula é a Sefin, ou o ISS
    /// vai no DAS do Simples).
    pub iss_apurado: Option<Valor>,
    /// O ISS apurado, quando retido pelo tomador ou pelo intermediário.
    pub iss_retido: Option<Valor>,
    /// IRRF, contribuição previdenciária e CSLL retidos.
    pub retencoes_federais: Valor,
    /// Retenções federais mais o ISS retido.
    pub total_retido: Valor,
    /// Serviço menos os descontos e o total retido.
    pub liquido: Valor,
}

impl ValoresEstimados {
    /// O ISS é retido numa operação tributável, mas a DPS não traz a alíquota (quem calcula é a
    /// Sefin): o total retido e o líquido estimados não são confiáveis. Fora da operação
    /// tributável não há ISS, e o retido é zero.
    pub fn iss_retido_desconhecido(&self, valores: &Valores) -> bool {
        let issqn = &valores.issqn;
        issqn.retencao != RetencaoIssqn::NaoRetido
            && issqn.tributacao == TributacaoIssqn::Tributavel
            && self.iss_retido.is_none()
    }
}

/// Recebe os `Valores` da DPS (e não a DPS inteira) porque a montagem calcula `{valor_liquido}`
/// antes de a DPS existir.
pub fn estimar(valores: &Valores) -> ValoresEstimados {
    let soma = |vs: &[Option<Valor>]| -> i64 { vs.iter().flatten().map(|v| v.centesimos()).sum() };
    let issqn = &valores.issqn;
    let base_calculo = Valor::de_centesimos(valores.servico.centesimos() - soma(&[valores.desconto_incondicionado]));
    let aliquota = issqn
        .aliquota
        .filter(|_| issqn.tributacao == TributacaoIssqn::Tributavel);
    let iss_apurado = aliquota.map(|a| base_calculo.aplicar(a));
    let iss_retido = iss_apurado.filter(|_| issqn.retencao != RetencaoIssqn::NaoRetido);
    let f = &valores.federais;
    let retencoes_federais = Valor::de_centesimos(soma(&[f.retencao_irrf, f.retencao_cp, f.retencao_csll]));
    let total_retido = Valor::de_centesimos(retencoes_federais.centesimos() + soma(&[iss_retido]));
    let liquido = Valor::de_centesimos(
        valores.servico.centesimos()
            - soma(&[valores.desconto_incondicionado, valores.desconto_condicionado])
            - total_retido.centesimos(),
    );
    ValoresEstimados {
        base_calculo,
        aliquota,
        iss_apurado,
        iss_retido,
        retencoes_federais,
        total_retido,
        liquido,
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use nfse_core::modelo::{Issqn, TotalTributos, TributosFederais};

    fn v(s: &str) -> Valor {
        Valor::parse(s).unwrap()
    }

    fn p(s: &str) -> Percentual {
        Percentual::parse(s).unwrap()
    }

    fn valores(servico: &str) -> Valores {
        Valores {
            servico: v(servico),
            desconto_incondicionado: None,
            desconto_condicionado: None,
            issqn: Issqn::default(),
            federais: TributosFederais::default(),
            total_tributos: TotalTributos::default(),
        }
    }

    #[test]
    fn sem_aliquota_nem_retencao() {
        let e = estimar(&valores("1000"));
        assert_eq!(e.base_calculo, v("1000"));
        assert_eq!(e.aliquota, None);
        assert_eq!(e.iss_apurado, None);
        assert_eq!(e.iss_retido, None);
        assert_eq!(e.retencoes_federais, v("0"));
        assert_eq!(e.total_retido, v("0"));
        assert_eq!(e.liquido, v("1000"));
    }

    #[test]
    fn iss_retido_pelo_tomador() {
        let mut d = valores("1000");
        d.issqn.aliquota = Some(p("2"));
        d.issqn.retencao = RetencaoIssqn::RetidoPeloTomador;
        let e = estimar(&d);
        assert_eq!(e.aliquota, Some(p("2")));
        assert_eq!(e.iss_apurado, Some(v("20")));
        assert_eq!(e.iss_retido, Some(v("20")));
        assert_eq!(e.total_retido, v("20"));
        assert_eq!(e.liquido, v("980"));
        assert!(!e.iss_retido_desconhecido(&d));
    }

    #[test]
    fn iss_proprio_nao_entra_no_retido() {
        let mut d = valores("1000");
        d.issqn.aliquota = Some(p("3"));
        let e = estimar(&d);
        assert_eq!(e.iss_apurado, Some(v("30")));
        assert_eq!(e.iss_retido, None);
        assert_eq!(e.liquido, v("1000"));
    }

    #[test]
    fn retencoes_federais() {
        let mut d = valores("1000");
        d.federais.retencao_irrf = Some(v("15"));
        d.federais.retencao_cp = Some(v("110"));
        d.federais.retencao_csll = Some(v("10"));
        d.issqn.aliquota = Some(p("5"));
        d.issqn.retencao = RetencaoIssqn::RetidoPeloIntermediario;
        let e = estimar(&d);
        assert_eq!(e.retencoes_federais, v("135"));
        assert_eq!(e.total_retido, v("185"));
        assert_eq!(e.liquido, v("815"));
    }

    #[test]
    fn desconto_incondicionado_reduz_a_base() {
        let mut d = valores("1000");
        d.desconto_incondicionado = Some(v("100"));
        d.desconto_condicionado = Some(v("50"));
        d.issqn.aliquota = Some(p("2"));
        d.issqn.retencao = RetencaoIssqn::RetidoPeloTomador;
        let e = estimar(&d);
        assert_eq!(e.base_calculo, v("900"));
        assert_eq!(e.iss_apurado, Some(v("18")));
        assert_eq!(e.liquido, v("832"), "1000 - 100 - 50 - 18");
    }

    #[test]
    fn simples_com_iss_no_das() {
        // Sem alíquota na DPS: o ISS vai no DAS e a Sefin não apura ISS na nota.
        let mut d = valores("1000");
        d.federais.retencao_irrf = Some(v("15"));
        let e = estimar(&d);
        assert_eq!(e.iss_apurado, None);
        assert_eq!(e.total_retido, v("15"));
        assert_eq!(e.liquido, v("985"));
    }

    #[test]
    fn iss_retido_sem_aliquota_e_desconhecido() {
        let mut d = valores("1000");
        d.issqn.retencao = RetencaoIssqn::RetidoPeloTomador;
        let e = estimar(&d);
        assert_eq!(e.iss_retido, None);
        assert!(e.iss_retido_desconhecido(&d));
    }

    #[test]
    fn sem_iss_fora_da_operacao_tributavel() {
        let mut d = valores("1000");
        d.issqn.tributacao = TributacaoIssqn::Exportacao;
        d.issqn.aliquota = Some(p("2"));
        d.issqn.retencao = RetencaoIssqn::RetidoPeloTomador;
        let e = estimar(&d);
        assert_eq!(e.aliquota, None);
        assert_eq!(e.iss_apurado, None);
        assert_eq!(e.liquido, v("1000"));
        // Sem ISS na operação, o retido é zero, não desconhecido.
        assert!(!e.iss_retido_desconhecido(&d));
    }
}
