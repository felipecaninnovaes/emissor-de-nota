use super::*;
use dados::TRACO;

/// NFS-e fictícia no formato da Sefin, com tomador e Simples Nacional (como uma nota real).
const NFSE: &str = include_str!("../tests/fixtures/nfse-exemplo.xml");

fn fontes() -> Fontes {
    Fontes::do_sistema().expect("Arial/Microsoft Sans Serif (Windows) ou Liberation Sans (Linux)")
}

#[test]
fn le_os_campos_da_nfse() {
    let d = dados::ler(NFSE).unwrap();
    assert_eq!(d.chave, "35111022211222333000181000000000007726107413634280");
    assert_eq!(d.numero, "77");
    assert_eq!(d.competencia, "16/10/2026");
    assert_eq!(d.emissao_nfse, "16/10/2026 16:12:30");
    assert_eq!(d.emitente, "Prestador");
    assert_eq!(d.situacao, "NFS-e Gerada");
    assert_eq!(d.municipio_cabecalho.as_deref(), Some("Município: Catanduva / SP"));
    assert_eq!(d.tipo_ambiente, "Produção");
    assert_eq!(d.prestador.documento, "11.222.333/0001-81");
    assert_eq!(d.prestador.nome, "EMPRESA TESTE LTDA", "nome vem do grupo emit");
    assert_eq!(d.prestador.endereco, "AVENIDA EXEMPLO, 100, CENTRO");
    assert_eq!(d.prestador.municipio_uf, "Catanduva / SP");
    assert_eq!(d.prestador.ibge_cep, "3511102 / 15.800-000");
    assert!(d.simples_nacional.starts_with("Optante - Microempresa"));
    let tomador = d.tomador.as_ref().unwrap();
    assert_eq!(tomador.documento, "12.ABC.345/01DE-35");
    assert_eq!(tomador.municipio_uf, "Catanduva / SP");
    assert_eq!(d.destinatario, Destinatario::ProprioTomador);
    assert_eq!(d.codigo_tributacao, "17.19.01");
    assert_eq!(d.nbs, "1.1302.21.00");
    assert_eq!(d.local_prestacao, "Catanduva / SP / BR");
    assert_eq!(d.totais.servico, "R$ 1,00");
    assert_eq!(d.totais.liquido, "R$ 1,00");
    assert_eq!(d.totais.liquido_com_ibs_cbs, TRACO);
    assert_eq!(d.federal.descricao_retidas, "PIS/COFINS/CSLL Não Retidos");
    assert!(d.federal.mostrar_pis_cofins);
    assert!(
        d.informacoes_complementares
            .ends_with("Totais Aproximados dos Tributos cfe. Lei nº 12.741/2012: Simples Nacional: 11,48%")
    );
}

#[test]
fn gera_pdf_de_uma_pagina() {
    let pdf = gerar_danfse(NFSE, &Opcoes::default(), &fontes()).unwrap();
    assert!(pdf.starts_with(b"%PDF-"));
    let paginas = pdf
        .windows(b"/Type /Page\n".len())
        .filter(|j| *j == b"/Type /Page\n")
        .count()
        + pdf
            .windows(b"/Type /Page/".len())
            .filter(|j| *j == b"/Type /Page/")
            .count()
        + pdf
            .windows(b"/Type /Page ".len())
            .filter(|j| *j == b"/Type /Page ")
            .count();
    assert!(paginas <= 1, "DANFSe deve ter página única");
}

#[test]
fn gera_pdf_com_a_logomarca_da_nfse() {
    let logo = include_bytes!("../../app/assets/logo-nfse.png").to_vec();
    let sem = gerar_danfse(NFSE, &Opcoes::default(), &fontes()).unwrap();
    let com = gerar_danfse(
        NFSE,
        &Opcoes {
            logo_png: Some(logo),
            ..Opcoes::default()
        },
        &fontes(),
    )
    .unwrap();
    assert!(com.starts_with(b"%PDF-"));
    assert!(com.len() > sem.len(), "a imagem deve entrar no PDF");
}

#[test]
fn cancelada_homologacao_e_textos_longos() {
    let longo = NFSE.replace("<tpAmb>1</tpAmb>", "<tpAmb>2</tpAmb>").replace(
        "SERVIÇOS CONTÁBEIS REFERENTE A 09/2026",
        &"Descrição muito longa do serviço prestado. ".repeat(40),
    );
    let pdf = gerar_danfse(
        &longo,
        &Opcoes {
            situacao: Situacao::Cancelada,
            logo_png: None,
        },
        &fontes(),
    )
    .unwrap();
    assert!(pdf.starts_with(b"%PDF-"));
}

#[test]
fn descricao_de_2000_caracteres_sai_inteira() {
    let descricao: String = "Serviço prestado no veículo placa ABC1D23 R$ 100,00 - "
        .chars()
        .cycle()
        .take(2000)
        .collect();
    let xml = NFSE.replace("SERVIÇOS CONTÁBEIS REFERENTE A 09/2026", &descricao);
    let d = dados::ler(&xml).unwrap();
    assert_eq!(d.descricao_servico, descricao, "sem corte antes do layout");
    let pdf = gerar_danfse(&xml, &Opcoes::default(), &fontes()).unwrap();
    assert!(pdf.starts_with(b"%PDF-"));
}

