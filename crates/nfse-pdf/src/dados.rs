//! Extração e formatação dos campos do DANFSe a partir do XML da NFS-e (NT 008/2026, item 2.4.5).
//!
//! Regra da NT: só se imprime o que está no XML; campo sem informação vira traço ("-").

use roxmltree::Node;

const NS: &str = "http://www.sped.fazenda.gov.br/nfse";
pub const TRACO: &str = "-";

#[derive(Debug, thiserror::Error)]
pub enum ErroDados {
    #[error("XML malformado: {0}")]
    Xml(#[from] roxmltree::Error),
    #[error("XML não é uma NFS-e do padrão nacional (falta {0})")]
    Estrutura(&'static str),
}

/// Prestador, tomador, destinatário ou intermediário, já formatados.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parte {
    pub documento: String,
    pub inscricao_municipal: String,
    pub telefone: String,
    pub nome: String,
    pub municipio_uf: String,
    pub ibge_cep: String,
    pub endereco: String,
    pub email: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Destinatario {
    ProprioTomador,
    NaoIdentificado,
    Outro(Parte),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issqn {
    pub tipo: String,
    pub municipio_incidencia: String,
    pub regime_especial: String,
    pub imunidade: String,
    pub suspensao: String,
    pub processo: String,
    pub beneficio: String,
    pub calculo_beneficio: String,
    pub deducoes: String,
    pub desconto_incondicionado: String,
    pub base_calculo: String,
    pub aliquota: String,
    pub retencao: String,
    pub apurado: String,
    /// Linhas da nota 5 (podem ser suprimidas se todos os campos estiverem vazios).
    pub mostrar_regime: bool,
    pub mostrar_beneficio: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Federal {
    pub irrf: String,
    pub previdenciaria: String,
    pub sociais: String,
    pub pis: String,
    pub cofins: String,
    pub descricao_retidas: String,
    /// Nota 6: linha de PIS/COFINS só para competência até o fim de 2026.
    pub mostrar_pis_cofins: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IbsCbs {
    pub cst_class: String,
    pub indicador_local: String,
    /// Soma dos ajustes da base do IBS/CBS (item 2.4.5), sem sinal.
    pub ajustes_base: String,
    pub base_calculo: String,
    pub reducoes: String,
    pub aliquotas_ibs: String,
    pub aliq_efetiva_mun: String,
    pub valor_mun: String,
    pub aliq_efetiva_uf: String,
    pub valor_uf: String,
    pub total_ibs: String,
    pub aliquota_cbs: String,
    pub aliq_efetiva_cbs: String,
    pub valor_cbs: String,
}

/// Bloco "Simples Nacional" (NT 008 v1.03, item 2.1.11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimplesNacional {
    pub receita_bruta: String,
    pub aliquota_ibs: String,
    pub valor_ibs: String,
    pub aliquota_cbs: String,
    pub valor_cbs: String,
    /// Nota 6: a linha das alíquotas e valores some quando nenhum dos quatro campos vem no XML.
    pub mostrar_tributos: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Totais {
    pub servico: String,
    pub desconto_incondicionado: String,
    pub desconto_condicionado: String,
    pub retencoes: String,
    pub liquido: String,
    pub total_ibs_cbs: String,
    pub liquido_com_ibs_cbs: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Danfse {
    pub homologacao: bool,
    /// "Município: Catanduva / SP" (omitido quando o item do código de tributação nacional é 99).
    pub municipio_cabecalho: Option<String>,
    pub ambiente_gerador: String,
    pub tipo_ambiente: String,

    pub chave: String,
    pub numero: String,
    pub competencia: String,
    pub emissao_nfse: String,
    pub numero_dps: String,
    pub serie_dps: String,
    pub emissao_dps: String,
    pub emitente: String,
    pub situacao: String,
    pub finalidade: String,

    pub prestador: Parte,
    pub simples_nacional: String,
    pub regime_apuracao_sn: String,
    /// `regApIBSCBSSN`: o código, até a NT 009 publicar as descrições.
    pub regime_apuracao_ibscbs_sn: String,
    pub tomador: Option<Parte>,
    pub destinatario: Destinatario,
    pub intermediario: Option<Parte>,

    pub codigo_tributacao: String,
    pub nbs: String,
    pub local_prestacao: String,
    pub descricao_codigo: String,
    /// `cAtvSN`; `None` suprime a linha (nota 6).
    pub atividade_sn: Option<String>,
    pub descricao_servico: String,

    /// `None`: operação não sujeita ao ISSQN (nota 4).
    pub issqn: Option<Issqn>,
    pub federal: Federal,
    pub ibs_cbs: IbsCbs,
    /// `None`: prestador não optante pelo Simples Nacional (item 2.3.3).
    pub simples: Option<SimplesNacional>,
    pub totais: Totais,
    /// Texto inteiro das Informações Complementares, terminado em [`Danfse::totais_tributos`].
    pub informacoes_complementares: String,
    /// Totais aproximados da Lei 12.741, no fim das Informações Complementares: se o texto não
    /// couber na página, o corte é antes deles.
    pub totais_tributos: String,
    /// `xInfComp` como está no começo das Informações Complementares ("Inf. Cont.: ..."): é o único
    /// campo que pode ser abreviado se o texto não couber (NT 008 v1.03).
    pub inf_cont: Option<String>,
}

// ---------- navegação no XML ----------

fn filho<'a, 'i>(no: Node<'a, 'i>, nome: &str) -> Option<Node<'a, 'i>> {
    no.children()
        .find(|n| n.is_element() && n.tag_name().name() == nome && n.tag_name().namespace() == Some(NS))
}

fn em<'a, 'i>(no: Node<'a, 'i>, caminho: &[&str]) -> Option<Node<'a, 'i>> {
    caminho.iter().try_fold(no, |atual, nome| filho(atual, nome))
}

fn txt<'a>(no: Node<'a, '_>, caminho: &[&str]) -> Option<&'a str> {
    em(no, caminho)
        .and_then(|n| n.text())
        .map(str::trim)
        .filter(|t| !t.is_empty())
}

fn ou_traco(v: Option<String>) -> String {
    v.filter(|s| !s.trim().is_empty()).unwrap_or_else(|| TRACO.to_owned())
}

// ---------- formatação ----------

/// `v` tem exatamente `n` dígitos ASCII (só então é seguro fatiar por posição).
fn digitos(v: &str, n: usize) -> bool {
    v.len() == n && v.bytes().all(|b| b.is_ascii_digit())
}

pub fn cnpj(v: &str) -> String {
    // O CNPJ alfanumérico tem letras nas 12 primeiras posições.
    if v.len() != 14 || !v.is_ascii() {
        return v.to_owned();
    }
    format!("{}.{}.{}/{}-{}", &v[..2], &v[2..5], &v[5..8], &v[8..12], &v[12..])
}

pub fn cpf(v: &str) -> String {
    if !digitos(v, 11) {
        return v.to_owned();
    }
    format!("{}.{}.{}-{}", &v[..3], &v[3..6], &v[6..9], &v[9..])
}

pub fn cep(v: &str) -> String {
    if !digitos(v, 8) {
        return v.to_owned();
    }
    format!("{}.{}-{}", &v[..2], &v[2..5], &v[5..])
}

/// `2026-10-07` → `07/10/2026`.
pub fn data(v: &str) -> String {
    match (v.get(0..4), v.get(5..7), v.get(8..10)) {
        (Some(a), Some(m), Some(d)) => format!("{d}/{m}/{a}"),
        _ => v.to_owned(),
    }
}

/// `2026-10-07T14:05:05-03:00` → `07/10/2026 14:05:05` (hora como consta no XML).
pub fn data_hora(v: &str) -> String {
    match v.get(11..19) {
        Some(hora) => format!("{} {hora}", data(v)),
        None => data(v),
    }
}

/// `3248.00` → `R$ 3.248,00`.
pub fn moeda(v: &str) -> String {
    let (inteiro, frac) = v.split_once('.').unwrap_or((v, "00"));
    let (sinal, inteiro) = inteiro.strip_prefix('-').map_or(("", inteiro), |i| ("-", i));
    let numero = |t: &str| t.bytes().all(|b| b.is_ascii_digit());
    if inteiro.is_empty() || !numero(inteiro) || !numero(frac) {
        return v.to_owned();
    }
    let frac = format!("{frac:0<2}");
    let mut com_milhar = String::new();
    for (i, c) in inteiro.chars().enumerate() {
        if i > 0 && (inteiro.len() - i) % 3 == 0 {
            com_milhar.push('.');
        }
        com_milhar.push(c);
    }
    format!("R$ {sinal}{com_milhar},{}", &frac[..2])
}

/// `-1.5` → `-150` centavos; `None` fora do formato decimal (sinal, dígitos e até 2 casas).
pub fn centavos(v: &str) -> Option<i64> {
    let (negativo, v) = v.strip_prefix('-').map_or((false, v), |r| (true, r));
    let (inteiro, frac) = v.split_once('.').unwrap_or((v, ""));
    let numero = |t: &str| t.bytes().all(|b| b.is_ascii_digit());
    if inteiro.is_empty() || !numero(inteiro) || !numero(frac) || frac.len() > 2 {
        return None;
    }
    let total = inteiro.parse::<i64>().ok()?.checked_mul(100)? + format!("{frac:0<2}").parse::<i64>().ok()?;
    Some(if negativo { -total } else { total })
}

/// `-150` centavos → `R$ -1,50`.
pub fn de_centavos(c: i64) -> String {
    let sinal = if c < 0 { "-" } else { "" };
    let c = c.unsigned_abs();
    moeda(&format!("{sinal}{}.{:02}", c / 100, c % 100))
}

/// `2.5` → `2,50%`.
pub fn percentual(v: &str) -> String {
    let (inteiro, frac) = v.split_once('.').unwrap_or((v, "00"));
    format!("{inteiro},{:0<2}%", frac)
}

/// UF a partir dos dois primeiros dígitos do código IBGE.
pub fn uf_do_ibge(codigo: &str) -> Option<&'static str> {
    Some(match codigo.get(0..2)? {
        "11" => "RO",
        "12" => "AC",
        "13" => "AM",
        "14" => "RR",
        "15" => "PA",
        "16" => "AP",
        "17" => "TO",
        "21" => "MA",
        "22" => "PI",
        "23" => "CE",
        "24" => "RN",
        "25" => "PB",
        "26" => "PE",
        "27" => "AL",
        "28" => "SE",
        "29" => "BA",
        "31" => "MG",
        "32" => "ES",
        "33" => "RJ",
        "35" => "SP",
        "41" => "PR",
        "42" => "SC",
        "43" => "RS",
        "50" => "MS",
        "51" => "MT",
        "52" => "GO",
        "53" => "DF",
        _ => return None,
    })
}

fn codigo_trib_nac(v: &str) -> String {
    if digitos(v, 6) {
        format!("{}.{}.{}", &v[..2], &v[2..4], &v[4..])
    } else {
        v.to_owned()
    }
}

fn nbs(v: &str) -> String {
    if digitos(v, 9) {
        format!("{}.{}.{}.{}", &v[..1], &v[1..5], &v[5..7], &v[7..])
    } else {
        v.to_owned()
    }
}

fn descricao(opcoes: &[(&str, &str)], valor: Option<&str>) -> Option<String> {
    let v = valor?;
    Some(
        opcoes
            .iter()
            .find(|(c, _)| *c == v)
            .map_or_else(|| v.to_owned(), |(_, d)| (*d).to_owned()),
    )
}

/// Corta com reticências quando passa de `max` caracteres (regras "supere N caracteres").
pub fn limitar(texto: &str, max: usize) -> String {
    if texto.chars().count() <= max {
        texto.to_owned()
    } else {
        let mut s: String = texto.chars().take(max.saturating_sub(3)).collect();
        s.push_str("...");
        s
    }
}

// ---------- montagem ----------

/// Nome, IM, telefone e e-mail do prestador: o grupo `emit` da NFS-e, ou o cadastro da empresa na prévia.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DadosPrestador {
    pub nome: Option<String>,
    pub inscricao_municipal: Option<String>,
    pub telefone: Option<String>,
    pub email: Option<String>,
}

/// Endereço do prestador no grupo `emit/enderNac` da NFS-e.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EnderecoEmit {
    pub logradouro: Option<String>,
    pub numero: Option<String>,
    pub complemento: Option<String>,
    pub bairro: Option<String>,
    pub codigo_municipio: Option<String>,
    pub uf: Option<String>,
    pub cep: Option<String>,
}

impl EnderecoEmit {
    fn texto(&self) -> Option<String> {
        juntar_endereco([&self.logradouro, &self.numero, &self.complemento, &self.bairro].map(|v| v.as_deref()))
    }
}

/// Valores que a Sefin apura, estimados pelo emissor para a prévia (texto decimal, como no XML).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ValoresPrevia {
    pub base_calculo: Option<String>,
    pub aliquota: Option<String>,
    pub iss_apurado: Option<String>,
    pub total_retido: Option<String>,
    pub liquido: Option<String>,
}

/// O que a Sefin preencheria na NFS-e e a prévia recebe do emissor (o `nfse-pdf` não conhece as
/// tabelas do `nfse-core`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Complemento {
    pub prestador: DadosPrestador,
    /// Da última NFS-e autorizada da empresa no ambiente; `None` deixa o endereço em traço.
    pub endereco_emit: Option<EnderecoEmit>,
    /// (código IBGE, nome) dos municípios citados na DPS.
    pub municipios: Vec<(String, String)>,
    /// Código IBGE do município de incidência do ISSQN.
    pub codigo_incidencia: Option<String>,
    pub descricao_trib_nac: Option<String>,
    pub valores: ValoresPrevia,
    pub gerada_em: chrono::NaiveDateTime,
}

/// O que só a Sefin preenche no DANFSe: lido do `infNFSe` ou, na prévia, tirado do [`Complemento`].
struct Sefin<'a, 'i> {
    chave: Option<String>,
    numero: Option<String>,
    dh_proc: Option<String>,
    c_stat: Option<String>,
    amb_ger: Option<String>,
    x_loc_emi: Option<String>,
    c_loc_incid: Option<String>,
    /// (código, nome) dos municípios cujo nome é conhecido.
    municipios: Vec<(String, String)>,
    /// `xTribMun` ou, na falta, `xTribNac`.
    x_trib: Option<String>,
    v_bc: Option<String>,
    p_aliq_aplic: Option<String>,
    v_issqn: Option<String>,
    v_total_ret: Option<String>,
    v_liq: Option<String>,
    tp_bm: Option<String>,
    v_calc_bm: Option<String>,
    /// `vCalcAjusteBCISSQN` ou, na falta, `vCalcDR`.
    v_deducoes: Option<String>,
    /// Documento do emitente, para a NFS-e sem `prest` na DPS.
    emit_documento: Option<String>,
    emit: Option<DadosPrestador>,
    endereco_emit: Option<EnderecoEmit>,
    /// Grupo `IBSCBS` da NFS-e (valores e totais apurados).
    ibscbs: Option<Node<'a, 'i>>,
    x_out_inf: Option<String>,
    /// Prévia: os valores de IBS/CBS ficam em traço (spec 0006, R10), inclusive a soma dos ajustes.
    previa: bool,
}

fn sefin_da_nfse<'a, 'i>(inf: Node<'a, 'i>, dps: Node<'a, 'i>) -> Sefin<'a, 'i> {
    let t = |caminho: &[&str]| txt(inf, caminho).map(str::to_owned);
    let serv = filho(dps, "serv");
    let mut municipios = Vec::new();
    for (c, n) in [
        ("cLocEmi", "xLocEmi"),
        ("cLocPrestacao", "xLocPrestacao"),
        ("cLocIncid", "xLocIncid"),
    ] {
        let codigo = txt(dps, &[c])
            .or_else(|| txt(inf, &[c]))
            .or_else(|| serv.and_then(|s| txt(s, &["locPrest", c])));
        if let (Some(codigo), Some(nome)) = (codigo, txt(inf, &[n])) {
            municipios.push((codigo.to_owned(), nome.to_owned()));
        }
    }
    let emit = filho(inf, "emit");
    let valores = filho(inf, "valores");
    let v = |nome: &str| valores.and_then(|v| txt(v, &[nome])).map(str::to_owned);
    Sefin {
        chave: inf
            .attribute("Id")
            .and_then(|i| i.strip_prefix("NFS"))
            .map(str::to_owned),
        numero: t(&["nNFSe"]),
        dh_proc: t(&["dhProc"]),
        c_stat: t(&["cStat"]),
        amb_ger: t(&["ambGer"]),
        x_loc_emi: t(&["xLocEmi"]),
        c_loc_incid: t(&["cLocIncid"]),
        municipios,
        x_trib: t(&["xTribMun"]).or_else(|| t(&["xTribNac"])),
        v_bc: v("vBC"),
        p_aliq_aplic: v("pAliqAplic"),
        v_issqn: v("vISSQN"),
        v_total_ret: v("vTotalRet"),
        v_liq: v("vLiq"),
        tp_bm: v("tpBM"),
        v_calc_bm: v("vCalcBM"),
        v_deducoes: v("vCalcAjusteBCISSQN").or_else(|| v("vCalcDR")),
        emit_documento: emit.and_then(documento),
        emit: emit.map(dados_prestador),
        endereco_emit: emit.and_then(|e| filho(e, "enderNac")).map(endereco_do_no),
        ibscbs: filho(inf, "IBSCBS"),
        x_out_inf: t(&["xOutInf"]),
        previa: false,
    }
}

fn sefin_da_previa<'a, 'i>(dps: Node<'a, 'i>, c: &Complemento) -> Sefin<'a, 'i> {
    let x_loc_emi = txt(dps, &["cLocEmi"])
        .and_then(|codigo| c.municipios.iter().find(|(k, _)| k == codigo))
        .map(|(_, nome)| nome.clone());
    Sefin {
        chave: None,
        numero: None,
        dh_proc: None,
        c_stat: None,
        amb_ger: None,
        x_loc_emi,
        c_loc_incid: c.codigo_incidencia.clone(),
        municipios: c.municipios.clone(),
        x_trib: c.descricao_trib_nac.clone(),
        v_bc: c.valores.base_calculo.clone(),
        p_aliq_aplic: c.valores.aliquota.clone(),
        v_issqn: c.valores.iss_apurado.clone(),
        v_total_ret: c.valores.total_retido.clone(),
        v_liq: c.valores.liquido.clone(),
        tp_bm: None,
        v_calc_bm: None,
        v_deducoes: None,
        emit_documento: None,
        emit: Some(c.prestador.clone()),
        endereco_emit: c.endereco_emit.clone(),
        ibscbs: None,
        x_out_inf: None,
        previa: true,
    }
}

/// Nomes de municípios conhecidos (o XML da DPS só traz o código).
struct Municipios<'a> {
    conhecidos: &'a [(String, String)],
}

