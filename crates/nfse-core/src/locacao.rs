//! Locação de bens imóveis (subitem 99.03) e móveis (99.04) da NT 009.
//!
//! A tabela de correlação do anexo VIII (`cTribNac` × NBS × `cIndOp` × `cClassTrib`) fica em
//! `dados/correlacao-locacao.tsv`, gerado pelo exemplo `gerar_lista_servicos` a partir da planilha
//! oficial.

use std::fmt;
use std::str::FromStr;
use std::sync::OnceLock;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::{Percentual, Valor};

const TSV: &str = include_str!("../dados/correlacao-locacao.tsv");

/// Tipo de nota de locação, pelo subitem do `cTribNac`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoLocacao {
    /// Subitem 99.03: locação, cessão onerosa e arrendamento de bens imóveis (`IBSCBS/imovel`).
    Imovel,
    /// Subitem 99.04: locação de bens móveis (`IBSCBS/bensMoveis`).
    BensMoveis,
}

pub fn tipo_de_locacao(codigo_tributacao_nacional: &str) -> Option<TipoLocacao> {
    if codigo_tributacao_nacional.len() != 6 {
        return None;
    }
    // `get`: com caractere multibyte, o byte 4 pode cair no meio dele.
    match codigo_tributacao_nacional.get(..4)? {
        "9903" => Some(TipoLocacao::Imovel),
        "9904" => Some(TipoLocacao::BensMoveis),
        _ => None,
    }
}

/// `IBSCBS/imovel` (`TCRTCInfoImovel`) da nota 99.03, com os dados da locação e as unidades.
/// É a cópia do cadastro usada na nota (ADR 0019): a DPS gravada não muda se o cadastro mudar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Imovel {
    /// Imóvel do cadastro de onde a cópia saiu; não vai no XML.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id_cadastro: Option<i64>,
    /// `cMun`: município do imóvel (IBGE).
    pub municipio: String,
    /// `gLocacao`
    pub locacao: Locacao,
    /// `gUnidImob`: de 1 a 99.
    pub unidades: Vec<UnidadeImobiliaria>,
}

/// `gLocacao` (`TCRTCLocacaoImovel`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Locacao {
    /// `pCopropriedade`: parte do locador, de 0,01 a 100,00.
    pub copropriedade: Percentual,
    /// `vTotOper`: valor total da operação (o `vServ` é a parte do locador).
    pub total_operacao: Valor,
    /// `vDescIncondTot`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub desconto_incondicionado_total: Option<Valor>,
    /// `vDescCondTot`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub desconto_condicionado_total: Option<Valor>,
    /// `dVencOrig`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vencimento_original: Option<NaiveDate>,
}

/// `gUnidImob` (`TCRTCUnidadesImobiliarias`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnidadeImobiliaria {
    /// `inscImobFisc`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inscricao_imobiliaria: Option<String>,
    pub identificacao: IdentificacaoUnidade,
    /// `gAjusteBCLocImoveis`: até 10.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ajustes: Vec<AjusteBc>,
}

/// Escolha `cCIB | end` da unidade imobiliária.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IdentificacaoUnidade {
    /// `cCIB`: Cadastro Imobiliário Brasileiro, 8 caracteres.
    Cib(String),
    /// `end` (`TCEnderImovel`, só a forma nacional).
    Endereco(EnderecoImovel),
}

/// `end` da unidade imobiliária; ao contrário do endereço da obra, o bairro é opcional.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnderecoImovel {
    pub cep: String,
    pub logradouro: String,
    pub numero: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub complemento: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bairro: Option<String>,
}

/// `gAjusteBCLocImoveis` (`TCRTCValoresBCImoveis`): parcela incluída no aluguel que não integra a
/// base de cálculo do IBS e da CBS.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AjusteBc {
    pub tipo: TipoAjusteBc,
    /// `xTpAjusteBCLocImoveis`: obrigatório no tipo 99 e só nele vai para o XML.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub descricao: Option<String>,
    /// `vAjusteBCLocImoveis`
    pub valor: Valor,
}

