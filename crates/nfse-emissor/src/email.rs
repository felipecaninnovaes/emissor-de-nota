//! E-mail da NFS-e ao tomador: PDF (DANFSe) e XML anexos, pela conta SMTP configurada, com o
//! nome da empresa emissora como remetente e "responder para" o e-mail dela.

use std::future::Future;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use lettre::message::header::ContentType;
use lettre::message::{Attachment, Mailbox, MultiPart, SinglePart};
use lettre::transport::smtp::authentication::Credentials;
use lettre::transport::smtp::extension::ClientId;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

use nfse_db::emails::{ConfigSmtp, DadosEmailNfse, Seguranca};

use crate::arquivo;

/// Quem entrega a mensagem: o SMTP de verdade ou, nos testes, um carteiro simulado.
pub trait Carteiro {
    fn entregar(
        &self,
        cfg: &ConfigSmtp,
        senha: Option<&str>,
        mensagem: Message,
    ) -> impl Future<Output = Result<(), String>> + Send;
}

/// Envio pelo servidor SMTP configurado.
pub struct CarteiroSmtp;

impl Carteiro for CarteiroSmtp {
    async fn entregar(&self, cfg: &ConfigSmtp, senha: Option<&str>, mensagem: Message) -> Result<(), String> {
        // Também na entrega: configuração gravada antes desta regra.
        if let Some(e) = nfse_db::emails::conferir_seguranca(cfg) {
            return Err(e.into());
        }
        let servidor = cfg.servidor.trim();
        let construtor = match cfg.seguranca {
            Seguranca::StartTls => AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(servidor),
            Seguranca::Ssl => AsyncSmtpTransport::<Tokio1Executor>::relay(servidor),
            Seguranca::Nenhuma => Ok(AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(servidor)),
        }
        .map_err(|e| format!("servidor de e-mail inválido: {e}"))?;
        // EHLO com o domínio do remetente: o nome da máquina (ex.: EFISCAL03) não é um domínio
        // completo e alguns servidores recusam.
        let mut construtor = construtor
            .port(cfg.porta)
            .timeout(Some(Duration::from_secs(30)))
            .hello_name(ClientId::Domain(dominio(&cfg.remetente)));
        if let Some(usuario) = cfg.usuario.as_deref().filter(|u| !u.trim().is_empty()) {
            construtor = construtor.credentials(Credentials::new(
                usuario.trim().to_owned(),
                senha.unwrap_or_default().to_owned(),
            ));
        }
        construtor
            .build()
            .send(mensagem)
            .await
            .map(|_| ())
            .map_err(|e| format!("o servidor de e-mail recusou: {e}"))
    }
}

/// Domínio do e-mail do remetente (identifica a conexão e os Message-ID).
fn dominio(remetente: &str) -> String {
    remetente
        .rsplit_once('@')
        .map(|(_, d)| d.trim().to_ascii_lowercase())
        .filter(|d| d.contains('.'))
        .unwrap_or_else(|| "localhost.localdomain".into())
}

/// Message-ID único com o domínio do remetente. Sem ele (ou com o nome da máquina no lugar do
/// domínio) filtros antispam recusam a mensagem "por política" (ex.: Terra, 550 5.7.1).
fn novo_message_id(remetente: &str) -> String {
    static CONTADOR: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    format!(
        "<{nanos:x}.{:x}.{}@{}>",
        std::process::id(),
        CONTADOR.fetch_add(1, Ordering::Relaxed),
        dominio(remetente)
    )
}

/// URL da consulta pública da nota no portal nacional (a mesma do QR Code do DANFSe).
pub fn link_consulta(chave: &str) -> String {
    format!("https://www.nfse.gov.br/ConsultaPublica/?tpc=1&chave={chave}")
}