impl Municipios<'_> {
    fn nome_uf(&self, codigo: &str) -> String {
        let uf = uf_do_ibge(codigo).unwrap_or("");
        match self.conhecidos.iter().find(|(c, _)| c == codigo) {
            Some((_, nome)) => format!("{nome} / {uf}"),
            None => format!("{codigo} / {uf}"),
        }
    }
}

fn documento(no: Node) -> Option<String> {
    txt(no, &["CNPJ"])
        .map(cnpj)
        .or_else(|| txt(no, &["CPF"]).map(cpf))
        .or_else(|| txt(no, &["NIF"]).map(str::to_owned))
        .or_else(|| txt(no, &["cNaoNIF"]).map(|_| "NIF não informado".to_owned()))
}

fn juntar_endereco<'a>(partes: impl IntoIterator<Item = Option<&'a str>>) -> Option<String> {
    let partes: Vec<&str> = partes.into_iter().flatten().collect();
    (!partes.is_empty()).then(|| partes.join(", "))
}

fn endereco_texto(end: Node) -> Option<String> {
    juntar_endereco(["xLgr", "nro", "xCpl", "xBairro"].map(|t| txt(end, &[t])))
}

fn endereco_do_no(end: Node) -> EnderecoEmit {
    let t = |nome: &str| txt(end, &[nome]).map(str::to_owned);
    EnderecoEmit {
        logradouro: t("xLgr"),
        numero: t("nro"),
        complemento: t("xCpl"),
        bairro: t("xBairro"),
        codigo_municipio: t("cMun"),
        uf: t("UF"),
        cep: t("CEP"),
    }
}