/// `tpAjusteBCLocImoveis` (`TSAjusteBCLocImoveis`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoAjusteBc {
    /// 01: tributos inclusos no aluguel (IPTU, contribuição de melhoria).
    Tributos,
    /// 02: emolumentos inclusos no aluguel.
    Emolumentos,
    /// 03: condomínio incluso no aluguel.
    Condominio,
    /// 04: redutor social (só imóvel residencial).
    RedutorSocial,
    /// 99: outras parcelas inclusas no aluguel.
    Outros,
}

impl TipoAjusteBc {
    pub const TODOS: [TipoAjusteBc; 5] = [
        Self::Tributos,
        Self::Emolumentos,
        Self::Condominio,
        Self::RedutorSocial,
        Self::Outros,
    ];

    /// Código do leiaute (`01`, `02`, `03`, `04` ou `99`).
    pub fn como_texto(self) -> &'static str {
        match self {
            Self::Tributos => "01",
            Self::Emolumentos => "02",
            Self::Condominio => "03",
            Self::RedutorSocial => "04",
            Self::Outros => "99",
        }
    }

    /// NBS em que o tipo é aceito (`None`: qualquer uma).
    pub fn nbs_aceitas(self) -> Option<&'static [&'static str]> {
        match self {
            Self::Tributos | Self::Emolumentos | Self::Condominio => Some(&[NBS_RESIDENCIAL, NBS_NAO_RESIDENCIAL]),
            Self::RedutorSocial => Some(&[NBS_RESIDENCIAL]),
            Self::Outros => None,
        }
    }
}

impl fmt::Display for TipoAjusteBc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.como_texto())
    }
}

impl FromStr for TipoAjusteBc {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::TODOS
            .into_iter()
            .find(|t| t.como_texto() == s)
            .ok_or_else(|| format!("tipo de ajuste {s} inválido (01, 02, 03, 04 ou 99)"))
    }
}

/// NBS 1.1002.10.00, locação de imóveis residenciais.
pub const NBS_RESIDENCIAL: &str = "110021000";
/// NBS 1.1002.20.00, locação de imóveis não residenciais.
pub const NBS_NAO_RESIDENCIAL: &str = "110022000";

/// `IBSCBS/bensMoveis` (`TCRTCInfoBensMoveis`) da nota 99.04.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BemMovel {
    /// `cNCMBemMovel`: 8 dígitos.
    pub ncm: String,
    /// `xNCMBemMovel`: até 150 caracteres.
    pub descricao: String,
    /// `qtdNCMBemMovel`: de 1 a 999.
    pub quantidade: u16,
}

/// NBS com os pontos (`1.1002.10.00`), para mensagens.
pub fn nbs_com_pontos(nbs: &str) -> String {
    if nbs.len() == 9 && nbs.is_ascii() {
        format!("{}.{}.{}.{}", &nbs[..1], &nbs[1..5], &nbs[5..7], &nbs[7..])
    } else {
        nbs.to_string()
    }
}

/// `cTribNac` com os pontos (`99.03.01`), para mensagens.
fn subitem_com_pontos(codigo: &str) -> String {
    if codigo.len() == 6 && codigo.is_ascii() {
        format!("{}.{}.{}", &codigo[..2], &codigo[2..4], &codigo[4..])
    } else {
        codigo.to_string()
    }
}

/// Lista legível: "a", "a ou b", "a, b ou c".
fn ou(itens: &[String]) -> String {
    match itens {
        [] => String::new(),
        [um] => um.clone(),
        [inicio @ .., ultimo] => format!("{} ou {ultimo}", inicio.join(", ")),
    }
}

fn sem_repetir<'a>(itens: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut lista: Vec<String> = Vec::new();
    for i in itens {
        if !lista.iter().any(|x| x == i) {
            lista.push(i.to_string());
        }
    }
    lista
}

