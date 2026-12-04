//! Cofre (senha mestra) e pasta de saída.

use std::path::PathBuf;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use nfse_core::modelo::{Ambiente, LeiauteDps};
use nfse_db::Banco;
use nfse_emissor::{ConectorSefin, Emissor};

use super::comum::{CHAVE_PASTA, R, exigir_cofre, fixar_pasta_padrao, pasta_configurada, texto};
use crate::Estado;
use crate::pasta_saida::{self, Relacao};

#[derive(Serialize)]
pub struct SituacaoCofre {
    existe: bool,
    aberto: bool,
}

#[tauri::command]
pub async fn situacao_cofre(estado: State<'_, Estado>) -> R<SituacaoCofre> {
    Ok(SituacaoCofre {
        existe: Banco::cofre_existe(estado.caminho_banco()).await.map_err(texto)?,
        aberto: estado.emissor.read().await.is_some(),
    })
}

/// Logomarca da NFS-e no cabeçalho do DANFSe. O PNG sai de `assets/logo-nfse.svg`, cópia do SVG
/// oficial (`logo-nfse-assinatura-horizontal.svg`) com dois ajustes: fonte Liberation Sans no
/// lugar da Segoe UI e largura de 231,5 para 240, para o texto não ser cortado fora do Windows.
/// Para regerar: `rsvg-convert -w 1200 assets/logo-nfse.svg -o assets/logo-nfse.png`.
const LOGO_NFSE: &[u8] = include_bytes!("../../assets/logo-nfse.png");

#[derive(Serialize)]
pub struct Abertura {
    /// Avisos da abertura (restauração de backup, falha ao preparar as pendências). O resultado da
    /// consulta à Sefin das DPS sem desfecho chega depois, no evento [`EVENTO_PENDENCIAS`].
    pendencias: Vec<String>,
}

/// Evento com o resultado da reconciliação em segundo plano (lista de textos, como `pendencias`).
const EVENTO_PENDENCIAS: &str = "pendencias-verificadas";

/// Roda a abertura do banco numa thread bloqueante. As migrações do sqlx usam `&mut conexão`, e o
/// rustc não consegue provar `Send` para isso dentro de um comando do Tauri; ali o futuro nunca
/// cruza threads, então não precisa ser `Send`.
async fn em_thread_bloqueante<F, Fut, T>(trabalho: F) -> Result<T, tauri::Error>
where
    F: FnOnce() -> Fut + Send + 'static,
    Fut: std::future::Future<Output = T>,
    T: Send + 'static,
{
    tauri::async_runtime::spawn_blocking(move || tauri::async_runtime::block_on(trabalho())).await
}

async fn iniciar(app: AppHandle, estado: &Estado, banco: Banco, cofre: nfse_db::Cofre) -> R<Abertura> {
    estado.trocar_banco(Some(banco.clone()));
    fixar_pasta_padrao(estado).await?;
    let pasta = pasta_configurada(estado).await?;
    let emissor = Emissor::novo(banco, cofre, ConectorSefin)
        .com_versao(concat!("emissor-nfse/", env!("CARGO_PKG_VERSION")))
        .com_logo(LOGO_NFSE.to_vec())
        .com_pasta(pasta);
    // Falha aqui não impede a abertura: vira aviso, e a conferência fica com o operador.
    let restauracao = super::backup::concluir_restauracao(estado).await.unwrap_or_else(|e| {
        Some(format!(
            "Backup restaurado, mas a numeração não foi marcada para conferência ({e}): antes de emitir, use \
             Empresas → Numeração / IM → Consultar na Sefin em cada empresa."
        ))
    });
    let mut pendencias: Vec<String> = restauracao.into_iter().collect();
    // Só a parte local fica no caminho da senha. Falhar nela não impede abrir: as DPS continuam
    // pendentes e são vistas na próxima abertura ou pelo "Verificar".
    let a_consultar = match emissor.preparar_pendentes().await {
        Ok(preparadas) => {
            // Certificado vencido: a consulta falharia no mTLS, então avisa uma vez por empresa.
            pendencias.extend(preparadas.puladas.iter().map(ToString::to_string));
            preparadas.verificar
        }
        Err(e) => {
            pendencias.push(format!(
                "Não foi possível conferir os envios anteriores ({e}); use Verificar nas notas pendentes."
            ));
            Vec::new()
        }
    };
    *estado.emissor.write().await = Some(emissor);
    // A consulta à Sefin (até 90 s por DPS com ela fora do ar) e o backup automático (até centenas
    // de MB) rodam depois de a tela abrir.
    tauri::async_runtime::spawn(async move {
        let estado = app.state::<Estado>();
        let verificadas = reconciliar_em_segundo_plano(&estado, a_consultar).await;
        if !verificadas.is_empty() {
            let _ = app.emit(EVENTO_PENDENCIAS, verificadas);
        }
        super::backup::automatico(&estado).await;
    });
    Ok(Abertura { pendencias })
}

