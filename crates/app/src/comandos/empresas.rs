//! Empresas, certificados A1 e numeração das DPS.

use std::path::PathBuf;

use chrono::Utc;
use serde::{Deserialize, Serialize};
use tauri::State;

use nfse_core::modelo::{Ambiente, RegimeTributario};
use nfse_core::receita_saude::ReceitaSaude;
use nfse_core::{ChavePix, Cnpj};
use nfse_db::empresas::{CertificadoUsado, Exclusao, NovaEmpresa};
use nfse_db::transferencia;

use super::comum::{R, emissor, exigir_cofre, texto, vazio_para_none};
use crate::Estado;

#[derive(Serialize)]
pub struct EmpresaDto {
    id: i64,
    cnpj: String,
    cnpj_formatado: String,
    nome: String,
    inscricao_municipal: Option<String>,
    im_na_dps_producao: bool,
    im_na_dps_homologacao: bool,
    municipio_emissor: String,
    regime: RegimeTributario,
    ambiente: Ambiente,
    serie: String,
    telefone: Option<String>,
    email: Option<String>,
    chave_pix: Option<String>,
    conferir_numeracao: bool,
    /// "proprio" ou "escritorio" (spec 0005, R2).
    certificado_usado: &'static str,
    /// O certificado em uso: o próprio ou o do escritório, conforme `certificado_usado`.
    certificado: Option<CertificadoDto>,
    /// Seção Receita Saúde (spec 0009); `None` = a empresa não é `de saúde`.
    receita_saude: Option<ReceitaSaudeDto>,
}

/// A seção Receita Saúde como o formulário mostra e devolve (CPF só em dígitos, ocupação pelo código).
#[derive(Serialize, Deserialize, Default)]
pub struct ReceitaSaudeDto {
    #[serde(default)]
    cpf_titular: String,
    #[serde(default)]
    ocupacao: String,
    #[serde(default)]
    registro: String,
}

impl From<ReceitaSaude> for ReceitaSaudeDto {
    fn from(r: ReceitaSaude) -> Self {
        Self {
            cpf_titular: r.cpf_titular.as_str().to_owned(),
            ocupacao: r.ocupacao.como_texto().to_owned(),
            registro: r.registro.unwrap_or_default(),
        }
    }
}

impl ReceitaSaudeDto {
    /// A seção conferida por `ReceitaSaude::de_campos`; os erros vêm como `receita_saude.campo: motivo`.
    fn secao(&self) -> R<Option<ReceitaSaude>> {
        ReceitaSaude::de_campos(&self.cpf_titular, &self.ocupacao, &self.registro).map_err(|erros| erros.join("; "))
    }
}

#[derive(Serialize)]
pub struct CertificadoDto {
    titular: String,
    valido_ate: String,
    dias_para_vencer: i64,
    /// "proprio" ou "escritorio".
    origem: &'static str,
    /// "CNPJ 11.222.333/0001-81" ou "CPF 529.982.247-25"; vazio em certificado importado antes da 0005.
    documento: Option<String>,
    /// e-CPF: experimental, como o certificado do escritório (R9).
    e_cpf: bool,
}

#[tauri::command]
pub async fn listar_empresas(estado: State<'_, Estado>) -> R<Vec<EmpresaDto>> {
    exigir_cofre(&estado).await?;
    let mut lista = Vec::new();
    for e in estado.banco()?.empresas().await.map_err(texto)? {
        let certificado = estado
            .banco()?
            .certificado_escolhido(e.id)
            .await
            .map_err(texto)?
            .map(|c| CertificadoDto {
                e_cpf: c.e_cpf(),
                origem: c.origem.como_texto(),
                documento: c.documento.as_ref().map(ToString::to_string),
                valido_ate: c.valido_ate.format("%d/%m/%Y").to_string(),
                dias_para_vencer: (c.valido_ate - Utc::now()).num_days(),
                titular: c.titular,
            });
        lista.push(EmpresaDto {
            id: e.id,
            cnpj: e.cnpj.as_str().to_owned(),
            cnpj_formatado: e.cnpj.to_string(),
            nome: e.nome,
            inscricao_municipal: e.inscricao_municipal,
            im_na_dps_producao: e.im_na_dps_producao,
            im_na_dps_homologacao: e.im_na_dps_homologacao,
            municipio_emissor: e.municipio_emissor,
            regime: e.regime,
            ambiente: e.ambiente,
            serie: e.serie,
            telefone: e.telefone,
            email: e.email,
            chave_pix: e.chave_pix.map(String::from),
            conferir_numeracao: e.conferir_numeracao,
            certificado_usado: e.certificado_usado.como_texto(),
            certificado,
            receita_saude: e.receita_saude.map(Into::into),
        });
    }
    Ok(lista)
}