fn dados_prestador(no: Node) -> DadosPrestador {
    let t = |nome: &str| txt(no, &[nome]).map(str::to_owned);
    DadosPrestador {
        nome: t("xNome"),
        inscricao_municipal: t("IM"),
        telefone: t("fone"),
        email: t("email"),
    }
}

/// Endereço do grupo `emit/enderNac` de uma NFS-e autorizada. `None` se o XML não abrir ou se o
/// `emit` não tiver `enderNac` (endereço no exterior, nota antiga).
pub fn endereco_do_emit(xml_nfse: &str) -> Option<EnderecoEmit> {
    let doc = roxmltree::Document::parse(xml_nfse).ok()?;
    let inf = doc
        .descendants()
        .find(|n| n.tag_name().name() == "infNFSe" && n.tag_name().namespace() == Some(NS))?;
    em(inf, &["emit", "enderNac"]).map(endereco_do_no)
}

fn parte(no: Node, municipios: &Municipios) -> Parte {
    let end = filho(no, "end");
    let nac = end.and_then(|e| filho(e, "endNac"));
    let ext = end.and_then(|e| filho(e, "endExt"));
    let municipio_uf = nac
        .and_then(|n| txt(n, &["cMun"]))
        .map(|c| municipios.nome_uf(c))
        .or_else(|| ext.and_then(|e| txt(e, &["xCidade"])).map(str::to_owned));
    let ibge_cep = match (nac, ext) {
        (Some(n), _) => Some(format!(
            "{} / {}",
            txt(n, &["cMun"]).unwrap_or(TRACO),
            txt(n, &["CEP"]).map_or(TRACO.into(), cep)
        )),
        (None, Some(e)) => txt(e, &["cEndPost"]).map(|c| format!("{c} (ext)")),
        _ => None,
    };
    Parte {
        documento: ou_traco(documento(no)),
        inscricao_municipal: ou_traco(txt(no, &["IM"]).map(str::to_owned)),
        telefone: ou_traco(txt(no, &["fone"]).map(str::to_owned)),
        nome: ou_traco(txt(no, &["xNome"]).map(|n| limitar(n, 80))),
        municipio_uf: ou_traco(municipio_uf.map(|m| limitar(&m, 37))),
        ibge_cep: ou_traco(ibge_cep),
        endereco: ou_traco(end.and_then(endereco_texto).map(|e| limitar(&e, 80))),
        email: ou_traco(txt(no, &["email"]).map(str::to_owned)),
    }
}

/// Prestador: a DPS emitida pelo próprio prestador não traz nome nem endereço; vêm do grupo `emit`
/// (na prévia, do cadastro e da última nota autorizada).
fn prestador(prest: Option<Node>, sefin: &Sefin, municipios: &Municipios) -> Parte {
    let mut p = match prest {
        Some(prest) => parte(prest, municipios),
        None => Parte {
            documento: ou_traco(sefin.emit_documento.clone()),
            inscricao_municipal: TRACO.into(),
            telefone: TRACO.into(),
            nome: TRACO.into(),
            municipio_uf: TRACO.into(),
            ibge_cep: TRACO.into(),
            endereco: TRACO.into(),
            email: TRACO.into(),
        },
    };
    let Some(emit) = &sefin.emit else {
        return p;
    };
    let vazio = |s: &str| s == TRACO;
    if vazio(&p.nome) {
        p.nome = ou_traco(emit.nome.as_deref().map(|n| limitar(n, 80)));
    }
    if vazio(&p.inscricao_municipal) {
        p.inscricao_municipal = ou_traco(emit.inscricao_municipal.clone());
    }
    if vazio(&p.telefone) {
        p.telefone = ou_traco(emit.telefone.clone());
    }
    if vazio(&p.email) {
        p.email = ou_traco(emit.email.clone());
    }
    if let Some(end) = &sefin.endereco_emit {
        if vazio(&p.endereco) {
            p.endereco = ou_traco(end.texto().map(|e| limitar(&e, 80)));
        }
        if vazio(&p.municipio_uf) {
            p.municipio_uf = ou_traco(end.codigo_municipio.as_deref().map(|c| municipios.nome_uf(c)));
        }
        if vazio(&p.ibge_cep) {
            p.ibge_cep = format!(
                "{} / {}",
                end.codigo_municipio.as_deref().unwrap_or(TRACO),
                end.cep.as_deref().map_or(TRACO.into(), cep)
            );
        }
    }
    p
}

