use super::*;
use dados::TRACO;

/// NFS-e fictícia no formato da Sefin, com tomador e Simples Nacional (como uma nota real).
const NFSE: &str = include_str!("../tests/fixtures/nfse-exemplo.xml");

fn fontes() -> Fontes {
    Fontes::do_sistema().expect("Arial/Microsoft Sans Serif (Windows) ou Liberation Sans (Linux)")
}

#[test]
fn destinatario_da_nt009_em_inf_dps_e_da_nt004_em_ibscbs() {
    // Spec 0009: o beneficiário vai no `dest`, numa posição em cada leiaute.
    let dest = "<indDest>1</indDest><dest><CPF>11144477735</CPF><xNome>MARIA DE TESTE</xNome></dest>";
    let nt009 = NFSE.replacen("</toma>", &format!("</toma>{dest}"), 1);
    let nt004 = NFSE.replacen(
        "</valores></infDPS>",
        &format!(
            "</valores><IBSCBS><finNFSe>0</finNFSe><indFinal>0</indFinal><cIndOp>030101</cIndOp>{dest}\
             <valores><trib><gIBSCBS><CST>000</CST><cClassTrib>000001</cClassTrib></gIBSCBS></trib></valores></IBSCBS></infDPS>"
        ),
        1,
    );
    for xml in [nt009, nt004] {
        let d = dados::ler(&xml).unwrap();
        let Destinatario::Outro(dest) = &d.destinatario else {
            panic!("sem destinatário: {:?}", d.destinatario)
        };
        assert_eq!(dest.documento, "111.444.777-35");
        assert_eq!(dest.nome, "MARIA DE TESTE");
    }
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
            .ends_with("Totais Aproximados dos Tributos cfe. Lei nº 12.741/2012: Alíquota no Simples Nacional: 11,48%")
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
    let fim = "Totais Aproximados dos Tributos cfe. Lei nº 12.741/2012: Alíquota no Simples Nacional: 11,48%";
    let texto = format!("{} | {fim}", "OBSERVAÇÃO LONGA DO CONTRIBUINTE ".repeat(60));
    let linhas = linhas_que_cabem(&f, &texto, Some(fim), None, largura, 4);
    assert_eq!(linhas.len(), 4);
    assert!(linhas[2].ends_with("..."), "{linhas:?}");
    assert_eq!(linhas[3], fim);
    // Sem `fim`, o corte é no fim do texto, como na Descrição do Serviço.
    let linhas = linhas_que_cabem(&f, &texto, None, None, largura, 4);
    assert!(linhas[3].ends_with("..."), "{linhas:?}");
    // O que cabe não muda.
    assert_eq!(
        linhas_que_cabem(&f, fim, Some(fim), None, largura, 4),
        vec![fim.to_owned()]
    );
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
    // CA1 (spec 0010): título do modelo v2.1 da NT 008 v1.03.
    assert!(registro.textos.iter().any(|t| t == "DANFSe v2.1"));
    assert!(!texto(&registro).contains("DANFSe v2.0"));
    assert!(texto(&registro).contains("autenticidade"));
    assert!(!registro.textos.iter().any(|t| t == "PRÉVIA"));
    assert!(!texto(&registro).contains("Prévia gerada em"));
}

// ---------- DANFSe v2.1 (spec 0010) ----------

fn desenhado(xml: &str) -> Registro {
    let d = dados::ler(xml).unwrap();
    renderizar(&d, &Opcoes::default(), &fontes(), Modo::Nfse).unwrap().1
}

#[test]
fn rotulos_da_v2_1() {
    // CA2 (rótulos) e CA6: a nota com dedução do ISSQN mostra a linha do benefício.
    let xml = NFSE.replacen("</vServPrest>", "</vServPrest><vDedRed><vDR>10.00</vDR></vDedRed>", 1);
    let registro = desenhado(&xml);
    let textos = &registro.textos;
    for rotulo in [
        "Ajustes da Base de Cálculo",
        "Base de Cálculo Após Ajustes",
        "Total de Ajustes (Deduções/Reduções)",
    ] {
        assert!(textos.iter().any(|t| t == rotulo), "{rotulo}: {textos:?}");
    }
    let t = texto(&registro);
    assert!(!t.contains("Exclusões e Reduções"), "{t}");
    assert!(!t.contains("Total Deduções/Reduções"), "{t}");
    assert_eq!(dados::ler(&xml).unwrap().issqn.unwrap().deducoes, "R$ 10,00");
}

