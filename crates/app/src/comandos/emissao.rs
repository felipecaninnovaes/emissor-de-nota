//! Pedido de emissão, prévia da DPS e emissão avulsa.

use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};
use tauri::State;

use nfse_core::Valor;
use nfse_core::modelo::{Ambiente, SituacaoSimples};
use nfse_db::servicos::AplicarRetencao;
use nfse_emissor::{ConectorSefin, Emissor, Origem, PedidoEmissao, ResultadoEmissao, SubstituirNota};

use super::comum::{R, emissor, exigir_cofre, texto, vazio_para_none};
use crate::Estado;

#[derive(Deserialize)]
pub struct PedidoDto {
    empresa_id: i64,
    tomador: Option<i64>,
    servico_id: i64,
    valor: Valor,
    descricao: Option<String>,
    /// `AAAA-MM`
    mes_referencia: Option<String>,
    #[serde(default)]
    obra: Option<nfse_core::modelo::Obra>,
    /// Município (IBGE) da prestação; vazio = o da empresa.
    #[serde(default)]
    local_prestacao: Option<String>,
    informacoes_complementares: Option<String>,
    /// Marcados na revisão; ausente = o cadastro do tomador.
    #[serde(default)]
    reter_federais: Option<bool>,
    #[serde(default)]
    reter_iss: Option<bool>,
    /// Reter mesmo sem passar de R$ 10,00 (outras notas do período, somadas, passam do limite).
    #[serde(default)]
    reter_irrf_ate_o_limite: bool,
    #[serde(default)]
    reter_contribuicoes_ate_o_limite: bool,
    /// Nota autorizada que esta substitui.
    #[serde(default)]
    substituir: Option<SubstituirDto>,
    /// Nota de locação 99.03: cópia do imóvel do cadastro, com os ajustes desta nota (spec 0007).
    #[serde(default)]
    imovel: Option<nfse_core::locacao::Imovel>,
    /// Nota de locação 99.04: os bens móveis digitados na nota.
    #[serde(default)]
    bens_moveis: Vec<nfse_core::locacao::BemMovel>,
    /// Beneficiário (spec 0009): CPF e nome como digitados; os dois vazios = sem beneficiário.
    #[serde(default)]
    beneficiario_cpf: Option<String>,
    #[serde(default)]
    beneficiario_nome: Option<String>,
    /// `AAAA-MM-DD`; vazio = a data da emissão.
    #[serde(default)]
    data_pagamento: Option<String>,
}

#[derive(Deserialize)]
pub struct SubstituirDto {
    nfse_id: i64,
    /// `cMotivo`: 01 a 05 ou 99.
    motivo: String,
    descricao_motivo: Option<String>,
}

impl PedidoDto {
    fn pedido(self) -> R<PedidoEmissao> {
        let mes_referencia = match vazio_para_none(self.mes_referencia) {
            Some(m) => Some(
                NaiveDate::parse_from_str(&format!("{m}-01"), "%Y-%m-%d").map_err(|_| "mês de referência inválido")?,
            ),
            None => None,
        };
        let data_pagamento = match vazio_para_none(self.data_pagamento) {
            Some(d) => Some(
                NaiveDate::parse_from_str(&d, "%Y-%m-%d").map_err(|_| "data_pagamento: data do pagamento inválida")?,
            ),
            None => None,
        };
        // Só um dos dois preenchido vai assim mesmo: `Emissor::validar` aponta o que falta no campo.
        let beneficiario = match (
            vazio_para_none(self.beneficiario_cpf),
            vazio_para_none(self.beneficiario_nome),
        ) {
            (None, None) => None,
            (cpf, nome) => Some(nfse_emissor::BeneficiarioPedido {
                cpf: cpf.unwrap_or_default(),
                nome: nome.unwrap_or_default(),
            }),
        };
        Ok(PedidoEmissao {
            empresa_id: self.empresa_id,
            tomador: self.tomador,
            servico_id: self.servico_id,
            valor: self.valor,
            descricao: vazio_para_none(self.descricao),
            mes_referencia,
            obra: self.obra,
            local_prestacao: vazio_para_none(self.local_prestacao),
            informacoes_complementares: vazio_para_none(self.informacoes_complementares),
            reter: nfse_emissor::ReterNota {
                federais: self.reter_federais,
                iss: self.reter_iss,
                irrf_ate_o_limite: self.reter_irrf_ate_o_limite,
                contribuicoes_ate_o_limite: self.reter_contribuicoes_ate_o_limite,
            },
            origem: Origem::Manual,
            substituir: self.substituir.map(|s| SubstituirNota {
                nfse_id: s.nfse_id,
                motivo: s.motivo,
                descricao_motivo: vazio_para_none(s.descricao_motivo),
            }),
            imovel: self.imovel,
            bens_moveis: self.bens_moveis,
            beneficiario,
            data_pagamento,
        })
    }
}