const EMITENTE: &[(&str, &str)] = &[("1", "Prestador"), ("2", "Tomador"), ("3", "Intermediário")];
const SITUACAO: &[(&str, &str)] = &[
    ("100", "NFS-e Gerada"),
    ("102", "NFS-e de Decisão Judicial"),
    ("103", "NFS-e Avulsa"),
    ("107", "NFS-e MEI"),
];
const AMB_GER: &[(&str, &str)] = &[("1", "Prefeitura"), ("2", "Sistema Nacional da NFS-e")];
const TP_AMB: &[(&str, &str)] = &[("1", "Produção"), ("2", "Homologação")];
const FINALIDADE: &[(&str, &str)] = &[("0", "NFS-e regular")];
/// `tpAjusteBCLocImoveis` (NT 009); o 99 é descrito pelo `xTpAjusteBCLocImoveis`.
const AJUSTE_LOCACAO: &[(&str, &str)] = &[
    ("01", "Tributos"),
    ("02", "Emolumentos"),
    ("03", "Condomínio"),
    ("04", "Redutor social"),
    ("99", "Outros"),
];
const SIMPLES: &[(&str, &str)] = &[
    ("1", "Não Optante"),
    ("2", "Optante - Microempreendedor Individual (MEI)"),
    ("3", "Optante - Microempresa ou Empresa de Pequeno Porte (ME/EPP)"),
];
const APURACAO_SN: &[(&str, &str)] = &[
    (
        "1",
        "Regime de apuração dos tributos federais e municipal pelo Simples Nacional",
    ),
    (
        "2",
        "Regime de apuração dos tributos federais pelo SN e o ISSQN pela NFS-e conforme respectiva legislação municipal do tributo",
    ),
    (
        "3",
        "Regime de apuração dos tributos federais e municipal pela NFS-e conforme respectivas legislações federal e municipal de cada tributo",
    ),
];
const TRIB_ISSQN: &[(&str, &str)] = &[
    ("1", "Operação Tributável"),
    ("2", "Imunidade"),
    ("3", "Exportação de serviço"),
    ("4", "Não Incidência"),
];
const REG_ESP: &[(&str, &str)] = &[
    ("0", "Nenhum"),
    ("1", "Ato Cooperado (Cooperativa)"),
    ("2", "Estimativa"),
    ("3", "Microempresa Municipal"),
    ("4", "Notário ou Registrador"),
    ("5", "Profissional Autônomo"),
    ("6", "Sociedade de Profissionais"),
    ("9", "Outros"),
];
const IMUNIDADE: &[(&str, &str)] = &[
    ("0", "Imunidade (tipo não informado na nota de origem)"),
    ("1", "Patrimônio, renda ou serviços, uns dos outros"),
    ("2", "Templos de qualquer culto"),
    (
        "3",
        "Patrimônio, renda ou serviços dos partidos políticos, entidades sindicais, educação e assistência social",
    ),
    ("4", "Livros, jornais, periódicos e o papel destinado a sua impressão"),
    ("5", "Fonogramas e videofonogramas musicais produzidos no Brasil"),
];
const SUSPENSAO: &[(&str, &str)] = &[
    ("1", "Exigibilidade Suspensa por Decisão Judicial"),
    ("2", "Exigibilidade Suspensa por Processo Administrativo"),
];
const BENEFICIO: &[(&str, &str)] = &[
    ("1", "Isenção"),
    ("2", "Redução da BC em percentual"),
    ("3", "Redução da BC em valor"),
    ("4", "Alíquota diferenciada"),
];
const RETENCAO_ISSQN: &[(&str, &str)] = &[
    ("1", "Não Retido"),
    ("2", "Retido pelo Tomador"),
    ("3", "Retido pelo Intermediário"),
];
const RETENCAO_PIS: &[(&str, &str)] = &[
    ("0", "PIS/COFINS/CSLL Não Retidos"),
    ("1", "PIS/COFINS Retidos"),
    ("2", "PIS/COFINS Não Retidos"),
    ("3", "PIS/COFINS/CSLL Retidos"),
    ("4", "PIS/COFINS Retidos, CSLL Não Retido"),
    ("5", "PIS Retido, COFINS/CSLL Não Retido"),
    ("6", "COFINS Retido, PIS/CSLL Não Retido"),
    ("7", "PIS Não Retido, COFINS/CSLL Retidos"),
    ("8", "PIS/COFINS Não Retidos, CSLL Retido"),
    ("9", "COFINS Não Retido, PIS/CSLL Retidos"),
];

fn valor(no: Option<Node>, caminho: &[&str]) -> String {
    ou_traco(no.and_then(|n| txt(n, caminho)).map(moeda))
}

fn perc(no: Option<Node>, caminho: &[&str]) -> String {
    ou_traco(no.and_then(|n| txt(n, caminho)).map(percentual))
}

fn totais_aproximados(trib: Option<Node>) -> String {
    let prefixo = "Totais Aproximados dos Tributos cfe. Lei nº 12.741/2012:";
    let tot = trib.and_then(|t| filho(t, "totTrib"));
    if let Some(v) = tot.and_then(|t| filho(t, "vTotTrib")) {
        return format!(
            "{prefixo} Federais: {}; Estaduais: {}; Municipais: {}",
            valor(Some(v), &["vTotTribFed"]),
            valor(Some(v), &["vTotTribEst"]),
            valor(Some(v), &["vTotTribMun"])
        );
    }
    if let Some(p) = tot.and_then(|t| filho(t, "pTotTrib")) {
        return format!(
            "{prefixo} Federais: {}; Estaduais: {}; Municipais: {}",
            perc(Some(p), &["pTotTribFed"]),
            perc(Some(p), &["pTotTribEst"]),
            perc(Some(p), &["pTotTribMun"])
        );
    }
    if let Some(sn) = tot.and_then(|t| txt(t, &["pTotTribSN"])) {
        return format!("{prefixo} Alíquota no Simples Nacional: {}", percentual(sn));
    }
    format!("{prefixo} não informados (Decreto 8.264/2014)")
}

/// DANFSe da NFS-e autorizada: a DPS dentro do `infNFSe` e o que a Sefin preencheu.
pub fn ler(xml: &str) -> Result<Danfse, ErroDados> {
    let doc = roxmltree::Document::parse(xml)?;
    let inf = doc
        .descendants()
        .find(|n| n.tag_name().name() == "infNFSe" && n.tag_name().namespace() == Some(NS))
        .ok_or(ErroDados::Estrutura("infNFSe"))?;
    let dps = em(inf, &["DPS", "infDPS"]).ok_or(ErroDados::Estrutura("DPS/infDPS"))?;
    montar(dps, &sefin_da_nfse(inf, dps))
}

/// Prévia: o DANFSe montado a partir do XML da DPS, com o [`Complemento`] no lugar do que a Sefin
/// preencheria. Número da NFS-e e da DPS, chave, processamento, situação, ambiente gerador e
/// valores de IBS/CBS ficam em traço.
pub fn ler_previa(xml_dps: &str, complemento: &Complemento) -> Result<Danfse, ErroDados> {
    let doc = roxmltree::Document::parse(xml_dps)?;
    let dps = doc
        .descendants()
        .find(|n| n.tag_name().name() == "infDPS" && n.tag_name().namespace() == Some(NS))
        .ok_or(ErroDados::Estrutura("infDPS"))?;
    let mut danfse = montar(dps, &sefin_da_previa(dps, complemento))?;
    // O nDPS da prévia é provisório: o número só é reservado na emissão.
    danfse.numero_dps = TRACO.to_owned();
    Ok(danfse)
}

fn montar(dps: Node, sefin: &Sefin) -> Result<Danfse, ErroDados> {
    // Toda NFS-e tem `prest`; na falta, os dados do emitente bastam para o cabeçalho do prestador.
    let prest = filho(dps, "prest");
    if prest.is_none() && sefin.emit.is_none() {
        return Err(ErroDados::Estrutura("prest"));
    }
    let serv = filho(dps, "serv");
    let ibscbs_dps = filho(dps, "IBSCBS");
    let municipios = Municipios {
        conhecidos: &sefin.municipios,
    };
    let c_trib_nac = serv.and_then(|s| txt(s, &["cServ", "cTribNac"]));
    let competencia = txt(dps, &["dCompet"]);
    let ano_competencia: i32 = competencia
        .and_then(|c| c.get(0..4))
        .and_then(|a| a.parse().ok())
        .unwrap_or(0);

    let tomador = filho(dps, "toma").map(|t| parte(t, &municipios));
    // NT 009: `dest` em infDPS, depois de `indDest`; NT 004: dentro de IBSCBS.
    let destinatario = match filho(dps, "dest").or_else(|| ibscbs_dps.and_then(|i| filho(i, "dest"))) {
        Some(d) => Destinatario::Outro(parte(d, &municipios)),
        None if tomador.is_some() => Destinatario::ProprioTomador,
        None => Destinatario::NaoIdentificado,
    };
    let (informacoes_complementares, totais_tributos, inf_cont) = complementares(dps, sefin, &municipios);

    let tp_amb = txt(dps, &["tpAmb"]);
    Ok(Danfse {
        homologacao: tp_amb == Some("2"),
        municipio_cabecalho: municipio_cabecalho(dps, c_trib_nac, sefin),
        ambiente_gerador: ou_traco(descricao(AMB_GER, sefin.amb_ger.as_deref())),
        tipo_ambiente: ou_traco(descricao(TP_AMB, tp_amb)),
        chave: ou_traco(sefin.chave.clone()),
        numero: ou_traco(sefin.numero.clone()),
        competencia: ou_traco(competencia.map(data)),
        emissao_nfse: ou_traco(sefin.dh_proc.as_deref().map(data_hora)),
        numero_dps: ou_traco(txt(dps, &["nDPS"]).map(str::to_owned)),
        serie_dps: ou_traco(txt(dps, &["serie"]).map(str::to_owned)),
        emissao_dps: ou_traco(txt(dps, &["dhEmi"]).map(data_hora)),
        emitente: ou_traco(descricao(EMITENTE, txt(dps, &["tpEmit"]))),
        situacao: ou_traco(descricao(SITUACAO, sefin.c_stat.as_deref()).map(|s| limitar(&s, 40))),
        finalidade: ou_traco(
            descricao(
                FINALIDADE,
                txt(dps, &["finNFSe"]).or_else(|| ibscbs_dps.and_then(|i| txt(i, &["finNFSe"]))),
            )
            .map(|s| limitar(&s, 40)),
        ),
        prestador: prestador(prest, sefin, &municipios),
        simples_nacional: ou_traco(
            descricao(SIMPLES, prest.and_then(|p| txt(p, &["regTrib", "opSimpNac"]))).map(|s| limitar(&s, 40)),
        ),
        regime_apuracao_sn: ou_traco(
            descricao(APURACAO_SN, prest.and_then(|p| txt(p, &["regTrib", "regApTribSN"]))).map(|s| limitar(&s, 80)),
        ),
        regime_apuracao_ibscbs_sn: ou_traco(
            prest
                .and_then(|p| txt(p, &["regTrib", "regApIBSCBSSN"]))
                .map(|s| limitar(s, 40)),
        ),
        tomador,
        destinatario,
        intermediario: filho(dps, "interm").map(|i| parte(i, &municipios)),
        codigo_tributacao: ou_traco(c_trib_nac.map(|c| {
            let mut s = codigo_trib_nac(c);
            if let Some(m) = serv.and_then(|s| txt(s, &["cServ", "cTribMun"])) {
                s.push_str(&format!(" / {m}"));
            }
            s
        })),
        nbs: ou_traco(serv.and_then(|s| txt(s, &["cServ", "cNBS"])).map(nbs)),
        local_prestacao: ou_traco(local_prestacao(serv, &municipios).map(|l| limitar(&l, 42))),
        descricao_codigo: ou_traco(sefin.x_trib.as_deref().map(|d| limitar(d, 170))),
        atividade_sn: serv.and_then(|s| txt(s, &["cServ", "cAtvSN"])).map(|a| limitar(a, 170)),
        // Inteira (até 2.000 caracteres, TSDesc2000): só `texto_livre` corta, se faltar espaço na página.
        descricao_servico: ou_traco(serv.and_then(|s| txt(s, &["cServ", "xDescServ"])).map(str::to_owned)),
        issqn: issqn(dps, prest, sefin, &municipios),
        federal: federal(dps, ano_competencia),
        ibs_cbs: ibs_cbs(dps, ibscbs_dps, sefin),
        simples: simples_nacional(prest, sefin),
        totais: totais(dps, sefin),
        informacoes_complementares,
        totais_tributos,
        inf_cont,
    })
}