/// Consulta cada DPS pendente na Sefin. Segura o emissor só durante cada consulta, para o bloqueio
/// do cofre não esperar a lista toda; se o cofre foi bloqueado no meio, para.
async fn reconciliar_em_segundo_plano(estado: &Estado, dps: Vec<i64>) -> Vec<String> {
    let mut textos = Vec::new();
    for dps_id in dps {
        let guarda = estado.emissor.read().await;
        let Some(emissor) = guarda.as_ref() else { break };
        textos.push(match emissor.reconciliar(dps_id).await {
            Ok(Some(n)) => format!(
                "DPS {dps_id}: a Sefin tinha autorizado a nota {}; gravada.",
                n.numero.unwrap_or_default()
            ),
            Ok(None) => format!("DPS {dps_id}: a Sefin não gerou nota; pode emitir de novo."),
            Err(e) => format!("DPS {dps_id}: ainda sem resposta ({e}); será verificada na próxima abertura."),
        });
    }
    textos
}

#[tauri::command]
pub async fn criar_cofre(app: AppHandle, estado: State<'_, Estado>, senha: String) -> R<Abertura> {
    let caminho = estado.caminho_banco();
    let (banco, cofre) = em_thread_bloqueante(move || Banco::criar_protegido(caminho, senha))
        .await
        .map_err(texto)?
        .map_err(texto)?;
    iniciar(app, &estado, banco, cofre).await
}

#[tauri::command]
pub async fn abrir_cofre(app: AppHandle, estado: State<'_, Estado>, senha: String) -> R<Abertura> {
    let caminho = estado.caminho_banco();
    let (banco, cofre) = em_thread_bloqueante(move || Banco::abrir_protegido(caminho, senha))
        .await
        .map_err(texto)?
        .map_err(texto)?;
    iniciar(app, &estado, banco, cofre).await
}

/// Descarta o emissor (e com ele a chave do cofre) e fecha o banco cifrado; a senha mestra volta
/// a ser exigida. Espera as operações em andamento terminarem, porque elas seguram o emissor em leitura.
#[tauri::command]
pub async fn bloquear_cofre(estado: State<'_, Estado>) -> R<()> {
    *estado.emissor.write().await = None;
    if let Some(banco) = estado.trocar_banco(None) {
        banco.fechar().await;
    }
    Ok(())
}

#[tauri::command]
pub async fn obter_pasta(estado: State<'_, Estado>) -> R<String> {
    Ok(pasta_configurada(&estado).await?.display().to_string())
}

#[derive(Serialize)]
pub struct LeiautesDto {
    producao: LeiauteDps,
    restrita: LeiauteDps,
}

#[tauri::command]
pub async fn obter_leiautes(estado: State<'_, Estado>) -> R<LeiautesDto> {
    exigir_cofre(&estado).await?;
    let banco = estado.banco()?;
    Ok(LeiautesDto {
        producao: banco.leiaute_dps(Ambiente::Producao).await.map_err(texto)?,
        restrita: banco.leiaute_dps(Ambiente::Homologacao).await.map_err(texto)?,
    })
}

#[tauri::command]
pub async fn definir_leiaute(estado: State<'_, Estado>, ambiente: Ambiente, leiaute: LeiauteDps) -> R<()> {
    exigir_cofre(&estado).await?;
    estado
        .banco()?
        .definir_leiaute_dps(ambiente, leiaute)
        .await
        .map_err(texto)
}

