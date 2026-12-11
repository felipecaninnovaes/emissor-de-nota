//! Montagem da DPS a partir dos cadastros: retenções, variáveis da descrição e data de emissão.

use chrono::{DateTime, Datelike, FixedOffset, NaiveDate, Utc};

use nfse_core::locacao::{Imovel, TipoLocacao, tipo_de_locacao};
use nfse_core::modelo::{
    Destinatario, Documento, LeiauteDps, OperacaoGovernamental, Prestador, Servico as ServicoDps, Valores,
};
use nfse_core::{Dps, Valor};
use nfse_db::empresas::Empresa;
use nfse_db::servicos::Servico;
use nfse_db::tomadores::TomadorVinculado;

use crate::{PedidoEmissao, ReterNota, VERSAO_APLICATIVO};

/// `tpOper` 1: fornecimento com pagamento posterior, o caso do serviço prestado a órgão público.
const PAGAMENTO_POSTERIOR: u8 = 1;

/// Tributação da nota: tira do serviço as retenções que só valem para tomador que retém e, para
/// estado ou município, as que ele não faz (CSLL, PIS e COFINS); alíquota do ISS 0% vira sem alíquota.
pub fn tributacao_da_nota(
    servico: &Servico,
    tomador: Option<&TomadorVinculado>,
    reter: ReterNota,
) -> nfse_db::servicos::Tributacao {
    let (federais, iss) = reter.efetiva(tomador);
    let mut t = servico.tributacao.clone();
    if !t.retencoes.aplicar.vale(federais) {
        t.retencoes = Default::default();
        t.federais.retencao_irrf = None;
        t.federais.retencao_csll = None;
        t.federais.retencao_cp = None;
        if let Some(pc) = t.federais.pis_cofins.as_mut() {
            pc.tipo_retencao = pc.tipo_retencao.map(|_| 0);
        }
    }
    // Estado, DF e município retêm o IRRF, mas não a CSLL, o PIS nem a COFINS (sem convênio com a RFB).
    if tomador.is_some_and(|t| !t.tipo.retem_contribuicoes()) {
        t.retencoes.csll = None;
        t.retencoes.pis = None;
        t.retencoes.cofins = None;
        t.federais.retencao_csll = None;
        if let Some(pc) = t.federais.pis_cofins.as_mut() {
            pc.tipo_retencao = pc.tipo_retencao.map(|_| 0);
        }
    }
    if !t.aplicar_retencao_iss.vale(iss) {
        t.issqn.retencao = nfse_core::modelo::RetencaoIssqn::NaoRetido;
    }
    // Alíquota 0% no serviço quer dizer "sem alíquota" (o ISS tem mínimo de 2%): `pAliq` zerado na
    // DPS do Simples sem retenção é recusado pela Sefin.
    if t.issqn.aliquota.is_some_and(|a| a.centesimos() == 0) {
        t.issqn.aliquota = None;
    }
    t
}

/// Brasília (sem horário de verão desde 2019), um minuto atrás: `dhEmi` no futuro é rejeitado.
pub fn agora_brasilia() -> DateTime<FixedOffset> {
    let brasilia = FixedOffset::west_opt(3 * 3600).expect("fuso fixo");
    let instante = Utc::now() - chrono::Duration::minutes(1);
    instante.with_timezone(&brasilia).with_nanosecond_zero()
}

trait SemNanos {
    fn with_nanosecond_zero(self) -> Self;
}

impl SemNanos for DateTime<FixedOffset> {
    fn with_nanosecond_zero(self) -> Self {
        use chrono::Timelike;
        self.with_nanosecond(0).expect("nanossegundo zero é sempre válido")
    }
}

const MESES: [&str; 12] = [
    "janeiro",
    "fevereiro",
    "março",
    "abril",
    "maio",
    "junho",
    "julho",
    "agosto",
    "setembro",
    "outubro",
    "novembro",
    "dezembro",
];

/// Variáveis aceitas na descrição e nas informações complementares, na ordem em que a tela as oferece.
pub const VARIAVEIS_DESCRICAO: [&str; 10] = [
    "mes_ref",
    "mes_ref_extenso",
    "ano_ref",
    "competencia",
    "data_emissao",
    "tomador",
    "empresa",
    "valor",
    "valor_liquido",
    "pix",
];