#[test]
fn totais_aproximados_do_simples() {
    // CA7 (nota 12 da NT 008 v1.03).
    let d = dados::ler(NFSE).unwrap();
    assert_eq!(
        d.totais_tributos,
        "Totais Aproximados dos Tributos cfe. Lei nº 12.741/2012: Alíquota no Simples Nacional: 11,48%"
    );
}

// ---------- locação (spec 0007) ----------

/// Grupo `imovel` da NT 009: 50% de copropriedade, uma unidade por CIB com inscrição e ajuste 01, e
/// outra por endereço com o ajuste 99.
const IMOVEL: &str = "<imovel><cMun>3511102</cMun><gLocacao><pCopropriedade>50.00</pCopropriedade>\
    <vTotOper>3000.00</vTotOper><vDescIncondTot>100.00</vDescIncondTot><dVencOrig>2026-10-10</dVencOrig></gLocacao>\
    <gUnidImob><inscImobFisc>01.02.003.0004</inscImobFisc><cCIB>ABCD1234</cCIB>\
    <gAjusteBCLocImoveis><tpAjusteBCLocImoveis>01</tpAjusteBCLocImoveis><vAjusteBCLocImoveis>120.00</vAjusteBCLocImoveis></gAjusteBCLocImoveis></gUnidImob>\
    <gUnidImob><end><CEP>15800000</CEP><xLgr>RUA EXEMPLO</xLgr><nro>10</nro><xBairro>CENTRO</xBairro></end>\
    <gAjusteBCLocImoveis><tpAjusteBCLocImoveis>99</tpAjusteBCLocImoveis><xTpAjusteBCLocImoveis>TAXA DE LIXO</xTpAjusteBCLocImoveis>\
    <vAjusteBCLocImoveis>50.00</vAjusteBCLocImoveis></gAjusteBCLocImoveis></gUnidImob></imovel>";

/// A DPS com o `grupo` no `IBSCBS`, antes de `valores` (ordem do XSD).
fn com_no_ibscbs(xml: &str, grupo: &str) -> String {
    xml.replacen(
        "<valores><trib><gIBSCBS>",
        &format!("{grupo}<valores><trib><gIBSCBS>"),
        1,
    )
}

#[test]
fn previa_locacao_mostra_imovel_unidades_e_ajustes() {
    // CA15 (R10)
    let dps = com_no_ibscbs(&dps_de_teste(), IMOVEL);
    let d = dados::ler_previa(&dps, &complemento()).unwrap();
    let info = &d.informacoes_complementares;
    for trecho in [
        "Imóvel: Catanduva / SP",
        "Copropriedade: 50,00%",
        "Total Oper.: R$ 3.000,00",
        "Desc. Incond. Tot.: R$ 100,00",
        "Venc. Orig.: 10/10/2026",
        "Unid. 1: CIB ABCD1234, Insc. Imob. 01.02.003.0004, Ajustes: Tributos R$ 120,00",
        "Unid. 2: RUA EXEMPLO, 10, CENTRO, CEP 15.800-000, Ajustes: TAXA DE LIXO R$ 50,00",
    ] {
        assert!(info.contains(trecho), "{trecho}: {info}");
    }
    // A inscrição da unidade não se repete no "Insc. Imob." da obra.
    assert!(!info.contains("Insc. Imob.:"), "{info}");
    let (_, registro) = previa(&dps);
    assert!(
        texto(&registro).contains("Copropriedade: 50,00%"),
        "{}",
        texto(&registro)
    );
}