/// Troca as variáveis do assunto e do corpo pelos dados da nota.
pub fn preencher(modelo: &str, dados: &DadosEmailNfse) -> String {
    let competencia = dados
        .competencia
        .as_deref()
        .and_then(|c| Some(format!("{}/{}", c.get(5..7)?, c.get(0..4)?)))
        .unwrap_or_default();
    // Sem evento, ou com evento ilegível, as duas ficam vazias e o e-mail sai assim mesmo.
    let (motivo, justificativa) = dados
        .xml_cancelamento
        .as_deref()
        .and_then(nfse_xml::motivo_do_cancelamento)
        .map(|(motivo, justificativa)| (motivo.map(|m| m.nome()).unwrap_or_default(), justificativa))
        .unwrap_or_default();
    modelo
        .replace("{numero}", dados.numero.as_deref().unwrap_or(""))
        .replace("{empresa}", &dados.empresa)
        .replace("{tomador}", dados.tomador.as_deref().unwrap_or("cliente"))
        .replace(
            "{valor}",
            &dados.valor.map(crate::montagem::valor_br).unwrap_or_default(),
        )
        .replace("{competencia}", &competencia)
        .replace("{chave}", &dados.chave)
        .replace("{link}", &link_consulta(&dados.chave))
        // Por último: o texto livre da justificativa não passa pelas trocas acima.
        .replace("{motivo}", motivo)
        .replace("{justificativa}", &justificativa)
}

fn caixa(endereco: &str, nome: Option<&str>) -> Result<Mailbox, String> {
    let endereco = endereco
        .trim()
        .parse()
        .map_err(|_| format!("e-mail inválido: \"{}\"", endereco.trim()))?;
    Ok(Mailbox::new(nome.map(str::to_owned), endereco))
}

/// Monta a mensagem com o PDF (se houver) e o XML anexos. Devolve também o assunto.
pub fn montar(
    cfg: &ConfigSmtp,
    dados: &DadosEmailNfse,
    para: &[String],
    pdf: Option<Vec<u8>>,
) -> Result<(Message, String), String> {
    if para.is_empty() {
        return Err("sem destinatário: cadastre os e-mails de envio do tomador".into());
    }
    let (assunto, corpo) = if dados.cancelada {
        (&cfg.assunto_cancelamento, &cfg.corpo_cancelamento)
    } else {
        (&cfg.assunto, &cfg.corpo)
    };
    let assunto = preencher(assunto, dados);
    let corpo = preencher(corpo, dados);
    let nome = cfg
        .nome_remetente
        .as_deref()
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .unwrap_or(&dados.empresa);
    let mut construtor = Message::builder()
        .from(caixa(&cfg.remetente, Some(nome))?)
        .subject(assunto.clone())
        .message_id(Some(novo_message_id(&cfg.remetente)));
    if let Some(email) = dados.email_empresa.as_deref().filter(|e| !e.trim().is_empty()) {
        construtor = construtor.reply_to(caixa(email, Some(&dados.empresa))?);
    }
    for endereco in para {
        construtor = construtor.to(caixa(endereco, None)?);
    }

    let nome_xml = arquivo::nome_xml_nfse(dados.numero.as_deref().unwrap_or("sem-numero"), &dados.chave);
    let mut partes = MultiPart::mixed().singlepart(SinglePart::plain(corpo));
    if let Some(pdf) = pdf {
        partes = partes.singlepart(
            Attachment::new(nome_xml.replace(".xml", ".pdf"))
                .body(pdf, ContentType::parse("application/pdf").expect("tipo fixo")),
        );
    }
    partes = partes.singlepart(Attachment::new(nome_xml).body(
        dados.xml.clone().into_bytes(),
        ContentType::parse("application/xml").expect("tipo fixo"),
    ));
    let mensagem = construtor
        .multipart(partes)
        .map_err(|e| format!("não foi possível montar o e-mail: {e}"))?;
    Ok((mensagem, assunto))
}

/// Mensagem simples para testar a configuração.
pub fn mensagem_teste(cfg: &ConfigSmtp, para: &str) -> Result<Message, String> {
    Message::builder()
        .from(caixa(
            &cfg.remetente,
            cfg.nome_remetente.as_deref().filter(|n| !n.trim().is_empty()),
        )?)
        .to(caixa(para, None)?)
        .subject("Teste do FCN Emissor NFS-e")
        .message_id(Some(novo_message_id(&cfg.remetente)))
        .singlepart(SinglePart::plain(
            "Se você recebeu esta mensagem, o envio de e-mail do FCN Emissor NFS-e está funcionando.".to_owned(),
        ))
        .map_err(|e| format!("não foi possível montar o e-mail: {e}"))
}