/// Confere NBS, `cIndOp` e `cClassTrib` com o anexo VIII (spec 0007, R8). Devolve o campo errado e
/// a mensagem com o que é aceito; `None` se a combinação existe ou se o subitem não tem tabela.
pub fn conferir_correlacao(
    codigo_tributacao_nacional: &str,
    nbs: Option<&str>,
    indicador_operacao: &str,
    classificacao_tributaria: &str,
) -> Option<(&'static str, String)> {
    let todas = combinacoes(codigo_tributacao_nacional);
    if todas.is_empty() {
        return None;
    }
    let subitem = subitem_com_pontos(codigo_tributacao_nacional);
    let nbs_aceitas = || {
        ou(&sem_repetir(todas.iter().map(|c| c.nbs))
            .iter()
            .map(|n| nbs_com_pontos(n))
            .collect::<Vec<_>>())
    };
    let Some(nbs) = nbs else {
        return Some((
            "servico.nbs",
            format!("a nota do subitem {subitem} exige a NBS: {}", nbs_aceitas()),
        ));
    };
    let da_nbs: Vec<&Combinacao> = todas.iter().filter(|c| c.nbs == nbs).collect();
    if da_nbs.is_empty() {
        return Some((
            "servico.nbs",
            format!(
                "a NBS {} não é aceita no subitem {subitem} (anexo VIII); use {}",
                nbs_com_pontos(nbs),
                nbs_aceitas()
            ),
        ));
    }
    let com_ind_op: Vec<&&Combinacao> = da_nbs
        .iter()
        .filter(|c| c.indicador_operacao == indicador_operacao)
        .collect();
    if com_ind_op.is_empty() {
        return Some((
            "ibs_cbs.indicador_operacao",
            format!(
                "no subitem {subitem} com a NBS {}, o cIndOp deve ser {} (anexo VIII), não {indicador_operacao}",
                nbs_com_pontos(nbs),
                ou(&sem_repetir(da_nbs.iter().map(|c| c.indicador_operacao)))
            ),
        ));
    }
    if com_ind_op
        .iter()
        .any(|c| c.classificacao_tributaria == classificacao_tributaria)
    {
        return None;
    }
    Some((
        "ibs_cbs.classificacao_tributaria",
        format!(
            "no subitem {subitem} com a NBS {} e o cIndOp {indicador_operacao}, o cClassTrib deve ser {} (anexo VIII), não {classificacao_tributaria}",
            nbs_com_pontos(nbs),
            ou(&sem_repetir(com_ind_op.iter().map(|c| c.classificacao_tributaria)))
        ),
    ))
}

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
    use crate::modelo::testes::dps_exemplo;
    use crate::modelo::{Dps, IbsCbs, LeiauteDps, TributacaoIssqn};

    fn imovel() -> Imovel {
        Imovel {
            id_cadastro: Some(7),
            municipio: "3511102".into(),
            locacao: Locacao {
                copropriedade: Percentual::parse("100").unwrap(),
                total_operacao: Valor::parse("3000").unwrap(),
                desconto_incondicionado_total: None,
                desconto_condicionado_total: None,
                vencimento_original: None,
            },
            unidades: vec![UnidadeImobiliaria {
                inscricao_imobiliaria: Some("123.456".into()),
                identificacao: IdentificacaoUnidade::Cib("ABCD1234".into()),
                ajustes: vec![AjusteBc {
                    tipo: TipoAjusteBc::Condominio,
                    descricao: None,
                    valor: Valor::parse("500").unwrap(),
                }],
            }],
        }
    }

    /// DPS fictícia de aluguel residencial (99.03.01) que passa na validação.
    fn dps_aluguel() -> Dps {
        let mut dps = dps_exemplo();
        dps.servico.codigo_tributacao_nacional = "990301".into();
        dps.servico.nbs = Some(NBS_RESIDENCIAL.into());
        dps.valores.issqn.tributacao = TributacaoIssqn::NaoIncidencia;
        dps.ibs_cbs = Some(IbsCbs {
            consumo_pessoal: None,
            indicador_operacao: "020101".into(),
            destinatario_diferente_do_tomador: false,
            cst: "200".into(),
            classificacao_tributaria: "200027".into(),
            governamental: None,
            imovel: Some(imovel()),
            bens_moveis: Vec::new(),
        });
        dps
    }

    fn dps_bens_moveis() -> Dps {
        let mut dps = dps_aluguel();
        dps.servico.codigo_tributacao_nacional = "990401".into();
        dps.servico.nbs = Some("111011100".into());
        let i = dps.ibs_cbs.as_mut().unwrap();
        i.indicador_operacao = "010101".into();
        i.cst = "000".into();
        i.classificacao_tributaria = "000001".into();
        i.imovel = None;
        i.bens_moveis = vec![BemMovel {
            ncm: "87032100".into(),
            descricao: "Automóvel".into(),
            quantidade: 1,
        }];
        dps
    }

    fn erros_em(dps: &Dps, campo: &str) -> Vec<String> {
        dps.validar().into_iter().filter(|e| e.starts_with(campo)).collect()
    }

    fn imovel_de(dps: &mut Dps) -> &mut Imovel {
        dps.ibs_cbs.as_mut().unwrap().imovel.as_mut().unwrap()
    }

    #[test]
    fn notas_de_locacao_validas() {
        assert_eq!(dps_aluguel().validar(), Vec::<String>::new());
        assert_eq!(dps_bens_moveis().validar(), Vec::<String>::new());
        assert_eq!(tipo_de_locacao("990305"), Some(TipoLocacao::Imovel));
        assert_eq!(tipo_de_locacao("990401"), Some(TipoLocacao::BensMoveis));
        assert_eq!(tipo_de_locacao("990101"), None);
    }

    /// CA11: sem imóvel, sem unidade, ajuste 04 em imóvel não residencial e tipo 99 sem descrição.
    #[test]
    fn imovel_incompleto_e_recusado() {
        let mut sem = dps_aluguel();
        sem.ibs_cbs.as_mut().unwrap().imovel = None;
        assert_eq!(erros_em(&sem, "ibs_cbs.imovel:").len(), 1, "{:?}", sem.validar());

        let mut sem_unidade = dps_aluguel();
        imovel_de(&mut sem_unidade).unidades.clear();
        assert_eq!(erros_em(&sem_unidade, "ibs_cbs.imovel.unidades:").len(), 1);

        let mut redutor = dps_aluguel();
        redutor.servico.nbs = Some(NBS_NAO_RESIDENCIAL.into());
        imovel_de(&mut redutor).unidades[0].ajustes[0].tipo = TipoAjusteBc::RedutorSocial;
        let e = erros_em(&redutor, "ibs_cbs.imovel.unidades[1].ajustes[1]:");
        assert!(e[0].contains("1.1002.10.00"), "{e:?}");

        let mut outros = dps_aluguel();
        imovel_de(&mut outros).unidades[0].ajustes[0].tipo = TipoAjusteBc::Outros;
        assert_eq!(erros_em(&outros, "ibs_cbs.imovel.unidades[1].ajustes[1]:").len(), 1);
        imovel_de(&mut outros).unidades[0].ajustes[0].descricao = Some("Seguro incêndio".into());
        assert_eq!(outros.validar(), Vec::<String>::new());
    }

    /// CA3 no nível da DPS, mais o CIB fora do `TSCodCIB` e 100 unidades.
    #[test]
    fn copropriedade_cib_e_unidades_no_limite() {
        for (p, erro) in [("0", true), ("0.01", false), ("100", false), ("100.01", true)] {
            let mut dps = dps_aluguel();
            imovel_de(&mut dps).locacao.copropriedade = Percentual::parse(p).unwrap();
            assert_eq!(
                !erros_em(&dps, "ibs_cbs.imovel.locacao.copropriedade:").is_empty(),
                erro,
                "{p}"
            );
        }
        let mut cib = dps_aluguel();
        imovel_de(&mut cib).unidades[0].identificacao = IdentificacaoUnidade::Cib("ABC1234".into());
        assert_eq!(erros_em(&cib, "ibs_cbs.imovel.unidades[1].cib:").len(), 1);

        let mut muitas = dps_aluguel();
        let unidade = imovel_de(&mut muitas).unidades[0].clone();
        imovel_de(&mut muitas).unidades = vec![unidade; 100];
        assert_eq!(erros_em(&muitas, "ibs_cbs.imovel.unidades:").len(), 1);
        imovel_de(&mut muitas).unidades.pop();
        assert_eq!(muitas.validar(), Vec::<String>::new());
    }

    #[test]
    fn unidade_por_endereco_sem_bairro() {
        let mut dps = dps_aluguel();
        imovel_de(&mut dps).unidades[0].identificacao = IdentificacaoUnidade::Endereco(EnderecoImovel {
            cep: "15800000".into(),
            logradouro: "RUA EXEMPLO".into(),
            numero: "10".into(),
            complemento: Some("APTO 2".into()),
            bairro: None,
        });
        assert_eq!(dps.validar(), Vec::<String>::new());
    }

    /// CA12: nota 99.04 sem bem móvel ou com NCM de 7 dígitos.
    #[test]
    fn bens_moveis_incompletos_sao_recusados() {
        let mut sem = dps_bens_moveis();
        sem.ibs_cbs.as_mut().unwrap().bens_moveis.clear();
        assert_eq!(erros_em(&sem, "ibs_cbs.bens_moveis:").len(), 1);

        let mut ncm = dps_bens_moveis();
        ncm.ibs_cbs.as_mut().unwrap().bens_moveis[0].ncm = "8703210".into();
        assert_eq!(erros_em(&ncm, "ibs_cbs.bens_moveis[1].ncm:").len(), 1);

        let mut zero = dps_bens_moveis();
        zero.ibs_cbs.as_mut().unwrap().bens_moveis[0].quantidade = 0;
        assert_eq!(erros_em(&zero, "ibs_cbs.bens_moveis[1].quantidade:").len(), 1);
    }

    /// `xNCMBemMovel` e `xTpAjusteBCLocImoveis` são `TSDesc150` (`TSString`): travessão e aspas
    /// curvas seriam rejeitados pela Sefin depois de reservado o número.
    #[test]
    fn descricoes_da_locacao_seguem_o_tsstring() {
        let mut bem = dps_bens_moveis();
        bem.ibs_cbs.as_mut().unwrap().bens_moveis[0].descricao = "Cadeira — modelo X".into();
        assert_eq!(erros_em(&bem, "ibs_cbs.bens_moveis[1].descricao:").len(), 1);

        let mut ajuste = dps_aluguel();
        imovel_de(&mut ajuste).unidades[0].ajustes = vec![AjusteBc {
            tipo: TipoAjusteBc::Outros,
            descricao: Some("Seguro “incêndio”".into()),
            valor: Valor::parse("10").unwrap(),
        }];
        let erros = ajuste.validar();
        assert!(erros.iter().any(|e| e.contains("ajustes[1].descricao:")), "{erros:?}");
        // O cadastro do imóvel usa as mesmas regras.
        let unidades = &imovel_de(&mut ajuste).unidades;
        assert_eq!(crate::modelo::erros_das_unidades(unidades).len(), 1);
    }

    /// O leiaute 1.02 limita `gAjusteBCLocImoveis` a 10 por unidade (eram 1.000 na 1.01).
    #[test]
    fn no_maximo_dez_ajustes_por_unidade() {
        let mut dps = dps_aluguel();
        let ajuste = AjusteBc {
            tipo: TipoAjusteBc::Outros,
            descricao: Some("Seguro incêndio".into()),
            valor: Valor::parse("10").unwrap(),
        };
        imovel_de(&mut dps).unidades[0].ajustes = vec![ajuste.clone(); 10];
        assert!(erros_em(&dps, "ibs_cbs.imovel.unidades[1].ajustes:").is_empty());
        imovel_de(&mut dps).unidades[0].ajustes.push(ajuste);
        assert_eq!(erros_em(&dps, "ibs_cbs.imovel.unidades[1].ajustes:").len(), 1);
    }

    #[test]
    fn codigo_com_caractere_multibyte_nao_derruba() {
        assert_eq!(tipo_de_locacao("9éé9"), None);
        assert_eq!(tipo_de_locacao("99é3"), None);
    }

    /// CA13 e CA22: combinações fora do anexo VIII, com o que é aceito na mensagem.
    #[test]
    fn combinacao_fora_do_anexo_viii_e_recusada() {
        let mut ind_op = dps_aluguel();
        ind_op.ibs_cbs.as_mut().unwrap().indicador_operacao = "020201".into();
        let e = erros_em(&ind_op, "ibs_cbs.indicador_operacao:");
        assert!(e[0].contains("020101 ou 030101"), "{e:?}");

        let mut class_trib = dps_aluguel();
        let i = class_trib.ibs_cbs.as_mut().unwrap();
        i.cst = "000".into();
        i.classificacao_tributaria = "000001".into();
        let e = erros_em(&class_trib, "ibs_cbs.classificacao_tributaria:");
        assert!(e[0].contains("200027, 200026 ou 221001"), "{e:?}");

        // CA22: 020102 só com imóvel não residencial
        let mut residencial = dps_aluguel();
        residencial.ibs_cbs.as_mut().unwrap().indicador_operacao = "020102".into();
        assert_eq!(erros_em(&residencial, "ibs_cbs.indicador_operacao:").len(), 1);
        residencial.servico.nbs = Some(NBS_NAO_RESIDENCIAL.into());
        assert_eq!(residencial.validar(), Vec::<String>::new());

        let mut sem_nbs = dps_aluguel();
        sem_nbs.servico.nbs = None;
        assert_eq!(erros_em(&sem_nbs, "servico.nbs:").len(), 1);
    }

    /// CA14 (R9): imóvel ou bens móveis em outro subitem.
    #[test]
    fn locacao_em_outro_subitem_e_recusada() {
        let mut dps = dps_aluguel();
        dps.servico.codigo_tributacao_nacional = "010101".into();
        dps.valores.issqn.tributacao = TributacaoIssqn::Tributavel;
        assert_eq!(erros_em(&dps, "ibs_cbs.imovel:").len(), 1, "{:?}", dps.validar());

        let mut bens = dps_bens_moveis();
        bens.servico.codigo_tributacao_nacional = "990301".into();
        assert_eq!(erros_em(&bens, "ibs_cbs.bens_moveis:").len(), 1);
    }

    /// CA17 (R12): a locação só existe no leiaute NT 009.
    #[test]
    fn locacao_exige_nt009() {
        let mut dps = dps_aluguel();
        dps.leiaute = LeiauteDps::Nt004;
        let e = erros_em(&dps, "servico.codigo_tributacao_nacional:");
        assert!(e[0].contains("NT 009"), "{e:?}");
    }

    /// CA21 (R16): locação sem incidência de ISS.
    #[test]
    fn locacao_exige_nao_incidencia_de_iss() {
        let mut dps = dps_aluguel();
        dps.valores.issqn.tributacao = TributacaoIssqn::Tributavel;
        assert_eq!(erros_em(&dps, "valores.issqn.tributacao:").len(), 1);
    }

    #[test]
    fn locacao_exige_ibs_cbs() {
        let mut dps = dps_aluguel();
        dps.ibs_cbs = None;
        assert_eq!(erros_em(&dps, "ibs_cbs:").len(), 1, "{:?}", dps.validar());
    }

    /// DPS de outros subitens: o JSON gravado não ganha os campos novos (invariante).
    #[test]
    fn json_sem_locacao_nao_muda_e_com_locacao_vai_e_volta() {
        let mut outra = dps_exemplo();
        outra.ibs_cbs = dps_aluguel().ibs_cbs;
        outra.ibs_cbs.as_mut().unwrap().imovel = None;
        let json = serde_json::to_string(&outra).unwrap();
        assert!(!json.contains("imovel") && !json.contains("bens_moveis"), "{json}");

        for dps in [dps_aluguel(), dps_bens_moveis()] {
            let json = serde_json::to_string(&dps).unwrap();
            assert_eq!(serde_json::from_str::<Dps>(&json).unwrap(), dps);
        }
    }

    #[test]
    fn tipo_de_ajuste_em_texto() {
        for t in TipoAjusteBc::TODOS {
            assert_eq!(t.como_texto().parse::<TipoAjusteBc>(), Ok(t));
        }
        assert!("05".parse::<TipoAjusteBc>().is_err());
        assert_eq!(nbs_com_pontos(NBS_RESIDENCIAL), "1.1002.10.00");
    }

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
