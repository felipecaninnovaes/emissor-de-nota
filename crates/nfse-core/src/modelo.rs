//! Modelo da DPS (leiaute 1.02, NT 009, e 1.01, NT 004) com os grupos que o emissor usa: prestador emitente,
//! tomador nacional, um serviço, ISSQN (com retenção), retenções federais, total de
//! tributos e o grupo IBS/CBS.
//!
//! Grupos ainda não modelados (comércio exterior, evento, deduções, intermediário,
//! reembolso IBS/CBS) entram quando houver cliente que precise deles.
//!
//! Os nomes dos campos seguem o leiaute em português legível; a tag XML de cada um está
//! no comentário. A ordem dos elementos é responsabilidade do gerador em `nfse-xml`.

use chrono::{DateTime, FixedOffset, NaiveDate};
use serde::{Deserialize, Serialize};

use crate::dps::{DpsId, DpsIdInvalido, Inscricao};
use crate::locacao::{BemMovel, IdentificacaoUnidade, Imovel, TipoLocacao, UnidadeImobiliaria};
use crate::{Cnpj, Cpf, Percentual, Valor};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ambiente {
    Producao,
    /// Produção Restrita (homologação).
    Homologacao,
}

impl Ambiente {
    /// `tpAmb`
    pub fn codigo(self) -> &'static str {
        match self {
            Ambiente::Producao => "1",
            Ambiente::Homologacao => "2",
        }
    }
}

/// Esquema XML da DPS. A Sefin troca o leiaute por ambiente em datas diferentes, então o
/// emissor gera o que o ambiente de destino aceita (Configurações).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LeiauteDps {
    /// NT 009 (versão 1.02 do leiaute): `finNFSe` em `infDPS`, `cNBS` antes de `xDescServ`, `CST` e
    /// `cClassTrib` em `IBSCBS/valores/trib`.
    #[default]
    Nt009,
    /// NT 004 (com `tpRetPisCofins` da NT 007): o leiaute vigente em Produção até a NT 009 entrar.
    Nt004,
}

impl LeiauteDps {
    /// Valor gravado nas configurações.
    pub fn codigo(self) -> &'static str {
        match self {
            LeiauteDps::Nt009 => "nt009",
            LeiauteDps::Nt004 => "nt004",
        }
    }

    pub fn do_codigo(codigo: &str) -> Option<Self> {
        match codigo {
            "nt009" => Some(LeiauteDps::Nt009),
            "nt004" => Some(LeiauteDps::Nt004),
            _ => None,
        }
    }

    /// Versão do leiaute (`DPS/@versao` e `pedRegEvento/@versao`). Desde 07/12/2026 a Produção
    /// Restrita só aceita a 1.02 (E1235 no `TVerNFSe` com a 1.01); a Produção recebe a 1.01
    /// (NT 004) no ambiente em que o app emite.
    pub fn versao(self) -> &'static str {
        match self {
            LeiauteDps::Nt009 => "1.02",
            LeiauteDps::Nt004 => "1.01",
        }
    }

    /// Padrão de cada ambiente: a Produção Restrita recebe as mudanças primeiro.
    pub fn padrao(ambiente: Ambiente) -> Self {
        match ambiente {
            Ambiente::Homologacao => LeiauteDps::Nt009,
            Ambiente::Producao => LeiauteDps::Nt004,
        }
    }
}

/// CNPJ ou CPF (grupo de escolha `CNPJ|CPF` do leiaute).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Documento {
    Cnpj(Cnpj),
    Cpf(Cpf),
}

impl Documento {
    pub fn inscricao(&self) -> Inscricao {
        match self {
            Documento::Cnpj(c) => Inscricao::Cnpj(c.clone()),
            Documento::Cpf(c) => Inscricao::Cpf(c.clone()),
        }
    }
}

/// `opSimpNac`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SituacaoSimples {
    NaoOptante,
    Mei,
    MeEpp,
}

impl SituacaoSimples {
    pub fn codigo(self) -> &'static str {
        match self {
            SituacaoSimples::NaoOptante => "1",
            SituacaoSimples::Mei => "2",
            SituacaoSimples::MeEpp => "3",
        }
    }
}

/// `regApTribSN` (só para ME/EPP optante).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApuracaoSimples {
    /// 1 – tributos federais e municipal pelo SN.
    TudoNoSimples,
    /// 2 – federais pelo SN e ISSQN por fora.
    IssqnPorFora,
    /// 3 – federais e municipal por fora do SN.
    TudoPorFora,
}

impl ApuracaoSimples {
    pub fn codigo(self) -> &'static str {
        match self {
            ApuracaoSimples::TudoNoSimples => "1",
            ApuracaoSimples::IssqnPorFora => "2",
            ApuracaoSimples::TudoPorFora => "3",
        }
    }
}

/// `regTrib`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegimeTributario {
    pub simples: SituacaoSimples,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub apuracao_simples: Option<ApuracaoSimples>,
    /// `regEspTrib`: 0 nenhum, 1 cooperativa, 2 estimativa, 3 ME municipal, 4 notário,
    /// 5 autônomo, 6 sociedade de profissionais, 9 outros.
    #[serde(default)]
    pub regime_especial: u8,
}

/// `prest` quando o prestador é o emitente (`tpEmit` = 1). Nesse caso o leiaute não aceita
/// nome e endereço do prestador: a Sefin usa o cadastro nacional (CNC).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Prestador {
    pub documento: Documento,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inscricao_municipal: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub telefone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    pub regime: RegimeTributario,
}

/// `end` com `endNac`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnderecoNacional {
    /// `cMun` (IBGE, 7 dígitos)
    pub municipio: String,
    pub cep: String,
    pub logradouro: String,
    pub numero: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub complemento: Option<String>,
    pub bairro: String,
}

/// `toma`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tomador {
    pub documento: Documento,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inscricao_municipal: Option<String>,
    pub nome: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub endereco: Option<EnderecoNacional>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub telefone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
}

/// `serv`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Servico {
    /// `locPrest/cLocPrestacao` (IBGE)
    pub municipio_prestacao: String,
    /// `cTribNac`, 6 dígitos sem pontos (item, subitem e desdobramento da LC 116).
    pub codigo_tributacao_nacional: String,
    /// `cTribMun`, 3 dígitos, quando o município exigir.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codigo_tributacao_municipal: Option<String>,
    /// `xDescServ`
    pub descricao: String,
    /// `cNBS`, 9 dígitos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nbs: Option<String>,
    /// `obra`: obrigatório para os códigos de [`exige_obra`] (regra E0370).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub obra: Option<Obra>,
    /// `infoCompl/xInfComp`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub informacoes_complementares: Option<String>,
}