#[derive(Serialize)]
pub struct PreviaDto {
    ambiente: Ambiente,
    serie: String,
    prestador: String,
    tomador: Option<String>,
    /// Beneficiário que vai no `dest`: `NOME (CPF)`.
    beneficiario: Option<String>,
    descricao: String,
    valor: String,
    competencia: String,
    /// Retenções federais (IRRF + CP + CSLL/PIS/COFINS retidos), já em centavos formatados.
    retencao_federal: Option<String>,
    /// Valor da nota menos as retenções federais (o ISS retido não entra: a Sefin o calcula).
    valor_liquido: Option<String>,
    iss_retido: bool,
    /// ISS retido (só com a alíquota do ISS conhecida); já descontado de `valor_liquido`.
    iss_retido_valor: Option<String>,
    retencao_irrf: Option<String>,
    retencao_cp: Option<String>,
    /// CSLL e, quando retidos, PIS e COFINS (somados em `vRetCSLL`).
    retencao_csll: Option<String>,
    /// PIS e COFINS de apuração própria (`vPis` e `vCofins`), quando o serviço os calcula.
    pis_proprio: Option<String>,
    cofins_proprio: Option<String>,
    ibs_cbs: Option<IbsCbsPreviaDto>,
    /// Nota de locação de imóvel (99.03): o total da operação e a parte do locador (`valor`).
    locacao: Option<LocacaoPreviaDto>,
    /// XML da DPS como seria enviado, sem assinatura (número e hora são provisórios).
    xml: Option<String>,
    /// O serviço tem retenção que depende do tomador: a tela mostra as caixas "Reter nesta nota".
    retencao_condicional: bool,
    reter_federais: bool,
    reter_iss: bool,
    /// IRRF de até R$ 10,00, dispensado salvo escolha: a revisão oferece reter mesmo assim.
    irrf_dispensavel: Option<String>,
    /// PIS, COFINS e CSLL somados, de até R$ 10,00.
    contribuicoes_dispensaveis: Option<String>,
    reter_irrf_ate_o_limite: bool,
    reter_contribuicoes_ate_o_limite: bool,
    erros: Vec<String>,
    /// Alertas que não impedem a emissão (retenção possivelmente indevida).
    avisos: Vec<String>,
}

/// Valores da locação de imóvel na revisão (spec 0007, R4): `valor` é a parte do locador.
#[derive(Serialize)]
pub struct LocacaoPreviaDto {
    copropriedade: String,
    total_operacao: String,
    desconto_incondicionado_total: Option<String>,
    desconto_condicionado_total: Option<String>,
}

/// IBS/CBS da DPS: só os códigos que o emissor envia; as alíquotas e os valores são da Sefin.
#[derive(Serialize)]
pub struct IbsCbsPreviaDto {
    indicador_operacao: String,
    cst: String,
    classificacao_tributaria: String,
    /// Valor − ISS − PIS − COFINS, como a Sefin calcula a base; estimativa para conferência.
    base_estimada: String,
}