#[test]
fn previa_locacao_mostra_os_bens_moveis() {
    let bens = "<bensMoveis><cNCMBemMovel>87032100</cNCMBemMovel><xNCMBemMovel>Automóvel de passeio</xNCMBemMovel>\
        <qtdNCMBemMovel>1</qtdNCMBemMovel></bensMoveis><bensMoveis><cNCMBemMovel>84295199</cNCMBemMovel>\
        <xNCMBemMovel>Pá carregadeira &amp; acessórios</xNCMBemMovel><qtdNCMBemMovel>12</qtdNCMBemMovel></bensMoveis>";
    let d = dados::ler_previa(&com_no_ibscbs(&dps_de_teste(), bens), &complemento()).unwrap();
    assert!(
        d.informacoes_complementares
            .contains("Bens Móveis: 87032100 Automóvel de passeio (1); 84295199 Pá carregadeira & acessórios (12)"),
        "{}",
        d.informacoes_complementares
    );
}

#[test]
fn danfse_locacao_le_o_ajuste_calculado_pela_sefin() {
    // R10: o DANFSe da nota autorizada mostra o vCalcAjusteBCLocImoveis nas exclusões do IBS/CBS.
    let nfse = NFSE
        .replacen(
            "<DPS ",
            "<IBSCBS><valores><vBC>2380.00</vBC><vCalcAjusteBCLocImoveis>620.00</vCalcAjusteBCLocImoveis>\
             </valores></IBSCBS><DPS ",
            1,
        )
        .replacen(
            "</valores></infDPS>",
            &format!(
                "</valores><IBSCBS><indFinal>0</indFinal><cIndOp>020101</cIndOp><indDest>0</indDest>{IMOVEL}\
                 <valores><trib><CST>200</CST><cClassTrib>200027</cClassTrib></trib></valores></IBSCBS></infDPS>"
            ),
            1,
        );
    let d = dados::ler(&nfse).unwrap();
    // CA5 (spec 0010): sem vCalcAjusteBCIBSCBS, a soma usa o vCalcAjusteBCLocImoveis.
    assert_eq!(d.ibs_cbs.ajustes_base, "R$ 620,00");
    assert_eq!(d.ibs_cbs.base_calculo, "R$ 2.380,00");
    assert!(d.informacoes_complementares.contains("Copropriedade: 50,00%"));
}

// ---------- ajustes da base do IBS/CBS (spec 0010, R3) ----------

/// A NFS-e de exemplo com os campos que entram na soma dos ajustes: `vISSQN` apurado, grupo
/// `IBSCBS/valores` da Sefin, grupos extras em `valores` da DPS e valores no `piscofins`.
fn nfse_com_ajustes(v_issqn: &str, valores_ibscbs: &str, valores_dps: &str, piscofins: &str) -> String {
    NFSE.replacen("<valores><vLiq>", &format!("<valores>{v_issqn}<vLiq>"), 1)
        .replacen(
            "<DPS ",
            &format!("<IBSCBS><valores>{valores_ibscbs}</valores></IBSCBS><DPS "),
            1,
        )
        .replacen("</vServPrest>", &format!("</vServPrest>{valores_dps}"), 1)
        .replacen(
            "<tpRetPisCofins>0</tpRetPisCofins>",
            &format!("<tpRetPisCofins>0</tpRetPisCofins>{piscofins}"),
            1,
        )
}

const DESC_INCOND: &str = "<vDescCondIncond><vDescIncond>10.00</vDescIncond></vDescCondIncond>";
const PIS_COFINS: &str = "<vPis>1.65</vPis><vCofins>7.60</vCofins>";
const ISSQN: &str = "<vISSQN>5.00</vISSQN>";
const AJUSTE_IBSCBS: &str = "<vCalcAjusteBCIBSCBS>20.00</vCalcAjusteBCIBSCBS>";

#[test]
fn ajustes_da_base_somam_os_campos_da_nt() {
    // CA2: 10,00 + 20,00 + 5,00 + 1,65 + 7,60.
    let xml = nfse_com_ajustes(ISSQN, AJUSTE_IBSCBS, DESC_INCOND, PIS_COFINS);
    assert_eq!(dados::ler(&xml).unwrap().ibs_cbs.ajustes_base, "R$ 44,25");
    // Com os dois, vale o vCalcAjusteBCIBSCBS.
    let xml = nfse_com_ajustes(
        ISSQN,
        &format!("<vCalcAjusteBCLocImoveis>620.00</vCalcAjusteBCLocImoveis>{AJUSTE_IBSCBS}"),
        DESC_INCOND,
        PIS_COFINS,
    );
    assert_eq!(dados::ler(&xml).unwrap().ibs_cbs.ajustes_base, "R$ 44,25");
}