/// Troca as variáveis do mês de referência: `{mes_ref}` (09/2026), `{mes_ref_extenso}` (setembro de
/// 2026) e `{ano_ref}`. As demais ficam para `montar_dps`, que conhece a nota inteira.
pub fn aplicar_mes_ref(texto: &str, mes: NaiveDate) -> String {
    texto
        .replace("{mes_ref}", &format!("{:02}/{}", mes.month(), mes.year()))
        .replace(
            "{mes_ref_extenso}",
            &format!("{} de {}", MESES[mes.month0() as usize], mes.year()),
        )
        .replace("{ano_ref}", &mes.year().to_string())
}

/// Valor menos as retenções federais e o ISS retido. O ISS só é conhecido quando o serviço traz a
/// alíquota (valor × alíquota); sem ela quem calcula é a Sefin e aqui não há como saber.
#[cfg(test)]
pub(crate) fn valor_liquido(
    valor: Valor,
    federais: &nfse_core::modelo::TributosFederais,
    t: &nfse_db::servicos::Tributacao,
) -> Option<Valor> {
    // Os mesmos `Valores` que `montar_dps` grava na DPS.
    let valores = Valores {
        servico: valor,
        desconto_incondicionado: None,
        desconto_condicionado: None,
        issqn: t.issqn.clone(),
        federais: federais.clone(),
        total_tributos: t.total_tributos.clone(),
    };
    liquido_de(&valores)
}

/// Líquido dos `Valores` da nota, ou `None` com ISS retido sem alíquota conhecida.
fn liquido_de(valores: &Valores) -> Option<Valor> {
    let e = crate::valores::estimar(valores);
    (!e.iss_retido_desconhecido(valores)).then_some(e.liquido)
}

/// Valores da nota de locação de imóvel tirados do pedido.
struct ParteDoLocador {
    servico: Valor,
    desconto_incondicionado: Option<Valor>,
    desconto_condicionado: Option<Valor>,
    imovel: Option<Imovel>,
}

/// Na locação de imóvel (99.03), o valor do pedido é o total da operação (`vTotOper`), e a nota
/// leva a parte do locador: `vServ` e os descontos são a copropriedade × os totais, arredondados
/// meio para cima (spec 0007, R4 e Q1). Nos outros subitens, o valor do pedido, sem descontos.
fn parte_do_locador(servico: &Servico, pedido: &PedidoEmissao) -> ParteDoLocador {
    let imovel_99_03 = tipo_de_locacao(&servico.codigo_trib_nac) == Some(TipoLocacao::Imovel);
    let Some(mut imovel) = pedido.imovel.clone().filter(|_| imovel_99_03) else {
        return ParteDoLocador {
            servico: pedido.valor,
            desconto_incondicionado: None,
            desconto_condicionado: None,
            imovel: pedido.imovel.clone(),
        };
    };
    let l = &mut imovel.locacao;
    l.total_operacao = pedido.valor;
    let parte = |v: Valor| v.aplicar(l.copropriedade);
    ParteDoLocador {
        servico: parte(pedido.valor),
        desconto_incondicionado: l.desconto_incondicionado_total.map(parte),
        desconto_condicionado: l.desconto_condicionado_total.map(parte),
        imovel: Some(imovel),
    }
}

/// Mensagem para as variáveis que sobraram no texto; `campo` abre a frase ("a descrição tem", "as
/// informações complementares têm"). As conhecidas que não puderam ser trocadas dizem o motivo.
pub fn texto_variaveis_desconhecidas(campo: &str, nomes: &[String]) -> String {
    let mut partes = Vec::new();
    let mut desconhecidas = Vec::new();
    for nome in nomes {
        match nome.as_str() {
            "valor_liquido" => partes.push(
                "{valor_liquido} não pode ser calculado: o ISS é retido e o serviço não tem a alíquota do ISS \
                 (a Sefin é quem calcula). Informe a alíquota no serviço ou tire a variável."
                    .to_owned(),
            ),
            "pix" => partes.push(
                "{pix}: a empresa não tem chave PIX cadastrada. Informe a chave no cadastro da empresa ou tire \
                 a variável."
                    .to_owned(),
            ),
            _ => desconhecidas.push(format!("{{{nome}}}")),
        }
    }
    if !desconhecidas.is_empty() {
        partes.push(format!(
            "{campo} variável desconhecida: {} (use {})",
            desconhecidas.join(", "),
            VARIAVEIS_DESCRICAO.map(|v| format!("{{{v}}}")).join(", ")
        ));
    }
    partes.join(" ")
}

