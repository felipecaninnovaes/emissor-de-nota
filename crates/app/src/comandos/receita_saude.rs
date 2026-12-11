//! Receita Saúde (spec 0009): ocupações, sugestão de beneficiários, data do pagamento e a
//! exportação do arquivo de lote do Carnê-Leão.

use serde::Serialize;
use tauri::State;

use nfse_core::modelo::Destinatario;
use nfse_core::receita_saude::Ocupacao;

use super::comum::{R, exigir_cofre, texto};
use crate::Estado;

#[derive(Serialize)]
pub struct OcupacaoDto {
    codigo: &'static str,
    rotulo: String,
}

/// As ocupações aceitas pelo Receita Saúde, para a lista do cadastro da empresa.
#[tauri::command]
pub fn ocupacoes_receita_saude() -> Vec<OcupacaoDto> {
    Ocupacao::TODAS
        .iter()
        .map(|o| OcupacaoDto {
            codigo: o.como_texto(),
            rotulo: o.to_string(),
        })
        .collect()
}

/// Beneficiários já usados nas notas deste tomador nesta empresa, o mais recente primeiro (R6).
#[tauri::command]
pub async fn beneficiarios_anteriores(
    estado: State<'_, Estado>,
    empresa_id: i64,
    tomador_id: i64,
) -> R<Vec<Destinatario>> {
    exigir_cofre(&estado).await?;
    estado
        .banco()?
        .beneficiarios_anteriores(empresa_id, tomador_id)
        .await
        .map_err(texto)
}