#[test]
fn ajustes_da_base_negativos_saem_sem_sinal() {
    // CA3: 44,25 - 60,00 = -15,75.
    let com_ext = format!("{DESC_INCOND}<vAjusteBC><vAjusteBCIBSCBSComExt>-60.00</vAjusteBCIBSCBSComExt></vAjusteBC>");
    let xml = nfse_com_ajustes(ISSQN, AJUSTE_IBSCBS, &com_ext, PIS_COFINS);
    assert_eq!(dados::ler(&xml).unwrap().ibs_cbs.ajustes_base, "R$ 15,75");
}

#[test]
fn ajustes_da_base_sem_campos_e_traco() {
    // CA4: o fixture não traz nenhum dos campos da soma.
    assert_eq!(dados::ler(NFSE).unwrap().ibs_cbs.ajustes_base, TRACO);
}

#[test]
fn ajustes_da_base_sem_ibs_cbs_na_nota_e_traco() {
    // Revisão da spec 0010: sem o grupo IBSCBS da Sefin não há base de IBS/CBS a ajustar, mesmo
    // com ISSQN, desconto e PIS/COFINS na nota.
    let xml = NFSE
        .replacen("<valores><vLiq>", &format!("<valores>{ISSQN}<vLiq>"), 1)
        .replacen("</vServPrest>", &format!("</vServPrest>{DESC_INCOND}"), 1)
        .replacen(
            "<tpRetPisCofins>0</tpRetPisCofins>",
            &format!("<tpRetPisCofins>0</tpRetPisCofins>{PIS_COFINS}"),
            1,
        );
    let d = dados::ler(&xml).unwrap();
    assert_eq!(d.issqn.unwrap().apurado, "R$ 5,00", "o ISSQN foi lido");
    assert_eq!(d.ibs_cbs.ajustes_base, TRACO);
}

#[test]
fn ajustes_da_base_ignoram_campo_fora_do_formato() {
    let xml = nfse_com_ajustes(
        ISSQN,
        AJUSTE_IBSCBS,
        DESC_INCOND,
        "<vPis>abc</vPis><vCofins>7.60</vCofins>",
    );
    assert_eq!(dados::ler(&xml).unwrap().ibs_cbs.ajustes_base, "R$ 42,60");
}

#[test]
fn previa_deixa_os_ajustes_da_base_em_traco() {
    // Spec 0006, R10: a prévia não mostra valores de IBS/CBS, nem com desconto e PIS/COFINS na DPS.
    let dps = dps_de_teste()
        .replacen("</vServPrest>", &format!("</vServPrest>{DESC_INCOND}"), 1)
        .replacen(
            "<tpRetPisCofins>0</tpRetPisCofins>",
            &format!("<tpRetPisCofins>0</tpRetPisCofins>{PIS_COFINS}"),
            1,
        );
    let d = dados::ler_previa(&dps, &complemento()).unwrap();
    assert_eq!(d.totais.desconto_incondicionado, "R$ 10,00", "o desconto foi lido");
    assert_eq!(d.ibs_cbs.ajustes_base, TRACO);
}

// ---------- obra e imóvel nas Informações Complementares (spec 0010, R7 e R8) ----------

