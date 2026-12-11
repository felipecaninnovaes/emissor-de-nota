//! Notas emitidas: listagem, cancelamento, reconciliação e abertura dos arquivos.

use std::path::PathBuf;

use serde::Serialize;
use tauri::State;

use nfse_db::dps::SituacaoDps;
use nfse_emissor::ErroEmissao;
use nfse_xml::MotivoCancelamento;

use super::comum::{R, abrir_no_sistema, emissor, exigir_cofre, pasta_configurada, texto, vazio_para_none};
use super::tomadores::TomadorDto;
use crate::Estado;

#[derive(Serialize)]
pub struct NotaDto {
    dps_id: i64,
    nfse_id: Option<i64>,
    serie: String,
    numero_dps: u64,
    numero_nfse: Option<String>,
    chave: Option<String>,
    situacao: &'static str,
    erro: Option<String>,
    tomador: Option<String>,
    descricao: Option<String>,
    valor: Option<String>,
    competencia: Option<String>,
    criada_em: String,
    email_enviado_em: Option<String>,
    /// Receita Saúde: data do pagamento (`AAAA-MM-DD`) e quando a nota foi exportada.
    data_pagamento: Option<chrono::NaiveDate>,
    receita_saude_exportada_em: Option<String>,
}

#[tauri::command]
pub async fn listar_notas(estado: State<'_, Estado>, empresa_id: i64, mes: Option<String>) -> R<Vec<NotaDto>> {
    exigir_cofre(&estado).await?;
    let mes = vazio_para_none(mes);
    Ok(estado
        .banco()?
        .listar_notas(empresa_id, mes.as_deref())
        .await
        .map_err(texto)?
        .into_iter()
        .map(|n| NotaDto {
            dps_id: n.dps_id,
            nfse_id: n.nfse_id,
            serie: n.serie,
            numero_dps: n.numero_dps,
            numero_nfse: n.numero_nfse,
            chave: n.chave,
            situacao: n.situacao.como_texto(),
            erro: n.ultimo_erro,
            tomador: n.tomador,
            descricao: n.descricao,
            valor: n.valor.map(|v| v.to_string()),
            competencia: n.competencia,
            criada_em: n.criada_em,
            email_enviado_em: n.email_enviado_em,
            data_pagamento: n.data_pagamento,
            receita_saude_exportada_em: n.receita_saude_exportada_em,
        })
        .collect())
}

#[derive(Debug, PartialEq, Serialize)]
pub struct EmailCancelamentoDto {
    enviado: bool,
    para: Vec<String>,
    erro: Option<String>,
}

/// Resultado do cancelamento de uma nota, para o resumo do lote e o diálogo individual.
#[derive(Debug, PartialEq, Serialize)]
pub struct ResultadoCancelamentoDto {
    /// `cancelada`, `recusada` (não cancelada, com o motivo) ou `sem_confirmacao` (repetir é seguro).
    situacao: &'static str,
    mensagem: Option<String>,
    /// `None` quando o aviso por e-mail não foi pedido ou a nota não foi cancelada.
    email: Option<EmailCancelamentoDto>,
}

fn classificar_cancelamento(
    resultado: Result<Option<Result<Vec<String>, String>>, ErroEmissao>,
) -> ResultadoCancelamentoDto {
    match resultado {
        Ok(email) => ResultadoCancelamentoDto {
            situacao: "cancelada",
            mensagem: None,
            email: email.map(|r| match r {
                Ok(para) => EmailCancelamentoDto {
                    enviado: true,
                    para,
                    erro: None,
                },
                Err(erro) => EmailCancelamentoDto {
                    enviado: false,
                    para: vec![],
                    erro: Some(erro),
                },
            }),
        },
        Err(ErroEmissao::CancelamentoIncerto(m)) => ResultadoCancelamentoDto {
            situacao: "sem_confirmacao",
            mensagem: Some(m),
            email: None,
        },
        Err(e) => ResultadoCancelamentoDto {
            situacao: "recusada",
            mensagem: Some(e.to_string()),
            email: None,
        },
    }
}

/// Cancela uma nota (no lote, a tela chama uma vez por nota) e, com `avisar`, envia o e-mail de
/// cancelamento ao tomador. A recusa da Sefin e a falta de confirmação voltam no resultado.
#[tauri::command]
pub async fn cancelar(
    estado: State<'_, Estado>,
    nfse_id: i64,
    motivo: MotivoCancelamento,
    justificativa: String,
    avisar: bool,
) -> R<ResultadoCancelamentoDto> {
    let guarda = emissor!(estado);
    let resultado = guarda
        .as_ref()
        .expect("verificado")
        .cancelar_e_avisar(
            nfse_id,
            motivo,
            &justificativa,
            avisar,
            &nfse_emissor::email::CarteiroSmtp,
        )
        .await;
    Ok(classificar_cancelamento(resultado))
}

