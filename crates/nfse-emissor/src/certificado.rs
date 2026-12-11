//! O certificado que a empresa usa na Sefin: o próprio ou o do escritório (spec 0005, ADR 0021). A
//! validade, a mensagem de certificado fora da validade e a orientação da E0718 seguem a escolha.

use chrono::NaiveDate;

use nfse_cert::InfoCertificado;

use nfse_db::empresas::{CertificadoUsado, Empresa};
use nfse_db::escritorio::ResumoCertificado;

use crate::{Conector, Emissor, ErroEmissao, agora_brasilia};

/// Validade vencida ou ainda não iniciada, com a data no horário de Brasília. Valer só no futuro conta
/// como vencido, como em [`nfse_cert::InfoCertificado::vencido_em`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForaDaValidade {
    Vencido(NaiveDate),
    AindaNaoValido(NaiveDate),
}

/// O certificado escolhido pela empresa, fora da validade.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CertificadoForaDaValidade {
    pub origem: CertificadoUsado,
    pub validade: ForaDaValidade,
}

impl CertificadoForaDaValidade {
    /// O que fazer: importar o certificado novo onde ele fica.
    pub fn orientacao(&self) -> &'static str {
        match self.origem {
            CertificadoUsado::Proprio => "importe o certificado novo da empresa",
            CertificadoUsado::Escritorio => {
                "importe o certificado novo do escritório em Configurações → Certificado do escritório"
            }
        }
    }

    fn de(resumo: &ResumoCertificado) -> Option<Self> {
        let agora = chrono::Utc::now();
        let data = |d: chrono::DateTime<chrono::Utc>| d.with_timezone(&agora_brasilia().timezone()).date_naive();
        let validade = if agora > resumo.valido_ate {
            ForaDaValidade::Vencido(data(resumo.valido_ate))
        } else if agora < resumo.valido_de {
            ForaDaValidade::AindaNaoValido(data(resumo.valido_de))
        } else {
            return None;
        };
        Some(Self {
            origem: resumo.origem,
            validade,
        })
    }
}

impl std::fmt::Display for CertificadoForaDaValidade {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let qual = match self.origem {
            CertificadoUsado::Proprio => "o certificado digital da empresa",
            CertificadoUsado::Escritorio => "o certificado do escritório, usado por esta empresa,",
        };
        match self.validade {
            ForaDaValidade::Vencido(d) => write!(f, "{qual} venceu em {}", d.format("%d/%m/%Y")),
            ForaDaValidade::AindaNaoValido(d) => write!(f, "{qual} só vale a partir de {}", d.format("%d/%m/%Y")),
        }
    }
}

/// Quem assina e conecta em nome da empresa: muda o que a E0718 ("Assinatura deve ser do emitente da DPS")
/// quer dizer (spec 0005, R6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Assinante {
    /// Certificado do escritório, por procuração eletrônica.
    Escritorio,
    /// e-CNPJ da própria empresa (ou da matriz, mesma raiz).
    ProprioCnpj,
    /// e-CPF do responsável legal ou de um procurador, importado como certificado da empresa.
    ProprioCpf,
}

impl Assinante {
    pub(crate) fn de(usado: CertificadoUsado, info: &InfoCertificado) -> Self {
        match usado {
            CertificadoUsado::Escritorio => Assinante::Escritorio,
            CertificadoUsado::Proprio if info.cnpj.is_none() && info.cpf.is_some() => Assinante::ProprioCpf,
            CertificadoUsado::Proprio => Assinante::ProprioCnpj,
        }
    }

    /// Orientação para a E0718, conforme o certificado usado. Só a do escritório e a do e-CPF falam em
    /// procuração (CA10).
    pub(crate) fn orientacao_e0718(self) -> &'static str {
        match self {
            Assinante::Escritorio => {
                "A nota foi assinada com o certificado do escritório, e a Sefin não encontrou procuração da \
                 empresa para ele. No Portal de Serviços da Receita (e-CAC), a empresa precisa outorgar \
                 procuração eletrônica para o CNPJ ou CPF do certificado do escritório, no serviço da NFS-e. \
                 Depois, emita de novo; ou passe a empresa para o certificado próprio em Empresas → Editar."
            }
            Assinante::ProprioCpf => {
                "A nota foi assinada com o e-CPF importado como certificado da empresa. O CPF precisa ser do \
                 responsável legal no cadastro do CNPJ na Receita ou ter procuração eletrônica da empresa no \
                 serviço da NFS-e (Portal de Serviços da Receita, e-CAC). Ou importe o e-CNPJ da empresa."
            }
            Assinante::ProprioCnpj => {
                "A Sefin não reconheceu o certificado como da empresa emitente. Confira se o e-CNPJ \
                 importado é da própria empresa (ou da matriz, mesma raiz de CNPJ)."
            }
        }
    }
}

/// Falta do certificado escolhido, para a validação antes da emissão.
pub(crate) fn sem_certificado(empresa: &Empresa) -> &'static str {
    match empresa.certificado_usado {
        CertificadoUsado::Proprio => "a empresa não tem certificado digital importado",
        CertificadoUsado::Escritorio => {
            "a empresa usa o certificado do escritório, que não está cadastrado; importe-o em Configurações → \
             Certificado do escritório"
        }
    }
}

impl<C: Conector> Emissor<C> {
    /// Confere, pelas datas gravadas (sem o cofre nem a rede), se o certificado que a empresa usa (o
    /// próprio ou o do escritório) está fora da validade agora. `None` também quando ele não está
    /// cadastrado: quem precisa dele diz isso.
    pub async fn certificado_fora_da_validade(
        &self,
        empresa_id: i64,
    ) -> Result<Option<CertificadoForaDaValidade>, ErroEmissao> {
        Ok(self
            .banco
            .certificado_escolhido(empresa_id)
            .await?
            .and_then(|r| CertificadoForaDaValidade::de(&r)))
    }
}