fn municipio_cabecalho(dps: Node, c_trib_nac: Option<&str>, sefin: &Sefin) -> Option<String> {
    if c_trib_nac.is_some_and(|c| c.starts_with("99")) {
        return None;
    }
    let uf_emitente = sefin
        .endereco_emit
        .as_ref()
        .and_then(|e| e.uf.as_deref())
        .or_else(|| txt(dps, &["cLocEmi"]).and_then(uf_do_ibge));
    sefin
        .x_loc_emi
        .as_deref()
        .map(|m| limitar(&format!("Município: {m} / {}", uf_emitente.unwrap_or("")), 37))
}

fn local_prestacao(serv: Option<Node>, municipios: &Municipios) -> Option<String> {
    serv.and_then(|s| filho(s, "locPrest"))
        .map(|l| match (txt(l, &["cLocPrestacao"]), txt(l, &["cPaisPrestacao"])) {
            (Some(c), _) => format!("{} / BR", municipios.nome_uf(c)),
            (None, Some(p)) => p.to_owned(),
            _ => TRACO.to_owned(),
        })
}

/// `None`: operação não sujeita ao ISSQN (nota 4).
fn issqn(dps: Node, prest: Option<Node>, sefin: &Sefin, municipios: &Municipios) -> Option<Issqn> {
    let valores_dps = filho(dps, "valores");
    let trib_mun = em(dps, &["valores", "trib", "tribMun"]);
    let trib_issqn = trib_mun.and_then(|t| txt(t, &["tribISSQN"]));
    if trib_issqn == Some("4") {
        return None;
    }
    let incidencia = sefin
        .c_loc_incid
        .as_deref()
        .map(|c| format!("{} / BR", municipios.nome_uf(c)))
        .or_else(|| trib_mun.and_then(|t| txt(t, &["cPaisResult"])).map(str::to_owned));
    let reg_esp = prest.and_then(|p| txt(p, &["regTrib", "regEspTrib"]));
    let imunidade = trib_mun.and_then(|t| txt(t, &["tpImunidade"]));
    let susp = trib_mun.and_then(|t| filho(t, "exigSusp"));
    let beneficio = sefin.tp_bm.as_deref();
    let calc_bm = sefin
        .v_calc_bm
        .as_deref()
        .or_else(|| trib_mun.and_then(|t| txt(t, &["BM", "vRedBCBM"])));
    let deducoes = sefin.v_deducoes.as_deref().or_else(|| {
        valores_dps.and_then(|v| txt(v, &["vAjusteBC", "vAjusteBCISSQN"]).or_else(|| txt(v, &["vDedRed", "vDR"])))
    });
    let desc_incond = valores_dps.and_then(|v| txt(v, &["vDescCondIncond", "vDescIncond"]));
    Some(Issqn {
        tipo: ou_traco(descricao(TRIB_ISSQN, trib_issqn)),
        municipio_incidencia: ou_traco(incidencia.map(|m| limitar(&m, 42))),
        regime_especial: ou_traco(descricao(REG_ESP, reg_esp)),
        imunidade: ou_traco(descricao(IMUNIDADE, imunidade).map(|d| limitar(&d, 40))),
        suspensao: ou_traco(descricao(SUSPENSAO, susp.and_then(|s| txt(s, &["tpSusp"]))).map(|d| limitar(&d, 40))),
        processo: ou_traco(susp.and_then(|s| txt(s, &["nProcesso"])).map(str::to_owned)),
        beneficio: ou_traco(descricao(BENEFICIO, beneficio)),
        calculo_beneficio: ou_traco(calc_bm.map(moeda)),
        deducoes: ou_traco(deducoes.map(moeda)),
        desconto_incondicionado: ou_traco(desc_incond.map(moeda)),
        base_calculo: ou_traco(sefin.v_bc.as_deref().map(moeda)),
        aliquota: ou_traco(sefin.p_aliq_aplic.as_deref().map(percentual)),
        retencao: ou_traco(descricao(
            RETENCAO_ISSQN,
            trib_mun.and_then(|t| txt(t, &["tpRetISSQN"])),
        )),
        apurado: ou_traco(sefin.v_issqn.as_deref().map(moeda)),
        mostrar_regime: reg_esp.is_some_and(|r| r != "0") || imunidade.is_some() || susp.is_some(),
        mostrar_beneficio: beneficio.is_some() || calc_bm.is_some() || deducoes.is_some() || desc_incond.is_some(),
    })
}

fn federal(dps: Node, ano_competencia: i32) -> Federal {
    let trib_fed = em(dps, &["valores", "trib", "tribFed"]);
    let piscofins = trib_fed.and_then(|t| filho(t, "piscofins"));
    Federal {
        irrf: valor(trib_fed, &["vRetIRRF"]),
        previdenciaria: valor(trib_fed, &["vRetCP"]),
        sociais: valor(trib_fed, &["vRetCSLL"]),
        pis: valor(piscofins, &["vPis"]),
        cofins: valor(piscofins, &["vCofins"]),
        descricao_retidas: ou_traco(descricao(
            RETENCAO_PIS,
            piscofins.and_then(|p| txt(p, &["tpRetPisCofins"])),
        )),
        mostrar_pis_cofins: ano_competencia <= 2026,
    }
}

/// "Ajustes da Base de Cálculo" do IBS/CBS (NT 008 v1.03, item 2.4.5): soma de `vDescIncond`,
/// `vCalcAjusteBCIBSCBS` (ou, na nota de locação, `vCalcAjusteBCLocImoveis`), `vISSQN`, `vPis`,
/// `vCofins` e `vAjusteBCIBSCBSComExt`, só dos presentes, sem o sinal. Campo fora do formato
/// decimal fica fora da soma; nenhum presente dá traço.
fn ajustes_base(dps: Node, sefin: &Sefin) -> String {
    if sefin.previa {
        return TRACO.to_owned();
    }
    let iv = sefin.ibscbs.and_then(|i| filho(i, "valores"));
    let valores_dps = filho(dps, "valores");
    let piscofins = em(dps, &["valores", "trib", "tribFed", "piscofins"]);
    let parcelas = [
        valores_dps.and_then(|v| txt(v, &["vDescCondIncond", "vDescIncond"])),
        iv.and_then(|v| txt(v, &["vCalcAjusteBCIBSCBS"]).or_else(|| txt(v, &["vCalcAjusteBCLocImoveis"]))),
        sefin.v_issqn.as_deref(),
        piscofins.and_then(|p| txt(p, &["vPis"])),
        piscofins.and_then(|p| txt(p, &["vCofins"])),
        valores_dps.and_then(|v| txt(v, &["vAjusteBC", "vAjusteBCIBSCBSComExt"])),
    ];
    let somados: Vec<i64> = parcelas.into_iter().flatten().filter_map(centavos).collect();
    if somados.is_empty() {
        return TRACO.to_owned();
    }
    de_centavos(somados.iter().sum::<i64>().abs())
}