/// Códigos de tributação nacional (subitens 07.02.01 a 14.14.04) que exigem o grupo de obra (E0370).
pub const CODIGOS_COM_OBRA: [&str; 13] = [
    "070201", "070202", "070401", "070501", "070502", "070601", "070602", "070701", "070801", "071701", "071901",
    "141403", "141404",
];

pub fn exige_obra(codigo_tributacao_nacional: &str) -> bool {
    CODIGOS_COM_OBRA.contains(&codigo_tributacao_nacional)
}

/// `obra`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Obra {
    /// `inscImobFisc`: inscrição imobiliária fiscal (prefeitura).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inscricao_imobiliaria: Option<String>,
    pub identificacao: IdentificacaoObra,
}

/// Escolha `cObra | cCIB | end` do grupo de obra.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IdentificacaoObra {
    /// `cObra`: Cadastro Nacional de Obras (CNO) ou CEI.
    Cno(String),
    /// `cCIB`: Cadastro Imobiliário Brasileiro, 8 caracteres.
    Cib(String),
    /// `end`: endereço da obra (nacional, com CEP).
    Endereco(EnderecoObra),
}

/// `end` do grupo de obra (`TCEnderObraEvento`, só a forma nacional).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnderecoObra {
    pub cep: String,
    pub logradouro: String,
    pub numero: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub complemento: Option<String>,
    pub bairro: String,
}

/// `tribISSQN`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TributacaoIssqn {
    #[default]
    Tributavel,
    Imunidade,
    Exportacao,
    NaoIncidencia,
}

impl TributacaoIssqn {
    pub fn codigo(self) -> &'static str {
        match self {
            TributacaoIssqn::Tributavel => "1",
            TributacaoIssqn::Imunidade => "2",
            TributacaoIssqn::Exportacao => "3",
            TributacaoIssqn::NaoIncidencia => "4",
        }
    }
}

/// `tpRetISSQN`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RetencaoIssqn {
    #[default]
    NaoRetido,
    RetidoPeloTomador,
    RetidoPeloIntermediario,
}

impl RetencaoIssqn {
    pub fn codigo(self) -> &'static str {
        match self {
            RetencaoIssqn::NaoRetido => "1",
            RetencaoIssqn::RetidoPeloTomador => "2",
            RetencaoIssqn::RetidoPeloIntermediario => "3",
        }
    }
}

/// `tribMun`
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Issqn {
    #[serde(default)]
    pub tributacao: TributacaoIssqn,
    #[serde(default)]
    pub retencao: RetencaoIssqn,
    /// `pAliq`: só quando a regra do município/regime pedir (ex.: Simples com ISS retido).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aliquota: Option<Percentual>,
}

/// `tribFed/piscofins`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PisCofins {
    /// `CST` (2 dígitos; "00" nenhum, "01" tributável alíquota básica...).
    pub cst: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_calculo: Option<Valor>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aliquota_pis: Option<Percentual>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aliquota_cofins: Option<Percentual>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valor_pis: Option<Valor>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valor_cofins: Option<Valor>,
    /// `tpRetPisCofins` (0 a 9; ver leiaute).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tipo_retencao: Option<u8>,
}

/// `tribFed`
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TributosFederais {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pis_cofins: Option<PisCofins>,
    /// `vRetCP` (contribuição previdenciária retida, INSS)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retencao_cp: Option<Valor>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retencao_irrf: Option<Valor>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retencao_csll: Option<Valor>,
}

impl TributosFederais {
    pub fn vazio(&self) -> bool {
        self == &Self::default()
    }
}

/// `totTrib` (Lei da Transparência, 12.741/2012).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TotalTributos {
    /// `indTotTrib` = 0: não informar estimativa.
    #[default]
    NaoInformado,
    /// `pTotTribSN`: percentual da alíquota do Simples Nacional.
    PercentualSimples(Percentual),
    /// `pTotTrib`
    Percentuais {
        federal: Percentual,
        estadual: Percentual,
        municipal: Percentual,
    },
    /// `vTotTrib`
    Valores {
        federal: Valor,
        estadual: Valor,
        municipal: Valor,
    },
}

/// Anexo I, regras E0710/E0712/E0713: a forma do total de tributos depende do Simples.
/// Devolve o motivo da rejeição, se a combinação não for aceita.
pub fn conferir_total_tributos(simples: SituacaoSimples, total: &TotalTributos) -> Option<&'static str> {
    match (simples, total) {
        (SituacaoSimples::MeEpp, TotalTributos::NaoInformado) => {
            Some("ME/EPP do Simples deve informar o % do Simples Nacional (E0712); ajuste o serviço")
        }
        (SituacaoSimples::NaoOptante, TotalTributos::NaoInformado | TotalTributos::PercentualSimples(_)) => Some(
            "não optante do Simples deve informar os percentuais federal, estadual e municipal (E0713); ajuste o serviço",
        ),
        (SituacaoSimples::Mei, TotalTributos::PercentualSimples(_)) => {
            Some("MEI não pode informar o % do Simples Nacional (E0710); ajuste o serviço")
        }
        _ => None,
    }
}

/// `valores`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Valores {
    /// `vServPrest/vServ`
    pub servico: Valor,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub desconto_incondicionado: Option<Valor>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub desconto_condicionado: Option<Valor>,
    #[serde(default)]
    pub issqn: Issqn,
    #[serde(default, skip_serializing_if = "TributosFederais::vazio")]
    pub federais: TributosFederais,
    #[serde(default)]
    pub total_tributos: TotalTributos,
}

/// Grupo `IBSCBS` (Reforma Tributária). Em 2026 é informativo; os códigos vêm das tabelas
/// oficiais (cIndOp: anexo de indicador de operação; CST/cClassTrib: tabela do IBS/CBS).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IbsCbs {
    /// `indFinal`: operação de uso ou consumo pessoal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consumo_pessoal: Option<bool>,
    /// `cIndOp`, 6 dígitos.
    pub indicador_operacao: String,
    /// `CST`, 3 dígitos.
    pub cst: String,
    /// `cClassTrib`, 6 dígitos.
    pub classificacao_tributaria: String,
    /// `tpOper` e `tpEnteGov`: só quando o tomador é a administração pública.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub governamental: Option<OperacaoGovernamental>,
    /// `imovel`: nota de locação de imóvel (subitem 99.03), só no leiaute NT 009.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub imovel: Option<Imovel>,
    /// `bensMoveis`: nota de locação de bens móveis (subitem 99.04), só no leiaute NT 009.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bens_moveis: Vec<BemMovel>,
}