#[derive(Deserialize)]
pub struct NovaEmpresaDto {
    cnpj: String,
    nome: String,
    inscricao_municipal: Option<String>,
    municipio_emissor: String,
    regime: RegimeTributario,
    ambiente: Ambiente,
    serie: String,
    telefone: Option<String>,
    email: Option<String>,
    #[serde(default)]
    chave_pix: Option<String>,
    #[serde(default)]
    receita_saude: ReceitaSaudeDto,
}

impl NovaEmpresaDto {
    fn empresa(self) -> R<NovaEmpresa> {
        Ok(NovaEmpresa {
            cnpj: Cnpj::parse(&self.cnpj).map_err(|e| format!("CNPJ: {e}"))?,
            nome: self.nome,
            inscricao_municipal: vazio_para_none(self.inscricao_municipal),
            municipio_emissor: self.municipio_emissor.trim().to_owned(),
            regime: self.regime,
            ambiente: self.ambiente,
            serie: self.serie.trim().to_owned(),
            telefone: vazio_para_none(self.telefone).map(|t| t.chars().filter(char::is_ascii_digit).collect()),
            email: vazio_para_none(self.email),
            chave_pix: vazio_para_none(self.chave_pix)
                .map(|c| ChavePix::parse(&c))
                .transpose()
                .map_err(|e| e.to_string())?,
            receita_saude: self.receita_saude.secao()?,
        })
    }
}

#[tauri::command]
pub async fn cadastrar_empresa(estado: State<'_, Estado>, empresa: NovaEmpresaDto) -> R<i64> {
    exigir_cofre(&estado).await?;
    let nova = empresa.empresa()?;
    Ok(estado.banco()?.cadastrar_empresa(&nova).await.map_err(texto)?.id)
}

#[tauri::command]
pub async fn atualizar_empresa(estado: State<'_, Estado>, empresa_id: i64, empresa: NovaEmpresaDto) -> R<()> {
    exigir_cofre(&estado).await?;
    let dados = empresa.empresa()?;
    estado
        .banco()?
        .atualizar_empresa(empresa_id, &dados)
        .await
        .map_err(texto)?;
    Ok(())
}

#[tauri::command]
pub async fn importar_certificado(
    estado: State<'_, Estado>,
    empresa_id: i64,
    pfx: Vec<u8>,
    senha: String,
) -> R<CertificadoImportadoDto> {
    let senha = zeroize::Zeroizing::new(senha);
    let guarda = emissor!(estado);
    let cofre = guarda.as_ref().expect("verificado").cofre();
    let importado = estado
        .banco()?
        .importar_certificado(cofre, empresa_id, &pfx, &senha)
        .await
        .map_err(texto)?;
    Ok(CertificadoImportadoDto::de(importado))
}

/// Certificado recém-importado, com os avisos para o operador (e-CPF, troca de documento).
#[derive(Serialize)]
pub struct CertificadoImportadoDto {
    titular: String,
    valido_ate: String,
    avisos: Vec<String>,
}

impl CertificadoImportadoDto {
    pub(crate) fn de(importado: nfse_db::empresas::CertificadoImportado) -> Self {
        Self {
            valido_ate: importado.info.valido_ate.format("%d/%m/%Y").to_string(),
            titular: importado.info.titular,
            avisos: importado.avisos,
        }
    }
}