fn ibs_cbs(dps: Node, ibscbs_dps: Option<Node>, sefin: &Sefin) -> IbsCbs {
    // NT 009 subiu CST e cClassTrib para `trib`; antes ficavam em `trib/gIBSCBS`.
    let g = ibscbs_dps.and_then(|i| em(i, &["valores", "trib", "gIBSCBS"]).or_else(|| em(i, &["valores", "trib"])));
    let iv = sefin.ibscbs.and_then(|i| filho(i, "valores"));
    let tot = sefin.ibscbs.and_then(|i| filho(i, "totCIBS"));
    let par = |a: String, b: String| {
        if a == TRACO && b == TRACO {
            TRACO.to_owned()
        } else {
            format!("{a} / {b}")
        }
    };
    IbsCbs {
        cst_class: match (
            g.and_then(|g| txt(g, &["CST"])),
            g.and_then(|g| txt(g, &["cClassTrib"])),
        ) {
            (Some(c), Some(k)) => format!("{c} / {k}"),
            _ => TRACO.to_owned(),
        },
        indicador_local: match ibscbs_dps.and_then(|i| txt(i, &["cIndOp"])) {
            Some(op) => {
                let cod = sefin
                    .ibscbs
                    .and_then(|i| txt(i, &["cLocalidadeIncid"]))
                    .unwrap_or(TRACO);
                let nome = sefin
                    .ibscbs
                    .and_then(|i| txt(i, &["xLocalidadeIncid"]))
                    .unwrap_or(TRACO);
                limitar(
                    &format!("{op} / {cod} / {nome} / {}", uf_do_ibge(cod).unwrap_or(TRACO)),
                    56,
                )
            }
            None => TRACO.to_owned(),
        },
        ajustes_base: ajustes_base(dps, sefin),
        base_calculo: valor(iv, &["vBC"]),
        reducoes: {
            let r = [
                iv.and_then(|v| txt(v, &["uf", "pRedAliqUF"])),
                iv.and_then(|v| txt(v, &["mun", "pRedAliqMun"])),
                iv.and_then(|v| txt(v, &["fed", "pRedAliqCBS"])),
            ];
            if r.iter().all(Option::is_none) {
                TRACO.to_owned()
            } else {
                r.iter()
                    .map(|p| p.map_or(TRACO.to_owned(), percentual))
                    .collect::<Vec<_>>()
                    .join(" / ")
            }
        },
        aliquotas_ibs: par(perc(iv, &["uf", "pIBSUF"]), perc(iv, &["mun", "pIBSMun"])),
        aliq_efetiva_mun: perc(iv, &["mun", "pAliqEfetMun"]),
        valor_mun: valor(tot, &["gIBS", "gIBSMunTot", "vIBSMun"]),
        aliq_efetiva_uf: perc(iv, &["uf", "pAliqEfetUF"]),
        valor_uf: valor(tot, &["gIBS", "gIBSUFTot", "vIBSUF"]),
        total_ibs: valor(tot, &["gIBS", "vIBSTot"]),
        aliquota_cbs: perc(iv, &["fed", "pCBS"]),
        aliq_efetiva_cbs: perc(iv, &["fed", "pAliqEfetCBS"]),
        valor_cbs: valor(tot, &["gCBS", "vCBS"]),
    }
}

/// Bloco "Simples Nacional": suprimido só para o não optante (`opSimpNac` = 1); MEI e ME/EPP veem
/// o bloco com traço nos campos que a Sefin ainda não preenche (as tags não estão no XSD v1.02).
fn simples_nacional(prest: Option<Node>, sefin: &Sefin) -> Option<SimplesNacional> {
    if prest.and_then(|p| txt(p, &["regTrib", "opSimpNac"])) == Some("1") {
        return None;
    }
    let iv = sefin.ibscbs.and_then(|i| filho(i, "valores"));
    let sn = sefin.ibscbs.and_then(|i| em(i, &["totCIBS", "gTribSN"]));
    Some(SimplesNacional {
        receita_bruta: valor(iv, &["vReceitaBrutaSN"]),
        aliquota_ibs: perc(sn, &["pIBSSN"]),
        valor_ibs: valor(sn, &["vIBSSN"]),
        aliquota_cbs: perc(sn, &["pCBSSN"]),
        valor_cbs: valor(sn, &["vCBSSN"]),
        mostrar_tributos: ["pIBSSN", "vIBSSN", "pCBSSN", "vCBSSN"]
            .iter()
            .any(|c| sn.and_then(|n| txt(n, &[c])).is_some()),
    })
}

fn totais(dps: Node, sefin: &Sefin) -> Totais {
    let valores_dps = filho(dps, "valores");
    let desc = valores_dps.and_then(|v| filho(v, "vDescCondIncond"));
    let tot = sefin.ibscbs.and_then(|i| filho(i, "totCIBS"));
    let total_ibs_cbs = match (
        tot.and_then(|t| txt(t, &["gIBS", "vIBSTot"])),
        tot.and_then(|t| txt(t, &["gCBS", "vCBS"])),
    ) {
        (None, None) => TRACO.to_owned(),
        (a, b) => de_centavos(a.and_then(centavos).unwrap_or(0) + b.and_then(centavos).unwrap_or(0)),
    };
    Totais {
        servico: valor(valores_dps, &["vServPrest", "vServ"]),
        desconto_incondicionado: valor(desc, &["vDescIncond"]),
        desconto_condicionado: valor(desc, &["vDescCond"]),
        retencoes: ou_traco(sefin.v_total_ret.as_deref().map(moeda)),
        liquido: ou_traco(sefin.v_liq.as_deref().map(moeda)),
        total_ibs_cbs,
        liquido_com_ibs_cbs: valor(tot, &["vTotNF"]),
    }
}

/// Partes das Informações Complementares com a locação da NT 009 (spec 0007): o `imovel`, com
/// cada unidade e os ajustes da base, ou os `bensMoveis`. O leiaute do DANFSe não tem quadro
/// próprio para eles.
fn locacao(ibscbs: Node, municipios: &Municipios) -> Vec<(String, String)> {
    let mut partes = Vec::new();
    if let Some(im) = filho(ibscbs, "imovel")
        && filho(im, "gLocacao").is_some()
    {
        let mut add = |rotulo: &str, v: Option<String>| {
            if let Some(v) = v {
                partes.push((rotulo.to_owned(), v));
            }
        };
        add("Imóvel:", txt(im, &["cMun"]).map(|c| municipios.nome_uf(c)));
        let loc = |t: &str| txt(im, &["gLocacao", t]);
        add("Copropriedade:", loc("pCopropriedade").map(percentual));
        add("Total Oper.:", loc("vTotOper").map(moeda));
        add("Desc. Incond. Tot.:", loc("vDescIncondTot").map(moeda));
        add("Desc. Cond. Tot.:", loc("vDescCondTot").map(moeda));
        add("Venc. Orig.:", loc("dVencOrig").map(data));
        let unidades = im.children().filter(|n| n.has_tag_name("gUnidImob"));
        for (i, u) in unidades.enumerate() {
            add(&format!("Unid. {}:", i + 1), Some(unidade(u)));
        }
    }
    let bens: Vec<String> = ibscbs
        .children()
        .filter(|n| n.has_tag_name("bensMoveis"))
        .map(|b| {
            let t = |c: &str| txt(b, &[c]).unwrap_or(TRACO);
            format!("{} {} ({})", t("cNCMBemMovel"), t("xNCMBemMovel"), t("qtdNCMBemMovel"))
        })
        .collect();
    if !bens.is_empty() {
        partes.push(("Bens Móveis:".to_owned(), bens.join("; ")));
    }
    partes
}