/// Tipo de ente governamental (`tpEnteGov`): administração pública direta, autarquias e fundações.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EnteGovernamental {
    Uniao,
    Estado,
    DistritoFederal,
    Municipio,
}

impl EnteGovernamental {
    pub fn codigo(self) -> &'static str {
        match self {
            Self::Uniao => "1",
            Self::Estado => "2",
            Self::DistritoFederal => "3",
            Self::Municipio => "4",
        }
    }
}

/// Operação com ente governamental na DPS: `tpEnteGov` e `tpOper`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperacaoGovernamental {
    pub ente: EnteGovernamental,
    /// `tpOper` (1 a 5): 1 = fornecimento com pagamento posterior (o caso comum de serviço
    /// prestado a órgão público); ver `TSRTCTpOper` no XSD.
    pub tipo_operacao: u8,
}

/// Dados da NFS-e substituída (`subst`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Substituicao {
    pub chave_substituida: String,
    /// `cMotivo`: 01 a 05 ou 99.
    pub motivo: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub descricao_motivo: Option<String>,
}

/// `dest`: destinatário do serviço quando não é o tomador (o paciente atendido, por exemplo).
/// Com ele, `indDest` = 1 (ADR 0021). Só pessoa física: o grupo do leiaute aceita também CNPJ,
/// NIF e endereço, ainda não modelados.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Destinatario {
    /// `dest/CPF`
    pub cpf: Cpf,
    /// `dest/xNome`
    pub nome: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dps {
    pub ambiente: Ambiente,
    /// Esquema em que o XML é gerado; não vai no XML.
    #[serde(default)]
    pub leiaute: LeiauteDps,
    /// `dhEmi`, com fuso (Brasília: -03:00). Não pode estar no futuro em relação à Sefin.
    pub emissao: DateTime<FixedOffset>,
    /// `verAplic`
    pub versao_aplicativo: String,
    pub serie: String,
    pub numero: u64,
    /// `dCompet`
    pub competencia: NaiveDate,
    /// `cLocEmi`: município do emitente (IBGE).
    pub municipio_emissor: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub substituicao: Option<Substituicao>,
    pub prestador: Prestador,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tomador: Option<Tomador>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destinatario: Option<Destinatario>,
    pub servico: Servico,
    pub valores: Valores,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ibs_cbs: Option<IbsCbs>,
}

impl Dps {
    pub fn id(&self) -> Result<DpsId, DpsIdInvalido> {
        DpsId::novo(
            &self.municipio_emissor,
            &self.prestador.documento.inscricao(),
            &self.serie,
            self.numero,
        )
    }

