//! Cliente mTLS da API Sefin Nacional (NFS-e Padrão Nacional).
//!
//! Endpoints e formatos conforme as bibliotecas de referência citadas no escopo;
//! **confirmar no Manual de Integração / Swagger oficial** antes de ir para Produção.
//!
//! Regra de idempotência: se `emitir` devolver [`ErroSefin::Incerto`], a DPS pode ter sido
//! autorizada. Consultar com [`ClienteSefin::consultar_dps`] antes de qualquer reenvio.

pub mod mensagens;

use std::io::{Read, Write};
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD as B64;
use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use reqwest::StatusCode;
use serde::Deserialize;

use nfse_cert::CertificadoA1;
use nfse_core::modelo::Ambiente;

/// Endereço da API da Sefin Nacional no ambiente (Homologação é a "Produção Restrita").
pub fn url_sefin(ambiente: Ambiente) -> &'static str {
    match ambiente {
        Ambiente::Homologacao => "https://sefin.producaorestrita.nfse.gov.br/SefinNacional",
        Ambiente::Producao => "https://sefin.nfse.gov.br/SefinNacional",
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct MensagemSefin {
    #[serde(alias = "Codigo")]
    pub codigo: Option<String>,
    #[serde(alias = "Descricao")]
    pub descricao: Option<String>,
    #[serde(alias = "Complemento")]
    pub complemento: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum ErroSefin {
    #[error("certificado não aceito para mTLS: {0}")]
    Identidade(String),
    /// A requisição não chegou à Sefin (DNS, conexão, handshake TLS). Pode reenviar.
    #[error("sem conexão com a Sefin: {0}")]
    SemConexao(String),
    /// A requisição pode ter sido processada (timeout, conexão caiu no meio). **Não reenviar sem reconciliar.**
    #[error("resposta não recebida; situação da DPS incerta: {0}")]
    Incerto(String),
    #[error("rejeitada pela Sefin (HTTP {status}): {}", resumo(.erros))]
    Rejeitada {
        status: u16,
        erros: Vec<MensagemSefin>,
        corpo: String,
    },
    #[error("HTTP {status} inesperado: {corpo}")]
    Http { status: u16, corpo: String },
    #[error("limite de requisições atingido (HTTP 429)")]
    LimiteRequisicoes,
    #[error("resposta em formato inesperado: {0}")]
    Formato(String),
}

fn resumo(erros: &[MensagemSefin]) -> String {
    erros
        .iter()
        .map(|e| {
            format!(
                "{} {}",
                e.codigo.as_deref().unwrap_or("?"),
                e.descricao.as_deref().unwrap_or("")
            )
        })
        .collect::<Vec<_>>()
        .join("; ")
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CorpoResposta {
    #[serde(alias = "idDPS")]
    id_dps: Option<String>,
    chave_acesso: Option<String>,
    nfse_xml_g_zip_b64: Option<String>,
    evento_xml_g_zip_b64: Option<String>,
    #[serde(default)]
    alertas: Option<Vec<MensagemSefin>>,
    #[serde(default)]
    erros: Option<Vec<MensagemSefin>>,
    #[serde(default)]
    erro: Option<MensagemSefin>,
}

#[derive(Debug, Clone)]
pub struct NfseAutorizada {
    pub id_dps: Option<String>,
    pub chave_acesso: String,
    /// XML da NFS-e como devolvido pela Sefin: é o documento fiscal, guardar sem alterar.
    pub xml: String,
    pub alertas: Vec<MensagemSefin>,
}

pub fn gzip_base64(xml: &str) -> String {
    let mut gz = GzEncoder::new(Vec::new(), Compression::default());
    gz.write_all(xml.as_bytes()).expect("escrita em memória");
    B64.encode(gz.finish().expect("escrita em memória"))
}

/// Teto do XML descompactado: uma NFS-e ou um evento têm poucos KB; sem teto, uma resposta
/// adulterada (gzip "bomba") esgotaria a memória.
const TETO_XML: u64 = 10 * 1024 * 1024;

pub fn de_gzip_base64(dados: &str) -> Result<String, ErroSefin> {
    let bytes = B64
        .decode(dados.trim())
        .map_err(|e| ErroSefin::Formato(format!("base64: {e}")))?;
    let mut xml = String::new();
    GzDecoder::new(bytes.as_slice())
        .take(TETO_XML + 1)
        .read_to_string(&mut xml)
        .map_err(|e| ErroSefin::Formato(format!("gzip: {e}")))?;
    if xml.len() as u64 > TETO_XML {
        return Err(ErroSefin::Formato(format!(
            "XML descompactado passa de {} MiB",
            TETO_XML / 1024 / 1024
        )));
    }
    Ok(xml)
}

pub struct ClienteSefin {
    http: reqwest::Client,
    base: String,
}

impl ClienteSefin {
    pub fn novo(certificado: &CertificadoA1, ambiente: Ambiente) -> Result<Self, ErroSefin> {
        Self::com_url_base(certificado, url_sefin(ambiente))
    }

    pub fn com_url_base(certificado: &CertificadoA1, base: &str) -> Result<Self, ErroSefin> {
        let (pfx, senha) = certificado.pkcs12();
        let identidade =
            reqwest::Identity::from_pkcs12_der(pfx, senha).map_err(|e| ErroSefin::Identidade(e.to_string()))?;
        let http = reqwest::Client::builder()
            .tls_backend_native()
            .identity(identidade)
            // Um redirecionamento reenviaria a DPS assinada (e apresentaria o certificado) a outro
            // host; a API não redireciona, então 3xx vira erro HTTP (incerto, no envio).
            .redirect(reqwest::redirect::Policy::none())
            .min_tls_version(reqwest::tls::Version::TLS_1_2)
            .connect_timeout(Duration::from_secs(15))
            .timeout(Duration::from_secs(90))
            .user_agent(concat!("emissor-nfse/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|e| ErroSefin::Identidade(e.to_string()))?;
        Ok(Self {
            http,
            base: base.trim_end_matches('/').to_owned(),
        })
    }

    /// Envia a DPS assinada. Síncrono: em caso de sucesso já devolve a NFS-e autorizada.
    pub async fn emitir(&self, dps_assinada: &str) -> Result<NfseAutorizada, ErroSefin> {
        let corpo = serde_json::json!({ "dpsXmlGZipB64": gzip_base64(dps_assinada) });
        tracing::debug!(base = %self.base, bytes = dps_assinada.len(), "enviando a DPS à Sefin");
        let resposta = self
            .http
            .post(format!("{}/nfse", self.base))
            .json(&corpo)
            .send()
            .await
            .map_err(|e| {
                tracing::warn!(erro = %e, "falha de rede ao enviar a DPS");
                classificar_envio(e)
            })?;
        let (status, texto) = ler(resposta).await?;
        if status.is_success() {
            nfse_da_resposta(&texto)
        } else {
            Err(erro_http(status, texto))
        }
    }

    /// Chave de acesso da NFS-e gerada a partir da DPS, ou `None` se a Sefin não tem NFS-e para ela.
    /// É a base da reconciliação depois de um envio incerto.
    pub async fn consultar_dps(&self, id_dps: &str) -> Result<Option<String>, ErroSefin> {
        let resposta = self
            .http
            .get(format!("{}/dps/{}", self.base, id_na_consulta(id_dps)))
            .send()
            .await
            .map_err(classificar_consulta)?;
        let (status, texto) = ler(resposta).await?;
        resultado_consulta_dps(status, texto)
    }

    pub async fn consultar_nfse(&self, chave_acesso: &str) -> Result<NfseAutorizada, ErroSefin> {
        let resposta = self
            .http
            .get(format!("{}/nfse/{}", self.base, chave_acesso))
            .send()
            .await
            .map_err(classificar_consulta)?;
        let (status, texto) = ler(resposta).await?;
        if status.is_success() {
            nfse_da_resposta(&texto)
        } else {
            Err(erro_http(status, texto))
        }
    }

    /// Registra um evento (ex.: cancelamento) e devolve o XML do evento homologado.
    /// Repetir o mesmo pedido não duplica o evento (o Id do pedido é fixo por chave e tipo).
    pub async fn registrar_evento(&self, chave_acesso: &str, pedido_assinado: &str) -> Result<String, ErroSefin> {
        let corpo = serde_json::json!({ "pedidoRegistroEventoXmlGZipB64": gzip_base64(pedido_assinado) });
        let resposta = self
            .http
            .post(format!("{}/nfse/{}/eventos", self.base, chave_acesso))
            .json(&corpo)
            .send()
            .await
            .map_err(classificar_envio)?;
        let (status, texto) = ler(resposta).await?;
        if !status.is_success() {
            return Err(erro_http(status, texto));
        }
        let corpo: CorpoResposta = serde_json::from_str(&texto).map_err(|e| ErroSefin::Formato(e.to_string()))?;
        match (corpo.evento_xml_g_zip_b64, corpo.erros.filter(|e| !e.is_empty())) {
            (Some(evento), _) => de_gzip_base64(&evento),
            (None, Some(erros)) => Err(ErroSefin::Rejeitada {
                status: status.as_u16(),
                erros,
                corpo: texto,
            }),
            (None, None) => Err(ErroSefin::Formato("resposta sem eventoXmlGZipB64".into())),
        }
    }

    /// XML do evento `tipo` (ex.: `101101`, cancelamento) de número `seq` registrado para a NFS-e,
    /// ou `None` se não existe. Pega eventos feitos fora do sistema (ex.: no portal nacional).
    pub async fn consultar_evento(
        &self,
        chave_acesso: &str,
        tipo: &str,
        seq: u32,
    ) -> Result<Option<String>, ErroSefin> {
        let (status, texto) = self.get(&format!("/nfse/{chave_acesso}/eventos/{tipo}/{seq}")).await?;
        match status {
            StatusCode::NOT_FOUND => Ok(None),
            s if s.is_success() => evento_da_consulta(&texto).map(Some),
            s => Err(erro_http(s, texto)),
        }
    }

    /// GET num caminho da API, devolvendo status HTTP e corpo sem interpretar (diagnóstico no `nfse-poc`).
    pub async fn consulta_bruta(&self, caminho: &str) -> Result<(u16, String), ErroSefin> {
        let (status, texto) = self.get(caminho).await?;
        Ok((status.as_u16(), texto))
    }

    async fn get(&self, caminho: &str) -> Result<(StatusCode, String), ErroSefin> {
        let resposta = self
            .http
            .get(format!("{}{caminho}", self.base))
            .send()
            .await
            .map_err(classificar_consulta)?;
        ler(resposta).await
    }
}

/// XML do evento na resposta da consulta. A Sefin (SefinNacional 1.6) devolve
/// `{"eventos": [{"arquivoXml", "chaveAcesso", "dataHoraRecebimento", "numeroPedidoRegistroEvento",
/// "tipoEvento"}]}`, e o `arquivoXml` vem em base64 do gzip+base64 (confirmado em Produção
/// Restrita: o texto começa com `SDRzSUFB`, base64 de `H4sI`). Aceita também XML puro, base64
/// simples e gzip+base64, preferindo `arquivoXml` e `eventoXmlGZipB64`.
fn evento_da_consulta(texto: &str) -> Result<String, ErroSefin> {
    fn xml_de(v: &serde_json::Value) -> Option<String> {
        decodificar(v.as_str()?, 2)
    }
    /// `camadas`: quantos base64 a mais (sem gzip) podem envolver o conteúdo.
    fn decodificar(s: &str, camadas: u8) -> Option<String> {
        // Sem BOM e espaços na frente: o XML começa em `<`.
        let xml = |x: String| {
            let x = x.trim_start_matches('\u{feff}').trim_start();
            x.starts_with('<').then(|| x.to_owned())
        };
        let s = s.trim();
        xml(s.to_owned())
            .or_else(|| de_gzip_base64(s).ok().and_then(xml))
            .or_else(|| {
                let texto = String::from_utf8(B64.decode(s).ok()?).ok()?;
                (camadas > 0).then(|| decodificar(&texto, camadas - 1)).flatten()
            })
    }
    fn procurar(v: &serde_json::Value) -> Option<String> {
        match v {
            serde_json::Value::Object(campos) => campos
                .iter()
                .filter(|(k, _)| k.eq_ignore_ascii_case("arquivoXml") || k.eq_ignore_ascii_case("eventoXmlGZipB64"))
                .find_map(|(_, v)| xml_de(v))
                .or_else(|| campos.values().find_map(xml_de))
                .or_else(|| campos.values().find_map(procurar)),
            serde_json::Value::Array(itens) => itens.iter().find_map(procurar),
            _ => None,
        }
    }
    /// Só os nomes dos campos, para o erro mostrar o formato sem despejar o conteúdo.
    fn estrutura(v: &serde_json::Value) -> String {
        match v {
            serde_json::Value::Object(campos) => {
                let itens: Vec<String> = campos.iter().map(|(k, v)| format!("{k}{}", estrutura(v))).collect();
                format!("{{{}}}", itens.join(", "))
            }
            serde_json::Value::Array(itens) => format!("[{}]", itens.first().map(estrutura).unwrap_or_default()),
            _ => String::new(),
        }
    }
    let json: serde_json::Value = serde_json::from_str(texto).map_err(|e| ErroSefin::Formato(e.to_string()))?;
    procurar(&json).ok_or_else(|| {
        ErroSefin::Formato(format!(
            "consulta de evento sem XML do evento; campos: {}",
            estrutura(&json)
        ))
    })
}

/// Operações da Sefin usadas pelo emissor. Existe para trocar o cliente real por um simulado nos testes.
#[allow(async_fn_in_trait)]
pub trait Sefin {
    async fn emitir(&self, dps_assinada: &str) -> Result<NfseAutorizada, ErroSefin>;
    async fn consultar_dps(&self, id_dps: &str) -> Result<Option<String>, ErroSefin>;
    async fn consultar_nfse(&self, chave_acesso: &str) -> Result<NfseAutorizada, ErroSefin>;
    async fn registrar_evento(&self, chave_acesso: &str, pedido_assinado: &str) -> Result<String, ErroSefin>;
    async fn consultar_evento(&self, chave_acesso: &str, tipo: &str, seq: u32) -> Result<Option<String>, ErroSefin>;
}

impl Sefin for ClienteSefin {
    async fn emitir(&self, dps_assinada: &str) -> Result<NfseAutorizada, ErroSefin> {
        ClienteSefin::emitir(self, dps_assinada).await
    }

    async fn consultar_dps(&self, id_dps: &str) -> Result<Option<String>, ErroSefin> {
        ClienteSefin::consultar_dps(self, id_dps).await
    }

    async fn consultar_nfse(&self, chave_acesso: &str) -> Result<NfseAutorizada, ErroSefin> {
        ClienteSefin::consultar_nfse(self, chave_acesso).await
    }

    async fn registrar_evento(&self, chave_acesso: &str, pedido_assinado: &str) -> Result<String, ErroSefin> {
        ClienteSefin::registrar_evento(self, chave_acesso, pedido_assinado).await
    }

    async fn consultar_evento(&self, chave_acesso: &str, tipo: &str, seq: u32) -> Result<Option<String>, ErroSefin> {
        ClienteSefin::consultar_evento(self, chave_acesso, tipo, seq).await
    }
}

/// Id da DPS como `GET /dps/{id}` o aceita: só os 42 números, sem o prefixo "DPS" do `infDPS`.
/// Com o prefixo, a Sefin recusa com E2400 (conferido na Produção Restrita em 05/12/2026).
fn id_na_consulta(id_dps: &str) -> &str {
    id_dps.strip_prefix("DPS").unwrap_or(id_dps)
}

/// Código da Sefin no 404 da consulta da DPS: "Não há NFS-e gerada para esta DPS".
const SEM_NFSE_PARA_A_DPS: &str = "E2404";

/// Resposta de `GET /dps/{id}`. O 404 libera a DPS para reenvio, então só vale o que traz o JSON da
/// Sefin com o E2404: um 404 de gateway, de manutenção ou de rota errada não prova que a nota não
/// existe e vira erro (a DPS continua `incerta`). Sucesso sem chave também é resposta inesperada.
fn resultado_consulta_dps(status: StatusCode, texto: String) -> Result<Option<String>, ErroSefin> {
    match status {
        StatusCode::NOT_FOUND
            if mensagens_da_sefin(&texto)
                .iter()
                .any(|m| m.codigo.as_deref() == Some(SEM_NFSE_PARA_A_DPS)) =>
        {
            Ok(None)
        }
        s if s.is_success() => {
            let corpo: CorpoResposta = serde_json::from_str(&texto).map_err(|e| ErroSefin::Formato(e.to_string()))?;
            corpo
                .chave_acesso
                .ok_or_else(|| ErroSefin::Formato("consulta da DPS sem chaveAcesso".into()))
                .and_then(chave_conferida)
                .map(Some)
        }
        s => Err(erro_http(s, texto)),
    }
}

/// Mensagens (`erros` e `erro`) do corpo JSON da Sefin; vazio se o corpo não é o JSON da Sefin.
fn mensagens_da_sefin(corpo: &str) -> Vec<MensagemSefin> {
    match serde_json::from_str::<CorpoResposta>(corpo) {
        Ok(c) => {
            let mut erros = c.erros.unwrap_or_default();
            erros.extend(c.erro);
            erros
        }
        Err(_) => Vec::new(),
    }
}

/// Erro no envio da emissão: só é seguro reenviar se a conexão nem chegou a ser estabelecida.
fn classificar_envio(e: reqwest::Error) -> ErroSefin {
    if e.is_connect() && !e.is_timeout() {
        ErroSefin::SemConexao(e.to_string())
    } else {
        ErroSefin::Incerto(e.to_string())
    }
}

/// Em consultas não há risco de duplicidade.
fn classificar_consulta(e: reqwest::Error) -> ErroSefin {
    ErroSefin::SemConexao(e.to_string())
}

async fn ler(resposta: reqwest::Response) -> Result<(StatusCode, String), ErroSefin> {
    let status = resposta.status();
    // Falha ao ler o corpo depois do status: a Sefin já processou, então é incerto.
    let texto = resposta.text().await.map_err(|e| ErroSefin::Incerto(e.to_string()))?;
    tracing::debug!(status = status.as_u16(), bytes = texto.len(), "resposta da Sefin");
    Ok((status, texto))
}

/// A chave vira caminho de URL e nome de arquivo: fora do formato, é resposta inesperada.
fn chave_conferida(chave: String) -> Result<String, ErroSefin> {
    if nfse_core::dps::chave_de_acesso_valida(&chave) {
        Ok(chave)
    } else {
        let inicio: String = chave.chars().take(60).collect();
        Err(ErroSefin::Formato(format!(
            "chave de acesso fora do formato: {inicio:?}"
        )))
    }
}

fn nfse_da_resposta(texto: &str) -> Result<NfseAutorizada, ErroSefin> {
    let corpo: CorpoResposta = serde_json::from_str(texto).map_err(|e| ErroSefin::Formato(e.to_string()))?;
    let chave_acesso = corpo
        .chave_acesso
        .ok_or_else(|| ErroSefin::Formato("resposta sem chaveAcesso".into()))
        .and_then(chave_conferida)?;
    let xml = de_gzip_base64(
        &corpo
            .nfse_xml_g_zip_b64
            .ok_or_else(|| ErroSefin::Formato("resposta sem nfseXmlGZipB64".into()))?,
    )?;
    Ok(NfseAutorizada {
        id_dps: corpo.id_dps,
        chave_acesso,
        xml,
        alertas: corpo.alertas.unwrap_or_default(),
    })
}

/// Só um 4xx com as mensagens da Sefin é rejeição definitiva. Um 5xx, mesmo com `erros` no JSON,
/// pode ter sido processado: vira [`ErroSefin::Http`], que a emissão trata como incerto.
fn erro_http(status: StatusCode, corpo: String) -> ErroSefin {
    if status == StatusCode::TOO_MANY_REQUESTS {
        return ErroSefin::LimiteRequisicoes;
    }
    let erros = if status.is_client_error() {
        mensagens_da_sefin(&corpo)
    } else {
        Vec::new()
    };
    if erros.is_empty() {
        ErroSefin::Http {
            status: status.as_u16(),
            corpo,
        }
    } else {
        ErroSefin::Rejeitada {
            status: status.as_u16(),
            erros,
            corpo,
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn gzip_acima_do_teto_e_recusado() {
        let grande = " ".repeat(TETO_XML as usize + 1);
        assert!(matches!(
            de_gzip_base64(&gzip_base64(&grande)),
            Err(ErroSefin::Formato(_))
        ));
        let no_teto = " ".repeat(TETO_XML as usize);
        assert_eq!(de_gzip_base64(&gzip_base64(&no_teto)).unwrap().len(), no_teto.len());
    }

    #[test]
    fn chave_fora_do_formato_e_recusada() {
        let chave = "35503082246231409000110000000000001526103831923593";
        assert_eq!(chave_conferida(chave.into()).unwrap(), chave);
        for ruim in ["../../etc/passwd", "", &format!("{}/", &chave[..49])] {
            assert!(
                matches!(chave_conferida(ruim.into()), Err(ErroSefin::Formato(_))),
                "{ruim}"
            );
        }
        let corpo = format!(
            r#"{{"chaveAcesso":"../x","nfseXmlGZipB64":"{}"}}"#,
            gzip_base64("<NFSe/>")
        );
        assert!(matches!(nfse_da_resposta(&corpo), Err(ErroSefin::Formato(_))));
    }

    #[test]
    fn evento_da_consulta_no_topo_ou_em_lista() {
        let gz = gzip_base64("<evento/>");
        let topo = format!(r#"{{"eventoXmlGZipB64":"{gz}"}}"#);
        assert_eq!(evento_da_consulta(&topo).unwrap(), "<evento/>");
        // Formato da SefinNacional 1.6: `arquivoXml` em base64 (sem gzip), em gzip+base64 ou puro.
        for arquivo in [
            B64.encode(&gz),
            B64.encode("<evento/>"),
            B64.encode("\u{feff}<evento/>"),
            gz.clone(),
            "<evento/>".into(),
        ] {
            let lista = serde_json::json!({
                "tipoAmbiente": 2,
                "eventos": [{"arquivoXml": arquivo, "chaveAcesso": "X", "tipoEvento": 101101}]
            });
            assert_eq!(evento_da_consulta(&lista.to_string()).unwrap(), "<evento/>");
        }
        let Err(ErroSefin::Formato(erro)) =
            evento_da_consulta(r#"{"eventos":[{"chaveAcesso":"X","tipoEvento":101101}]}"#)
        else {
            panic!()
        };
        assert!(erro.contains("eventos[{chaveAcesso, tipoEvento}]"), "{erro}");
    }

    #[test]
    fn gzip_base64_ida_e_volta() {
        let xml = "<DPS>acentuação</DPS>";
        assert_eq!(de_gzip_base64(&gzip_base64(xml)).unwrap(), xml);
    }

    #[test]
    fn le_resposta_de_sucesso() {
        let json = serde_json::json!({
            "tipoAmbiente": 2,
            "idDps": "DPS1",
            "chaveAcesso": "35111022112223330001810000000000000042261012345678",
            "nfseXmlGZipB64": gzip_base64("<NFSe/>"),
            "alertas": [{"codigo": "A001", "descricao": "aviso"}]
        });
        let nfse = nfse_da_resposta(&json.to_string()).unwrap();
        assert_eq!(nfse.xml, "<NFSe/>");
        assert_eq!(nfse.chave_acesso.len(), 50);
        assert_eq!(nfse.alertas[0].codigo.as_deref(), Some("A001"));
    }

    #[test]
    fn le_rejeicao() {
        let corpo = r#"{"idDPS":"DPS1","erros":[{"Codigo":"E0717","Descricao":"Assinatura inválida"}]}"#;
        match erro_http(StatusCode::BAD_REQUEST, corpo.into()) {
            ErroSefin::Rejeitada { status, erros, .. } => {
                assert_eq!(status, 400);
                assert_eq!(erros[0].codigo.as_deref(), Some("E0717"));
            }
            outro => panic!("{outro:?}"),
        }
        assert!(matches!(
            erro_http(StatusCode::TOO_MANY_REQUESTS, String::new()),
            ErroSefin::LimiteRequisicoes
        ));
        assert!(matches!(
            erro_http(StatusCode::BAD_GATEWAY, "<html>".into()),
            ErroSefin::Http { status: 502, .. }
        ));
    }

    #[test]
    fn erro_5xx_com_mensagens_nao_e_rejeicao() {
        let corpo = r#"{"erros":[{"Codigo":"E9999","Descricao":"Erro interno"}]}"#;
        assert!(matches!(
            erro_http(StatusCode::INTERNAL_SERVER_ERROR, corpo.into()),
            ErroSefin::Http { status: 500, .. }
        ));
    }

    #[test]
    fn consulta_da_dps_usa_so_os_42_numeros() {
        let id = "DPS351110221122233300018100001000000000000042";
        assert_eq!(id_na_consulta(id), "351110221122233300018100001000000000000042");
        assert_eq!(id_na_consulta(id).len(), 42);
        assert_eq!(id_na_consulta(&id[3..]), &id[3..]);
    }

    #[test]
    fn so_o_404_da_sefin_prova_que_a_dps_nao_gerou_nota() {
        // Corpo real do 404 da Produção Restrita (05/12/2026).
        let real = r#"{"tipoAmbiente": 0, "dataHoraProcessamento": "2026-12-05T18:50:06.9992194-03:00",
            "erro": {"codigo": "E2404", "descricao": "Não foi gerada uma NFS-e com o identificador de DPS informado"}}"#;
        assert!(matches!(
            resultado_consulta_dps(StatusCode::NOT_FOUND, real.into()),
            Ok(None)
        ));
        let da_sefin = r#"{"erro":{"Codigo":"E2404","Descricao":"Não há NFS-e gerada para esta DPS."}}"#;
        assert!(matches!(
            resultado_consulta_dps(StatusCode::NOT_FOUND, da_sefin.into()),
            Ok(None)
        ));
        let em_lista = r#"{"erros":[{"codigo":"E2404","descricao":"x"}]}"#;
        assert!(matches!(
            resultado_consulta_dps(StatusCode::NOT_FOUND, em_lista.into()),
            Ok(None)
        ));
        // 404 de gateway, de manutenção ou com outro código: a DPS continua incerta.
        for corpo in ["", "<html>Not Found</html>", r#"{"erros":[{"Codigo":"E0001"}]}"#] {
            assert!(
                resultado_consulta_dps(StatusCode::NOT_FOUND, corpo.into()).is_err(),
                "{corpo:?}"
            );
        }
        let chave = "35111022112223330001810000000000000042261012345678";
        assert_eq!(
            resultado_consulta_dps(StatusCode::OK, format!(r#"{{"chaveAcesso":"{chave}"}}"#)).unwrap(),
            Some(chave.to_owned())
        );
    }

    #[test]
    fn identidade_mtls_a_partir_do_pfx() {
        let pfx = include_bytes!("../../nfse-cert/tests/fixtures/teste-ecnpj-legacy.pfx");
        let cert = CertificadoA1::carregar(pfx, "1234").unwrap();
        // Só monta o cliente (SChannel no Windows); não faz requisição.
        ClienteSefin::novo(&cert, Ambiente::Homologacao).unwrap();
    }
}
