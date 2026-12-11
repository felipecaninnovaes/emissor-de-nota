//! Numeração e ciclo de vida da DPS.
//!
//! ```text
//! reservada ──envio──▶ enviando ──▶ autorizada ──▶ cancelada / substituida
//!     ▲                   │  └────▶ rejeitada ──(corrigir e reenviar)──▶ enviando
//!     │                   └───────▶ incerta (timeout)
//!     └──(consulta: Sefin não tem a NFS-e)── incerta ──(consulta: tem)──▶ autorizada
//! ```
//!
//! O número é reservado numa única instrução `UPDATE ... RETURNING`, então duas emissões
//! simultâneas nunca recebem o mesmo número. Pular número não é problema: a DPS não tem
//! inutilização. Reenviar uma DPS em situação `incerta` sem reconciliar é bloqueado.

use sha2::{Digest, Sha256};
use sqlx::Row;
use sqlx::sqlite::SqliteRow;

use nfse_core::modelo::{Ambiente, LeiauteDps};
use nfse_core::{Dps, DpsId, Valor};

use crate::empresas::{ambiente_de, ambiente_texto, empresa_em};
use crate::{Banco, ErroBanco, Resultado, agora, auditar_em, de_json, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SituacaoDps {
    Reservada,
    Enviando,
    Autorizada,
    Rejeitada,
    Incerta,
    Cancelada,
    Substituida,
    /// Encerrada pelo usuário sem prova da Sefin (ADR 0020): sai da verificação, mas o número não volta.
    Encerrada,
}

impl SituacaoDps {
    pub fn como_texto(self) -> &'static str {
        match self {
            SituacaoDps::Reservada => "reservada",
            SituacaoDps::Enviando => "enviando",
            SituacaoDps::Autorizada => "autorizada",
            SituacaoDps::Rejeitada => "rejeitada",
            SituacaoDps::Incerta => "incerta",
            SituacaoDps::Cancelada => "cancelada",
            SituacaoDps::Substituida => "substituida",
            SituacaoDps::Encerrada => "encerrada",
        }
    }
}

impl std::str::FromStr for SituacaoDps {
    type Err = ErroBanco;