#[test]
fn obra_nas_informacoes_complementares() {
    // CA10 (nota 9).
    let obra = "<obra><inscImobFisc>01.02.003.0004</inscImobFisc><cObra>OBRA123</cObra><cCIB>CIB9876</cCIB></obra>";
    let xml = NFSE.replacen("</cServ>", &format!("</cServ>{obra}"), 1);
    let info = dados::ler(&xml).unwrap().informacoes_complementares;
    for trecho in [
        "Inf. Obra - Cód. Obra: OBRA123",
        "Inf. Obra - CIB: CIB9876",
        "Insc. Imob.: 01.02.003.0004",
    ] {
        assert!(info.contains(trecho), "{trecho}: {info}");
    }
    assert!(!info.contains("Cod. Obra:"), "{info}");

    let por_endereco =
        "<obra><end><CEP>15800000</CEP><xLgr>RUA DA OBRA</xLgr><nro>1</nro><xBairro>CENTRO</xBairro></end></obra>";
    let xml = NFSE.replacen("</cServ>", &format!("</cServ>{por_endereco}"), 1);
    let info = dados::ler(&xml).unwrap().informacoes_complementares;
    assert!(info.contains("Inf. Obra - CEP: 15.800-000"), "{info}");

    let exterior = "<obra><end><endExt><cEndPost>10115</cEndPost><xCidade>BERLIM</xCidade><xEstProvReg>BE</xEstProvReg></endExt>\
        <xLgr>STRASSE</xLgr><nro>1</nro><xBairro>MITTE</xBairro></end></obra>";
    let xml = NFSE.replacen("</cServ>", &format!("</cServ>{exterior}"), 1);
    let info = dados::ler(&xml).unwrap().informacoes_complementares;
    assert!(info.contains("Inf. Obra - CEP Ext.: 10115"), "{info}");
}

#[test]
fn imovel_sem_locacao_nas_informacoes_complementares() {
    // CA11 (nota 10): XSD v1.02, com CIB e CEP em cada `gUnidImob`.
    let imovel = "<imovel><cMun>3511102</cMun><gUnidImob><inscImobFisc>05.06.007.0008</inscImobFisc><cCIB>CIB1111</cCIB></gUnidImob>\
        <gUnidImob><end><CEP>15800000</CEP><xLgr>RUA EXEMPLO</xLgr><nro>10</nro><xBairro>CENTRO</xBairro></end></gUnidImob></imovel>";
    let d = dados::ler_previa(&com_no_ibscbs(&dps_de_teste(), imovel), &complemento()).unwrap();
    let info = &d.informacoes_complementares;
    for trecho in [
        "Inf. Imóvel - CIB: CIB1111",
        "Inf. Imóvel - CEP: 15.800-000",
        "Insc. Imob.: 05.06.007.0008",
    ] {
        assert!(info.contains(trecho), "{trecho}: {info}");
    }
    assert!(
        !info.contains("Unid. 1:"),
        "sem locação, sem o texto da locação: {info}"
    );

    // Forma que a NT descreve, com os campos direto no `imovel`.
    let direto = "<imovel><inscImobFisc>09.09.009.0009</inscImobFisc><end><CEP>15800000</CEP><xLgr>RUA EXEMPLO</xLgr>\
        <nro>10</nro><xBairro>CENTRO</xBairro></end></imovel>";
    let d = dados::ler_previa(&com_no_ibscbs(&dps_de_teste(), direto), &complemento()).unwrap();
    let info = &d.informacoes_complementares;
    assert!(info.contains("Inf. Imóvel - CEP: 15.800-000"), "{info}");
    assert!(info.contains("Insc. Imob.: 09.09.009.0009"), "{info}");
}

#[test]
fn locacao_continua_com_o_texto_de_hoje() {
    // CA11: com `gLocacao`, nada de "Inf. Imóvel" (a locação vai para o DANFSe Especial em outra spec).
    let d = dados::ler_previa(&com_no_ibscbs(&dps_de_teste(), IMOVEL), &complemento()).unwrap();
    let info = &d.informacoes_complementares;
    assert!(!info.contains("Inf. Imóvel"), "{info}");
    assert!(
        info.contains("Unid. 1: CIB ABCD1234, Insc. Imob. 01.02.003.0004, Ajustes: Tributos R$ 120,00"),
        "{info}"
    );
}

// ---------- abreviação do xInfComp (spec 0010, R6) ----------

const CHAVE_SUBST: &str = "35111022211222333000181000000000007626107413634280";

