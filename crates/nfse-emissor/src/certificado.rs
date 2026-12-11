//! O certificado que a empresa usa na Sefin: o próprio ou o do escritório (spec 0005, ADR 0021). A
//! validade, a mensagem de certificado fora da validade e a orientação da E0718 seguem a escolha.

use chrono::NaiveDate;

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