/// Avisos de retenção federal que parece indevida; o operador decide, nada é bloqueado.
fn avisos_retencao(simples: SituacaoSimples, f: &nfse_core::modelo::TributosFederais) -> Vec<String> {
    let mut avisos = Vec::new();
    let retem_csll = f.retencao_csll.is_some_and(|v| v.centesimos() > 0);
    let retem_federal = retem_csll
        || [f.retencao_irrf, f.retencao_cp]
            .into_iter()
            .flatten()
            .any(|v| v.centesimos() > 0);
    if simples != SituacaoSimples::NaoOptante && retem_federal {
        avisos.push(
            "A empresa é optante pelo Simples Nacional: em regra não sofre retenção federal. Confira antes de emitir."
                .into(),
        );
    }
    avisos
}

/// Monta a DPS do pedido como ela sairia agora e lista os erros que impedem a emissão: a mesma
/// conferência da emissão ([`Emissor::validar`](nfse_emissor::Emissor::validar)).
pub(crate) async fn validar_pedido(
    emissor: &Emissor<ConectorSefin>,
    pedido: &PedidoEmissao,
) -> R<(nfse_core::Dps, nfse_db::empresas::Empresa, Vec<String>)> {
    let v = emissor.validar(pedido).await.map_err(texto)?;
    let erros = v.erros();
    Ok((v.dps, v.empresa, erros))
}