/// A NFS-e de exemplo com chave substituída, número de pedido e o `xInfComp` dado.
fn nfse_com_inf_comp(x_inf_comp: &str) -> String {
    NFSE.replacen(
        "<prest>",
        &format!("<subst><chSubstda>{CHAVE_SUBST}</chSubstda><cMotivo>99</cMotivo><xMotivo>OUTROS MOTIVOS</xMotivo></subst><prest>"),
        1,
    )
    .replacen(
        "</cServ>",
        &format!("</cServ><infoCompl><xPed>PED-123</xPed><xInfComp>{x_inf_comp}</xInfComp></infoCompl>"),
        1,
    )
}

#[test]
fn xinfcomp_e_abreviado_antes_dos_outros_campos() {
    // CA8
    let longo = "OBSERVAÇÃO DO CONTRIBUINTE ".repeat(75);
    let d = dados::ler(&nfse_com_inf_comp(longo.trim())).unwrap();
    let info = &d.informacoes_complementares;
    assert!(info.chars().count() <= 2000, "{}", info.chars().count());
    let inf_cont = d.inf_cont.as_deref().expect("xInfComp");
    assert!(inf_cont.ends_with("..."), "{inf_cont}");
    assert!(
        info.starts_with(&format!("Inf. Cont.: {inf_cont} | NFS-e Subst.: {CHAVE_SUBST}")),
        "{info}"
    );
    assert!(info.contains("Núm. Ped.: PED-123"), "{info}");
    assert!(info.ends_with(&d.totais_tributos), "{info}");
    // O que cabe não muda.
    let d = dados::ler(&nfse_com_inf_comp("CURTO")).unwrap();
    assert_eq!(d.inf_cont.as_deref(), Some("CURTO"));
    assert!(d.informacoes_complementares.starts_with("Inf. Cont.: CURTO | "));
}

#[test]
fn sem_espaco_nem_sem_o_xinfcomp_corta_pelo_fim() {
    // CA9: o texto municipal (xOutInf) sozinho já passa do limite.
    let xml = nfse_com_inf_comp("OBSERVAÇÃO").replacen(
        "<emit>",
        &format!("<xOutInf>{}</xOutInf><emit>", "TEXTO DO MUNICÍPIO ".repeat(110).trim()),
        1,
    );
    let d = dados::ler(&xml).unwrap();
    let info = &d.informacoes_complementares;
    assert!(info.chars().count() <= 2000, "{}", info.chars().count());
    assert!(info.starts_with("Inf. Cont.: ... | NFS-e Subst.:"), "{info}");
    assert!(info.ends_with(&format!("... | {}", d.totais_tributos)), "{info}");
}

#[test]
fn desenho_abrevia_o_xinfcomp_para_caber_na_caixa() {
    // R6 na página: a caixa de 4 linhas não comporta o xInfComp inteiro.
    let f = fontes().conteudo;
    let fim = "Totais Aproximados dos Tributos cfe. Lei nº 12.741/2012: Alíquota no Simples Nacional: 11,48%";
    let inf_cont = "OBSERVAÇÃO LONGA DO CONTRIBUINTE ".repeat(30);
    let inf_cont = inf_cont.trim();
    let texto = format!("Inf. Cont.: {inf_cont} | NFS-e Subst.: {CHAVE_SUBST} | Núm. Ped.: PED-123 | {fim}");
    let linhas = linhas_que_cabem(&f, &texto, Some(fim), Some(inf_cont), 19.0, 4);
    assert!(linhas.len() <= 4, "{linhas:?}");
    let junto = linhas.join(" ");
    assert!(junto.starts_with("Inf. Cont.: OBSERVAÇÃO"), "{junto}");
    assert!(junto.contains("... | NFS-e Subst.: "), "{junto}");
    assert!(junto.contains(CHAVE_SUBST), "chave inteira: {junto}");
    assert!(junto.contains("Núm. Ped.: PED-123"), "{junto}");
    assert!(junto.ends_with(fim), "totais inteiros no fim: {junto}");
}

// ---------- Simples Nacional (spec 0010, R9 a R13) ----------

fn tem(registro: &Registro, texto: &str) -> bool {
    registro.textos.iter().any(|t| t == texto)
}