/// Certificado que a empresa usa na Sefin: "proprio" ou "escritorio" (spec 0005, R2). "escritorio" é
/// recusado sem o certificado do escritório cadastrado.
#[tauri::command]
pub async fn definir_certificado_usado(estado: State<'_, Estado>, empresa_id: i64, usado: String) -> R<()> {
    exigir_cofre(&estado).await?;
    let usado: CertificadoUsado = usado.parse().map_err(texto)?;
    estado
        .banco()?
        .definir_certificado_usado(empresa_id, usado)
        .await
        .map_err(texto)
}

/// Exclui a empresa (sem notas) ou arquiva (com notas); devolve a mensagem para o operador.
#[tauri::command]
pub async fn excluir_empresa(estado: State<'_, Estado>, empresa_id: i64) -> R<String> {
    exigir_cofre(&estado).await?;
    Ok(
        match estado.banco()?.excluir_empresa(empresa_id).await.map_err(texto)? {
            Exclusao::Excluida => "Empresa excluída.".into(),
            Exclusao::Arquivada { notas } => format!(
                "Empresa arquivada: ela tem {notas} NFS-e no banco, que continuam guardadas.              Cadastrar o mesmo CNPJ de novo traz a empresa de volta com as notas."
            ),
        },
    )
}

#[tauri::command]
pub async fn definir_im_na_dps(
    estado: State<'_, Estado>,
    empresa_id: i64,
    ambiente: Ambiente,
    informar: bool,
) -> R<()> {
    exigir_cofre(&estado).await?;
    estado
        .banco()?
        .definir_im_na_dps(empresa_id, ambiente, informar)
        .await
        .map_err(texto)
}

#[tauri::command]
pub async fn definir_proximo_numero(
    estado: State<'_, Estado>,
    empresa_id: i64,
    ambiente: Ambiente,
    serie: String,
    proximo: u64,
) -> R<()> {
    exigir_cofre(&estado).await?;
    estado
        .banco()?
        .definir_proximo_numero(empresa_id, ambiente, &serie, proximo)
        .await
        .map_err(texto)
}

/// Pergunta à Sefin quais números da série atual já geraram NFS-e e ajusta o próximo.
#[tauri::command]
pub async fn ajustar_numeracao(estado: State<'_, Estado>, empresa_id: i64) -> R<String> {
    let guarda = emissor!(estado);
    let (ultimo, proximo) = guarda
        .as_ref()
        .expect("verificado")
        .ajustar_numeracao_pela_sefin(empresa_id)
        .await
        .map_err(texto)?;
    Ok(match ultimo {
        Some(u) => format!("A Sefin já tem DPS desta série até o nº {u}. A próxima nota sai com o nº {proximo}."),
        None => format!("Nenhum número usado na Sefin a partir daqui. A próxima nota sai com o nº {proximo}."),
    })
}

#[derive(Serialize)]
pub struct VencimentoDto {
    /// `null` no certificado do escritório.
    empresa_id: Option<i64>,
    empresa: String,
    valido_ate: String,
    dias: i64,
    usado_por: Option<i64>,
}

#[tauri::command]
pub async fn certificados_vencendo(estado: State<'_, Estado>, dias: i64) -> R<Vec<VencimentoDto>> {
    exigir_cofre(&estado).await?;
    Ok(estado
        .banco()?
        .certificados_vencendo(dias)
        .await
        .map_err(texto)?
        .into_iter()
        .map(|v| VencimentoDto {
            empresa_id: v.empresa_id,
            empresa: v.empresa,
            valido_ate: v.valido_ate.format("%d/%m/%Y").to_string(),
            dias: (v.valido_ate - Utc::now()).num_days(),
            usado_por: v.usado_por,
        })
        .collect())
}

/// Teto do arquivo de exportação lido: cadastros, sem notas, ficam muito abaixo disso.
const TETO_EXPORTACAO: u64 = 64 * 1024 * 1024;