/// Uma `gUnidImob`: CIB ou endereço, inscrição imobiliária e ajustes da base.
fn unidade(u: Node) -> String {
    let mut itens = Vec::new();
    if let Some(cib) = txt(u, &["cCIB"]) {
        itens.push(format!("CIB {cib}"));
    }
    if let Some(end) = filho(u, "end") {
        let cep_texto = txt(end, &["CEP"]).map(|c| format!("CEP {}", cep(c)));
        itens.extend(endereco_texto(end));
        itens.extend(cep_texto);
    }
    if let Some(insc) = txt(u, &["inscImobFisc"]) {
        itens.push(format!("Insc. Imob. {insc}"));
    }
    let ajustes: Vec<String> = u
        .children()
        .filter(|n| n.has_tag_name("gAjusteBCLocImoveis"))
        .map(|a| {
            let tipo = txt(a, &["xTpAjusteBCLocImoveis"])
                .map(str::to_owned)
                .or_else(|| descricao(AJUSTE_LOCACAO, txt(a, &["tpAjusteBCLocImoveis"])))
                .unwrap_or_else(|| TRACO.to_owned());
            format!(
                "{tipo} {}",
                txt(a, &["vAjusteBCLocImoveis"]).map_or(TRACO.to_owned(), moeda)
            )
        })
        .collect();
    if !ajustes.is_empty() {
        itens.push(format!("Ajustes: {}", ajustes.join("; ")));
    }
    itens.join(", ")
}

/// Texto das Informações Complementares, os totais aproximados que o encerram e o `xInfComp` como
/// ficou no texto.
fn complementares(dps: Node, sefin: &Sefin, municipios: &Municipios) -> (String, String, Option<String>) {
    let serv = filho(dps, "serv");
    let ibscbs_dps = filho(dps, "IBSCBS");
    let info = serv.and_then(|s| filho(s, "infoCompl"));
    let locacao = ibscbs_dps.map(|i| locacao(i, municipios)).unwrap_or_default();
    let mut partes: Vec<String> = Vec::new();
    let mut add = |rotulo: &str, v: Option<&str>| {
        if let Some(v) = v {
            partes.push(format!("{rotulo} {v}"));
        }
    };
    let x_inf_comp = info.and_then(|i| txt(i, &["xInfComp"]));
    add("Inf. Cont.:", x_inf_comp);
    add("NFS-e Subst.:", txt(dps, &["subst", "chSubstda"]));
    add("Doc. Ref.:", info.and_then(|i| txt(i, &["docRef"])));
    // Nota 9: cada campo da obra como "Inf. Obra - <campo>:".
    let obra = serv.and_then(|s| filho(s, "obra"));
    add("Inf. Obra - Cód. Obra:", obra.and_then(|o| txt(o, &["cObra"])));
    add("Inf. Obra - CIB:", obra.and_then(|o| txt(o, &["cCIB"])));
    let cep_obra = obra.and_then(|o| txt(o, &["end", "CEP"])).map(cep);
    add("Inf. Obra - CEP:", cep_obra.as_deref());
    add(
        "Inf. Obra - CEP Ext.:",
        obra.and_then(|o| txt(o, &["end", "endExt", "cEndPost"])),
    );
    // Nota 10: imóvel fora da locação (a locação tem texto próprio, em `locacao`). A NT descreve
    // CIB, CEP e inscrição direto no `imovel`; no XSD v1.02 eles ficam em cada `gUnidImob`.
    let imoveis: Vec<Node> = ibscbs_dps
        .and_then(|i| filho(i, "imovel"))
        .filter(|im| filho(*im, "gLocacao").is_none())
        .map(|im| {
            std::iter::once(im)
                .chain(im.children().filter(|n| n.has_tag_name("gUnidImob")))
                .collect()
        })
        .unwrap_or_default();
    for im in &imoveis {
        add("Inf. Imóvel - CIB:", txt(*im, &["cCIB"]));
        let cep_imovel = txt(*im, &["end", "CEP"]).map(cep);
        add("Inf. Imóvel - CEP:", cep_imovel.as_deref());
    }
    add("Insc. Imob.:", obra.and_then(|o| txt(o, &["inscImobFisc"])));
    for im in &imoveis {
        add("Insc. Imob.:", txt(*im, &["inscImobFisc"]));
    }
    for (rotulo, v) in &locacao {
        add(rotulo, Some(v));
    }
    add("Cod. Evt.:", serv.and_then(|s| txt(s, &["atvEvento", "idAtvEvt"])));
    add("Doc. Tec.:", info.and_then(|i| txt(i, &["idDocTec"])));
    add("Núm. Ped.:", info.and_then(|i| txt(i, &["xPed"])));
    let itens: Vec<&str> = info
        .and_then(|i| filho(i, "gItemPed"))
        .map(|g| {
            g.children()
                .filter(|n| n.is_element())
                .filter_map(|n| n.text())
                .collect()
        })
        .unwrap_or_default();
    let itens = itens.join(", ");
    add("Item Ped.:", (!itens.is_empty()).then_some(itens.as_str()));
    add("Inf. A. T. Mun.:", sefin.x_out_inf.as_deref());
    let totais_tributos = totais_aproximados(em(dps, &["valores", "trib"]));
    let juntar = |corpo: &str| {
        if corpo.is_empty() {
            totais_tributos.clone()
        } else {
            format!("{corpo} | {totais_tributos}")
        }
    };
    let cabe = |corpo: &str| juntar(corpo).chars().count() <= LIMITE_INFO;
    let mut corpo = partes.join(" | ");
    let mut inf_cont = x_inf_comp.map(str::to_owned);
    if !cabe(&corpo)
        && let Some((abreviado, ic)) = x_inf_comp.and_then(|ic| abreviar_inf_cont(&corpo, ic, cabe))
    {
        corpo = abreviado;
        inf_cont = Some(ic);
    }
    if !cabe(&corpo) {
        // Nem com o xInfComp reduzido a nada: corta o resto pelo fim, sem os totais.
        corpo = limitar(&corpo, LIMITE_INFO.saturating_sub(totais_tributos.chars().count() + 3));
    }
    let texto = juntar(&corpo);
    (texto, totais_tributos, inf_cont)
}

/// Tamanho do campo Informações Complementares (item 2.4.5).
const LIMITE_INFO: usize = 2000;
const INF_CONT: &str = "Inf. Cont.: ";