/// Grupo `IBSCBS` da NFS-e com os campos do Simples Nacional da NT 008 v1.03.
const IBSCBS_SN: &str = "<IBSCBS><valores><vReceitaBrutaSN>120000.00</vReceitaBrutaSN></valores><totCIBS>\
    <gTribSN><pIBSSN>0.10</pIBSSN><vIBSSN>0.01</vIBSSN><pCBSSN>0.90</pCBSSN><vCBSSN>0.09</vCBSSN></gTribSN></totCIBS></IBSCBS>";

#[test]
fn regime_de_apuracao_do_ibs_cbs_pelo_sn() {
    // CA12
    // O código 3 não aparece em nenhuma outra célula do fixture (número e série da DPS são 1).
    let xml = NFSE.replacen("</regApTribSN>", "</regApTribSN><regApIBSCBSSN>3</regApIBSCBSSN>", 1);
    assert!(!tem(&desenhado(NFSE), "3"));
    let registro = desenhado(&xml);
    assert!(tem(&registro, "Reg. Apur. Tributária pelo SN para IBS/CBS"));
    assert_eq!(dados::ler(&xml).unwrap().regime_apuracao_ibscbs_sn, "3");
    assert!(tem(&registro, "3"), "{:?}", registro.textos);
    assert_eq!(dados::ler(NFSE).unwrap().regime_apuracao_ibscbs_sn, TRACO);
}

#[test]
fn codigo_da_atividade_do_simples() {
    // CA13
    let xml = NFSE.replacen("</cNBS>", "</cNBS><cAtvSN>07</cAtvSN>", 1);
    let registro = desenhado(&xml);
    assert!(tem(&registro, "Código da Atividade do Simples Nacional"));
    assert!(tem(&registro, "07"), "{:?}", registro.textos);
    assert!(!tem(&desenhado(NFSE), "Código da Atividade do Simples Nacional"));
}

#[test]
fn bloco_do_simples_com_traco_sem_os_campos() {
    // CA14: o fixture é ME/EPP e a Sefin ainda não manda os campos do SN.
    let d = dados::ler(NFSE).unwrap();
    let sn = d.simples.as_ref().expect("ME/EPP vê o bloco");
    assert_eq!(sn.receita_bruta, TRACO);
    assert!(!sn.mostrar_tributos);
    let registro = desenhado(NFSE);
    assert!(tem(&registro, "SIMPLES NACIONAL"));
    assert!(tem(&registro, "Receita Bruta no Simples Nacional"));
    assert!(!tem(&registro, "Alíq. Total do IBS no Simples Nacional"));
}

#[test]
fn bloco_do_simples_com_os_valores() {
    // CA15
    let xml = NFSE.replacen("<DPS ", &format!("{IBSCBS_SN}<DPS "), 1);
    let sn = dados::ler(&xml).unwrap().simples.expect("bloco");
    assert_eq!(
        (
            sn.receita_bruta.as_str(),
            sn.aliquota_ibs.as_str(),
            sn.valor_ibs.as_str(),
            sn.aliquota_cbs.as_str(),
            sn.valor_cbs.as_str()
        ),
        ("R$ 120.000,00", "0,10%", "R$ 0,01", "0,90%", "R$ 0,09")
    );
    let registro = desenhado(&xml);
    for t in [
        "Alíq. Total do IBS no Simples Nacional",
        "Valor Apurado do IBS no Simples Nacional",
        "Alíq. da CBS no Simples Nacional",
        "Valor Apurado da CBS no Simples Nacional",
        "R$ 120.000,00",
        "0,10%",
        "R$ 0,01",
        "0,90%",
        "R$ 0,09",
    ] {
        assert!(tem(&registro, t), "{t}: {:?}", registro.textos);
    }
}

#[test]
fn nao_optante_sem_bloco_do_simples() {
    // CA16 (item 2.3.3)
    let xml = NFSE.replacen(
        "<opSimpNac>3</opSimpNac><regApTribSN>1</regApTribSN>",
        "<opSimpNac>1</opSimpNac>",
        1,
    );
    let d = dados::ler(&xml).unwrap();
    assert_eq!(d.simples, None);
    assert_eq!(d.simples_nacional, "Não Optante");
    let registro = desenhado(&xml);
    assert!(!tem(&registro, "SIMPLES NACIONAL"));
    assert!(!tem(&registro, "Receita Bruta no Simples Nacional"));
}