/// Lê e abre o `.nfemp` com a senha da exportação (Argon2 fora do runtime assíncrono).
async fn ler_exportacao(arquivo: &str, senha: String) -> R<transferencia::PacoteEmpresas> {
    let caminho = PathBuf::from(arquivo.trim());
    let tamanho = tokio::fs::metadata(&caminho)
        .await
        .map_err(|e| format!("não foi possível ler {}: {e}", caminho.display()))?
        .len();
    if tamanho > TETO_EXPORTACAO {
        return Err("o arquivo é grande demais para uma exportação de empresas".into());
    }
    let bytes = tokio::fs::read(&caminho)
        .await
        .map_err(|e| format!("não foi possível ler {}: {e}", caminho.display()))?;
    let senha = zeroize::Zeroizing::new(senha);
    tokio::task::spawn_blocking(move || transferencia::decifrar_pacote(&bytes, &senha))
        .await
        .map_err(texto)?
        .map_err(texto)
}

/// Exporta as empresas (cadastros, serviços, tomadores e recorrências; sem notas, numeração nem
/// certificado) para `destino`, cifrado com a senha da exportação (ADR 0015).
#[tauri::command]
pub async fn exportar_empresas(
    estado: State<'_, Estado>,
    empresa_ids: Vec<i64>,
    senha: String,
    destino: String,
) -> R<String> {
    exigir_cofre(&estado).await?;
    let destino = PathBuf::from(destino.trim());
    if destino.as_os_str().is_empty() {
        return Err("escolha onde salvar o arquivo".into());
    }
    let pacote = estado.banco()?.exportar_empresas(&empresa_ids).await.map_err(texto)?;
    let senha = zeroize::Zeroizing::new(senha);
    let bytes = tokio::task::spawn_blocking(move || transferencia::cifrar_pacote(&pacote, &senha))
        .await
        .map_err(texto)?
        .map_err(texto)?;
    let caminho = destino.clone();
    tokio::task::spawn_blocking(move || nfse_emissor::arquivo::gravar(&caminho, bytes))
        .await
        .map_err(texto)?
        .map_err(|e| format!("não foi possível gravar {}: {e}", destino.display()))?;
    estado
        .banco()?
        .auditar(
            "empresas_exportadas",
            None,
            Some(&format!("{} empresa(s)", empresa_ids.len())),
        )
        .await
        .map_err(texto)?;
    Ok(destino.display().to_string())
}

/// Abre o arquivo e diz, por empresa, se ela é nova aqui, já existe ou está arquivada.
#[tauri::command]
pub async fn ler_exportacao_empresas(
    estado: State<'_, Estado>,
    arquivo: String,
    senha: String,
) -> R<Vec<transferencia::PreviaEmpresa>> {
    exigir_cofre(&estado).await?;
    let pacote = ler_exportacao(&arquivo, senha).await?;
    estado.banco()?.previa_importacao(&pacote).await.map_err(texto)
}

/// Importa as empresas marcadas (pelo CNPJ), tudo ou nada.
#[tauri::command]
pub async fn importar_empresas(
    estado: State<'_, Estado>,
    arquivo: String,
    senha: String,
    cnpjs: Vec<String>,
) -> R<Vec<transferencia::ResumoImportacaoEmpresa>> {
    exigir_cofre(&estado).await?;
    let pacote = ler_exportacao(&arquivo, senha).await?;
    estado.banco()?.importar_empresas(&pacote, &cnpjs).await.map_err(texto)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn secao_receita_saude_do_formulario() {
        // CA17: os erros vêm com o campo; tudo vazio é empresa sem a seção.
        let dto = |cpf: &str, ocupacao: &str, registro: &str| ReceitaSaudeDto {
            cpf_titular: cpf.into(),
            ocupacao: ocupacao.into(),
            registro: registro.into(),
        };
        assert_eq!(dto("", "", "").secao().unwrap(), None);
        let secao = dto("390.533.447-05", "255", "CRP 06/1").secao().unwrap().unwrap();
        let volta = ReceitaSaudeDto::from(secao);
        assert_eq!(
            (
                volta.cpf_titular.as_str(),
                volta.ocupacao.as_str(),
                volta.registro.as_str()
            ),
            ("39053344705", "255", "CRP 06/1")
        );
        let erro = dto("390.533.447-05", "", "").secao().unwrap_err();
        assert!(erro.starts_with("receita_saude.ocupacao: "), "{erro}");
        let erro = dto("111.111.111-12", "255", "").secao().unwrap_err();
        assert!(erro.starts_with("receita_saude.cpf_titular: "), "{erro}");
    }
}