/// Mostra como a DPS vai sair (descrição com o mês já aplicado) e os erros de validação, sem emitir.
#[tauri::command]
pub async fn previa_dps(estado: State<'_, Estado>, pedido: PedidoDto) -> R<PreviaDto> {
    let guarda = emissor!(estado);
    let emissor = guarda.as_ref().expect("verificado");
    let mut pedido = pedido.pedido()?;
    completar_mes(&estado, &mut pedido).await?;
    let (dps, empresa, erros) = validar_pedido(emissor, &pedido).await?;
    let servico = estado.banco()?.servico(pedido.servico_id).await.map_err(texto)?;
    let tomador = match pedido.tomador {
        Some(id) => Some(estado.banco()?.tomador(empresa.id, id).await.map_err(texto)?),
        None => None,
    };
    let t = &servico.tributacao;
    // Sem tomador não há quem retenha: as caixas "Reter nesta nota" não aparecem.
    let retencao_condicional = tomador.is_some()
        && (t.retencoes.aplicar != AplicarRetencao::Sempre || t.aplicar_retencao_iss != AplicarRetencao::Sempre);
    let f = &dps.valores.federais;
    // A mesma estimativa da prévia em PDF (spec 0006, R9).
    let estimados = nfse_emissor::valores::estimar(&dps.valores);
    let retido = estimados.retencoes_federais.centesimos();
    let valor_nota = dps.valores.servico;
    let iss_valor = estimados.iss_apurado;
    let iss_retido = dps.valores.issqn.retencao != nfse_core::modelo::RetencaoIssqn::NaoRetido;
    let iss_retido_valor = estimados.iss_retido;
    let (pis, cofins) = f
        .pis_cofins
        .as_ref()
        .map_or((None, None), |pc| (pc.valor_pis, pc.valor_cofins));
    let ibs_cbs = dps.ibs_cbs.as_ref().map(|i| IbsCbsPreviaDto {
        indicador_operacao: i.indicador_operacao.clone(),
        cst: i.cst.clone(),
        classificacao_tributaria: i.classificacao_tributaria.clone(),
        base_estimada: Valor::de_centesimos(
            valor_nota.centesimos()
                - [iss_valor, pis, cofins]
                    .into_iter()
                    .flatten()
                    .map(|v| v.centesimos())
                    .sum::<i64>(),
        )
        .to_string(),
    });
    let locacao = dps
        .ibs_cbs
        .as_ref()
        .and_then(|i| i.imovel.as_ref())
        .map(|im| LocacaoPreviaDto {
            copropriedade: im.locacao.copropriedade.to_string(),
            total_operacao: im.locacao.total_operacao.to_string(),
            desconto_incondicionado_total: im.locacao.desconto_incondicionado_total.map(|v| v.to_string()),
            desconto_condicionado_total: im.locacao.desconto_condicionado_total.map(|v| v.to_string()),
        });
    let xml = nfse_xml::gerar_dps(&dps).ok().map(|(xml, _)| xml);
    let formatado = |v: Option<Valor>| v.filter(|v| v.centesimos() > 0).map(|v| v.to_string());
    let (reter_federais, reter_iss) = pedido.reter.efetiva(tomador.as_ref());
    let mut avisos = avisos_retencao(empresa.regime.simples, f);
    let dispensaveis = nfse_emissor::retencoes_dispensaveis(
        &nfse_emissor::tributacao_da_nota(&servico, tomador.as_ref(), pedido.reter),
        valor_nota,
    );
    let reais = |v: Valor| v.to_string().replace('.', ",");
    if let Some(v) = dispensaveis.irrf.filter(|_| !pedido.reter.irrf_ate_o_limite) {
        avisos.push(format!(
            "IRRF de R$ {} não retido: retenção de até R$ 10,00 é dispensada.",
            reais(v)
        ));
    }
    if let Some(v) = dispensaveis
        .contribuicoes
        .filter(|_| !pedido.reter.contribuicoes_ate_o_limite)
    {
        avisos.push(format!(
            "PIS/COFINS/CSLL de R$ {} não retidos: retenção de até R$ 10,00 é dispensada.",
            reais(v)
        ));
    }
    Ok(PreviaDto {
        ambiente: dps.ambiente,
        serie: dps.serie,
        prestador: format!("{} ({})", empresa.nome, empresa.cnpj),
        tomador: dps.tomador.map(|t| t.nome),
        beneficiario: dps.destinatario.map(|d| format!("{} ({})", d.nome, d.cpf)),
        descricao: dps.servico.descricao,
        valor: dps.valores.servico.to_string(),
        competencia: dps.competencia.format("%d/%m/%Y").to_string(),
        retencao_federal: (retido > 0).then(|| estimados.retencoes_federais.to_string()),
        valor_liquido: (retido > 0 || iss_retido_valor.is_some()).then(|| estimados.liquido.to_string()),
        iss_retido,
        iss_retido_valor: formatado(iss_retido_valor),
        retencao_irrf: formatado(f.retencao_irrf),
        retencao_cp: formatado(f.retencao_cp),
        retencao_csll: formatado(f.retencao_csll),
        pis_proprio: formatado(pis),
        cofins_proprio: formatado(cofins),
        ibs_cbs,
        locacao,
        xml,
        retencao_condicional,
        reter_federais,
        reter_iss,
        irrf_dispensavel: dispensaveis.irrf.map(|v| v.to_string()),
        contribuicoes_dispensaveis: dispensaveis.contribuicoes.map(|v| v.to_string()),
        reter_irrf_ate_o_limite: pedido.reter.irrf_ate_o_limite,
        reter_contribuicoes_ate_o_limite: pedido.reter.contribuicoes_ate_o_limite,
        erros,
        avisos,
    })
}

/// Mês de referência que as telas sugerem: `atual` (padrão) ou `anterior` (para quem cobra o mês
/// que passou, como mensalidades). Só muda o texto da nota (`{mes_ref}`); a competência é a data da
/// emissão (ADR 0004).
const CHAVE_MES_PADRAO: &str = "mes_referencia_padrao";

async fn mes_padrao(estado: &Estado) -> R<&'static str> {
    let gravado = estado.banco()?.configuracao(CHAVE_MES_PADRAO).await.map_err(texto)?;
    Ok(if gravado.as_deref() == Some("anterior") {
        "anterior"
    } else {
        "atual"
    })
}

/// Mês de referência apagado na tela: vale o sugerido na configuração (e não o padrão da biblioteca).
async fn completar_mes(estado: &Estado, pedido: &mut PedidoEmissao) -> R<()> {
    if pedido.mes_referencia.is_none() {
        let hoje = nfse_emissor::agora_brasilia().date_naive();
        pedido.mes_referencia = Some(primeiro_dia(hoje, mes_padrao(estado).await? == "anterior"));
    }
    Ok(())
}