fn paginas(pdf: &[u8]) -> usize {
    [&b"/Type /Page\n"[..], b"/Type /Page/", b"/Type /Page "]
        .iter()
        .map(|j| pdf.windows(j.len()).filter(|w| w == j).count())
        .sum()
}

#[test]
fn simples_com_tudo_preenchido_cabe_numa_pagina() {
    // CA17 (R13): o pior caso de altura com o bloco do SN e a linha do cAtvSN.
    let xml = NFSE
        .replacen("<DPS ", &format!("{IBSCBS_SN}<DPS "), 1)
        .replacen(
            "<regEspTrib>0</regEspTrib>",
            "<regApIBSCBSSN>1</regApIBSCBSSN><regEspTrib>1</regEspTrib>",
            1,
        )
        .replacen(
            "</toma>",
            "</toma><indDest>1</indDest><dest><CPF>11144477735</CPF><xNome>MARIA DE TESTE</xNome></dest>\
             <interm><CPF>52998224725</CPF><xNome>INTERMEDIÁRIO DE TESTE</xNome></interm>",
            1,
        )
        .replacen("</cNBS>", "</cNBS><cAtvSN>07</cAtvSN>", 1)
        .replacen(
            "SERVIÇOS CONTÁBEIS REFERENTE A 09/2026",
            "Descrição muito longa do serviço prestado. ".repeat(45).trim(),
            1,
        )
        .replacen(
            "</cServ>",
            &format!(
                "</cServ><infoCompl><xInfComp>{}</xInfComp></infoCompl>",
                "OBSERVAÇÃO DO CONTRIBUINTE ".repeat(70).trim()
            ),
            1,
        )
        .replacen("</vServPrest>", "</vServPrest><vDedRed><vDR>10.00</vDR></vDedRed>", 1);
    let d = dados::ler(&xml).unwrap();
    assert!(matches!(d.destinatario, Destinatario::Outro(_)));
    assert!(d.intermediario.is_some());
    let issqn = d.issqn.as_ref().unwrap();
    assert!(issqn.mostrar_regime && issqn.mostrar_beneficio);
    let (pdf, registro) = renderizar(&d, &Opcoes::default(), &fontes(), Modo::Nfse).unwrap();
    assert_eq!(paginas(&pdf), 1);
    assert!(registro.fundo <= RODAPE + 0.001, "desenho até {} cm", registro.fundo);
    assert!(tem(&registro, "SIMPLES NACIONAL"));
    assert!(tem(&registro, "Código da Atividade do Simples Nacional"));
    assert!(tem(&registro, "Valor Líquido da NFS-e + IBS/CBS"));
    assert!(texto(&registro).ends_with(&d.totais_tributos), "totais por último");
}

#[test]
fn previa_no_modelo_v2_1() {
    // CA18 (R14): a DPS de teste é ME/EPP; a dedução mostra a linha do benefício do ISSQN.
    let dps = dps_de_teste().replacen("</vServPrest>", "</vServPrest><vDedRed><vDR>10.00</vDR></vDedRed>", 1);
    let (_, registro) = previa(&dps);
    for t in [
        "SIMPLES NACIONAL",
        "Receita Bruta no Simples Nacional",
        "Reg. Apur. Tributária pelo SN para IBS/CBS",
        "Ajustes da Base de Cálculo",
        "Base de Cálculo Após Ajustes",
        "Total de Ajustes (Deduções/Reduções)",
        "Prévia da NFS-e — sem valor fiscal",
    ] {
        assert!(tem(&registro, t), "{t}: {:?}", registro.textos);
    }
    assert!(
        !texto(&registro).contains("DANFSe v2"),
        "a prévia não leva o título do DANFSe"
    );
    assert!(!tem(&registro, "Alíq. Total do IBS no Simples Nacional"));
    assert!(registro.fundo <= RODAPE + 0.001, "desenho até {} cm", registro.fundo);
}