/// Valor no formato brasileiro, sem símbolo: `1.250,00`.
pub(crate) fn valor_br(v: Valor) -> String {
    let c = v.centesimos();
    let sinal = if c < 0 { "-" } else { "" };
    let c = c.unsigned_abs();
    let inteiro = (c / 100).to_string();
    let mut milhares = String::new();
    for (i, d) in inteiro.chars().enumerate() {
        if i > 0 && (inteiro.len() - i).is_multiple_of(3) {
            milhares.push('.');
        }
        milhares.push(d);
    }
    format!("{sinal}{milhares},{:02}", c % 100)
}

/// Variáveis `{nome}` que sobraram no texto (digitadas errado ou inexistentes).
pub fn variaveis_desconhecidas(texto: &str) -> Vec<String> {
    let mut achadas = Vec::new();
    let mut resto = texto;
    while let Some(ini) = resto.find('{') {
        let depois = &resto[ini + 1..];
        let Some(fim) = depois.find('}') else { break };
        let nome = &depois[..fim];
        if !nome.is_empty()
            && nome
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
            && !achadas.iter().any(|a| a == nome)
        {
            achadas.push(nome.to_owned());
        }
        resto = depois;
    }
    achadas
}

pub(crate) fn mes_anterior(data: NaiveDate) -> NaiveDate {
    let primeiro = data.with_day(1).expect("dia 1 existe");
    primeiro
        .pred_opt()
        .expect("data válida")
        .with_day(1)
        .expect("dia 1 existe")
}

/// Retenção de até R$ 10,00 é dispensada, em centavos: IRRF (Lei 9.430/1996, art. 67) e PIS, COFINS e
/// CSLL somados (Lei 10.833/2003, art. 31, § 3º). É o que dá nota de até R$ 666,66 com IRRF de 1,5% e de
/// até R$ 215,05 com 4,65% de PIS, COFINS e CSLL.
const LIMITE_DISPENSA_RETENCAO: i64 = 1_000;

/// Tributos federais da nota: os percentuais de retenção do serviço viram valores sobre o valor da nota.
/// IRRF ou PIS/COFINS/CSLL retidos de até R$ 10,00 são dispensados: a nota sai como se o serviço não os
/// retivesse (PIS e COFINS de apuração própria continuam).
pub fn federais_da_nota(t: &nfse_db::servicos::Tributacao, valor: Valor) -> nfse_core::modelo::TributosFederais {
    federais_com_escolha(t, valor, ReterNota::default())
}

/// Como `federais_da_nota`, com a escolha da emissão: `ReterNota::irrf_ate_o_limite` e
/// `ReterNota::contribuicoes_ate_o_limite` retêm mesmo sem passar de R$ 10,00 (outras notas do
/// período, somadas, passam do limite).
pub fn federais_com_escolha(
    t: &nfse_db::servicos::Tributacao,
    valor: Valor,
    reter: ReterNota,
) -> nfse_core::modelo::TributosFederais {
    let dispensaveis = retencoes_dispensaveis(t, valor);
    let irrf = dispensaveis.irrf.is_some() && !reter.irrf_ate_o_limite;
    let contribuicoes = dispensaveis.contribuicoes.is_some() && !reter.contribuicoes_ate_o_limite;
    if !irrf && !contribuicoes {
        return calcular_federais(t, valor);
    }
    let mut t = t.clone();
    if irrf {
        t.retencoes.irrf = None;
        t.federais.retencao_irrf = None;
    }
    if contribuicoes {
        t.retencoes.csll = None;
        t.retencoes.pis = None;
        t.retencoes.cofins = None;
        t.federais.retencao_csll = None;
        if let Some(pc) = t.federais.pis_cofins.as_mut() {
            pc.tipo_retencao = pc.tipo_retencao.map(|_| 0);
        }
    }
    calcular_federais(&t, valor)
}

/// Retenções da nota que não passam de R$ 10,00, com o valor que seria retido: são dispensadas, salvo
/// escolha na emissão.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RetencoesDispensaveis {
    pub irrf: Option<Valor>,
    /// PIS, COFINS e CSLL somados (`vRetCSLL`).
    pub contribuicoes: Option<Valor>,
}

pub fn retencoes_dispensaveis(t: &nfse_db::servicos::Tributacao, valor: Valor) -> RetencoesDispensaveis {
    let f = calcular_federais(t, valor);
    let ate_o_limite = |v: Option<Valor>| v.filter(|v| (1..=LIMITE_DISPENSA_RETENCAO).contains(&v.centesimos()));
    RetencoesDispensaveis {
        irrf: ate_o_limite(f.retencao_irrf),
        contribuicoes: ate_o_limite(f.retencao_csll),
    }
}