#[cfg(test)]
pub(crate) mod testes {
    use nfse_core::Valor;

    use super::*;

    pub fn dados() -> DadosEmailNfse {
        DadosEmailNfse {
            nfse_id: 1,
            numero: Some("77".into()),
            chave: "35111022211222333000181000000000007726101234567890".into(),
            xml: "<NFSe/>".into(),
            cancelada: false,
            empresa_id: 1,
            empresa: "EMPRESA EXEMPLO LTDA".into(),
            email_empresa: Some("contato@exemplo.com".into()),
            tomador: Some("CLIENTE EXEMPLO LTDA".into()),
            destinatarios: vec!["financeiro@cliente.com".into()],
            valor: Some(Valor::parse("1250").unwrap()),
            competencia: Some("2026-10-16".into()),
            xml_cancelamento: None,
        }
    }

    pub fn cfg() -> ConfigSmtp {
        ConfigSmtp {
            servidor: "smtp.exemplo.com".into(),
            usuario: Some("notas@escritorio.com".into()),
            remetente: "notas@escritorio.com".into(),
            enviar_ao_emitir: true,
            ..ConfigSmtp::padrao()
        }
    }

    #[test]
    fn preenche_variaveis() {
        let texto = preencher("{numero}|{empresa}|{tomador}|{valor}|{competencia}|{link}", &dados());
        assert_eq!(
            texto,
            "77|EMPRESA EXEMPLO LTDA|CLIENTE EXEMPLO LTDA|1.250,00|10/2026|\
             https://www.nfse.gov.br/ConsultaPublica/?tpc=1&chave=35111022211222333000181000000000007726101234567890"
        );
    }

    #[test]
    fn mensagem_com_anexos_e_responder_para() {
        let (msg, assunto) = montar(&cfg(), &dados(), &dados().destinatarios, Some(b"%PDF-1.7".to_vec())).unwrap();
        assert_eq!(assunto, "NFS-e nº 77 - EMPRESA EXEMPLO LTDA");
        let bruto = String::from_utf8_lossy(&msg.formatted()).to_string();
        assert!(
            bruto.contains("From: \"EMPRESA EXEMPLO LTDA\" <notas@escritorio.com>"),
            "{bruto}"
        );
        assert!(
            bruto.contains("Reply-To: \"EMPRESA EXEMPLO LTDA\" <contato@exemplo.com>"),
            "{bruto}"
        );
        assert!(bruto.contains("To: financeiro@cliente.com"), "{bruto}");
        // Nome longo vai em partes (RFC 2231: filename*0, filename*1), que o leitor de e-mail junta.
        let nomes = bruto
            .split_whitespace()
            .collect::<String>()
            .replace("\";filename*1=\"", "");
        assert!(
            nomes.contains("NFSe-77-35111022211222333000181000000000007726101234567890.pdf"),
            "{bruto}"
        );
        assert!(
            nomes.contains("NFSe-77-35111022211222333000181000000000007726101234567890.xml"),
            "{bruto}"
        );
        assert!(bruto.contains("Content-Type: application/pdf") && bruto.contains("Content-Type: application/xml"));
    }

    /// Cabeçalhos que filtros antispam exigem (a falta deles levou a 550 5.7.1 no Terra).
    #[test]
    fn cabecalhos_que_os_filtros_exigem() {
        let teste = mensagem_teste(&cfg(), "destino@exemplo.com").unwrap();
        let (nota, _) = montar(&cfg(), &dados(), &dados().destinatarios, None).unwrap();
        for msg in [teste, nota] {
            let bruto = String::from_utf8_lossy(&msg.formatted()).to_string();
            let cabecalho = &bruto[..bruto.find("\r\n\r\n").unwrap()];
            assert!(cabecalho.contains("MIME-Version: 1.0"), "{cabecalho}");
            assert!(cabecalho.contains("Date: "), "{cabecalho}");
            let id = cabecalho
                .lines()
                .find_map(|l| l.strip_prefix("Message-ID: "))
                .unwrap_or_else(|| panic!("sem Message-ID: {cabecalho}"));
            assert!(id.ends_with("@escritorio.com>"), "{id}");
        }
        let teste = mensagem_teste(&cfg(), "destino@exemplo.com").unwrap();
        let bruto = String::from_utf8_lossy(&teste.formatted()).to_string();
        assert!(bruto.contains("Content-Type: text/plain; charset=utf-8"), "{bruto}");
        assert_ne!(novo_message_id("a@b.com"), novo_message_id("a@b.com"));
    }