/// Dia 1 do mês de `data` ou, com `anterior`, do mês antes dele.
fn primeiro_dia(data: NaiveDate, anterior: bool) -> NaiveDate {
    let inicio = data.with_day(1).expect("dia 1 existe");
    if !anterior {
        return inicio;
    }
    inicio
        .pred_opt()
        .expect("data válida")
        .with_day(1)
        .expect("dia 1 existe")
}

#[tauri::command]
pub async fn obter_mes_padrao(estado: State<'_, Estado>) -> R<String> {
    exigir_cofre(&estado).await?;
    Ok(mes_padrao(&estado).await?.into())
}

#[tauri::command]
pub async fn definir_mes_padrao(estado: State<'_, Estado>, mes: String) -> R<()> {
    exigir_cofre(&estado).await?;
    if !matches!(mes.as_str(), "atual" | "anterior") {
        return Err("mês de referência padrão inválido (atual ou anterior)".into());
    }
    estado
        .banco()?
        .definir_configuracao(CHAVE_MES_PADRAO, &mes)
        .await
        .map_err(texto)
}

#[derive(Serialize)]
pub struct ResultadoDto {
    autorizada: bool,
    nfse_id: Option<i64>,
    numero: Option<String>,
    chave: Option<String>,
    avisos: Vec<String>,
    /// Quando incerta: o que aconteceu e a DPS a verificar na Sefin.
    motivo: Option<String>,
    dps_id: Option<i64>,
}

impl From<ResultadoEmissao> for ResultadoDto {
    fn from(r: ResultadoEmissao) -> Self {
        match r {
            ResultadoEmissao::Autorizada { nfse, avisos } => ResultadoDto {
                autorizada: true,
                nfse_id: Some(nfse.id),
                numero: nfse.numero,
                chave: Some(nfse.chave),
                avisos,
                motivo: None,
                dps_id: None,
            },
            ResultadoEmissao::Incerta { dps_id, motivo } => ResultadoDto {
                autorizada: false,
                nfse_id: None,
                numero: None,
                chave: None,
                avisos: vec![],
                motivo: Some(format!(
                    "{motivo}. A nota pode ter sido autorizada: o sistema consulta a Sefin antes de qualquer reenvio."
                )),
                dps_id: Some(dps_id),
            },
        }
    }
}

/// Converte o resultado e, se autorizada e o envio automático estiver ligado, manda o e-mail
/// (o resultado do envio entra nos avisos; falha no e-mail não desfaz a nota).
pub(crate) async fn concluir(emissor: &Emissor<ConectorSefin>, resultado: ResultadoEmissao) -> ResultadoDto {
    let nfse_id = match &resultado {
        ResultadoEmissao::Autorizada { nfse, .. } => Some(nfse.id),
        ResultadoEmissao::Incerta { .. } => None,
    };
    let mut dto = ResultadoDto::from(resultado);
    if let Some(id) = nfse_id
        && let Some(aviso) = emissor
            .enviar_email_apos_emissao(id, &nfse_emissor::email::CarteiroSmtp)
            .await
    {
        dto.avisos.push(aviso);
    }
    dto
}

#[tauri::command]
pub async fn emitir(estado: State<'_, Estado>, pedido: PedidoDto) -> R<ResultadoDto> {
    exigir_cofre(&estado).await?;
    let mut pedido = pedido.pedido()?;
    completar_mes(&estado, &mut pedido).await?;
    let guarda = emissor!(estado);
    let emissor = guarda.as_ref().expect("verificado");
    let resultado = emissor.emitir(&pedido).await.map_err(texto)?;
    Ok(concluir(emissor, resultado).await)
}

/// Nome sugerido no "salvar como" da prévia: `Previa-<CNPJ ou CPF do tomador>-<AAAA-MM-DD>.pdf`.
fn nome_sugerido(tomador: Option<&nfse_core::modelo::Documento>, dia: NaiveDate) -> String {
    use nfse_core::modelo::Documento;
    let documento = match tomador {
        Some(Documento::Cnpj(c)) => c.as_str(),
        Some(Documento::Cpf(c)) => c.as_str(),
        None => "sem-tomador",
    };
    format!("Previa-{documento}-{}.pdf", dia.format("%Y-%m-%d"))
}