fn calcular_federais(t: &nfse_db::servicos::Tributacao, valor: Valor) -> nfse_core::modelo::TributosFederais {
    let r = &t.retencoes;
    let mut f = t.federais.clone();
    let aplicar = |p: Option<nfse_core::Percentual>| p.map(|p| valor.aplicar(p));
    f.retencao_irrf = aplicar(r.irrf).or(f.retencao_irrf);
    // NT 007/2026: PIS, COFINS e CSLL retidos vão somados em vRetCSLL (o tpRetPisCofins diz quais
    // entram); vPis/vCofins são débito de apuração própria e não entram no vTotalRet nem no vLiq.
    let retidos: Vec<Valor> = [r.csll, r.pis, r.cofins].into_iter().filter_map(aplicar).collect();
    if !retidos.is_empty() {
        f.retencao_csll = Some(Valor::de_centesimos(retidos.iter().map(|v| v.centesimos()).sum()));
    }
    f.retencao_cp = aplicar(r.cp).or(f.retencao_cp);
    if r.pis.is_some() || r.cofins.is_some() {
        let pc = f.pis_cofins.get_or_insert_with(|| nfse_core::modelo::PisCofins {
            cst: "01".into(),
            base_calculo: None,
            aliquota_pis: None,
            aliquota_cofins: None,
            valor_pis: None,
            valor_cofins: None,
            tipo_retencao: None,
        });
        // Como no Portal Nacional, o retido também segue como débito de apuração própria (vPis/vCofins
        // com os mesmos valores somados em vRetCSLL); sem eles o DANFSe sai com PIS e COFINS zerados e a
        // Sefin não os desconta da base do IBS/CBS. Tributo não retido usa a alíquota própria, truncada.
        pc.base_calculo = Some(valor);
        pc.aliquota_pis = r.pis.or(pc.aliquota_pis);
        pc.aliquota_cofins = r.cofins.or(pc.aliquota_cofins);
        pc.valor_pis = aplicar(r.pis).or_else(|| pc.aliquota_pis.map(|p| valor.aplicar_truncado(p)));
        pc.valor_cofins = aplicar(r.cofins).or_else(|| pc.aliquota_cofins.map(|p| valor.aplicar_truncado(p)));
    } else if let Some(pc) = f.pis_cofins.as_mut()
        && matches!(pc.cst.as_str(), "01" | "02")
        && (pc.aliquota_pis.is_some() || pc.aliquota_cofins.is_some())
    {
        // Apuração própria: o Emissor Web manda base, alíquotas e valores (truncados no centavo) e a
        // Sefin desconta vPis e vCofins da base do IBS/CBS; sem eles a base fica só menos o ISS.
        pc.base_calculo = Some(valor);
        pc.valor_pis = pc.aliquota_pis.map(|p| valor.aplicar_truncado(p));
        pc.valor_cofins = pc.aliquota_cofins.map(|p| valor.aplicar_truncado(p));
        // Retidos pelo tipo do cadastro (sem percentual de retenção): como no Portal Nacional, vPis e
        // vCofins seguem na DPS e também entram na soma de vRetCSLL.
        let (pis_retido, cofins_retida) = match pc.tipo_retencao {
            Some(1 | 3 | 4) => (true, true),
            Some(5 | 9) => (true, false),
            Some(6 | 7) => (false, true),
            _ => (false, false),
        };
        let retidos = [(pis_retido, pc.valor_pis), (cofins_retida, pc.valor_cofins)]
            .into_iter()
            .filter_map(|(retido, v)| v.filter(|_| retido))
            .map(|v| v.centesimos())
            .sum::<i64>();
        if retidos > 0 {
            let csll = f.retencao_csll.map_or(0, |v| v.centesimos());
            f.retencao_csll = Some(Valor::de_centesimos(csll + retidos));
        }
    }
    // Com retenção percentual no serviço, o tipo sai dela (e não do que ficou no cadastro).
    if (r.pis.is_some() || r.cofins.is_some() || r.csll.is_some())
        && let Some(pc) = f.pis_cofins.as_mut()
    {
        pc.tipo_retencao = Some(tipo_retencao_pis_cofins(
            r.pis.is_some(),
            r.cofins.is_some(),
            r.csll.is_some(),
        ));
    }
    f
}

/// `tpRetPisCofins` para a combinação de tributos retidos.
fn tipo_retencao_pis_cofins(pis: bool, cofins: bool, csll: bool) -> u8 {
    match (pis, cofins, csll) {
        (false, false, false) => 0,
        (true, true, true) => 3,
        (true, true, false) => 4,
        (true, false, false) => 5,
        (false, true, false) => 6,
        (false, true, true) => 7,
        (false, false, true) => 8,
        (true, false, true) => 9,
    }
}