#[derive(Serialize)]
pub struct ConferenciaPasta {
    /// Pasta em uso agora (a configurada ou a padrão).
    atual: String,
    /// Arquivos na pasta atual que a troca deixaria para trás; zero quando é a mesma pasta.
    arquivos: u64,
}

/// Antes de trocar a pasta: quantos arquivos ficariam na atual, para a tela perguntar se move.
#[tauri::command]
pub async fn conferir_pasta(estado: State<'_, Estado>, pasta: String) -> R<ConferenciaPasta> {
    exigir_cofre(&estado).await?;
    let atual = pasta_configurada(&estado).await?;
    let nova = PathBuf::from(pasta.trim());
    let mesma = nova.is_dir() && pasta_saida::relacao(&atual, &nova).map_err(texto)? == Relacao::Mesma;
    let arquivos = if mesma {
        0
    } else {
        pasta_saida::contar_arquivos(&atual).map_err(texto)?
    };
    Ok(ConferenciaPasta {
        atual: atual.display().to_string(),
        arquivos,
    })
}

#[derive(Serialize)]
pub struct TrocaPasta {
    movidos: usize,
    /// Arquivos deixados na pasta antiga porque a nova já tem um diferente com o mesmo nome.
    conflitos: Vec<String>,
}

/// Troca a pasta das notas. Com `migrar`, leva os arquivos da pasta atual: copia tudo, grava a
/// configuração e só então apaga da antiga. Segura o emissor em escrita durante a troca, para
/// nenhuma emissão gravar XML ou PDF no meio dela.
#[tauri::command]
pub async fn definir_pasta(estado: State<'_, Estado>, pasta: String, migrar: bool) -> R<TrocaPasta> {
    exigir_cofre(&estado).await?;
    let caminho = PathBuf::from(pasta.trim());
    if caminho.as_os_str().is_empty() {
        return Err("informe a pasta".into());
    }
    let mut guarda = estado.emissor.write().await;
    let antiga = pasta_configurada(&estado).await?;
    std::fs::create_dir_all(&caminho).map_err(|e| format!("não foi possível usar a pasta: {e}"))?;
    let relacao = pasta_saida::relacao(&antiga, &caminho).map_err(texto)?;
    let copia = if migrar && relacao != Relacao::Mesma {
        if relacao == Relacao::Aninhadas {
            return Err(
                "para mover os arquivos, a pasta nova não pode ficar dentro da atual (nem a atual dentro da nova)"
                    .into(),
            );
        }
        // Cópia e fsync de muitos arquivos: fora do executor async, para não prender uma thread
        // dele. A trava do emissor continua segura até a pasta ser gravada.
        let (de, para) = (antiga.clone(), caminho.clone());
        let copia = tokio::task::spawn_blocking(move || pasta_saida::copiar(&de, &para))
            .await
            .map_err(texto)?
            .map_err(|e| format!("não foi possível copiar os arquivos (nada foi apagado e a pasta não mudou): {e}"))?;
        Some(copia)
    } else {
        None
    };
    estado
        .banco()?
        .definir_configuracao(CHAVE_PASTA, &caminho.display().to_string())
        .await
        .map_err(texto)?;
    if let Some(emissor) = guarda.as_mut() {
        emissor.definir_pasta(caminho.clone());
    }
    drop(guarda);
    let Some(copia) = copia else {
        return Ok(TrocaPasta {
            movidos: 0,
            conflitos: Vec::new(),
        });
    };
    tracing::info!(
        arquivos = copia.copiados.len(),
        conflitos = copia.conflitos.len(),
        "pasta das notas migrada"
    );
    let (movidos, conflitos) = (
        copia.copiados.len(),
        copia.conflitos.iter().map(|c| c.display().to_string()).collect(),
    );
    let de = antiga.clone();
    tokio::task::spawn_blocking(move || pasta_saida::apagar_origens(&de, &copia))
        .await
        .map_err(texto)?
        .map_err(|e| {
            format!(
                "a pasta mudou e os arquivos foram copiados, mas não foi possível apagar todos da pasta antiga ({}): {e}",
                antiga.display()
            )
        })?;
    Ok(TrocaPasta { movidos, conflitos })
}