#[derive(Serialize)]
pub struct PreviaPdfDto {
    caminho: String,
    /// O PDF foi gravado, mas não abriu no visualizador do sistema.
    aviso: Option<String>,
}

/// Gera a prévia da NFS-e em PDF (sem valor fiscal), pergunta onde gravar e abre o arquivo.
/// Não reserva número nem fala com a Sefin (spec 0006). `None` se o diálogo for cancelado.
#[tauri::command]
pub async fn gerar_previa_pdf(
    app: tauri::AppHandle,
    estado: State<'_, Estado>,
    pedido: PedidoDto,
) -> R<Option<PreviaPdfDto>> {
    let mut pedido = pedido.pedido()?;
    completar_mes(&estado, &mut pedido).await?;
    let gerada_em = nfse_emissor::agora_brasilia().naive_local();
    // O PDF sai antes do diálogo: com erro, nada é perguntado nem gravado. A guarda do emissor é
    // solta antes do diálogo, que espera o operador.
    let (pdf, tomador, pasta) = {
        let guarda = emissor!(estado);
        let emissor = guarda.as_ref().expect("verificado");
        let pdf = emissor.previa_pdf(&pedido, gerada_em).await.map_err(texto)?;
        let tomador = match pedido.tomador {
            Some(id) => Some(
                emissor
                    .banco()
                    .tomador(pedido.empresa_id, id)
                    .await
                    .map_err(texto)?
                    .tomador
                    .documento,
            ),
            None => None,
        };
        let pasta = emissor.pasta().map(|p| p.display().to_string()).unwrap_or_default();
        (pdf, tomador, pasta)
    };
    let nome = nome_sugerido(tomador.as_ref(), gerada_em.date());
    let extensoes = ["pdf".to_owned()];
    let Some(caminho) =
        super::dialogo::salvar_como(&app, "Salvar prévia da NFS-e", "PDF", &extensoes, &pasta, &nome).await?
    else {
        return Ok(None);
    };
    let destino = caminho.clone();
    tokio::task::spawn_blocking(move || nfse_emissor::arquivo::gravar(&destino, &pdf))
        .await
        .map_err(texto)?
        .map_err(|e| format!("{}: {e}", caminho.display()))?;
    let aviso = super::comum::abrir_no_sistema(&caminho)
        .err()
        .map(|e| format!("A prévia foi gravada, mas não abriu no visualizador: {e}"));
    Ok(Some(PreviaPdfDto {
        caminho: caminho.display().to_string(),
        aviso,
    }))
}

#[cfg(test)]
mod testes {
    use super::*;
    use nfse_core::modelo::TributosFederais;

    fn csll(centavos: i64) -> TributosFederais {
        TributosFederais {
            retencao_csll: Some(Valor::de_centesimos(centavos)),
            ..Default::default()
        }
    }

