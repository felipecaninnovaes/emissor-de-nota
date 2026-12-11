//! Dados de uma nota já enviada para preencher outra emissão: refazer a rejeitada, copiar ou
//! substituir a autorizada.

use chrono::NaiveDate;
use nfse_core::Valor;
use nfse_core::locacao::{BemMovel, Imovel};
use nfse_core::modelo::{Destinatario, Documento, Obra};
use nfse_db::dps::SituacaoDps;
use nfse_db::servicos::Servico;
use nfse_db::tomadores::TomadorVinculado;

use crate::{Conector, Emissor, ErroEmissao};

/// Dados de uma DPS rejeitada para preencher uma nova emissão (que recebe o próximo número:
/// pelo Anexo I, só a DPS que gerou NFS-e trava série e número — regra E0014).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refazer {
    pub empresa_id: i64,
    /// `None` se não havia tomador ou se ele não está mais vinculado à empresa.
    pub tomador: Option<TomadorVinculado>,
    /// Serviço usado na nota, se ainda está no cadastro; na nota emitida antes de o emissor guardá-lo,
    /// um serviço com o mesmo código (e NBS, se houver mais de um). O operador confere.
    pub servico_id: Option<i64>,
    /// Valor digitado na emissão: na nota 99.03, o total da operação (`vTotOper`), não a parte do
    /// locador que foi no `vServ`.
    pub valor: Valor,
    /// Descrição como foi enviada (com o mês de referência já aplicado).
    pub descricao: String,
    pub obra: Option<Obra>,
    /// Município da prestação, só quando não é o da empresa.
    pub local_prestacao: Option<String>,
    pub informacoes_complementares: Option<String>,
    /// Nota 99.03: a cópia do imóvel enviada, com os ajustes e os descontos desta nota (spec 0007).
    pub imovel: Option<Imovel>,
    /// Nota 99.04: os bens móveis enviados.
    pub bens_moveis: Vec<BemMovel>,
    /// Beneficiário enviado (`dest`); a cópia não o traz (spec 0009).
    pub beneficiario: Option<Destinatario>,
    /// Data do pagamento gravada; a cópia não a traz.
    pub data_pagamento: Option<NaiveDate>,
}

impl<C: Conector> Emissor<C> {
    /// Lê uma DPS rejeitada (pela Sefin ou não enviada por falta de conexão) para emitir de novo.
    pub async fn dados_para_refazer(&self, dps_id: i64) -> Result<Refazer, ErroEmissao> {
        let registro = self.banco.dps(dps_id).await?;
        if registro.situacao != SituacaoDps::Rejeitada {
            return Err(ErroEmissao::Regra(format!(
                "só nota rejeitada pode ser refeita (esta está \"{}\")",
                registro.situacao.como_texto()
            )));
        }
        self.ler_dados_da_dps(dps_id).await
    }

    /// Lê uma nota autorizada ou cancelada para emitir outra igual. A descrição devolvida é a da nota
    /// antiga (com o mês dela): quem copia deve refazê-la a partir do modelo do serviço.
    pub async fn dados_para_copiar(&self, dps_id: i64) -> Result<Refazer, ErroEmissao> {
        let registro = self.banco.dps(dps_id).await?;
        if !matches!(registro.situacao, SituacaoDps::Autorizada | SituacaoDps::Cancelada) {
            return Err(ErroEmissao::Regra(format!(
                "só nota autorizada ou cancelada pode ser copiada (esta está \"{}\")",
                registro.situacao.como_texto()
            )));
        }
        // Outro atendimento: o beneficiário e a data do pagamento são informados de novo.
        let mut dados = self.ler_dados_da_dps(dps_id).await?;
        dados.beneficiario = None;
        dados.data_pagamento = None;
        Ok(dados)
    }

    /// Lê uma nota autorizada para emitir a que a substitui. A descrição devolvida é a enviada.
    pub async fn dados_para_substituir(&self, dps_id: i64) -> Result<Refazer, ErroEmissao> {
        let registro = self.banco.dps(dps_id).await?;
        if registro.situacao != SituacaoDps::Autorizada {
            return Err(ErroEmissao::Regra(format!(
                "só nota autorizada pode ser substituída (esta está \"{}\")",
                registro.situacao.como_texto()
            )));
        }
        self.ler_dados_da_dps(dps_id).await
    }

    async fn ler_dados_da_dps(&self, dps_id: i64) -> Result<Refazer, ErroEmissao> {
        let registro = self.banco.dps(dps_id).await?;
        let modelo = self
            .banco
            .modelo_dps(dps_id)
            .await?
            .ok_or_else(|| ErroEmissao::Regra("a DPS não tem os dados do envio".into()))?;
        let empresa_id = registro.empresa_id;

        let mut tomador = None;
        if let Some(t) = &modelo.tomador {
            let documento = match &t.documento {
                Documento::Cnpj(c) => c.as_str(),
                Documento::Cpf(c) => c.as_str(),
            };
            if let Some(pessoa) = self.banco.pessoa_por_documento(documento).await? {
                tomador = self.banco.tomador(empresa_id, pessoa).await.ok();
            }
        }

        let servicos = self.banco.servicos(empresa_id).await?;
        let usado = self.banco.servico_da_dps(dps_id).await?;
        let codigo = &modelo.servico.codigo_tributacao_nacional;
        let candidatos: Vec<&Servico> = servicos.iter().filter(|s| &s.codigo_trib_nac == codigo).collect();
        let servico_id = servicos
            .iter()
            .find(|s| usado.is_some() && s.id == usado)
            .or_else(|| candidatos.iter().find(|s| s.nbs == modelo.servico.nbs).copied())
            .or(candidatos.first().copied())
            .and_then(|s| s.id);

        let local_prestacao = Some(modelo.servico.municipio_prestacao).filter(|m| *m != modelo.municipio_emissor);
        let (imovel, bens_moveis) = modelo.ibs_cbs.map(|i| (i.imovel, i.bens_moveis)).unwrap_or_default();
        let data_pagamento = self.banco.pago_em(dps_id).await?;
        Ok(Refazer {
            empresa_id,
            tomador,
            servico_id,
            valor: imovel
                .as_ref()
                .map_or(modelo.valores.servico, |i| i.locacao.total_operacao),
            descricao: modelo.servico.descricao,
            obra: modelo.servico.obra,
            local_prestacao,
            informacoes_complementares: modelo.servico.informacoes_complementares,
            imovel,
            bens_moveis,
            beneficiario: modelo.destinatario,
            data_pagamento,
        })
    }
}