/// Informações Complementares que não cabem (NT 008 v1.03): todos os campos saem inteiros, salvo o
/// `xInfComp`, abreviado com reticências. `texto` começa com "Inf. Cont.: {inf_cont}"; devolve o
/// texto com o maior começo do `inf_cont` que satisfaz `cabe` e esse começo (com "..."). Se nem
/// "Inf. Cont.: ..." couber, devolve essa forma mínima, e quem chama corta o resto pelo fim.
/// `None` se o texto não começar pelo `inf_cont`.
pub(crate) fn abreviar_inf_cont(texto: &str, inf_cont: &str, cabe: impl Fn(&str) -> bool) -> Option<(String, String)> {
    let resto = texto.strip_prefix(INF_CONT)?.strip_prefix(inf_cont)?;
    // Já abreviado nos dados: o desenho abrevia de novo a partir do mesmo começo.
    let base: Vec<char> = inf_cont.strip_suffix("...").unwrap_or(inf_cont).chars().collect();
    let montar = |n: usize| {
        let ic = format!("{}...", base[..n].iter().collect::<String>().trim_end());
        (format!("{INF_CONT}{ic}{resto}"), ic)
    };
    // Busca binária: um começo maior nunca ocupa menos espaço.
    let (mut cabe_ate, mut nao_cabe) = (0, base.len() + 1);
    if !cabe(&montar(0).0) {
        return Some(montar(0));
    }
    while nao_cabe - cabe_ate > 1 {
        let meio = (cabe_ate + nao_cabe) / 2;
        if meio <= base.len() && cabe(&montar(meio).0) {
            cabe_ate = meio;
        } else {
            nao_cabe = meio;
        }
    }
    Some(montar(cabe_ate))
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;

    #[test]
    fn texto_fora_do_formato_nao_derruba() {
        // Multibyte na posição do corte: antes fatiava por byte no meio do caractere.
        assert_eq!(cnpj("1é222333000181"), "1é222333000181");
        assert_eq!(cpf("5é998224725"), "5é998224725");
        assert_eq!(cep("1é800000"), "1é800000");
        assert_eq!(nbs("1é2345678"), "1é2345678");
        assert_eq!(moeda("10.é"), "10.é");
        assert_eq!(moeda("abc"), "abc");
        assert_eq!(moeda("-0.05"), "R$ -0,05");
    }

    /// Fixação do DANFSe da nota autorizada (CA12 da spec 0006): o `Debug` do `Danfse` lido do
    /// fixture tem de continuar igual ao gravado. Para regravar depois de uma mudança
    /// intencional, rode com `NFSE_PDF_REGRAVAR_FIXACAO=1` e confira o diff.
    #[test]
    fn danfse_da_nfse_exemplo_nao_muda() {
        let caminho = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/nfse-exemplo.danfse.txt");
        let xml = include_str!("../tests/fixtures/nfse-exemplo.xml");
        let atual = format!("{:#?}\n", ler(xml).expect("fixture lido"));
        if std::env::var_os("NFSE_PDF_REGRAVAR_FIXACAO").is_some() {
            std::fs::write(caminho, &atual).expect("fixação gravada");
        }
        // Com core.autocrlf, o checkout no Windows traz o arquivo com CRLF.
        let esperado = std::fs::read_to_string(caminho)
            .expect("fixação existe")
            .replace("\r\n", "\n");
        assert_eq!(atual, esperado, "o DANFSe da nota autorizada mudou");
    }

    const NFSE: &str = include_str!("../tests/fixtures/nfse-exemplo.xml");

    /// A DPS do fixture, com prestação em São Paulo e grupo IBSCBS (NT 009).
    pub(crate) fn dps_de_teste() -> String {
        let inicio = NFSE.find("<DPS ").expect("DPS no fixture");
        let fim = NFSE.find("</DPS>").expect("fim da DPS") + "</DPS>".len();
        NFSE[inicio..fim]
            .replace(
                "<cLocPrestacao>3511102</cLocPrestacao>",
                "<cLocPrestacao>3550308</cLocPrestacao>",
            )
            .replace(
                "</valores></infDPS>",
                "</valores><IBSCBS><indFinal>0</indFinal><cIndOp>030101</cIndOp><indDest>0</indDest>\
                 <valores><trib><gIBSCBS><CST>000</CST><cClassTrib>000001</cClassTrib></gIBSCBS></trib>\
                 </valores></IBSCBS></infDPS>",
            )
    }

    pub(crate) fn complemento() -> Complemento {
        Complemento {
            prestador: DadosPrestador {
                nome: Some("EMPRESA DO CADASTRO LTDA".into()),
                inscricao_municipal: Some("12345".into()),
                telefone: Some("1733334444".into()),
                email: Some("contato@exemplo.com.br".into()),
            },
            endereco_emit: endereco_do_emit(NFSE),
            municipios: vec![
                ("3511102".into(), "Catanduva".into()),
                ("3550308".into(), "São Paulo".into()),
            ],
            codigo_incidencia: Some("3511102".into()),
            descricao_trib_nac: Some("Contabilidade, inclusive serviços técnicos e auxiliares.".into()),
            valores: ValoresPrevia {
                base_calculo: Some("1.00".into()),
                aliquota: Some("2.00".into()),
                iss_apurado: Some("0.02".into()),
                total_retido: Some("0.00".into()),
                liquido: Some("1.00".into()),
            },
            gerada_em: chrono::NaiveDate::from_ymd_opt(2026, 12, 2)
                .and_then(|d| d.and_hms_opt(14, 30, 0))
                .expect("data válida"),
        }
    }

    #[test]
    fn ler_previa_usa_os_nomes_do_complemento() {
        let d = ler_previa(&dps_de_teste(), &complemento()).expect("prévia lida");
        // CA9: município pela tabela IBGE e descrição do cTribNac por extenso.
        assert_eq!(d.local_prestacao, "São Paulo / SP / BR");
        assert_eq!(
            d.descricao_codigo,
            "Contabilidade, inclusive serviços técnicos e auxiliares."
        );
        assert_eq!(d.municipio_cabecalho.as_deref(), Some("Município: Catanduva / SP"));
        let issqn = d.issqn.expect("operação tributável");
        assert_eq!(issqn.municipio_incidencia, "Catanduva / SP / BR");
        assert_eq!(issqn.base_calculo, "R$ 1,00");
        assert_eq!(issqn.aliquota, "2,00%");
        assert_eq!(issqn.apurado, "R$ 0,02");
        assert_eq!(d.totais.retencoes, "R$ 0,00");
        assert_eq!(d.totais.liquido, "R$ 1,00");
        // Da DPS, como no DANFSe da nota autorizada.
        assert_eq!(d.tomador.expect("tomador").nome, "CLIENTE EXEMPLO LTDA");
        assert_eq!(d.descricao_servico, "SERVIÇOS CONTÁBEIS REFERENTE A 09/2026");
        assert_eq!(d.totais.servico, "R$ 1,00");
        assert_eq!(d.serie_dps, "1");
        assert_eq!(d.competencia, "16/10/2026");
    }

    #[test]
    fn ler_previa_deixa_em_traco_o_que_so_a_sefin_preenche() {
        let d = ler_previa(&dps_de_teste(), &complemento()).expect("prévia lida");
        // R5
        for campo in [
            &d.chave,
            &d.numero,
            &d.numero_dps,
            &d.emissao_nfse,
            &d.situacao,
            &d.ambiente_gerador,
        ] {
            assert_eq!(campo, TRACO);
        }
        // CA11 / R10: CST e cClassTrib da DPS; valores de IBS/CBS em traço.
        assert_eq!(d.ibs_cbs.cst_class, "000 / 000001");
        assert!(d.ibs_cbs.indicador_local.starts_with("030101 / "));
        for campo in [
            &d.ibs_cbs.base_calculo,
            &d.ibs_cbs.aliq_efetiva_mun,
            &d.ibs_cbs.valor_mun,
            &d.ibs_cbs.valor_uf,
            &d.ibs_cbs.total_ibs,
            &d.ibs_cbs.valor_cbs,
            &d.totais.total_ibs_cbs,
            &d.totais.liquido_com_ibs_cbs,
        ] {
            assert_eq!(campo, TRACO);
        }
        assert!(!d.informacoes_complementares.contains("Inf. A. T. Mun."));
    }

    #[test]
    fn ler_previa_prestador_do_cadastro_e_endereco_do_emit() {
        let d = ler_previa(&dps_de_teste(), &complemento()).expect("prévia lida");
        assert_eq!(d.prestador.nome, "EMPRESA DO CADASTRO LTDA");
        assert_eq!(d.prestador.documento, "11.222.333/0001-81");
        assert_eq!(d.prestador.endereco, "AVENIDA EXEMPLO, 100, CENTRO");
        assert_eq!(d.prestador.municipio_uf, "Catanduva / SP");
        assert_eq!(d.prestador.ibge_cep, "3511102 / 15.800-000");

        let sem_nota = Complemento {
            endereco_emit: None,
            ..complemento()
        };
        let d = ler_previa(&dps_de_teste(), &sem_nota).expect("prévia lida");
        assert_eq!(d.prestador.nome, "EMPRESA DO CADASTRO LTDA");
        assert_eq!(d.prestador.endereco, TRACO);
        assert_eq!(d.prestador.municipio_uf, TRACO);
    }

    #[test]
    fn ler_previa_sem_infdps_e_erro() {
        assert!(matches!(
            ler_previa("<a/>", &complemento()),
            Err(ErroDados::Estrutura("infDPS"))
        ));
    }

    #[test]
    fn endereco_do_emit_com_e_sem_endernac() {
        let e = endereco_do_emit(NFSE).expect("enderNac no fixture");
        assert_eq!(e.logradouro.as_deref(), Some("AVENIDA EXEMPLO"));
        assert_eq!(e.numero.as_deref(), Some("100"));
        assert_eq!(e.complemento, None);
        assert_eq!(e.bairro.as_deref(), Some("CENTRO"));
        assert_eq!(e.codigo_municipio.as_deref(), Some("3511102"));
        assert_eq!(e.uf.as_deref(), Some("SP"));
        assert_eq!(e.cep.as_deref(), Some("15800000"));

        let inicio = NFSE.find("<enderNac>").expect("enderNac");
        let fim = NFSE.find("</enderNac>").expect("fim") + "</enderNac>".len();
        let sem = format!("{}{}", &NFSE[..inicio], &NFSE[fim..]);
        assert_eq!(endereco_do_emit(&sem), None);
        assert_eq!(endereco_do_emit("não é xml"), None);
    }

    #[test]
    fn formatos() {
        assert_eq!(cnpj("11222333000181"), "11.222.333/0001-81");
        assert_eq!(cpf("52998224725"), "529.982.247-25");
        assert_eq!(cep("15800000"), "15.800-000");
        assert_eq!(moeda("3248.00"), "R$ 3.248,00");
        assert_eq!(moeda("1234567.5"), "R$ 1.234.567,50");
        assert_eq!(moeda("0.07"), "R$ 0,07");
        assert_eq!(percentual("11.48"), "11,48%");
        assert_eq!(percentual("2"), "2,00%");
        assert_eq!(data_hora("2026-10-07T14:05:05-03:00"), "07/10/2026 14:05:05");
        assert_eq!(codigo_trib_nac("171901"), "17.19.01");
        assert_eq!(nbs("113022100"), "1.1302.21.00");
        assert_eq!(uf_do_ibge("3511102"), Some("SP"));
        assert_eq!(limitar("abcdef", 5), "ab...");
        assert_eq!(centavos("-1.50"), Some(-150));
        assert_eq!(centavos("7.6"), Some(760));
        assert_eq!(centavos("12"), Some(1200));
        assert_eq!(centavos("1.234"), None);
        assert_eq!(centavos("1,50"), None);
        assert_eq!(de_centavos(-4425), "R$ -44,25");
    }
}