    /// Corpo da mensagem montada, decodificado (o texto com acento vai em quoted-printable).
    pub(crate) fn corpo(bruto: &str) -> String {
        crate::leitura_email::texto_do_email("nota.eml", bruto.as_bytes()).unwrap()
    }

    pub(crate) fn evento(c_motivo: &str, x_motivo: &str) -> String {
        format!(
            r#"<evento xmlns="http://www.sped.fazenda.gov.br/nfse" versao="1.01"><infEvento Id="EVT1"><pedRegEvento versao="1.01"><infPedReg Id="PRE1"><e101101><xDesc>Cancelamento de NFS-e</xDesc><cMotivo>{c_motivo}</cMotivo><xMotivo>{x_motivo}</xMotivo></e101101></infPedReg></pedRegEvento></infEvento></evento>"#
        )
    }

    #[test]
    fn preenche_motivo_e_justificativa() {
        let mut d = dados();
        assert_eq!(preencher("[{motivo}|{justificativa}]", &d), "[|]", "sem evento: vazias");
        d.xml_cancelamento = Some(evento("2", "Tomador desistiu do serviço"));
        assert_eq!(
            preencher("{motivo}|{justificativa}|{numero}", &d),
            "Serviço não prestado|Tomador desistiu do serviço|77"
        );
        d.xml_cancelamento = Some("<evento".into());
        assert_eq!(preencher("[{motivo}|{justificativa}]", &d), "[|]", "evento ilegível");
    }

    #[test]
    fn cancelada_usa_modelo_de_cancelamento() {
        let mut d = dados();
        d.cancelada = true;
        d.xml_cancelamento = Some(evento("2", "Tomador desistiu do serviço"));
        let (msg, assunto) = montar(&cfg(), &d, &d.destinatarios, Some(b"%PDF-1.7".to_vec())).unwrap();
        assert_eq!(assunto, "CANCELAMENTO da NFS-e nº 77 - EMPRESA EXEMPLO LTDA");
        let bruto = String::from_utf8_lossy(&msg.formatted()).into_owned();
        let texto = corpo(&bruto);
        assert!(texto.contains("foi CANCELADA"), "{texto}");
        assert!(texto.contains("Motivo: Serviço não prestado"), "{texto}");
        assert!(texto.contains("Justificativa: Tomador desistiu do serviço"), "{texto}");
        assert!(
            !texto.contains("Segue em anexo a NFS-e"),
            "sem o texto da emissão: {texto}"
        );
        assert!(bruto.contains("Content-Type: application/pdf") && bruto.contains("Content-Type: application/xml"));

        // O modelo editado pelo escritório vale; o da emissão continua para a nota autorizada.
        let mut c = cfg();
        c.assunto_cancelamento = "Nota {numero} cancelada: {motivo}".into();
        let (_, assunto) = montar(&c, &d, &d.destinatarios, None).unwrap();
        assert_eq!(assunto, "Nota 77 cancelada: Serviço não prestado");
        let (_, assunto) = montar(&c, &dados(), &d.destinatarios, None).unwrap();
        assert_eq!(assunto, "NFS-e nº 77 - EMPRESA EXEMPLO LTDA");
    }

    #[test]
    fn cancelada_e_sem_destinatario() {
        let mut d = dados();
        d.cancelada = true;
        assert!(montar(&cfg(), &d, &[], None).unwrap_err().contains("sem destinatário"));
        assert!(
            montar(&cfg(), &d, &["nao-e-email".into()], None)
                .unwrap_err()
                .contains("inválido")
        );
    }
}