    fn from_str(s: &str) -> Resultado<Self> {
        Ok(match s {
            "reservada" => SituacaoDps::Reservada,
            "enviando" => SituacaoDps::Enviando,
            "autorizada" => SituacaoDps::Autorizada,
            "rejeitada" => SituacaoDps::Rejeitada,
            "incerta" => SituacaoDps::Incerta,
            "cancelada" => SituacaoDps::Cancelada,
            "substituida" => SituacaoDps::Substituida,
            "encerrada" => SituacaoDps::Encerrada,
            outro => return Err(ErroBanco::DadoInvalido(format!("situação da DPS {outro:?}"))),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistroDps {
    pub id: i64,
    pub empresa_id: i64,
    pub ambiente: Ambiente,
    pub serie: String,
    pub numero: u64,
    pub id_dps: String,
    pub situacao: SituacaoDps,
    pub xml_assinado: Option<String>,
    pub tentativas: i64,
    pub ultimo_erro: Option<String>,
    /// Último envio à Sefin (RFC 3339, UTC); `None` se nunca enviada ou gravada antes da migração 0007.
    pub enviado_em: Option<String>,
    /// Chave da NFS-e que a Sefin devolveu como autorizada, quando a nota não chegou a ser gravada
    /// ([`Banco::registrar_autorizada_nao_gravada`]). É a prova de que a nota existe: a reconciliação
    /// busca a NFS-e por ela e nunca libera a DPS para reenvio.
    pub chave_recebida: Option<String>,
}

/// Dados da NFS-e autorizada a gravar (o XML é guardado exatamente como veio).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NfseRecebida {
    pub chave: String,
    pub numero: Option<String>,
    pub xml: String,
    pub valor_servico: Valor,
    pub competencia: chrono::NaiveDate,
}

/// Linha da lista de notas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResumoNota {
    pub dps_id: i64,
    pub serie: String,
    pub numero_dps: u64,
    pub situacao: SituacaoDps,
    pub ultimo_erro: Option<String>,
    pub criada_em: String,
    pub nfse_id: Option<i64>,
    pub chave: Option<String>,
    pub numero_nfse: Option<String>,
    pub valor: Option<Valor>,
    pub competencia: Option<String>,
    pub tomador: Option<String>,
    pub descricao: Option<String>,
    /// Último envio por e-mail que deu certo.
    pub email_enviado_em: Option<String>,
    /// Data do pagamento (Receita Saúde): a informada ou, sem ela, a da emissão.
    pub data_pagamento: Option<chrono::NaiveDate>,
    /// `agora()` da última exportação para o Receita Saúde.
    pub receita_saude_exportada_em: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NfseGravada {
    pub id: i64,
    pub dps_id: i64,
    pub chave: String,
    pub numero: Option<String>,
    pub xml: String,
    pub xml_sha256: String,
}

/// Tamanho máximo, em caracteres, da resposta da Sefin guardada para diagnóstico.
const LIMITE_RESPOSTA_SEFIN: usize = 20_000;

const SELECT_DPS: &str = "SELECT id, empresa_id, ambiente, serie, numero, id_dps, situacao, xml_assinado, tentativas, ultimo_erro, enviado_em, chave_recebida FROM dps";

fn dps_de(r: &SqliteRow) -> Resultado<RegistroDps> {
    Ok(RegistroDps {
        id: r.get(0),
        empresa_id: r.get(1),
        ambiente: ambiente_de(r.get(2))?,
        serie: r.get(3),
        numero: r.get::<i64, _>(4) as u64,
        id_dps: r.get(5),
        situacao: r.get::<&str, _>(6).parse::<SituacaoDps>()?,
        xml_assinado: r.get(7),
        tentativas: r.get(8),
        ultimo_erro: r.get(9),
        enviado_em: r.get(10),
        chave_recebida: r.get(11),
    })
}

pub fn sha256_hex(dados: &[u8]) -> String {
    hex::encode(Sha256::digest(dados))
}

impl Banco {
    /// Reserva o próximo número da série da empresa no ambiente configurado e cria a DPS.
    pub async fn reservar_dps(&self, empresa_id: i64) -> Resultado<RegistroDps> {
        // A empresa é lida na transação da reserva: uma troca de ambiente ou série não entra no meio.
        let mut tx = self.transacao().await?;
        let empresa = empresa_em(&mut tx, empresa_id).await?;
        if empresa.conferir_numeracao {
            return Err(ErroBanco::Regra(
                "a numeração desta empresa precisa ser conferida (empresa importada de outra máquina ou banco \
                 restaurado de um backup): use Empresas → Numeração / IM → Consultar na Sefin antes de emitir"
                    .into(),
            ));
        }
        let ambiente = ambiente_texto(empresa.ambiente);
        sqlx::query("INSERT INTO numeracao (empresa_id, ambiente, serie, proximo_numero) VALUES (?, ?, ?, 1) ON CONFLICT DO NOTHING")
            .bind(empresa_id)
            .bind(ambiente)
            .bind(&empresa.serie)
            .execute(&mut *tx)
            .await?;
        let numero: i64 = sqlx::query(
            "UPDATE numeracao SET proximo_numero = proximo_numero + 1
             WHERE empresa_id = ? AND ambiente = ? AND serie = ? RETURNING proximo_numero - 1",
        )
        .bind(empresa_id)
        .bind(ambiente)
        .bind(&empresa.serie)
        .fetch_one(&mut *tx)
        .await?
        .get(0);
        let inscricao = nfse_core::Inscricao::Cnpj(empresa.cnpj.clone());
        let id_dps = DpsId::novo(&empresa.municipio_emissor, &inscricao, &empresa.serie, numero as u64)
            .map_err(|e| ErroBanco::Regra(e.to_string()))?;
        // Versão do leiaute escolhido para o ambiente, o mesmo que o emissor usa para gerar a DPS.
        let leiaute: Option<String> = sqlx::query_scalar("SELECT valor FROM configuracao WHERE chave = ?")
            .bind(crate::chave_leiaute(empresa.ambiente))
            .fetch_optional(&mut *tx)
            .await?;
        let leiaute = leiaute
            .and_then(|c| LeiauteDps::do_codigo(&c))
            .unwrap_or_else(|| LeiauteDps::padrao(empresa.ambiente));
        let agora = agora();
        let id: i64 = sqlx::query(
            "INSERT INTO dps (empresa_id, ambiente, serie, numero, id_dps, situacao, versao_leiaute, criado_em, atualizado_em)
             VALUES (?, ?, ?, ?, ?, 'reservada', ?, ?, ?) RETURNING id",
        )
        .bind(empresa_id)
        .bind(ambiente)
        .bind(&empresa.serie)
        .bind(numero)
        .bind(id_dps.as_str())
        .bind(leiaute.versao())
        .bind(&agora)
        .bind(&agora)
        .fetch_one(&mut *tx)
        .await?
        .get(0);
        tx.commit().await?;
        self.dps(id).await
    }

    /// Próximo número que será reservado na série (1 se a série ainda não foi usada).
    pub async fn proximo_numero(&self, empresa_id: i64, ambiente: Ambiente, serie: &str) -> Resultado<u64> {
        let proximo: Option<i64> =
            sqlx::query("SELECT proximo_numero FROM numeracao WHERE empresa_id = ? AND ambiente = ? AND serie = ?")
                .bind(empresa_id)
                .bind(ambiente_texto(ambiente))
                .bind(serie)
                .fetch_optional(self.pool())
                .await?
                .map(|r| r.get(0));
        Ok(proximo.unwrap_or(1) as u64)
    }

    /// Ajusta o próximo número (ex.: continuar de onde outro emissor parou na mesma série).
    /// Não deixa voltar para um número já usado por este sistema.
    pub async fn definir_proximo_numero(
        &self,
        empresa_id: i64,
        ambiente: Ambiente,
        serie: &str,
        proximo: u64,
    ) -> Resultado<()> {
        let ambiente = ambiente_texto(ambiente);
        if proximo == 0 || proximo > 999_999_999_999_999 {
            return Err(ErroBanco::Regra("número da DPS fora da faixa".into()));
        }
        // Conferência e ajuste na mesma transação: uma reserva não entra entre os dois.
        let mut tx = self.transacao().await?;
        let maior: Option<i64> =
            sqlx::query("SELECT MAX(numero) FROM dps WHERE empresa_id = ? AND ambiente = ? AND serie = ?")
                .bind(empresa_id)
                .bind(ambiente)
                .bind(serie)
                .fetch_one(&mut *tx)
                .await?
                .get(0);
        if let Some(maior) = maior.filter(|m| proximo as i64 <= *m) {
            return Err(ErroBanco::Regra(format!(
                "o número {maior} da série {serie} já foi usado; o próximo deve ser maior"
            )));
        }
        sqlx::query(
            "INSERT INTO numeracao (empresa_id, ambiente, serie, proximo_numero) VALUES (?, ?, ?, ?)
             ON CONFLICT (empresa_id, ambiente, serie) DO UPDATE SET proximo_numero = excluded.proximo_numero",
        )
        .bind(empresa_id)
        .bind(ambiente)
        .bind(serie)
        .bind(proximo as i64)
        .execute(&mut *tx)
        .await?;
        auditar_em(
            &mut tx,
            "numeracao_ajustada",
            empresa_id,
            &format!("série {serie}: próximo {proximo}"),
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// A numeração da empresa foi conferida na Sefin: libera a reserva de número da empresa importada.
    pub async fn marcar_numeracao_conferida(&self, empresa_id: i64) -> Resultado<()> {
        let mut tx = self.transacao().await?;
        let marcada = sqlx::query("UPDATE empresa SET conferir_numeracao = 0 WHERE id = ? AND conferir_numeracao = 1")
            .bind(empresa_id)
            .execute(&mut *tx)
            .await?
            .rows_affected();
        if marcada > 0 {
            auditar_em(&mut tx, "numeracao_conferida", empresa_id, "consulta na Sefin").await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// Depois de restaurar um backup, a numeração gravada pode estar atrás da Sefin (notas emitidas
    /// depois do backup): todas as empresas passam a exigir a conferência antes da próxima reserva.
    pub async fn exigir_conferencia_de_numeracao(&self) -> Resultado<()> {
        let mut tx = self.transacao().await?;
        sqlx::query("UPDATE empresa SET conferir_numeracao = 1")
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        self.auditar("numeracao_a_conferir", None, Some("banco restaurado de backup"))
            .await
    }

    pub async fn dps(&self, id: i64) -> Resultado<RegistroDps> {
        let linha = sqlx::query(&format!("{SELECT_DPS} WHERE id = ?"))
            .bind(id)
            .fetch_optional(self.pool())
            .await?
            .ok_or(ErroBanco::NaoEncontrado("DPS"))?;
        dps_de(&linha)
    }

    /// Guarda a resposta da Sefin à tentativa atual (limitada, só para diagnóstico).
    pub async fn guardar_resposta_sefin(&self, dps_id: i64, resposta: &str) -> Resultado<()> {
        let resposta: String = resposta.chars().take(LIMITE_RESPOSTA_SEFIN).collect();
        sqlx::query("UPDATE dps SET resposta_sefin = ?1 WHERE id = ?2")
            .bind(resposta)
            .bind(dps_id)
            .execute(self.pool())
            .await?;
        Ok(())
    }

    /// Resposta da Sefin guardada por [`Banco::guardar_resposta_sefin`], se houver.
    pub async fn resposta_sefin(&self, dps_id: i64) -> Resultado<Option<String>> {
        Ok(sqlx::query("SELECT resposta_sefin FROM dps WHERE id = ?")
            .bind(dps_id)
            .fetch_optional(self.pool())
            .await?
            .ok_or(ErroBanco::NaoEncontrado("DPS"))?
            .get(0))
    }

    /// Modelo da DPS como foi enviado (`None` se nunca chegou a ser enviada).
    pub async fn modelo_dps(&self, id: i64) -> Resultado<Option<Dps>> {
        let json: Option<String> = sqlx::query("SELECT modelo_json FROM dps WHERE id = ?")
            .bind(id)
            .fetch_optional(self.pool())
            .await?
            .ok_or(ErroBanco::NaoEncontrado("DPS"))?
            .get(0);
        json.map(|j| de_json(&j, "modelo da DPS")).transpose()
    }

    /// DPS que ficaram sem desfecho (queda durante o envio ou timeout): reconciliar ao iniciar.
    pub async fn dps_pendentes(&self) -> Resultado<Vec<RegistroDps>> {
        sqlx::query(&format!(
            "{SELECT_DPS} WHERE situacao IN ('enviando', 'incerta') ORDER BY id"
        ))
        .fetch_all(self.pool())
        .await?
        .iter()
        .map(dps_de)
        .collect()
    }

    async fn mudar_situacao(
        &self,
        dps_id: i64,
        de: &[SituacaoDps],
        para: SituacaoDps,
        erro: Option<&str>,
    ) -> Resultado<()> {
        let lista = de
            .iter()
            .map(|s| format!("'{}'", s.como_texto()))
            .collect::<Vec<_>>()
            .join(",");
        let afetadas = sqlx::query(&format!(
            "UPDATE dps SET situacao = ?, ultimo_erro = COALESCE(?, ultimo_erro), atualizado_em = ?
             WHERE id = ? AND situacao IN ({lista})"
        ))
        .bind(para.como_texto())
        .bind(erro)
        .bind(agora())
        .bind(dps_id)
        .execute(self.pool())
        .await?
        .rows_affected();
        if afetadas == 0 {
            let atual = self.dps(dps_id).await?.situacao;
            return Err(ErroBanco::Regra(format!(
                "DPS em situação \"{}\" não pode passar para \"{}\"",
                atual.como_texto(),
                para.como_texto()
            )));
        }
        Ok(())
    }

    /// Grava o XML assinado e marca como `enviando` antes de chamar a Sefin. Se o programa cair
    /// depois daqui, a DPS aparece em [`Banco::dps_pendentes`] e é reconciliada. Só uma DPS
    /// `reservada` é enviada: a rejeitada ou liberada pela reconciliação não volta à Sefin (a nova
    /// tentativa reserva outro número).
    pub async fn registrar_envio(&self, dps_id: i64, modelo: &Dps, xml_assinado: &str) -> Resultado<()> {
        let registro = self.dps(dps_id).await?;
        if modelo.id().ok().as_ref().map(DpsId::as_str) != Some(registro.id_dps.as_str()) {
            return Err(ErroBanco::Regra(
                "o modelo não corresponde ao Id reservado da DPS".into(),
            ));
        }
        let afetadas = sqlx::query(
            "UPDATE dps SET situacao = 'enviando', modelo_json = ?1, xml_assinado = ?2, tentativas = tentativas + 1,
                 atualizado_em = ?3, enviado_em = ?3, resposta_sefin = NULL
             WHERE id = ?4 AND situacao = 'reservada'",
        )
        .bind(json(modelo))
        .bind(xml_assinado)
        .bind(agora())
        .bind(dps_id)
        .execute(self.pool())
        .await?
        .rows_affected();
        if afetadas == 0 {
            return Err(ErroBanco::Regra(format!(
                "DPS em situação \"{}\" não pode ser enviada{}",
                registro.situacao.como_texto(),
                if registro.situacao == SituacaoDps::Incerta {
                    " antes da reconciliação"
                } else {
                    ""
                }
            )));
        }
        Ok(())
    }

    /// Guarda o serviço do cadastro usado na DPS, para copiar ou refazer a nota com o mesmo serviço
    /// (vários serviços podem ter o mesmo código, como um com e outro sem retenção).
    pub async fn registrar_servico_da_dps(&self, dps_id: i64, servico_id: i64) -> Resultado<()> {
        sqlx::query("UPDATE dps SET servico_id = ? WHERE id = ?")
            .bind(servico_id)
            .bind(dps_id)
            .execute(self.pool())
            .await?;
        Ok(())
    }

    /// Serviço do cadastro usado na DPS; `None` na DPS emitida antes de o emissor guardá-lo.
    pub async fn servico_da_dps(&self, dps_id: i64) -> Resultado<Option<i64>> {
        Ok(sqlx::query("SELECT servico_id FROM dps WHERE id = ?")
            .bind(dps_id)
            .fetch_optional(self.pool())
            .await?
            .ok_or(ErroBanco::NaoEncontrado("DPS"))?
            .get(0))
    }

    pub async fn registrar_rejeicao(&self, dps_id: i64, erro: &str) -> Resultado<()> {
        self.mudar_situacao(
            dps_id,
            &[SituacaoDps::Reservada, SituacaoDps::Enviando],
            SituacaoDps::Rejeitada,
            Some(erro),
        )
        .await
    }

    pub async fn registrar_incerta(&self, dps_id: i64, erro: &str) -> Resultado<()> {
        self.mudar_situacao(
            dps_id,
            &[SituacaoDps::Enviando, SituacaoDps::Incerta],
            SituacaoDps::Incerta,
            Some(erro),
        )
        .await
    }

    /// A Sefin autorizou a NFS-e `chave`, mas ela não foi gravada (XML ilegível, falha do banco): a
    /// DPS fica `incerta` com a chave guardada, para a reconciliação buscar a nota por ela.
    pub async fn registrar_autorizada_nao_gravada(&self, dps_id: i64, chave: &str, erro: &str) -> Resultado<()> {
        let afetadas = sqlx::query(
            "UPDATE dps SET situacao = 'incerta', chave_recebida = ?, ultimo_erro = ?, atualizado_em = ?
             WHERE id = ? AND situacao IN ('enviando', 'incerta')",
        )
        .bind(chave)
        .bind(erro)
        .bind(agora())
        .bind(dps_id)
        .execute(self.pool())
        .await?
        .rows_affected();
        if afetadas == 0 {
            return Err(ErroBanco::Regra(format!(
                "DPS em situação \"{}\" não pode ficar incerta",
                self.dps(dps_id).await?.situacao.como_texto()
            )));
        }
        Ok(())
    }

    /// Reconciliação concluiu que a Sefin não gerou NFS-e: a DPS fica `rejeitada`, e o número, livre
    /// de pendência (a nova tentativa reserva outro). Recusa a DPS com chave recebida: essa nota existe.
    pub async fn liberar_para_reenvio(&self, dps_id: i64) -> Resultado<()> {
        let afetadas = sqlx::query(
            "UPDATE dps SET situacao = 'rejeitada', atualizado_em = ?
             WHERE id = ? AND situacao IN ('enviando', 'incerta') AND chave_recebida IS NULL",
        )
        .bind(agora())
        .bind(dps_id)
        .execute(self.pool())
        .await?
        .rows_affected();
        if afetadas == 0 {
            let dps = self.dps(dps_id).await?;
            return Err(ErroBanco::Regra(match dps.chave_recebida {
                Some(chave) => format!("a Sefin já autorizou a NFS-e {chave} para esta DPS; ela não pode ser liberada"),
                None => format!(
                    "DPS em situação \"{}\" não pode ser liberada",
                    dps.situacao.como_texto()
                ),
            }));
        }
        Ok(())
    }

    /// O usuário encerra a DPS sem prova da Sefin (ADR 0020): ela sai das pendentes, mas não é liberada
    /// (o número, o mês da recorrência e a linha da planilha continuam ocupados) e ainda pode ser
    /// verificada. Audita na mesma transação. A janela de reconciliação do `enviando` é conferida no
    /// emissor. Recusa a DPS com chave recebida: essa nota existe e deve ser buscada pela chave.
    pub async fn encerrar_sem_verificar(&self, dps_id: i64) -> Resultado<()> {
        let mut tx = self.transacao().await?;
        let Some(linha) = sqlx::query(
            "UPDATE dps SET situacao = 'encerrada', atualizado_em = ?
             WHERE id = ? AND situacao IN ('enviando', 'incerta') AND chave_recebida IS NULL
             RETURNING empresa_id, id_dps",
        )
        .bind(agora())
        .bind(dps_id)
        .fetch_optional(&mut *tx)
        .await?
        else {
            drop(tx);
            let dps = self.dps(dps_id).await?;
            return Err(ErroBanco::Regra(match dps.chave_recebida {
                Some(chave) => {
                    format!("a Sefin já autorizou a NFS-e {chave} para esta DPS; use \"Verificar\" para buscá-la")
                }
                None => format!(
                    "DPS em situação \"{}\" não pode ser encerrada",
                    dps.situacao.como_texto()
                ),
            }));
        };
        let empresa_id: i64 = linha.get(0);
        let id_dps: String = linha.get(1);
        auditar_em(&mut tx, "dps_encerrada_sem_verificar", empresa_id, &id_dps).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Grava a NFS-e, marca a DPS como autorizada e audita, na mesma transação: depois do commit
    /// nada mais pode falhar (a nota já existe na Sefin). Se a DPS substitui outra nota (`subst`),
    /// a original passa a `substituida` na mesma transação: a Sefin a cancela ao autorizar esta.
    pub async fn registrar_autorizacao(&self, dps_id: i64, nfse: &NfseRecebida) -> Resultado<NfseGravada> {
        let mut tx = self.transacao().await?;
        let agora = agora();
        let linha = sqlx::query(
            "UPDATE dps SET situacao = 'autorizada', ultimo_erro = NULL, atualizado_em = ?
             WHERE id = ? AND situacao IN ('enviando', 'incerta', 'encerrada') RETURNING empresa_id, modelo_json",
        )
        .bind(&agora)
        .bind(dps_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| ErroBanco::Regra("a DPS não estava aguardando autorização".into()))?;
        let empresa_id: i64 = linha.get(0);
        let substituida = linha
            .get::<Option<String>, _>(1)
            .and_then(|j| serde_json::from_str::<Dps>(&j).ok())
            .and_then(|m| m.substituicao)
            .map(|s| s.chave_substituida);
        if let Some(chave) = &substituida {
            let marcada = sqlx::query(
                "UPDATE dps SET situacao = 'substituida', atualizado_em = ?
                 WHERE situacao = 'autorizada' AND id = (SELECT dps_id FROM nfse WHERE chave = ?)",
            )
            .bind(&agora)
            .bind(chave)
            .execute(&mut *tx)
            .await?
            .rows_affected();
            if marcada > 0 {
                auditar_em(&mut tx, "nfse_substituida", empresa_id, chave).await?;
            }
        }
        let sha = sha256_hex(nfse.xml.as_bytes());
        let id: i64 = sqlx::query(
            "INSERT INTO nfse (dps_id, chave, numero, xml, xml_sha256, valor_servico, competencia, autorizada_em)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?) RETURNING id",
        )
        .bind(dps_id)
        .bind(&nfse.chave)
        .bind(&nfse.numero)
        .bind(&nfse.xml)
        .bind(&sha)
        .bind(nfse.valor_servico.centesimos())
        .bind(nfse.competencia.format("%Y-%m-%d").to_string())
        .bind(&agora)
        .fetch_one(&mut *tx)
        .await?
        .get(0);
        auditar_em(&mut tx, "nfse_autorizada", empresa_id, &nfse.chave).await?;
        tx.commit().await?;
        Ok(NfseGravada {
            id,
            dps_id,
            chave: nfse.chave.clone(),
            numero: nfse.numero.clone(),
            xml: nfse.xml.clone(),
            xml_sha256: sha,
        })
    }

    pub async fn nfse(&self, id: i64) -> Resultado<NfseGravada> {
        let r = sqlx::query("SELECT id, dps_id, chave, numero, xml, xml_sha256 FROM nfse WHERE id = ?")
            .bind(id)
            .fetch_optional(self.pool())
            .await?
            .ok_or(ErroBanco::NaoEncontrado("NFS-e"))?;
        let gravada = NfseGravada {
            id: r.get(0),
            dps_id: r.get(1),
            chave: r.get(2),
            numero: r.get(3),
            xml: r.get(4),
            xml_sha256: r.get(5),
        };
        // Integridade: o documento fiscal não pode ter sido alterado no banco.
        if sha256_hex(gravada.xml.as_bytes()) != gravada.xml_sha256 {
            return Err(ErroBanco::DadoInvalido(format!(
                "XML da NFS-e {} alterado (hash não confere)",
                gravada.chave
            )));
        }
        Ok(gravada)
    }

    /// Última NFS-e autorizada (e não cancelada nem substituída) da empresa no ambiente. A prévia
    /// tira dela o endereço do prestador, que a Sefin preenche pelo CNC.
    pub async fn ultima_nfse_autorizada(&self, empresa_id: i64, ambiente: Ambiente) -> Resultado<Option<NfseGravada>> {
        let id: Option<i64> = sqlx::query(
            "SELECT nfse.id FROM nfse JOIN dps ON dps.id = nfse.dps_id
             WHERE dps.empresa_id = ? AND dps.ambiente = ? AND dps.situacao = 'autorizada'
             ORDER BY nfse.id DESC LIMIT 1",
        )
        .bind(empresa_id)
        .bind(ambiente_texto(ambiente))
        .fetch_optional(self.pool())
        .await?
        .map(|r| r.get(0));
        match id {
            Some(id) => Ok(Some(self.nfse(id).await?)),
            None => Ok(None),
        }
    }

    /// Id da NFS-e gravada com esta chave de acesso.
    pub async fn nfse_id_por_chave(&self, chave: &str) -> Resultado<Option<i64>> {
        Ok(sqlx::query("SELECT id FROM nfse WHERE chave = ?")
            .bind(chave)
            .fetch_optional(self.pool())
            .await?
            .map(|r| r.get(0)))
    }

    /// DPS ainda sem resposta definitiva (reservada, enviando, incerta ou encerrada sem verificar)
    /// que substitui a nota desta chave: outra substituta só depois de resolver esta, senão as duas
    /// poderiam sair.
    pub async fn substituta_em_andamento(&self, chave: &str) -> Resultado<Option<i64>> {
        Ok(sqlx::query(
            "SELECT id FROM dps
             WHERE situacao IN ('reservada', 'enviando', 'incerta', 'encerrada')
               AND json_extract(modelo_json, '$.substituicao.chave_substituida') = ?
             LIMIT 1",
        )
        .bind(chave)
        .fetch_optional(self.pool())
        .await?
        .map(|r| r.get(0)))
    }

    /// Notas da empresa (DPS e, quando autorizada, a NFS-e), mais recentes primeiro.
    /// `mes` no formato `AAAA-MM` filtra pela competência (ou pela data de criação da DPS sem nota).
    pub async fn listar_notas(&self, empresa_id: i64, mes: Option<&str>) -> Resultado<Vec<ResumoNota>> {
        let linhas = sqlx::query(&format!(
            "SELECT d.id, d.serie, d.numero, d.situacao, d.ultimo_erro, d.modelo_json, d.criado_em,
                    n.id, n.chave, n.numero, n.valor_servico, n.competencia,
                    (SELECT MAX(criado_em) FROM envio_email WHERE nfse_id = n.id AND erro IS NULL),
                    {}, d.receita_saude_exportada_em
             FROM dps d LEFT JOIN nfse n ON n.dps_id = d.id
             WHERE d.empresa_id = ? AND d.situacao <> 'reservada'
               AND (? IS NULL OR COALESCE(n.competencia, substr(d.criado_em, 1, 10)) LIKE ? || '%')
             ORDER BY d.id DESC LIMIT 500",
            crate::receita_saude::DATA_PAGAMENTO
        ))
        .bind(empresa_id)
        .bind(mes)
        .bind(mes)
        .fetch_all(self.pool())
        .await?;
        linhas
            .iter()
            .map(|r| {
                let modelo: Option<Dps> = r
                    .get::<Option<String>, _>(5)
                    .and_then(|j| serde_json::from_str(&j).ok());
                Ok(ResumoNota {
                    dps_id: r.get(0),
                    serie: r.get(1),
                    numero_dps: r.get::<i64, _>(2) as u64,
                    situacao: r.get::<&str, _>(3).parse::<SituacaoDps>()?,
                    ultimo_erro: r.get(4),
                    criada_em: r.get(6),
                    nfse_id: r.get(7),
                    chave: r.get(8),
                    numero_nfse: r.get(9),
                    valor: r
                        .get::<Option<i64>, _>(10)
                        .map(Valor::de_centesimos)
                        .or_else(|| modelo.as_ref().map(|m| m.valores.servico)),
                    competencia: r.get(11),
                    email_enviado_em: r.get(12),
                    // Data ilegível não derruba a lista: a nota só fica sem data na tela.
                    data_pagamento: crate::receita_saude::data_de(r.get(13)).unwrap_or_default(),
                    receita_saude_exportada_em: r.get(14),
                    tomador: modelo.as_ref().and_then(|m| m.tomador.as_ref()).map(|t| t.nome.clone()),
                    descricao: modelo.map(|m| m.servico.descricao),
                })
            })
            .collect()
    }

    /// Registra o evento de cancelamento homologado e marca a DPS como cancelada, na mesma transação.
    pub async fn registrar_cancelamento(&self, nfse_id: i64, xml_evento: &str) -> Resultado<()> {
        let nfse = self.nfse(nfse_id).await?;
        let mut tx = self.transacao().await?;
        let agora = agora();
        let Some(linha) = sqlx::query(
            "UPDATE dps SET situacao = 'cancelada', atualizado_em = ?
             WHERE id = ? AND situacao = 'autorizada' RETURNING empresa_id",
        )
        .bind(&agora)
        .bind(nfse.dps_id)
        .fetch_optional(&mut *tx)
        .await?
        else {
            let atual = self.dps(nfse.dps_id).await?.situacao;
            return Err(ErroBanco::Regra(format!(
                "DPS em situação \"{}\" não pode passar para \"cancelada\"",
                atual.como_texto()
            )));
        };
        let empresa_id: i64 = linha.get(0);
        sqlx::query("INSERT INTO evento (nfse_id, tipo, xml, criado_em) VALUES (?, 'cancelamento', ?, ?)")
            .bind(nfse_id)
            .bind(xml_evento)
            .bind(&agora)
            .execute(&mut *tx)
            .await?;
        auditar_em(&mut tx, "nfse_cancelada", empresa_id, &nfse.chave).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Ao abrir o sistema: DPS que ficaram `reservada` (o programa caiu, ou a geração ou a assinatura
    /// falharam, entre a reserva e o envio) nunca chegaram à Sefin. Passam a `rejeitada` para não
    /// bloquear a recorrência ou a linha da planilha. Devolve quantas foram liberadas.
    pub async fn liberar_reservadas(&self) -> Resultado<u64> {
        Ok(sqlx::query(
            "UPDATE dps SET situacao = 'rejeitada', atualizado_em = ?,
                 ultimo_erro = COALESCE(ultimo_erro, 'não enviada: o programa foi fechado antes do envio')
             WHERE situacao = 'reservada'",
        )
        .bind(agora())
        .execute(self.pool())
        .await?
        .rows_affected())
    }
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;
    use crate::empresas::testes::banco_com_empresa;

    pub(crate) fn modelo_para(registro: &RegistroDps) -> Dps {
        let mut dps: Dps = serde_json::from_str(include_str!("../../../exemplos/dps-exemplo.json")).unwrap();
        dps.serie = registro.serie.clone();
        dps.numero = registro.numero;
        dps
    }

    pub(crate) fn nfse_recebida() -> NfseRecebida {
        NfseRecebida {
            chave: "35111022211222333000181000000000000126101234567890".into(),
            numero: Some("1".into()),
            xml: "<NFSe>...</NFSe>".into(),
            valor_servico: Valor::parse("1500").unwrap(),
            competencia: chrono::NaiveDate::from_ymd_opt(2026, 10, 16).unwrap(),
        }
    }

    #[tokio::test]
    async fn ultima_nfse_autorizada_por_empresa_e_ambiente() {
        let (banco, _, empresa) = banco_com_empresa().await;
        let ultima = |ambiente| {
            let banco = banco.clone();
            async move {
                banco
                    .ultima_nfse_autorizada(empresa.id, ambiente)
                    .await
                    .unwrap()
                    .map(|n| n.chave)
            }
        };
        assert_eq!(ultima(Ambiente::Homologacao).await, None);

        let mut chaves = Vec::new();
        let mut ids = Vec::new();
        for fim in ["1", "2"] {
            let r = banco.reservar_dps(empresa.id).await.unwrap();
            banco.registrar_envio(r.id, &modelo_para(&r), "<DPS/>").await.unwrap();
            let mut nfse = nfse_recebida();
            nfse.chave.replace_range(nfse.chave.len() - 1.., fim);
            ids.push(banco.registrar_autorizacao(r.id, &nfse).await.unwrap().id);
            chaves.push(nfse.chave);
        }
        assert_eq!(ultima(Ambiente::Homologacao).await.as_ref(), Some(&chaves[1]));
        assert_eq!(ultima(Ambiente::Producao).await, None, "a nota é de outro ambiente");

        // Cancelada não conta: volta para a anterior.
        banco.registrar_cancelamento(ids[1], "<evento/>").await.unwrap();
        assert_eq!(ultima(Ambiente::Homologacao).await.as_ref(), Some(&chaves[0]));
    }

    #[tokio::test]
    async fn guarda_a_resposta_da_sefin() {
        let (banco, _, empresa) = banco_com_empresa().await;
        let r = banco.reservar_dps(empresa.id).await.unwrap();
        assert_eq!(banco.resposta_sefin(r.id).await.unwrap(), None);
        banco.registrar_envio(r.id, &modelo_para(&r), "<DPS/>").await.unwrap();
        banco
            .guardar_resposta_sefin(r.id, r#"{"erros":[{"Codigo":"E0617"}]}"#)
            .await
            .unwrap();
        banco.registrar_rejeicao(r.id, "E0617").await.unwrap();
        assert!(banco.resposta_sefin(r.id).await.unwrap().unwrap().contains("E0617"));
        // Resposta enorme é cortada.
        banco.guardar_resposta_sefin(r.id, &"x".repeat(50_000)).await.unwrap();
        assert_eq!(
            banco.resposta_sefin(r.id).await.unwrap().unwrap().len(),
            LIMITE_RESPOSTA_SEFIN
        );
    }

    #[tokio::test]
    async fn banco_restaurado_exige_conferir_a_numeracao() {
        let (banco, _, empresa) = banco_com_empresa().await;
        banco.exigir_conferencia_de_numeracao().await.unwrap();
        assert!(banco.empresa(empresa.id).await.unwrap().conferir_numeracao);
        let erro = banco.reservar_dps(empresa.id).await.unwrap_err();
        assert!(erro.to_string().contains("Consultar na Sefin"), "{erro}");
        banco.marcar_numeracao_conferida(empresa.id).await.unwrap();
        assert_eq!(banco.reservar_dps(empresa.id).await.unwrap().numero, 1);
    }

    #[tokio::test]
    async fn numeracao_sequencial_sem_repetir() {
        let (banco, _, empresa) = banco_com_empresa().await;
        let mut tarefas = Vec::new();
        for _ in 0..20 {
            let b = banco.clone();
            tarefas.push(tokio::spawn(
                async move { b.reservar_dps(empresa.id).await.unwrap().numero },
            ));
        }
        let mut numeros = Vec::new();
        for t in tarefas {
            numeros.push(t.await.unwrap());
        }
        numeros.sort();
        assert_eq!(numeros, (1..=20).collect::<Vec<_>>());
        let primeira = banco.dps(1).await.unwrap();
        assert_eq!(primeira.id_dps.len(), 45);
        assert_eq!(primeira.situacao, SituacaoDps::Reservada);
    }

    #[tokio::test]
    async fn mesma_serie_e_numero_em_cada_ambiente() {
        // Tentativa em homologação e depois a empresa passa para produção: a numeração de
        // produção começa do 1 e gera o mesmo Id de DPS, o que é válido (Sefins separadas).
        let (banco, _, empresa) = banco_com_empresa().await;
        let homologacao = banco.reservar_dps(empresa.id).await.unwrap();
        let mut dados = crate::empresas::testes::nova_empresa();
        dados.ambiente = Ambiente::Producao;
        banco.atualizar_empresa(empresa.id, &dados).await.unwrap();
        let producao = banco.reservar_dps(empresa.id).await.unwrap();
        assert_eq!(producao.numero, homologacao.numero);
        assert_eq!(producao.id_dps, homologacao.id_dps);
        assert_eq!(producao.ambiente, Ambiente::Producao);
        // No mesmo ambiente continua sem repetir.
        assert_eq!(banco.reservar_dps(empresa.id).await.unwrap().numero, 2);
    }

    #[tokio::test]
    async fn versao_do_leiaute_gravada_na_reserva() {
        // A Produção Restrita (padrão NT 009) recebe a 1.02; a NT 004 continua 1.01.
        let (banco, _, empresa) = banco_com_empresa().await;
        let versao = async |id: i64| -> String {
            sqlx::query_scalar("SELECT versao_leiaute FROM dps WHERE id = ?")
                .bind(id)
                .fetch_one(&banco.pool)
                .await
                .unwrap()
        };
        let r = banco.reservar_dps(empresa.id).await.unwrap();
        assert_eq!(versao(r.id).await, "1.02");
        banco
            .definir_leiaute_dps(Ambiente::Homologacao, LeiauteDps::Nt004)
            .await
            .unwrap();
        let r = banco.reservar_dps(empresa.id).await.unwrap();
        assert_eq!(versao(r.id).await, "1.01");
    }

    #[tokio::test]
    async fn exclusao_de_empresa_depende_do_historico() {
        use crate::empresas::Exclusao;
        use crate::empresas::testes::nova_empresa;

        // Sem nota: sai tudo (inclusive DPS só reservada, serviços e imóveis).
        let (banco, cofre, empresa) = banco_com_empresa().await;
        banco
            .importar_certificado(&cofre, empresa.id, crate::empresas::testes::PFX, "1234")
            .await
            .unwrap();
        let reservada = banco.reservar_dps(empresa.id).await.unwrap();
        let servico_id = crate::recorrencias::testes::servico(&banco, empresa.id, Some("10")).await;
        let imovel = crate::imoveis::testes::imovel(empresa.id);
        banco.salvar_imovel(&imovel).await.unwrap();
        let recorrencia = banco
            .salvar_recorrencia(&crate::recorrencias::Recorrencia {
                id: None,
                empresa_id: empresa.id,
                tomador: None,
                servico_id,
                valor: None,
                descricao: None,
                informacoes_complementares: None,
                obra: None,
                beneficiario: None,
            })
            .await
            .unwrap();
        banco
            .registrar_emissao_recorrente(recorrencia, "2026-09", reservada.id)
            .await
            .unwrap();
        assert_eq!(banco.excluir_empresa(empresa.id).await.unwrap(), Exclusao::Excluida);
        assert!(banco.empresas().await.unwrap().is_empty());
        let certificados: i64 = sqlx::query("SELECT COUNT(*) FROM certificado")
            .fetch_one(banco.pool())
            .await
            .unwrap()
            .get(0);
        assert_eq!(certificados, 0);
        let imoveis: i64 = sqlx::query("SELECT COUNT(*) FROM imovel")
            .fetch_one(banco.pool())
            .await
            .unwrap()
            .get(0);
        assert_eq!(imoveis, 0);

        // Envio sem resposta: recusa.
        let empresa = banco.cadastrar_empresa(&nova_empresa()).await.unwrap();
        let r = banco.reservar_dps(empresa.id).await.unwrap();
        banco.registrar_envio(r.id, &modelo_para(&r), "<DPS/>").await.unwrap();
        banco.registrar_incerta(r.id, "timeout").await.unwrap();
        assert!(matches!(
            banco.excluir_empresa(empresa.id).await,
            Err(ErroBanco::Regra(_))
        ));
        // Também não troca de ambiente enquanto o envio não for resolvido.
        let mut producao = nova_empresa();
        producao.ambiente = Ambiente::Producao;
        assert!(matches!(
            banco.atualizar_empresa(empresa.id, &producao).await,
            Err(ErroBanco::Regra(m)) if m.contains("sem resposta")
        ));

        // Com nota autorizada: só arquiva, e recadastrar o CNPJ traz a empresa de volta.
        banco.registrar_autorizacao(r.id, &nfse_recebida()).await.unwrap();
        assert_eq!(
            banco.excluir_empresa(empresa.id).await.unwrap(),
            Exclusao::Arquivada { notas: 1 }
        );
        assert!(banco.empresas().await.unwrap().is_empty());
        let de_volta = banco.cadastrar_empresa(&nova_empresa()).await.unwrap();
        assert_eq!(de_volta.id, empresa.id);
        assert_eq!(banco.listar_notas(empresa.id, None).await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn proximo_numero_nao_volta() {
        let (banco, _, empresa) = banco_com_empresa().await;
        banco
            .definir_proximo_numero(empresa.id, Ambiente::Homologacao, "1", 50)
            .await
            .unwrap();
        assert_eq!(banco.reservar_dps(empresa.id).await.unwrap().numero, 50);
        assert!(matches!(
            banco
                .definir_proximo_numero(empresa.id, Ambiente::Homologacao, "1", 50)
                .await,
            Err(ErroBanco::Regra(_))
        ));
        banco
            .definir_proximo_numero(empresa.id, Ambiente::Homologacao, "1", 51)
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn ciclo_feliz_ate_cancelamento() {
        let (banco, _, empresa) = banco_com_empresa().await;
        let r = banco.reservar_dps(empresa.id).await.unwrap();
        banco.registrar_envio(r.id, &modelo_para(&r), "<DPS/>").await.unwrap();
        assert_eq!(
            banco.dps_pendentes().await.unwrap().len(),
            1,
            "enviando conta como pendente"
        );

        let nfse = banco.registrar_autorizacao(r.id, &nfse_recebida()).await.unwrap();
        assert_eq!(nfse.xml_sha256, sha256_hex(b"<NFSe>...</NFSe>"));
        assert_eq!(banco.dps(r.id).await.unwrap().situacao, SituacaoDps::Autorizada);
        assert!(banco.dps_pendentes().await.unwrap().is_empty());

        banco.registrar_cancelamento(nfse.id, "<evento/>").await.unwrap();
        assert_eq!(banco.dps(r.id).await.unwrap().situacao, SituacaoDps::Cancelada);
        assert!(banco.registrar_cancelamento(nfse.id, "<evento/>").await.is_err());
    }

    #[tokio::test]
    async fn substituta_autorizada_marca_a_original() {
        let (banco, _, empresa) = banco_com_empresa().await;
        let original = banco.reservar_dps(empresa.id).await.unwrap();
        banco
            .registrar_envio(original.id, &modelo_para(&original), "<DPS/>")
            .await
            .unwrap();
        let nfse = banco
            .registrar_autorizacao(original.id, &nfse_recebida())
            .await
            .unwrap();
        assert_eq!(banco.nfse_id_por_chave(&nfse.chave).await.unwrap(), Some(nfse.id));

        let nova = banco.reservar_dps(empresa.id).await.unwrap();
        let mut modelo = modelo_para(&nova);
        modelo.substituicao = Some(nfse_core::modelo::Substituicao {
            chave_substituida: nfse.chave.clone(),
            motivo: "99".into(),
            descricao_motivo: Some("valor do serviço informado errado".into()),
        });
        banco.registrar_envio(nova.id, &modelo, "<DPS/>").await.unwrap();
        assert_eq!(banco.substituta_em_andamento(&nfse.chave).await.unwrap(), Some(nova.id));
        assert_eq!(banco.substituta_em_andamento("outra").await.unwrap(), None);

        let substituta = NfseRecebida {
            chave: "35111022211222333000181000000000000226101234567891".into(),
            numero: Some("2".into()),
            ..nfse_recebida()
        };
        banco.registrar_autorizacao(nova.id, &substituta).await.unwrap();
        assert_eq!(banco.dps(original.id).await.unwrap().situacao, SituacaoDps::Substituida);
        assert_eq!(banco.dps(nova.id).await.unwrap().situacao, SituacaoDps::Autorizada);
        assert_eq!(banco.substituta_em_andamento(&nfse.chave).await.unwrap(), None);
        // A substituída não pode mais ser cancelada aqui.
        assert!(banco.registrar_cancelamento(nfse.id, "<evento/>").await.is_err());
    }

    #[tokio::test]
    async fn substituta_encerrada_continua_bloqueando_outra() {
        // Spec 0008 / ADR 0020: encerrar não libera. Se a Sefin autorizou a substituta encerrada,
        // uma segunda substituta da mesma nota também sairia.
        let (banco, _, empresa) = banco_com_empresa().await;
        let original = banco.reservar_dps(empresa.id).await.unwrap();
        banco
            .registrar_envio(original.id, &modelo_para(&original), "<DPS/>")
            .await
            .unwrap();
        let nfse = banco
            .registrar_autorizacao(original.id, &nfse_recebida())
            .await
            .unwrap();
        let nova = banco.reservar_dps(empresa.id).await.unwrap();
        let mut modelo = modelo_para(&nova);
        modelo.substituicao = Some(nfse_core::modelo::Substituicao {
            chave_substituida: nfse.chave.clone(),
            motivo: "99".into(),
            descricao_motivo: None,
        });
        banco.registrar_envio(nova.id, &modelo, "<DPS/>").await.unwrap();
        banco.registrar_incerta(nova.id, "timeout").await.unwrap();
        banco.encerrar_sem_verificar(nova.id).await.unwrap();

        assert_eq!(banco.substituta_em_andamento(&nfse.chave).await.unwrap(), Some(nova.id));
    }

    #[tokio::test]
    async fn incerta_bloqueia_reenvio_ate_reconciliar() {
        let (banco, _, empresa) = banco_com_empresa().await;
        let r = banco.reservar_dps(empresa.id).await.unwrap();
        let modelo = modelo_para(&r);
        banco.registrar_envio(r.id, &modelo, "<DPS/>").await.unwrap();
        banco.registrar_incerta(r.id, "timeout").await.unwrap();

        let erro = banco.registrar_envio(r.id, &modelo, "<DPS/>").await.unwrap_err();
        assert!(matches!(erro, ErroBanco::Regra(m) if m.contains("reconciliação")));

        // Consulta disse que não há NFS-e: libera, mas a DPS não volta à Sefin (a nova tentativa
        // reserva outro número).
        banco.liberar_para_reenvio(r.id).await.unwrap();
        assert!(banco.registrar_envio(r.id, &modelo, "<DPS/>").await.is_err());
    }

    #[tokio::test]
    async fn chave_recebida_impede_liberar() {
        let (banco, _, empresa) = banco_com_empresa().await;
        let r = banco.reservar_dps(empresa.id).await.unwrap();
        banco.registrar_envio(r.id, &modelo_para(&r), "<DPS/>").await.unwrap();
        let chave = "35111022211222333000181000000000000126101234567890";
        banco
            .registrar_autorizada_nao_gravada(r.id, chave, "XML ilegível")
            .await
            .unwrap();
        let dps = banco.dps(r.id).await.unwrap();
        assert_eq!(dps.situacao, SituacaoDps::Incerta);
        assert_eq!(dps.chave_recebida.as_deref(), Some(chave));
        assert!(banco.liberar_para_reenvio(r.id).await.is_err());
        banco.registrar_autorizacao(r.id, &nfse_recebida()).await.unwrap();
    }

    #[tokio::test]
    async fn encerrada_sai_das_pendentes_e_nao_devolve_o_numero() {
        let (banco, _, empresa) = banco_com_empresa().await;
        let r = banco.reservar_dps(empresa.id).await.unwrap();
        banco.registrar_envio(r.id, &modelo_para(&r), "<DPS/>").await.unwrap();
        banco.registrar_incerta(r.id, "timeout").await.unwrap();

        banco.encerrar_sem_verificar(r.id).await.unwrap();

        assert_eq!(banco.dps(r.id).await.unwrap().situacao, SituacaoDps::Encerrada);
        assert!(banco.dps_pendentes().await.unwrap().is_empty());
        assert_eq!(banco.reservar_dps(empresa.id).await.unwrap().numero, r.numero + 1);
        let encerramentos = |registros: Vec<(String, String, Option<i64>, Option<String>)>| {
            registros
                .into_iter()
                .filter(|(_, acao, ..)| acao == "dps_encerrada_sem_verificar")
                .map(|(_, _, empresa_id, detalhe)| (empresa_id, detalhe))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            encerramentos(banco.auditoria(10).await.unwrap()),
            vec![(Some(empresa.id), Some(r.id_dps.clone()))]
        );
        // Segunda tentativa: recusada, sem novo registro.
        assert!(matches!(
            banco.encerrar_sem_verificar(r.id).await.unwrap_err(),
            ErroBanco::Regra(m) if m.contains("encerrada")
        ));
        assert_eq!(encerramentos(banco.auditoria(10).await.unwrap()).len(), 1);
    }

    #[tokio::test]
    async fn enviando_pode_ser_encerrada_no_banco() {
        // A janela de reconciliação é conferida no emissor; o banco aceita `enviando`.
        let (banco, _, empresa) = banco_com_empresa().await;
        let r = banco.reservar_dps(empresa.id).await.unwrap();
        banco.registrar_envio(r.id, &modelo_para(&r), "<DPS/>").await.unwrap();
        banco.encerrar_sem_verificar(r.id).await.unwrap();
        assert_eq!(banco.dps(r.id).await.unwrap().situacao, SituacaoDps::Encerrada);
    }

    #[tokio::test]
    async fn so_dps_sem_resposta_pode_ser_encerrada() {
        let (banco, _, empresa) = banco_com_empresa().await;
        let autorizada = banco.reservar_dps(empresa.id).await.unwrap();
        banco
            .registrar_envio(autorizada.id, &modelo_para(&autorizada), "<DPS/>")
            .await
            .unwrap();
        banco
            .registrar_autorizacao(autorizada.id, &nfse_recebida())
            .await
            .unwrap();
        let rejeitada = banco.reservar_dps(empresa.id).await.unwrap();
        banco
            .registrar_envio(rejeitada.id, &modelo_para(&rejeitada), "<DPS/>")
            .await
            .unwrap();
        banco.registrar_rejeicao(rejeitada.id, "E0120").await.unwrap();

        for (dps, situacao) in [
            (&autorizada, SituacaoDps::Autorizada),
            (&rejeitada, SituacaoDps::Rejeitada),
        ] {
            let erro = banco.encerrar_sem_verificar(dps.id).await.unwrap_err();
            assert!(matches!(erro, ErroBanco::Regra(m) if m.contains(situacao.como_texto())));
            assert_eq!(banco.dps(dps.id).await.unwrap().situacao, situacao);
        }
        assert!(
            !banco
                .auditoria(10)
                .await
                .unwrap()
                .iter()
                .any(|(_, acao, ..)| acao == "dps_encerrada_sem_verificar")
        );
    }

    #[tokio::test]
    async fn chave_recebida_impede_encerrar() {
        let (banco, _, empresa) = banco_com_empresa().await;
        let r = banco.reservar_dps(empresa.id).await.unwrap();
        banco.registrar_envio(r.id, &modelo_para(&r), "<DPS/>").await.unwrap();
        let chave = "35111022211222333000181000000000000126101234567890";
        banco
            .registrar_autorizada_nao_gravada(r.id, chave, "XML ilegível")
            .await
            .unwrap();
        let erro = banco.encerrar_sem_verificar(r.id).await.unwrap_err();
        assert!(matches!(erro, ErroBanco::Regra(m) if m.contains(chave)));
        assert_eq!(banco.dps(r.id).await.unwrap().situacao, SituacaoDps::Incerta);
    }

    #[tokio::test]
    async fn encerrada_pode_virar_autorizada_mas_nao_liberada() {
        let (banco, _, empresa) = banco_com_empresa().await;
        let r = banco.reservar_dps(empresa.id).await.unwrap();
        banco.registrar_envio(r.id, &modelo_para(&r), "<DPS/>").await.unwrap();
        banco.registrar_incerta(r.id, "timeout").await.unwrap();
        banco.encerrar_sem_verificar(r.id).await.unwrap();

        assert!(banco.liberar_para_reenvio(r.id).await.is_err());
        assert_eq!(banco.dps(r.id).await.unwrap().situacao, SituacaoDps::Encerrada);
        banco.registrar_autorizacao(r.id, &nfse_recebida()).await.unwrap();
        assert_eq!(banco.dps(r.id).await.unwrap().situacao, SituacaoDps::Autorizada);
    }

    #[tokio::test]
    async fn incerta_pode_virar_autorizada() {
        let (banco, _, empresa) = banco_com_empresa().await;
        let r = banco.reservar_dps(empresa.id).await.unwrap();
        banco.registrar_envio(r.id, &modelo_para(&r), "<DPS/>").await.unwrap();
        banco.registrar_incerta(r.id, "timeout").await.unwrap();
        banco.registrar_autorizacao(r.id, &nfse_recebida()).await.unwrap();
        assert_eq!(banco.dps(r.id).await.unwrap().situacao, SituacaoDps::Autorizada);
    }

    #[tokio::test]
    async fn so_dps_reservada_e_enviada() {
        let (banco, _, empresa) = banco_com_empresa().await;
        let r = banco.reservar_dps(empresa.id).await.unwrap();
        let mut outro = modelo_para(&r);
        outro.numero += 1;
        assert!(
            banco.registrar_envio(r.id, &outro, "<DPS/>").await.is_err(),
            "Id diferente do reservado"
        );
        banco.registrar_envio(r.id, &modelo_para(&r), "<DPS/>").await.unwrap();
        banco.registrar_rejeicao(r.id, "E0120 IM").await.unwrap();
        let rejeitada = banco.dps(r.id).await.unwrap();
        assert_eq!(rejeitada.ultimo_erro.as_deref(), Some("E0120 IM"));
        assert!(
            banco.registrar_envio(r.id, &modelo_para(&r), "<DPS/>").await.is_err(),
            "rejeitada não volta à Sefin"
        );
    }

    #[tokio::test]
    async fn lista_notas_por_mes() {
        let (banco, _, empresa) = banco_com_empresa().await;
        let r = banco.reservar_dps(empresa.id).await.unwrap();
        banco.registrar_envio(r.id, &modelo_para(&r), "<DPS/>").await.unwrap();
        banco.registrar_autorizacao(r.id, &nfse_recebida()).await.unwrap();
        let r2 = banco.reservar_dps(empresa.id).await.unwrap();
        banco.registrar_envio(r2.id, &modelo_para(&r2), "<DPS/>").await.unwrap();
        banco.registrar_rejeicao(r2.id, "E0120").await.unwrap();
        banco.reservar_dps(empresa.id).await.unwrap(); // só reservada: não aparece

        let todas = banco.listar_notas(empresa.id, None).await.unwrap();
        assert_eq!(todas.len(), 2);
        assert_eq!(todas[0].situacao, SituacaoDps::Rejeitada);
        assert_eq!(todas[1].numero_nfse.as_deref(), Some("1"));
        assert_eq!(todas[1].tomador.as_deref(), Some("CLINICA EXEMPLO LTDA"));
        let mes_atual = chrono::Utc::now().format("%Y-%m").to_string();
        // A autorizada é de 2026-10 (competência); a rejeitada conta pelo dia em que foi criada.
        assert_eq!(
            banco.listar_notas(empresa.id, Some("2026-10")).await.unwrap().len(),
            if mes_atual == "2026-10" { 2 } else { 1 }
        );
        assert!(
            banco
                .listar_notas(empresa.id, Some("2020-01"))
                .await
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn detecta_xml_alterado_no_banco() {
        let (banco, _, empresa) = banco_com_empresa().await;
        let r = banco.reservar_dps(empresa.id).await.unwrap();
        banco.registrar_envio(r.id, &modelo_para(&r), "<DPS/>").await.unwrap();
        let nfse = banco.registrar_autorizacao(r.id, &nfse_recebida()).await.unwrap();
        sqlx::query("UPDATE nfse SET xml = '<NFSe>alterado</NFSe>'")
            .execute(banco.pool())
            .await
            .unwrap();
        assert!(matches!(banco.nfse(nfse.id).await, Err(ErroBanco::DadoInvalido(_))));
    }
}
