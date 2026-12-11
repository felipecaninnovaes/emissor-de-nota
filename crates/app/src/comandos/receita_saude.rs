//! Receita Saúde (spec 0009): ocupações, sugestão de beneficiários, data do pagamento e a
//! exportação do arquivo de lote do Carnê-Leão.

use std::path::Path;

use chrono::NaiveDate;
use serde::Serialize;
use tauri::State;

use nfse_core::modelo::Destinatario;
use nfse_core::receita_saude::Ocupacao;
use nfse_emissor::receita_saude::{NotaResumo, PreviaReceitaSaude, ResultadoExportacao};

use super::comum::{R, emissor, exigir_cofre, texto};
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

#[tauri::command]
pub async fn definir_data_pagamento(estado: State<'_, Estado>, nfse_id: i64, data: NaiveDate) -> R<()> {
    exigir_cofre(&estado).await?;
    estado
        .banco()?
        .definir_data_pagamento(nfse_id, data)
        .await
        .map_err(texto)
}

#[derive(Serialize)]
pub struct NotaResumoDto {
    numero: Option<String>,
    data_pagamento: NaiveDate,
    tomador: Option<String>,
    valor: String,
    /// Por que a nota fica de fora (só nas notas de fora).
    motivo: Option<&'static str>,
}

fn nota_dto(n: &NotaResumo, motivo: Option<&'static str>) -> NotaResumoDto {
    NotaResumoDto {
        numero: n.numero.clone(),
        data_pagamento: n.data_pagamento,
        tomador: n.tomador.clone(),
        valor: n.valor.to_string(),
        motivo,
    }
}

#[derive(Serialize)]
pub struct ArquivoPreviaDto {
    nome: String,
    ano: i32,
    notas: usize,
    total: String,
}

#[derive(Serialize)]
pub struct PreviaEmpresaDto {
    empresa_id: i64,
    empresa: String,
    arquivos: Vec<ArquivoPreviaDto>,
    de_fora: Vec<NotaResumoDto>,
    reexportadas: Vec<NotaResumoDto>,
    cancelar_no_carne_leao: Vec<NotaResumoDto>,
}

fn previa_dto(p: PreviaReceitaSaude) -> Vec<PreviaEmpresaDto> {
    p.empresas
        .into_iter()
        .map(|e| PreviaEmpresaDto {
            empresa_id: e.empresa_id,
            empresa: e.empresa,
            arquivos: e
                .arquivos
                .into_iter()
                .map(|a| ArquivoPreviaDto {
                    nome: a.nome,
                    ano: a.ano,
                    notas: a.notas,
                    total: a.total.to_string(),
                })
                .collect(),
            de_fora: e
                .de_fora
                .iter()
                .map(|f| nota_dto(&f.nota, Some(f.motivo.como_texto())))
                .collect(),
            reexportadas: e.reexportadas.iter().map(|n| nota_dto(n, None)).collect(),
            cancelar_no_carne_leao: e.cancelar_no_carne_leao.iter().map(|n| nota_dto(n, None)).collect(),
        })
        .collect()
}

/// O que a exportação faria, sem gravar nada (R13).
#[tauri::command]
pub async fn previa_receita_saude(
    estado: State<'_, Estado>,
    empresas: Vec<i64>,
    de: NaiveDate,
    ate: NaiveDate,
    incluir_exportadas: bool,
) -> R<Vec<PreviaEmpresaDto>> {
    let guarda = emissor!(estado);
    let emissor = guarda.as_ref().expect("verificado");
    let previa = emissor
        .previa_receita_saude(&empresas, de, ate, incluir_exportadas)
        .await
        .map_err(texto)?;
    Ok(previa_dto(previa))
}

#[derive(Serialize)]
pub struct ExportacaoDto {
    /// Arquivos que já existem na pasta: nada foi gravado, falta confirmar (R15).
    existentes: Vec<String>,
    arquivos: Vec<String>,
    notas: usize,
    pasta: String,
}

/// Grava os arquivos do Receita Saúde na pasta escolhida e marca as notas como exportadas.
#[tauri::command]
pub async fn exportar_receita_saude(
    estado: State<'_, Estado>,
    empresas: Vec<i64>,
    de: NaiveDate,
    ate: NaiveDate,
    incluir_exportadas: bool,
    pasta: String,
    sobrescrever: bool,
) -> R<ExportacaoDto> {
    let guarda = emissor!(estado);
    let emissor = guarda.as_ref().expect("verificado");
    let pasta = pasta.trim();
    if pasta.is_empty() {
        return Err("pasta: escolha a pasta onde gravar os arquivos".into());
    }
    let resultado = emissor
        .exportar_receita_saude(&empresas, de, ate, incluir_exportadas, Path::new(pasta), sobrescrever)
        .await
        .map_err(texto)?;
    Ok(match resultado {
        ResultadoExportacao::ArquivosExistentes(existentes) => ExportacaoDto {
            existentes,
            arquivos: Vec::new(),
            notas: 0,
            pasta: pasta.to_owned(),
        },
        ResultadoExportacao::Gravada { arquivos, notas } => ExportacaoDto {
            existentes: Vec::new(),
            arquivos,
            notas,
            pasta: pasta.to_owned(),
        },
    })
}