/// Confere a justificativa antes do primeiro envio do lote (mesmas regras do pedido à Sefin).
#[tauri::command]
pub fn conferir_justificativa_cancelamento(justificativa: String) -> R<()> {
    nfse_xml::conferir_justificativa(&justificativa).map_err(texto)
}

/// Confere na Sefin se a nota foi cancelada fora do sistema (portal nacional). `true` se cancelou.
#[tauri::command]
pub async fn sincronizar_cancelamento(estado: State<'_, Estado>, nfse_id: i64) -> R<bool> {
    let guarda = emissor!(estado);
    guarda
        .as_ref()
        .expect("verificado")
        .sincronizar_cancelamento(nfse_id)
        .await
        .map_err(texto)
}

#[tauri::command]
pub async fn reconciliar(estado: State<'_, Estado>, dps_id: i64) -> R<String> {
    let guarda = emissor!(estado);
    Ok(
        match guarda
            .as_ref()
            .expect("verificado")
            .reconciliar(dps_id)
            .await
            .map_err(texto)?
        {
            Some(n) => format!(
                "A Sefin tinha autorizado: nota {} gravada.",
                n.numero.unwrap_or_default()
            ),
            None => "A Sefin não gerou nota para esta DPS; pode emitir de novo.".into(),
        },
    )
}

/// Encerra a DPS sem consultar a Sefin (ADR 0020): a interface confirma o risco antes de chamar.
#[tauri::command]
pub async fn encerrar_sem_verificar(estado: State<'_, Estado>, dps_id: i64) -> R<()> {
    let guarda = emissor!(estado);
    guarda
        .as_ref()
        .expect("verificado")
        .encerrar_sem_verificar(dps_id)
        .await
        .map_err(texto)
}

#[derive(Serialize)]
pub struct RefazerDto {
    empresa_id: i64,
    tomador: Option<TomadorDto>,
    servico_id: Option<i64>,
    valor: String,
    descricao: String,
    obra: Option<nfse_core::modelo::Obra>,
    local_prestacao: Option<String>,
    informacoes_complementares: Option<String>,
    imovel: Option<nfse_core::locacao::Imovel>,
    bens_moveis: Vec<nfse_core::locacao::BemMovel>,
    beneficiario: Option<nfse_core::modelo::Destinatario>,
    /// `AAAA-MM-DD`.
    data_pagamento: Option<chrono::NaiveDate>,
}

impl From<nfse_emissor::Refazer> for RefazerDto {
    fn from(r: nfse_emissor::Refazer) -> Self {
        RefazerDto {
            empresa_id: r.empresa_id,
            tomador: r.tomador.map(Into::into),
            servico_id: r.servico_id,
            valor: r.valor.to_string(),
            descricao: r.descricao,
            obra: r.obra,
            local_prestacao: r.local_prestacao,
            informacoes_complementares: r.informacoes_complementares,
            imovel: r.imovel,
            bens_moveis: r.bens_moveis,
            beneficiario: r.beneficiario,
            data_pagamento: r.data_pagamento,
        }
    }
}

/// Dados de uma nota rejeitada para preencher a tela de emissão de novo.
#[tauri::command]
pub async fn dados_para_refazer(estado: State<'_, Estado>, dps_id: i64) -> R<RefazerDto> {
    let guarda = emissor!(estado);
    let r = guarda
        .as_ref()
        .expect("verificado")
        .dados_para_refazer(dps_id)
        .await
        .map_err(texto)?;
    Ok(r.into())
}

/// Dados de uma nota autorizada ou cancelada para emitir outra igual.
#[tauri::command]
pub async fn dados_para_copiar(estado: State<'_, Estado>, dps_id: i64) -> R<RefazerDto> {
    let guarda = emissor!(estado);
    let r = guarda
        .as_ref()
        .expect("verificado")
        .dados_para_copiar(dps_id)
        .await
        .map_err(texto)?;
    Ok(r.into())
}

/// Dados de uma nota autorizada para emitir a que a substitui.
#[tauri::command]
pub async fn dados_para_substituir(estado: State<'_, Estado>, dps_id: i64) -> R<RefazerDto> {
    let guarda = emissor!(estado);
    let r = guarda
        .as_ref()
        .expect("verificado")
        .dados_para_substituir(dps_id)
        .await
        .map_err(texto)?;
    Ok(r.into())
}