#[test]
fn corta_e_quebra_pelo_tamanho_real() {
    let f = fontes();
    let cortado = caber(&f.conteudo, 7.0, &"X".repeat(200), 5.0);
    assert!(cortado.ends_with("..."));
    assert!(f.conteudo.largura(&cortado, 7.0) <= 5.0 * CM);
    let linhas = quebrar(&f.conteudo, 7.0, &"palavra ".repeat(100), 10.0);
    assert!(linhas.len() > 3);
    assert!(linhas.iter().all(|l| f.conteudo.largura(l, 7.0) <= 10.0 * CM));
}

#[test]
fn corte_das_informacoes_complementares_preserva_os_totais() {
    let f = fontes().conteudo;
    let largura = 19.0;
    let fim = "Totais Aproximados dos Tributos cfe. Lei nº 12.741/2012: Simples Nacional: 11,48%";
    let texto = format!("{} | {fim}", "OBSERVAÇÃO LONGA DO CONTRIBUINTE ".repeat(60));
    let linhas = linhas_que_cabem(&f, &texto, Some(fim), largura, 4);
    assert_eq!(linhas.len(), 4);
    assert!(linhas[2].ends_with("..."), "{linhas:?}");
    assert_eq!(linhas[3], fim);
    // Sem `fim`, o corte é no fim do texto, como na Descrição do Serviço.
    let linhas = linhas_que_cabem(&f, &texto, None, largura, 4);
    assert!(linhas[3].ends_with("..."), "{linhas:?}");
    // O que cabe não muda.
    assert_eq!(linhas_que_cabem(&f, fim, Some(fim), largura, 4), vec![fim.to_owned()]);
}

// ---------- prévia (spec 0006) ----------

use dados::testes::{complemento, dps_de_teste};

fn previa(xml_dps: &str) -> (Vec<u8>, Registro) {
    let c = complemento();
    let d = dados::ler_previa(xml_dps, &c).unwrap();
    renderizar(
        &d,
        &Opcoes::default(),
        &fontes(),
        Modo::Previa { gerada_em: c.gerada_em },
    )
    .unwrap()
}

fn texto(registro: &Registro) -> String {
    registro.textos.join(" ")
}

#[test]
fn previa_gera_pdf_com_os_dados_da_dps() {
    // CA4
    let (pdf, registro) = previa(&dps_de_teste());
    assert!(pdf.starts_with(b"%PDF-"));
    let t = texto(&registro);
    assert!(t.contains("CLIENTE EXEMPLO LTDA"), "tomador");
    assert!(t.contains("SERVIÇOS CONTÁBEIS REFERENTE A 09/2026"), "descrição");
    assert!(t.contains("R$ 1,00"), "valor do serviço");
    // A entrada pública gera o mesmo PDF.
    let publico = gerar_previa(&dps_de_teste(), &complemento(), &Opcoes::default(), &fontes()).unwrap();
    assert!(publico.starts_with(b"%PDF-"));
}

#[test]
fn previa_marcada_como_sem_valor_fiscal() {
    // CA5
    let (_, registro) = previa(&dps_de_teste());
    assert!(registro.textos.iter().any(|t| t == "PRÉVIA"), "marca d'água");
    assert!(texto(&registro).contains("sem valor fiscal"));
    assert!(
        !registro.textos.iter().any(|t| t.contains("DANFSe")),
        "título do DANFSe"
    );
    assert!(!registro.textos.iter().any(|t| t.contains("Documento Auxiliar")));
    assert!(!texto(&registro).contains("autenticidade"), "aviso do QR");
    assert!(!registro.qr, "a prévia não leva QR code");
}

#[test]
fn previa_rodape_com_data_e_aviso() {
    // CA6
    let (_, registro) = previa(&dps_de_teste());
    let t = texto(&registro);
    assert!(
        t.contains(
            "Prévia gerada em 02/12/2026 14:30. Documento sem valor fiscal; valores estimados. \
             Os valores definitivos são os da NFS-e autorizada pela Sefin."
        ),
        "{t}"
    );
}

#[test]
fn previa_sem_tomador() {
    let dps = dps_de_teste();
    let inicio = dps.find("<toma>").unwrap();
    let fim = dps.find("</toma>").unwrap() + "</toma>".len();
    let sem = format!("{}{}", &dps[..inicio], &dps[fim..]);
    let (pdf, registro) = previa(&sem);
    assert!(pdf.starts_with(b"%PDF-"));
    assert!(texto(&registro).contains("TOMADOR/ADQUIRENTE DA OPERAÇÃO NÃO IDENTIFICADO NA NFS-E"));
}

#[test]
fn previa_com_descricao_de_2000_caracteres() {
    let descricao: String = "Serviço prestado no veículo placa ABC1D23 R$ 100,00 - "
        .chars()
        .cycle()
        .take(2000)
        .collect();
    let dps = dps_de_teste().replace("SERVIÇOS CONTÁBEIS REFERENTE A 09/2026", &descricao);
    let (pdf, registro) = previa(&dps);
    assert!(pdf.starts_with(b"%PDF-"));
    // O rodapé continua inteiro, mesmo com a descrição ocupando o espaço livre.
    assert!(texto(&registro).contains("Prévia gerada em 02/12/2026 14:30."));
}

#[test]
fn danfse_continua_com_qr_e_titulo() {
    let d = dados::ler(NFSE).unwrap();
    let (_, registro) = renderizar(&d, &Opcoes::default(), &fontes(), Modo::Nfse).unwrap();
    assert!(registro.qr);
    assert!(registro.textos.iter().any(|t| t == "DANFSe v2.0"));
    assert!(texto(&registro).contains("autenticidade"));
    assert!(!registro.textos.iter().any(|t| t == "PRÉVIA"));
    assert!(!texto(&registro).contains("Prévia gerada em"));
}