    #[test]
    fn pedido_leva_imovel_e_bens_moveis() {
        // R3, R6 (spec 0007): a tela envia a cópia do imóvel (com os ajustes da nota) e os bens.
        let json = r#"{
            "empresa_id": 1, "tomador": null, "servico_id": 2, "valor": "3000,00",
            "descricao": null, "mes_referencia": null, "informacoes_complementares": null,
            "imovel": { "id_cadastro": 5, "municipio": "3550308",
                "locacao": { "copropriedade": "50.00", "total_operacao": "3000,00",
                             "desconto_incondicionado_total": "100,00", "vencimento_original": "2026-12-10" },
                "unidades": [{ "identificacao": { "cib": "ABCD1234" },
                               "ajustes": [{ "tipo": "condominio", "valor": "520,00" }] }] },
            "bens_moveis": [{ "ncm": "84713012", "descricao": "Notebook", "quantidade": 2 }]
        }"#;
        let pedido = serde_json::from_str::<PedidoDto>(json).unwrap().pedido().unwrap();
        let imovel = pedido.imovel.unwrap();
        assert_eq!(imovel.id_cadastro, Some(5));
        assert_eq!(imovel.unidades[0].ajustes[0].valor.to_string(), "520.00");
        assert_eq!(
            imovel.locacao.vencimento_original,
            NaiveDate::from_ymd_opt(2026, 12, 10)
        );
        assert_eq!(pedido.bens_moveis.len(), 1);
        assert_eq!(pedido.bens_moveis[0].quantidade, 2);
    }

    #[test]
    fn pedido_leva_beneficiario_e_data_do_pagamento() {
        // Spec 0009 (R3, R7): os dois campos do beneficiário vazios = sem beneficiário.
        let base = r#""empresa_id": 1, "tomador": 3, "servico_id": 2, "valor": "180,00",
            "descricao": null, "mes_referencia": null, "informacoes_complementares": null"#;
        let pedido = |extra: &str| {
            serde_json::from_str::<PedidoDto>(&format!("{{{base}{extra}}}"))
                .unwrap()
                .pedido()
        };
        let p = pedido(
            r#", "beneficiario_cpf": "111.444.777-35", "beneficiario_nome": "JOAO", "data_pagamento": "2027-10-24""#,
        )
        .unwrap();
        assert_eq!(
            p.beneficiario,
            Some(nfse_emissor::BeneficiarioPedido {
                cpf: "111.444.777-35".into(),
                nome: "JOAO".into()
            })
        );
        assert_eq!(p.data_pagamento, NaiveDate::from_ymd_opt(2027, 10, 24));

        let vazio = pedido(r#", "beneficiario_cpf": " ", "beneficiario_nome": "", "data_pagamento": """#).unwrap();
        assert_eq!((vazio.beneficiario, vazio.data_pagamento), (None, None));
        // Só o nome: vai, e a validação aponta o CPF que falta.
        let so_nome = pedido(r#", "beneficiario_nome": "JOAO""#).unwrap();
        assert_eq!(so_nome.beneficiario.unwrap().cpf, "");
        assert!(pedido(r#", "data_pagamento": "24/10/2027""#).is_err());
    }

    #[test]
    fn primeiro_dia_do_mes_atual_ou_anterior() {
        let d = |a, m, dia| NaiveDate::from_ymd_opt(a, m, dia).unwrap();
        assert_eq!(primeiro_dia(d(2026, 10, 20), false), d(2026, 10, 1));
        assert_eq!(primeiro_dia(d(2026, 10, 20), true), d(2026, 9, 1));
        assert_eq!(primeiro_dia(d(2026, 1, 1), true), d(2025, 12, 1));
    }

    #[test]
    fn nome_sugerido() {
        use nfse_core::modelo::Documento;
        let dia = NaiveDate::from_ymd_opt(2026, 12, 2).unwrap();
        let cnpj = Documento::Cnpj(nfse_core::Cnpj::parse("12ABC34501DE35").unwrap());
        let cpf = Documento::Cpf(nfse_core::Cpf::parse("52998224725").unwrap());
        assert_eq!(
            super::nome_sugerido(Some(&cnpj), dia),
            "Previa-12ABC34501DE35-2026-12-02.pdf"
        );
        assert_eq!(
            super::nome_sugerido(Some(&cpf), dia),
            "Previa-52998224725-2026-12-02.pdf"
        );
        assert_eq!(super::nome_sugerido(None, dia), "Previa-sem-tomador-2026-12-02.pdf");
    }

    #[test]
    fn avisa_retencao_no_simples() {
        let f = csll(1_000);
        assert!(avisos_retencao(SituacaoSimples::NaoOptante, &f).is_empty());
        assert_eq!(avisos_retencao(SituacaoSimples::MeEpp, &f).len(), 1);
        assert_eq!(avisos_retencao(SituacaoSimples::Mei, &f).len(), 1);
        assert!(avisos_retencao(SituacaoSimples::Mei, &TributosFederais::default()).is_empty());
    }
}