    /// Confere tamanhos, padrões e faixas do XSD antes de gerar o XML.
    /// Devolve todas as violações encontradas, com o caminho do campo.
    pub fn validar(&self) -> Vec<String> {
        let mut v = Validador::default();
        if let Err(e) = self.id() {
            v.erro("id", e.to_string());
        }
        v.texto("versao_aplicativo", &self.versao_aplicativo, 1, 20);
        v.serie("serie", &self.serie);
        v.digitos("municipio_emissor", &self.municipio_emissor, 7, 7);

        if let Some(s) = &self.substituicao {
            // Como no cancelamento: a chave leva o CNPJ do emitente, que pode ter letras.
            if !crate::dps::chave_de_acesso_valida(&s.chave_substituida) {
                v.erro(
                    "substituicao.chave_substituida",
                    "deve ter 50 posições (números e letras maiúsculas)",
                );
            }
            if !["01", "02", "03", "04", "05", "99"].contains(&s.motivo.as_str()) {
                v.erro("substituicao.motivo", "deve ser 01, 02, 03, 04, 05 ou 99");
            }
            if let Some(d) = &s.descricao_motivo {
                v.texto_xsd("substituicao.descricao_motivo", d, 15, 255);
            }
        }

        let p = &self.prestador;
        v.opcional_texto("prestador.inscricao_municipal", &p.inscricao_municipal, 1, 15);
        v.opcional_telefone("prestador.telefone", &p.telefone);
        v.opcional_texto_xsd("prestador.email", &p.email, 1, 80);
        if p.regime.apuracao_simples.is_some() && p.regime.simples != SituacaoSimples::MeEpp {
            v.erro(
                "prestador.regime.apuracao_simples",
                "só se aplica a ME/EPP optante do Simples",
            );
        }
        if ![0, 1, 2, 3, 4, 5, 6, 9].contains(&p.regime.regime_especial) {
            v.erro("prestador.regime.regime_especial", "deve ser 0 a 6 ou 9");
        }

        let f = &self.valores.federais;
        let retem_federal = [f.retencao_irrf, f.retencao_cp, f.retencao_csll]
            .into_iter()
            .flatten()
            .any(|r| r.centesimos() > 0);
        if self.tomador.is_none() {
            if retem_federal {
                v.erro(
                    "valores.federais",
                    "nota sem tomador não tem quem retenha tributos federais; informe o tomador ou desmarque a retenção",
                );
            }
            if self.valores.issqn.retencao == RetencaoIssqn::RetidoPeloTomador {
                v.erro(
                    "valores.issqn.retencao",
                    "nota sem tomador não tem quem retenha o ISS; informe o tomador ou desmarque a retenção",
                );
            }
        }
        if let Some(t) = &self.tomador {
            v.opcional_texto("tomador.inscricao_municipal", &t.inscricao_municipal, 1, 15);
            v.texto("tomador.nome", &t.nome, 1, 300);
            v.opcional_telefone("tomador.telefone", &t.telefone);
            v.opcional_texto_xsd("tomador.email", &t.email, 1, 80);
            if matches!(t.documento, Documento::Cpf(_)) && retem_federal {
                v.erro(
                    "valores.federais",
                    "tomador pessoa física não retém tributos federais; desmarque a retenção da nota",
                );
            }
            if let Some(e) = &t.endereco {
                v.digitos("tomador.endereco.municipio", &e.municipio, 7, 7);
                v.digitos("tomador.endereco.cep", &e.cep, 8, 8);
                v.texto_xsd("tomador.endereco.logradouro", &e.logradouro, 1, 255);
                v.texto_xsd("tomador.endereco.numero", &e.numero, 1, 60);
                v.opcional_texto_xsd("tomador.endereco.complemento", &e.complemento, 1, 156);
                v.texto_xsd("tomador.endereco.bairro", &e.bairro, 1, 60);
            }
        }

        self.validar_destinatario(&mut v);

        let s = &self.servico;
        v.digitos("servico.municipio_prestacao", &s.municipio_prestacao, 7, 7);
        v.digitos(
            "servico.codigo_tributacao_nacional",
            &s.codigo_tributacao_nacional,
            6,
            6,
        );
        if let Some(c) = &s.codigo_tributacao_municipal {
            v.digitos("servico.codigo_tributacao_municipal", c, 3, 3);
        }
        v.texto("servico.descricao", &s.descricao, 1, 2000);
        if let Some(n) = &s.nbs {
            v.digitos("servico.nbs", n, 9, 9);
        }
        match &s.obra {
            None if exige_obra(&s.codigo_tributacao_nacional) => v.erro(
                "servico.obra",
                "este código de serviço exige os dados da obra (E0370): informe o CNO, o CIB ou o endereço da obra",
            ),
            None => {}
            Some(o) => {
                v.opcional_texto("servico.obra.inscricao_imobiliaria", &o.inscricao_imobiliaria, 1, 30);
                match &o.identificacao {
                    IdentificacaoObra::Cno(c) => v.texto("servico.obra.cno", c, 1, 30),
                    IdentificacaoObra::Cib(c) => {
                        if c.chars().count() != 8 {
                            v.erro("servico.obra.cib", "deve ter 8 caracteres");
                        }
                    }
                    IdentificacaoObra::Endereco(e) => {
                        v.digitos("servico.obra.endereco.cep", &e.cep, 8, 8);
                        v.texto_xsd("servico.obra.endereco.logradouro", &e.logradouro, 1, 255);
                        v.texto_xsd("servico.obra.endereco.numero", &e.numero, 1, 60);
                        v.opcional_texto_xsd("servico.obra.endereco.complemento", &e.complemento, 1, 156);
                        v.texto_xsd("servico.obra.endereco.bairro", &e.bairro, 1, 60);
                    }
                }
            }
        }
        v.opcional_texto_xsd(
            "servico.informacoes_complementares",
            &s.informacoes_complementares,
            1,
            2000,
        );

        let val = &self.valores;
        v.valor15("valores.servico", val.servico);
        v.opcional_valor15("valores.desconto_incondicionado", val.desconto_incondicionado);
        v.opcional_valor15("valores.desconto_condicionado", val.desconto_condicionado);
        if let Some(erro) = conferir_total_tributos(p.regime.simples, &val.total_tributos) {
            v.erro("valores.total_tributos", erro);
        }
        if let Some(a) = val.issqn.aliquota {
            v.percentual("valores.issqn.aliquota", a, 1);
        }
        if let Some(pc) = &val.federais.pis_cofins {
            v.digitos("valores.federais.pis_cofins.cst", &pc.cst, 2, 2);
            v.opcional_valor15("valores.federais.pis_cofins.base_calculo", pc.base_calculo);
            for (campo, p) in [
                ("aliquota_pis", pc.aliquota_pis),
                ("aliquota_cofins", pc.aliquota_cofins),
            ] {
                if let Some(p) = p {
                    v.percentual(&format!("valores.federais.pis_cofins.{campo}"), p, 2);
                }
            }
            v.opcional_valor15("valores.federais.pis_cofins.valor_pis", pc.valor_pis);
            v.opcional_valor15("valores.federais.pis_cofins.valor_cofins", pc.valor_cofins);
            if pc.tipo_retencao.is_some_and(|t| t > 9) {
                v.erro("valores.federais.pis_cofins.tipo_retencao", "deve ser 0 a 9");
            }
        }
        v.opcional_valor15("valores.federais.retencao_cp", val.federais.retencao_cp);
        v.opcional_valor15("valores.federais.retencao_irrf", val.federais.retencao_irrf);
        v.opcional_valor15("valores.federais.retencao_csll", val.federais.retencao_csll);
        match &val.total_tributos {
            TotalTributos::NaoInformado => {}
            TotalTributos::PercentualSimples(p) => v.percentual("valores.total_tributos", *p, 2),
            TotalTributos::Percentuais {
                federal,
                estadual,
                municipal,
            } => {
                for p in [federal, estadual, municipal] {
                    v.percentual("valores.total_tributos", *p, 3);
                }
            }
            TotalTributos::Valores {
                federal,
                estadual,
                municipal,
            } => {
                for x in [federal, estadual, municipal] {
                    v.valor15("valores.total_tributos", *x);
                }
            }
        }

        self.validar_ibs_cbs(&mut v);
        self.validar_locacao(&mut v);
        v.erros
    }

    /// Grupo `dest` (spec 0009, R5). As mensagens citam o campo, nunca o CPF (dado de saúde).
    fn validar_destinatario(&self, v: &mut Validador) {
        let Some(d) = &self.destinatario else { return };
        v.texto("destinatario.nome", &d.nome, 1, 150);
        match &self.tomador {
            None => v.erro(
                "destinatario",
                "nota sem tomador não tem beneficiário; informe o tomador ou tire o beneficiário",
            ),
            Some(t) if t.documento == Documento::Cpf(d.cpf.clone()) => v.erro(
                "destinatario.cpf",
                "o beneficiário é o próprio tomador; deixe o beneficiário em branco",
            ),
            Some(_) => {}
        }
        if self.leiaute == LeiauteDps::Nt004 && self.ibs_cbs.is_none() {
            v.erro(
                "destinatario",
                "no leiaute NT 004 o beneficiário só vai na nota com IBS/CBS; preencha o grupo no cadastro do serviço",
            );
        }
    }