/// Monta o modelo da DPS a partir dos cadastros. O número é provisório até a reserva.
pub fn montar_dps(
    empresa: &Empresa,
    tomador: Option<&TomadorVinculado>,
    servico: &Servico,
    pedido: &PedidoEmissao,
    emissao: DateTime<FixedOffset>,
) -> Dps {
    let mes = pedido
        .mes_referencia
        .unwrap_or_else(|| mes_anterior(emissao.date_naive()));
    let t = &tributacao_da_nota(servico, tomador, pedido.reter);
    let locacao = parte_do_locador(servico, pedido);
    let valor = locacao.servico;
    let federais = federais_com_escolha(t, valor, pedido.reter);
    let liquido = liquido_de(&Valores {
        servico: valor,
        desconto_incondicionado: locacao.desconto_incondicionado,
        desconto_condicionado: locacao.desconto_condicionado,
        issqn: t.issqn.clone(),
        federais: federais.clone(),
        total_tributos: t.total_tributos.clone(),
    });
    let variaveis = |texto: &str| {
        let mut texto = aplicar_mes_ref(texto, mes)
            .replace("{competencia}", &emissao.format("%m/%Y").to_string())
            .replace("{data_emissao}", &emissao.format("%d/%m/%Y").to_string())
            .replace("{tomador}", tomador.map_or("", |t| t.tomador.nome.as_str()))
            .replace("{empresa}", &empresa.nome)
            .replace("{valor}", &valor_br(valor));
        // Sem como calcular (ISS retido sem alíquota no serviço) ou sem chave PIX cadastrada, a
        // variável fica e a emissão é barrada com o motivo.
        if let Some(liquido) = liquido {
            texto = texto.replace("{valor_liquido}", &valor_br(liquido));
        }
        if let Some(pix) = &empresa.chave_pix {
            texto = texto.replace("{pix}", pix.as_str());
        }
        texto
    };
    let descricao = variaveis(pedido.descricao.as_deref().unwrap_or(&servico.descricao));
    Dps {
        ambiente: empresa.ambiente,
        leiaute: LeiauteDps::padrao(empresa.ambiente),
        emissao,
        versao_aplicativo: VERSAO_APLICATIVO.into(),
        serie: empresa.serie.clone(),
        numero: 1,
        // Competência = data da emissão; o mês de referência vai só na descrição.
        competencia: emissao.date_naive(),
        municipio_emissor: empresa.municipio_emissor.clone(),
        substituicao: None,
        prestador: Prestador {
            documento: Documento::Cnpj(empresa.cnpj.clone()),
            inscricao_municipal: empresa.im_para_dps(empresa.ambiente).map(str::to_owned),
            telefone: empresa.telefone.clone(),
            email: empresa.email.clone(),
            regime: empresa.regime.clone(),
        },
        tomador: tomador.map(|t| t.tomador.clone()),
        // CPF inválido fica de fora da DPS; `Emissor::validar` aponta o erro no campo.
        destinatario: pedido.beneficiario.as_ref().and_then(|b| {
            Some(Destinatario {
                cpf: nfse_core::Cpf::parse(&b.cpf).ok()?,
                nome: b.nome.trim().to_owned(),
            })
        }),
        servico: ServicoDps {
            municipio_prestacao: pedido
                .local_prestacao
                .clone()
                .unwrap_or_else(|| empresa.municipio_emissor.clone()),
            codigo_tributacao_nacional: servico.codigo_trib_nac.clone(),
            codigo_tributacao_municipal: servico.codigo_trib_mun.clone(),
            descricao,
            nbs: servico.nbs.clone(),
            obra: pedido.obra.clone(),
            informacoes_complementares: pedido.informacoes_complementares.as_deref().map(variaveis),
        },
        valores: Valores {
            servico: valor,
            desconto_incondicionado: locacao.desconto_incondicionado,
            desconto_condicionado: locacao.desconto_condicionado,
            issqn: t.issqn.clone(),
            federais,
            total_tributos: t.total_tributos.clone(),
        },
        ibs_cbs: t.ibs_cbs.clone().map(|mut i| {
            i.governamental = tomador
                .and_then(|t| t.tipo.ente_governamental())
                .map(|ente| OperacaoGovernamental {
                    ente,
                    tipo_operacao: PAGAMENTO_POSTERIOR,
                });
            i.imovel = locacao.imovel;
            i.bens_moveis = pedido.bens_moveis.clone();
            i
        }),
    }
}
