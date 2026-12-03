//! Prévia da NFS-e em PDF, sem valor fiscal (spec 0006): a DPS como sairia agora, desenhada no
//! leiaute do DANFSe sem reservar número, gravar nada nem falar com a Sefin.

use std::collections::BTreeSet;

use chrono::NaiveDateTime;
use nfse_pdf::dados::{Complemento, DadosPrestador, ValoresPrevia};

use crate::{Conector, Emissor, ErroEmissao, PedidoEmissao, valores};

impl<C: Conector> Emissor<C> {
    /// PDF da prévia do pedido. Pedido que não passa na conferência da emissão é
    /// [`ErroEmissao::Regra`], com todos os motivos.
    pub async fn previa_pdf(&self, pedido: &PedidoEmissao, gerada_em: NaiveDateTime) -> Result<Vec<u8>, ErroEmissao> {
        let (xml, complemento) = self.montar_previa(pedido, gerada_em).await?;
        let fontes = self.fontes.clone();
        let opcoes = nfse_pdf::Opcoes {
            situacao: nfse_pdf::Situacao::Normal,
            logo_png: self.logo.clone(),
        };
        // Renderização CPU-bound: fora do executor, como o DANFSe.
        tokio::task::spawn_blocking(move || {
            // Sem pasta de saída o emissor não carregou as fontes; a prévia as carrega aqui.
            let fontes = match fontes {
                Some(Ok(f)) => f,
                Some(Err(e)) => return Err(e),
                None => nfse_pdf::Fontes::do_sistema().map_err(|e| e.to_string())?,
            };
            nfse_pdf::gerar_previa(&xml, &complemento, &opcoes, &fontes).map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| ErroEmissao::Pdf(format!("falha ao gerar a prévia: {e}")))?
        .map_err(ErroEmissao::Pdf)
    }

    /// XML da DPS e o que a Sefin preencheria na nota, estimado para a prévia.
    pub(crate) async fn montar_previa(
        &self,
        pedido: &PedidoEmissao,
        gerada_em: NaiveDateTime,
    ) -> Result<(String, Complemento), ErroEmissao> {
        let validacao = self.validar(pedido).await?;
        let erros = validacao.erros();
        if !erros.is_empty() {
            return Err(ErroEmissao::Regra(erros.join("; ")));
        }
        let dps = &validacao.dps;
        let empresa = &validacao.empresa;
        let (xml, _) = nfse_xml::gerar_dps(dps)?;
        let estimados = valores::estimar(&dps.valores);
        // ISS retido sem alíquota: a revisão avisa que o líquido é "antes do ISS retido"; o PDF
        // deixa o total retido e o líquido em traço, em vez de valores que o tomador não vai pagar.
        let conhecido = !estimados.iss_retido_desconhecido(&dps.valores);
        let endereco_emit = self
            .banco
            .ultima_nfse_autorizada(empresa.id, dps.ambiente)
            .await?
            .and_then(|n| nfse_pdf::dados::endereco_do_emit(&n.xml));

        // Fora do município da empresa, o ISS pode ser devido no local da prestação (exceções do
        // art. 3º da LC 116): quem decide é a Sefin, e a prévia deixa a incidência em traço.
        let codigo_incidencia =
            (dps.servico.municipio_prestacao == dps.municipio_emissor).then(|| dps.municipio_emissor.clone());
        let tomador = dps.tomador.as_ref().and_then(|t| t.endereco.as_ref());
        let codigos: BTreeSet<&str> = [
            Some(dps.municipio_emissor.as_str()),
            Some(dps.servico.municipio_prestacao.as_str()),
            tomador.map(|e| e.municipio.as_str()),
            endereco_emit.as_ref().and_then(|e| e.codigo_municipio.as_deref()),
        ]
        .into_iter()
        .flatten()
        .collect();
        let municipios = codigos
            .into_iter()
            .filter_map(nfse_core::municipios::por_codigo)
            .map(|m| (m.codigo.to_owned(), m.nome.to_owned()))
            .collect();

        let complemento = Complemento {
            prestador: DadosPrestador {
                nome: Some(empresa.nome.clone()),
                inscricao_municipal: empresa.inscricao_municipal.clone(),
                telefone: empresa.telefone.clone(),
                email: empresa.email.clone(),
            },
            endereco_emit,
            municipios,
            codigo_incidencia,
            descricao_trib_nac: nfse_core::lista_servicos::por_codigo(&dps.servico.codigo_tributacao_nacional)
                .map(|i| i.descricao.to_owned()),
            valores: ValoresPrevia {
                base_calculo: Some(estimados.base_calculo.to_string()),
                aliquota: estimados.aliquota.map(|a| a.to_string()),
                iss_apurado: estimados.iss_apurado.map(|v| v.to_string()),
                total_retido: conhecido.then(|| estimados.total_retido.to_string()),
                liquido: conhecido.then(|| estimados.liquido.to_string()),
            },
            gerada_em,
        };
        Ok((xml, complemento))
    }
}