    /// Grupo `IBSCBS`: obrigatório para o regime regular desde 08/2026.
    fn validar_ibs_cbs(&self, v: &mut Validador) {
        // Reforma Tributária: grupo IBSCBS obrigatório para o regime regular desde 08/2026.
        if self.ibs_cbs.is_none() && self.prestador.regime.simples == SituacaoSimples::NaoOptante {
            v.erro(
                "ibs_cbs",
                "empresa fora do Simples Nacional deve informar IBS/CBS; preencha o grupo no cadastro do serviço",
            );
        }
        if let Some(i) = &self.ibs_cbs {
            v.digitos("ibs_cbs.indicador_operacao", &i.indicador_operacao, 6, 6);
            v.digitos("ibs_cbs.cst", &i.cst, 3, 3);
            v.digitos("ibs_cbs.classificacao_tributaria", &i.classificacao_tributaria, 6, 6);
            if i.governamental.is_some_and(|g| !(1..=5).contains(&g.tipo_operacao)) {
                v.erro("ibs_cbs.governamental", "tpOper deve ser de 1 a 5");
            }
            // código fora da tabela embutida não bloqueia (ela pode atrasar); o par errado, sim
            if let Some(c) = crate::class_trib::por_codigo(&i.classificacao_tributaria)
                && c.cst != i.cst
            {
                v.erro(
                    "ibs_cbs.cst",
                    format!("o cClassTrib {} pertence ao CST {}, não ao {}", c.codigo, c.cst, i.cst),
                );
            }
        }
    }

    /// Nota de locação (spec 0007): imóvel no 99.03 e bens móveis no 99.04, só na NT 009, com
    /// `tribISSQN` de não incidência e NBS, cIndOp e cClassTrib do anexo VIII.
    fn validar_locacao(&self, v: &mut Validador) {
        let codigo = &self.servico.codigo_tributacao_nacional;
        let tipo = crate::locacao::tipo_de_locacao(codigo);
        let imovel = self.ibs_cbs.as_ref().and_then(|i| i.imovel.as_ref());
        let bens = self.ibs_cbs.as_ref().map_or(&[][..], |i| &i.bens_moveis[..]);
        if imovel.is_some() && tipo != Some(TipoLocacao::Imovel) {
            v.erro(
                "ibs_cbs.imovel",
                "o imóvel só vai na nota de locação de imóvel (subitem 99.03)",
            );
        }
        if !bens.is_empty() && tipo != Some(TipoLocacao::BensMoveis) {
            v.erro(
                "ibs_cbs.bens_moveis",
                "os bens móveis só vão na nota de locação de bens móveis (subitem 99.04)",
            );
        }
        let Some(tipo) = tipo else { return };
        if self.leiaute == LeiauteDps::Nt004 {
            v.erro(
                "servico.codigo_tributacao_nacional",
                "a nota de locação (99.03 e 99.04) exige o leiaute NT 009; troque em Configurações → Leiaute da DPS",
            );
            return;
        }
        if self.valores.issqn.tributacao != TributacaoIssqn::NaoIncidencia {
            v.erro(
                "valores.issqn.tributacao",
                "a locação (99.03 e 99.04) não tem incidência de ISS; marque \"não incidência\" no serviço",
            );
        }
        let Some(i) = &self.ibs_cbs else {
            v.erro(
                "ibs_cbs",
                "a nota de locação exige o grupo IBS/CBS (cIndOp, CST e cClassTrib); preencha no cadastro do serviço",
            );
            return;
        };
        if let Some((campo, msg)) = crate::locacao::conferir_correlacao(
            codigo,
            self.servico.nbs.as_deref(),
            &i.indicador_operacao,
            &i.classificacao_tributaria,
        ) {
            v.erro(campo, msg);
        }
        match tipo {
            TipoLocacao::Imovel => match imovel {
                None => v.erro("ibs_cbs.imovel", "a nota de locação de imóvel exige o imóvel"),
                Some(im) => validar_imovel(v, im, self.servico.nbs.as_deref()),
            },
            TipoLocacao::BensMoveis => validar_bens_moveis(v, bens),
        }
    }
}

fn validar_imovel(v: &mut Validador, im: &Imovel, nbs: Option<&str>) {
    v.digitos("ibs_cbs.imovel.municipio", &im.municipio, 7, 7);
    let l = &im.locacao;
    let p = l.copropriedade.centesimos();
    if p <= 0 || p > 10_000 {
        v.erro(
            "ibs_cbs.imovel.locacao.copropriedade",
            "deve ser maior que 0 e no máximo 100,00%",
        );
    }
    v.valor15("ibs_cbs.imovel.locacao.total_operacao", l.total_operacao);
    v.opcional_valor15(
        "ibs_cbs.imovel.locacao.desconto_incondicionado_total",
        l.desconto_incondicionado_total,
    );
    v.opcional_valor15(
        "ibs_cbs.imovel.locacao.desconto_condicionado_total",
        l.desconto_condicionado_total,
    );
    validar_unidades(v, "ibs_cbs.imovel.", &im.unidades);
    for (n, u) in im.unidades.iter().enumerate() {
        for (k, a) in u.ajustes.iter().enumerate() {
            if let Some(aceitas) = a.tipo.nbs_aceitas()
                && !nbs.is_some_and(|n| aceitas.contains(&n))
            {
                let lista: Vec<String> = aceitas.iter().map(|n| crate::locacao::nbs_com_pontos(n)).collect();
                v.erro(
                    &format!("ibs_cbs.imovel.unidades[{}].ajustes[{}]", n + 1, k + 1),
                    format!("o ajuste do tipo {} só vale com a NBS {}", a.tipo, lista.join(" ou ")),
                );
            }
        }
    }
}