#[derive(Serialize)]
pub struct PendenteDto {
    dps_id: i64,
    empresa_id: i64,
    id_dps: String,
    erro: Option<String>,
}

#[tauri::command]
pub async fn pendentes(estado: State<'_, Estado>) -> R<Vec<PendenteDto>> {
    exigir_cofre(&estado).await?;
    Ok(estado
        .banco()?
        .dps_pendentes()
        .await
        .map_err(texto)?
        .into_iter()
        .filter(|d| d.situacao == SituacaoDps::Incerta || d.situacao == SituacaoDps::Enviando)
        .map(|d| PendenteDto {
            dps_id: d.id,
            empresa_id: d.empresa_id,
            id_dps: d.id_dps,
            erro: d.ultimo_erro,
        })
        .collect())
}

/// Abre um arquivo ou pasta da pasta de saída com o programa padrão do Windows.
#[tauri::command]
pub async fn abrir_arquivo(estado: State<'_, Estado>, caminho: String) -> R<()> {
    exigir_cofre(&estado).await?;
    let base = std::fs::canonicalize(pasta_configurada(&estado).await?)
        .map_err(|e| format!("pasta de saída indisponível: {e}"))?;
    let alvo = std::fs::canonicalize(caminho.trim()).map_err(|e| format!("caminho inválido: {e}"))?;
    if !alvo.starts_with(&base) {
        return Err("só é possível abrir arquivos da pasta de saída".into());
    }
    if alvo.is_file() {
        let ext = alvo
            .extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase)
            .unwrap_or_default();
        if !["pdf", "xml", "csv"].contains(&ext.as_str()) {
            return Err("tipo de arquivo não permitido".into());
        }
    }
    abrir_no_sistema(&alvo)
}

/// Abre o PDF (ou, com `pasta = true`, a pasta) da nota.
#[tauri::command]
pub async fn abrir_nota(estado: State<'_, Estado>, nfse_id: i64, pasta: bool) -> R<()> {
    let guarda = emissor!(estado);
    let xml = guarda
        .as_ref()
        .expect("verificado")
        .caminho_xml(nfse_id)
        .await
        .map_err(texto)?
        .ok_or("pasta de saída não configurada")?;
    let alvo = if pasta {
        xml.parent().map(PathBuf::from).unwrap_or(xml)
    } else {
        xml.with_extension("pdf")
    };
    if !alvo.exists() {
        return Err(format!("arquivo não encontrado: {}", alvo.display()));
    }
    abrir_no_sistema(&alvo)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn classifica_resultado_do_cancelamento() {
        assert_eq!(
            classificar_cancelamento(Ok(None)),
            ResultadoCancelamentoDto {
                situacao: "cancelada",
                mensagem: None,
                email: None
            }
        );
        assert_eq!(
            classificar_cancelamento(Ok(Some(Ok(vec!["a@x.com".into()])))).email,
            Some(EmailCancelamentoDto {
                enviado: true,
                para: vec!["a@x.com".into()],
                erro: None
            })
        );
        let sem_email = classificar_cancelamento(Ok(Some(Err("sem destinatário".into()))));
        assert_eq!(sem_email.situacao, "cancelada");
        assert_eq!(
            sem_email.email,
            Some(EmailCancelamentoDto {
                enviado: false,
                para: vec![],
                erro: Some("sem destinatário".into())
            })
        );

        let recusada = classificar_cancelamento(Err(ErroEmissao::Rejeitada {
            dps_id: None,
            mensagem: "E0840 prazo vencido".into(),
        }));
        assert_eq!(recusada.situacao, "recusada");
        assert!(recusada.mensagem.unwrap().contains("E0840 prazo vencido"));
        assert_eq!(recusada.email, None);

        let incerta = classificar_cancelamento(Err(ErroEmissao::CancelamentoIncerto("sem resposta".into())));
        assert_eq!(incerta.situacao, "sem_confirmacao");
        assert_eq!(incerta.mensagem.as_deref(), Some("sem resposta"));

        // Nota fora de "autorizada", certificado, conexão: não cancelada, com o motivo.
        let outra = classificar_cancelamento(Err(ErroEmissao::Regra("a nota está \"cancelada\"".into())));
        assert_eq!(outra.situacao, "recusada");
    }

    #[test]
    fn confere_justificativa() {
        assert_eq!(
            conferir_justificativa_cancelamento("Notas emitidas em duplicidade".into()),
            Ok(())
        );
        for invalida in [
            "Catorze caract",
            "Valor errado\nna emissão",
            "Valor errado — na emissão",
        ] {
            assert!(
                conferir_justificativa_cancelamento(invalida.into()).is_err(),
                "{invalida}"
            );
        }
    }
}
