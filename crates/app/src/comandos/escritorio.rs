//! Certificado do escritório, usado pelas empresas que outorgaram procuração eletrônica (spec 0005,
//! ADR 0021). A escolha de cada empresa fica em `empresas::definir_certificado_usado`.

use chrono::Utc;
use serde::Serialize;
use tauri::State;

use super::comum::{R, emissor, exigir_cofre, texto};
use super::empresas::CertificadoImportadoDto;
use crate::Estado;

#[derive(Serialize)]
pub struct CertificadoEscritorioDto {
    titular: String,
    /// "CNPJ 11.222.333/0001-81" ou "CPF 529.982.247-25".
    documento: Option<String>,
    e_cpf: bool,
    valido_ate: String,
    dias_para_vencer: i64,
    /// Nomes das empresas ativas que o usam.
    empresas: Vec<String>,
}

#[tauri::command]
pub async fn obter_certificado_escritorio(estado: State<'_, Estado>) -> R<Option<CertificadoEscritorioDto>> {
    exigir_cofre(&estado).await?;
    Ok(estado
        .banco()?
        .certificado_escritorio()
        .await
        .map_err(texto)?
        .map(|c| CertificadoEscritorioDto {
            e_cpf: c.resumo.e_cpf(),
            documento: c.resumo.documento.as_ref().map(ToString::to_string),
            valido_ate: c.resumo.valido_ate.format("%d/%m/%Y").to_string(),
            dias_para_vencer: (c.resumo.valido_ate - Utc::now()).num_days(),
            titular: c.resumo.titular,
            empresas: c.empresas.into_iter().map(|(_, nome)| nome).collect(),
        }))
}

#[tauri::command]
pub async fn importar_certificado_escritorio(
    estado: State<'_, Estado>,
    pfx: Vec<u8>,
    senha: String,
) -> R<CertificadoImportadoDto> {
    let senha = zeroize::Zeroizing::new(senha);
    let guarda = emissor!(estado);
    let cofre = guarda.as_ref().expect("verificado").cofre();
    let importado = estado
        .banco()?
        .importar_certificado_escritorio(cofre, &pfx, &senha)
        .await
        .map_err(texto)?;
    Ok(CertificadoImportadoDto::de(importado))
}

/// Recusado enquanto alguma empresa o usa; a mensagem lista as empresas.
#[tauri::command]
pub async fn remover_certificado_escritorio(estado: State<'_, Estado>) -> R<()> {
    exigir_cofre(&estado).await?;
    estado.banco()?.remover_certificado_escritorio().await.map_err(texto)
}