/// Unidades imobiliárias e ajustes, sem a NBS do serviço (que só a nota conhece). `prefixo` vai
/// antes de `unidades[N]` no nome do campo: a DPS e o cadastro de imóveis usam a mesma conferência.
fn validar_unidades(v: &mut Validador, prefixo: &str, unidades: &[UnidadeImobiliaria]) {
    if !(1..=99).contains(&unidades.len()) {
        v.erro(&format!("{prefixo}unidades"), "informe de 1 a 99 unidades imobiliárias");
    }
    for (n, u) in unidades.iter().enumerate() {
        let campo = |c: &str| format!("{prefixo}unidades[{}].{c}", n + 1);
        v.opcional_texto(&campo("inscricao_imobiliaria"), &u.inscricao_imobiliaria, 1, 30);
        match &u.identificacao {
            IdentificacaoUnidade::Cib(c) => {
                if c.chars().count() != 8 {
                    v.erro(&campo("cib"), "deve ter 8 caracteres");
                }
            }
            IdentificacaoUnidade::Endereco(e) => {
                v.digitos(&campo("endereco.cep"), &e.cep, 8, 8);
                v.texto_xsd(&campo("endereco.logradouro"), &e.logradouro, 1, 255);
                v.texto_xsd(&campo("endereco.numero"), &e.numero, 1, 60);
                v.opcional_texto_xsd(&campo("endereco.complemento"), &e.complemento, 1, 156);
                v.opcional_texto_xsd(&campo("endereco.bairro"), &e.bairro, 1, 60);
            }
        }
        // `gAjusteBCLocImoveis`: até 10 por unidade no leiaute 1.02 (eram 1.000 na 1.01).
        if u.ajustes.len() > 10 {
            v.erro(&campo("ajustes"), "no máximo 10 ajustes por unidade");
        }
        for (k, a) in u.ajustes.iter().enumerate() {
            let campo = campo(&format!("ajustes[{}]", k + 1));
            match (&a.descricao, a.tipo) {
                (None, crate::locacao::TipoAjusteBc::Outros) => {
                    v.erro(&campo, "o ajuste do tipo 99 (outros) exige a descrição")
                }
                (Some(d), _) => v.texto_xsd(&format!("{campo}.descricao"), d, 1, 150),
                (None, _) => {}
            }
            v.valor15(&format!("{campo}.valor"), a.valor);
        }
    }
}

/// Erros das unidades imobiliárias de um imóvel do cadastro (`unidades[N].campo: motivo`), com as
/// mesmas regras da DPS, menos a NBS dos ajustes, que depende do serviço da nota.
pub fn erros_das_unidades(unidades: &[UnidadeImobiliaria]) -> Vec<String> {
    let mut v = Validador { erros: Vec::new() };
    validar_unidades(&mut v, "", unidades);
    v.erros
}

fn validar_bens_moveis(v: &mut Validador, bens: &[BemMovel]) {
    if !(1..=1000).contains(&bens.len()) {
        v.erro(
            "ibs_cbs.bens_moveis",
            "a nota de locação de bens móveis exige de 1 a 1.000 bens",
        );
    }
    for (n, b) in bens.iter().enumerate() {
        let campo = |c: &str| format!("ibs_cbs.bens_moveis[{}].{c}", n + 1);
        v.digitos(&campo("ncm"), &b.ncm, 8, 8);
        v.texto_xsd(&campo("descricao"), &b.descricao, 1, 150);
        if !(1..=999).contains(&b.quantidade) {
            v.erro(&campo("quantidade"), "deve ser de 1 a 999");
        }
    }
}

#[derive(Default)]
struct Validador {
    erros: Vec<String>,
}

impl Validador {
    fn erro(&mut self, campo: &str, msg: impl std::fmt::Display) {
        self.erros.push(format!("{campo}: {msg}"));
    }

    fn texto(&mut self, campo: &str, s: &str, min: usize, max: usize) {
        let n = s.chars().count();
        if s.trim().is_empty() {
            self.erro(campo, "não pode ficar vazio");
        } else if n < min || n > max {
            self.erro(campo, format!("deve ter de {min} a {max} caracteres (tem {n})"));
        }
        if s.chars().any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t')) {
            self.erro(campo, "contém caractere de controle");
        }
        // Fora da produção `Char` do XML 1.0: a DPS validaria e só quebraria na assinatura, depois
        // de reservar o número.
        if s.chars().any(|c| matches!(c, '\u{FFFE}' | '\u{FFFF}')) {
            self.erro(campo, "contém caractere inválido (U+FFFE ou U+FFFF)");
        }
    }

    fn opcional_texto(&mut self, campo: &str, s: &Option<String>, min: usize, max: usize) {
        if let Some(s) = s {
            self.texto(campo, s, min, max);
        }
    }

    /// Campo de tipo `TSString` no XSD: além do tamanho, a faixa de caracteres e as pontas.
    fn texto_xsd(&mut self, campo: &str, s: &str, min: usize, max: usize) {
        self.texto(campo, s, min, max);
        if !s.trim().is_empty()
            && let Err(e) = conferir_tsstring(s)
        {
            self.erro(campo, e);
        }
    }

    fn opcional_texto_xsd(&mut self, campo: &str, s: &Option<String>, min: usize, max: usize) {
        if let Some(s) = s {
            self.texto_xsd(campo, s, min, max);
        }
    }

    fn digitos(&mut self, campo: &str, s: &str, min: usize, max: usize) {
        if s.len() < min || s.len() > max || !s.bytes().all(|b| b.is_ascii_digit()) {
            let tamanho = if min == max {
                format!("{min}")
            } else {
                format!("{min} a {max}")
            };
            self.erro(campo, format!("deve ter {tamanho} dígitos"));
        }
    }

    fn opcional_telefone(&mut self, campo: &str, s: &Option<String>) {
        if let Some(s) = s {
            self.digitos(campo, s, 6, 20);
        }
    }

    fn serie(&mut self, campo: &str, s: &str) {
        // TSSerieDPS: [0-9]{1,4}|[0-8][0-9]{4} — séries 90000 a 99999 são reservadas.
        let ok = match s.len() {
            1..=4 => s.bytes().all(|b| b.is_ascii_digit()),
            5 => s.bytes().all(|b| b.is_ascii_digit()) && s.as_bytes()[0] != b'9',
            _ => false,
        };
        if !ok {
            self.erro(campo, "deve ter 1 a 5 dígitos (séries 90000 a 99999 são reservadas)");
        }
    }

    fn valor15(&mut self, campo: &str, v: Valor) {
        if v.centesimos() < 0 || v.parte_inteira() > 999_999_999_999_999 {
            self.erro(campo, "fora da faixa do leiaute");
        }
    }

    fn opcional_valor15(&mut self, campo: &str, v: Option<Valor>) {
        if let Some(v) = v {
            self.valor15(campo, v);
        }
    }

    /// `digitos_inteiros`: 1 para TSDec1V2 (até 9,99), 2 para TSDec2V2, 3 para TSDec3V2.
    fn percentual(&mut self, campo: &str, p: Percentual, digitos_inteiros: u32) {
        let max = 10_i64.pow(digitos_inteiros) - 1;
        if p.centesimos() < 0 || p.parte_inteira() > max {
            self.erro(campo, format!("deve estar entre 0 e {max}.99"));
        }
    }
}

/// Confere o padrão do tipo `TSString` do XSD (`[!-ÿ]{1}[ -ÿ]{0,}[!-ÿ]{1}|[!-ÿ]{1}`): só caracteres
/// de U+0020 a U+00FF, sem quebra de linha nem tabulação, e sem espaço no começo ou no fim. A Sefin
/// recusa por schema o que foge disso, depois de o número da DPS já ter sido reservado.
pub fn conferir_tsstring(s: &str) -> Result<(), String> {
    if let Some(c) = s.chars().find(|c| !matches!(c, ' '..='\u{FF}')) {
        return Err(match c {
            '\n' | '\r' => "não aceita quebra de linha".into(),
            '\t' => "não aceita tabulação".into(),
            _ => format!(
                "contém o caractere \"{c}\" (U+{:04X}), que a Sefin não aceita",
                c as u32
            ),
        });
    }
    if s.starts_with(' ') || s.ends_with(' ') {
        return Err("não pode começar nem terminar com espaço".into());
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;

    /// DPS fictícia usada nos testes de todos os crates.
    pub fn dps_exemplo() -> Dps {
        serde_json::from_str(include_str!("../../../exemplos/dps-exemplo.json")).unwrap()
    }

    #[test]
    fn exemplo_valido() {
        let dps = dps_exemplo();
        assert_eq!(dps.validar(), Vec::<String>::new());
        assert_eq!(
            dps.id().unwrap().as_str(),
            "DPS351110221122233300018100001000000000000001"
        );
    }

    #[test]
    fn tomador_pessoa_fisica_nao_retem_tributos_federais() {
        let mut dps = dps_exemplo();
        dps.valores.federais.retencao_irrf = Some(Valor::de_centesimos(1_000));
        let erro = |dps: &Dps| dps.validar().iter().any(|e| e.starts_with("valores.federais:"));
        dps.tomador.as_mut().unwrap().documento = Documento::Cnpj(Cnpj::parse("11222333000181").unwrap());
        assert!(!erro(&dps), "{:?}", dps.validar());
        dps.tomador.as_mut().unwrap().documento = Documento::Cpf(Cpf::parse("52998224725").unwrap());
        assert!(erro(&dps));
    }

    #[test]
    fn nao_caracteres_do_xml_sao_recusados() {
        for c in ['\u{FFFE}', '\u{FFFF}'] {
            let mut dps = dps_exemplo();
            dps.servico.descricao = format!("Consultoria{c}");
            let erros = dps.validar();
            assert!(erros.iter().any(|e| e.starts_with("servico.descricao:")), "{erros:?}");
        }
    }

    #[test]
    fn nota_sem_tomador_nao_tem_retencao() {
        let mut dps = dps_exemplo();
        dps.tomador = None;
        assert_eq!(dps.validar(), Vec::<String>::new());
        dps.valores.federais.retencao_irrf = Some(Valor::de_centesimos(1_000));
        dps.valores.issqn.retencao = RetencaoIssqn::RetidoPeloTomador;
        let erros = dps.validar();
        assert!(erros.iter().any(|e| e.starts_with("valores.federais:")), "{erros:?}");
        assert!(
            erros.iter().any(|e| e.starts_with("valores.issqn.retencao:")),
            "{erros:?}"
        );
    }

    #[test]
    fn aponta_campos_invalidos() {
        let mut dps = dps_exemplo();
        dps.serie = "90000".into();
        dps.servico.codigo_tributacao_nacional = "17.19.01".into();
        dps.servico.descricao = "   ".into();
        dps.valores.issqn.aliquota = Some(Percentual::parse("10").unwrap());
        let erros = dps.validar();
        assert!(erros.iter().any(|e| e.starts_with("serie:")), "{erros:?}");
        assert!(
            erros
                .iter()
                .any(|e| e.starts_with("servico.codigo_tributacao_nacional:"))
        );
        assert!(erros.iter().any(|e| e.starts_with("servico.descricao:")));
        assert!(erros.iter().any(|e| e.starts_with("valores.issqn.aliquota:")));
    }

    #[test]
    fn total_de_tributos_conforme_o_simples() {
        let mut dps = dps_exemplo();
        let erro = |dps: &Dps| dps.validar().iter().any(|e| e.starts_with("valores.total_tributos:"));
        let simples = TotalTributos::PercentualSimples(Percentual::parse("11.48").unwrap());
        let percentuais = TotalTributos::Percentuais {
            federal: Percentual::parse("13.45").unwrap(),
            estadual: Percentual::parse("0").unwrap(),
            municipal: Percentual::parse("2").unwrap(),
        };
        for (situacao, total, recusa) in [
            (SituacaoSimples::MeEpp, TotalTributos::NaoInformado, true),
            (SituacaoSimples::MeEpp, simples.clone(), false),
            (SituacaoSimples::NaoOptante, TotalTributos::NaoInformado, true),
            (SituacaoSimples::NaoOptante, simples.clone(), true),
            (SituacaoSimples::NaoOptante, percentuais.clone(), false),
            (SituacaoSimples::Mei, simples, true),
            (SituacaoSimples::Mei, TotalTributos::NaoInformado, false),
        ] {
            dps.prestador.regime.simples = situacao;
            dps.prestador.regime.apuracao_simples =
                (situacao == SituacaoSimples::MeEpp).then_some(ApuracaoSimples::TudoNoSimples);
            dps.valores.total_tributos = total.clone();
            assert_eq!(erro(&dps), recusa, "{situacao:?} {total:?}");
        }
    }

    #[test]
    fn obra_obrigatoria_nos_codigos_de_construcao() {
        let mut dps = dps_exemplo();
        dps.servico.codigo_tributacao_nacional = "070201".into();
        let erro = |dps: &Dps| dps.validar().iter().any(|e| e.starts_with("servico.obra"));
        assert!(erro(&dps));
        dps.servico.obra = Some(Obra {
            inscricao_imobiliaria: None,
            identificacao: IdentificacaoObra::Cno("900112345678".into()),
        });
        assert!(!erro(&dps), "{:?}", dps.validar());
        dps.servico.obra.as_mut().unwrap().identificacao = IdentificacaoObra::Cib("123".into());
        assert!(erro(&dps));
    }

    #[test]
    fn ibs_cbs_obrigatorio_fora_do_simples() {
        let mut dps = dps_exemplo();
        dps.ibs_cbs = None;
        let erro = |dps: &Dps| dps.validar().iter().any(|e| e.starts_with("ibs_cbs:"));
        assert!(!erro(&dps), "Simples pode omitir");
        dps.prestador.regime.simples = SituacaoSimples::NaoOptante;
        dps.prestador.regime.apuracao_simples = None;
        assert!(erro(&dps));
        dps.ibs_cbs = Some(IbsCbs {
            consumo_pessoal: None,
            indicador_operacao: "100301".into(),
            cst: "000".into(),
            classificacao_tributaria: "000001".into(),
            governamental: None,
            imovel: None,
            bens_moveis: Vec::new(),
        });
        assert!(!erro(&dps));
    }

    #[test]
    fn cst_precisa_ser_o_do_class_trib() {
        let mut dps = dps_exemplo();
        let erro = |dps: &Dps| dps.validar().iter().any(|e| e.starts_with("ibs_cbs.cst:"));
        let mut ibs = |cst: &str, class: &str| {
            dps.ibs_cbs = Some(IbsCbs {
                consumo_pessoal: None,
                indicador_operacao: "030101".into(),
                cst: cst.into(),
                classificacao_tributaria: class.into(),
                governamental: None,
                imovel: None,
                bens_moveis: Vec::new(),
            });
            erro(&dps)
        };
        assert!(!ibs("200", "200029"), "saúde humana: alíquota reduzida");
        assert!(ibs("000", "200029"), "CST de outro código");
        assert!(!ibs("000", "999999"), "código fora da tabela não bloqueia");
    }

    fn com_beneficiario(mut dps: Dps) -> Dps {
        dps.destinatario = Some(Destinatario {
            cpf: Cpf::parse("11144477735").unwrap(),
            nome: "MARIA DE TESTE".into(),
        });
        dps
    }

    #[test]
    fn destinatario_exige_tomador_cpf_distinto_e_ibscbs_na_nt004() {
        let erros_do_destinatario = |dps: &Dps| -> Vec<String> {
            dps.validar()
                .into_iter()
                .filter(|e| e.starts_with("destinatario"))
                .collect()
        };
        let dps = com_beneficiario(dps_exemplo());
        assert_eq!(erros_do_destinatario(&dps), Vec::<String>::new());

        let mut sem_nome = dps.clone();
        sem_nome.destinatario.as_mut().unwrap().nome = "  ".into();
        assert!(!erros_do_destinatario(&sem_nome).is_empty());
        let mut nome_longo = dps.clone();
        nome_longo.destinatario.as_mut().unwrap().nome = "A".repeat(151);
        assert!(!erros_do_destinatario(&nome_longo).is_empty());

        let mut mesmo_cpf = dps.clone();
        mesmo_cpf.tomador.as_mut().unwrap().documento = Documento::Cpf(Cpf::parse("11144477735").unwrap());
        assert!(
            erros_do_destinatario(&mesmo_cpf)
                .iter()
                .any(|e| e.starts_with("destinatario.cpf:")),
            "{:?}",
            mesmo_cpf.validar()
        );

        let mut sem_tomador = dps.clone();
        sem_tomador.tomador = None;
        assert!(!erros_do_destinatario(&sem_tomador).is_empty());

        // NT 004: o `dest` só existe dentro de IBSCBS.
        let mut nt004 = dps.clone();
        nt004.leiaute = LeiauteDps::Nt004;
        nt004.ibs_cbs = None;
        assert!(!erros_do_destinatario(&nt004).is_empty());
        nt004.ibs_cbs = Some(IbsCbs {
            consumo_pessoal: None,
            indicador_operacao: "030101".into(),
            cst: "000".into(),
            classificacao_tributaria: "000001".into(),
            governamental: None,
            imovel: None,
            bens_moveis: Vec::new(),
        });
        assert_eq!(erros_do_destinatario(&nt004), Vec::<String>::new());
    }

    #[test]
    fn json_antigo_com_o_indicador_de_destinatario_continua_legivel() {
        let mut json: serde_json::Value = serde_json::to_value(dps_exemplo()).unwrap();
        json["ibs_cbs"] = serde_json::json!({
            "indicador_operacao": "030101",
            "destinatario_diferente_do_tomador": false,
            "cst": "000",
            "classificacao_tributaria": "000001"
        });
        let dps: Dps = serde_json::from_value(json).unwrap();
        assert!(dps.ibs_cbs.is_some());
        assert_eq!(dps.destinatario, None);
    }

    #[test]
    fn json_ida_e_volta() {
        let dps = com_beneficiario(dps_exemplo());
        let json = serde_json::to_string(&dps).unwrap();
        assert_eq!(serde_json::from_str::<Dps>(&json).unwrap(), dps);
    }

    #[test]
    fn json_ida_e_volta_sem_beneficiario() {
        let dps = dps_exemplo();
        let json = serde_json::to_string_pretty(&dps).unwrap();
        assert_eq!(serde_json::from_str::<Dps>(&json).unwrap(), dps);
    }
    #[test]
    fn texto_fora_do_tsstring_e_recusado_antes_de_reservar() {
        assert_eq!(conferir_tsstring("Rua São João, nº 5"), Ok(()));
        assert_eq!(conferir_tsstring("x"), Ok(()));
        assert!(
            conferir_tsstring("Contrato 5 – renovação")
                .unwrap_err()
                .contains("U+2013")
        );
        assert!(conferir_tsstring("CENTRO ").is_err());
        assert!(conferir_tsstring(" CENTRO").is_err());
        assert!(
            conferir_tsstring("linha1\nlinha2")
                .unwrap_err()
                .contains("quebra de linha")
        );

        let mut dps = dps_exemplo();
        dps.servico.informacoes_complementares = Some("Pedido “123”".into());
        if let Some(e) = dps.tomador.as_mut().and_then(|t| t.endereco.as_mut()) {
            e.bairro = "CENTRO ".into();
        }
        let erros = dps.validar();
        assert!(
            erros
                .iter()
                .any(|e| e.starts_with("servico.informacoes_complementares")),
            "{erros:?}"
        );
        assert!(
            erros.iter().any(|e| e.starts_with("tomador.endereco.bairro")),
            "{erros:?}"
        );

        // A descrição do serviço (TSDesc2000) aceita quebra de linha.
        let mut dps = dps_exemplo();
        dps.servico.descricao = "Linha 1\nLinha 2".into();
        assert_eq!(dps.validar(), Vec::<String>::new());
    }
}
