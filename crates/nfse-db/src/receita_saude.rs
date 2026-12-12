//! Dados do Receita Saúde guardados só no banco (ADR 0022, spec 0009): a data do pagamento de
//! cada nota (`dps.pago_em`) e a marca de exportação (`dps.receita_saude_exportada_em`). Nada aqui
//! muda o XML gravado nem o seu SHA-256.

use std::collections::HashSet;

use chrono::NaiveDate;
use sqlx::Row;

use nfse_core::Dps;
use nfse_core::modelo::{Ambiente, Destinatario, Documento};

use crate::dps::SituacaoDps;
use crate::empresas::ambiente_de;
use crate::{Banco, ErroBanco, Resultado, agora, auditar_em};

/// NFS-e de uma empresa com a data do pagamento no período, para a exportação (spec 0009, R8).
#[derive(Debug, Clone, PartialEq)]
pub struct NotaReceitaSaude {
    pub dps_id: i64,
    pub nfse_id: i64,
    pub numero: Option<String>,
    pub situacao: SituacaoDps,
    pub ambiente: Ambiente,
    /// A informada ou, sem ela, a data de emissão.
    pub data_pagamento: NaiveDate,
    /// `agora()` da exportação, se a nota já foi exportada.
    pub exportada_em: Option<String>,
    pub modelo: Dps,
}

/// Data do pagamento efetiva da DPS `d`: a informada ou, sem ela, a data de emissão (R7).
pub(crate) const DATA_PAGAMENTO: &str = "COALESCE(d.pago_em, substr(json_extract(d.modelo_json, '$.emissao'), 1, 10))";

pub(crate) fn data_de(texto: Option<String>) -> Resultado<Option<NaiveDate>> {
    texto
        .map(|t| {
            NaiveDate::parse_from_str(&t, "%Y-%m-%d")
                .map_err(|e| ErroBanco::DadoInvalido(format!("data do pagamento {t:?}: {e}")))
        })
        .transpose()
}

impl Banco {
    /// Grava a data do pagamento da DPS, na emissão (antes do envio).
    pub async fn registrar_pagamento(&self, dps_id: i64, data: NaiveDate) -> Resultado<()> {
        sqlx::query("UPDATE dps SET pago_em = ? WHERE id = ?")
            .bind(data.format("%Y-%m-%d").to_string())
            .bind(dps_id)
            .execute(self.pool())
            .await?;
        Ok(())
    }

    /// Data do pagamento informada para a DPS; `None` se não há (empresa sem Receita Saúde ou nota
    /// anterior à spec 0009).
    pub async fn pago_em(&self, dps_id: i64) -> Resultado<Option<NaiveDate>> {
        let texto: Option<String> = sqlx::query("SELECT pago_em FROM dps WHERE id = ?")
            .bind(dps_id)
            .fetch_optional(self.pool())
            .await?
            .ok_or(ErroBanco::NaoEncontrado("DPS"))?
            .get(0);
        data_de(texto)
    }

    /// Data do pagamento efetiva da NFS-e (a informada ou a de emissão), para a substituta começar
    /// com ela.
    pub async fn data_pagamento_da_nfse(&self, nfse_id: i64) -> Resultado<Option<NaiveDate>> {
        let texto: Option<String> = sqlx::query(&format!(
            "SELECT {DATA_PAGAMENTO} FROM nfse n JOIN dps d ON d.id = n.dps_id WHERE n.id = ?"
        ))
        .bind(nfse_id)
        .fetch_optional(self.pool())
        .await?
        .ok_or(ErroBanco::NaoEncontrado("NFS-e"))?
        .get(0);
        data_de(texto)
    }

    /// Beneficiários das notas anteriores da empresa para o tomador (`pessoa_id`), do mais recente
    /// para o mais antigo, um por CPF (R6). Só a empresa dada: o tomador de outra empresa não vê
    /// os pacientes desta. A nota rejeitada não conta.
    pub async fn beneficiarios_anteriores(&self, empresa_id: i64, pessoa_id: i64) -> Resultado<Vec<Destinatario>> {
        let documento: String = sqlx::query("SELECT documento FROM pessoa WHERE id = ?")
            .bind(pessoa_id)
            .fetch_optional(self.pool())
            .await?
            .ok_or(ErroBanco::NaoEncontrado("tomador"))?
            .get(0);
        let linhas = sqlx::query(
            "SELECT modelo_json FROM dps WHERE empresa_id = ? AND situacao <> 'rejeitada'
                 AND json_extract(modelo_json, '$.destinatario') IS NOT NULL ORDER BY id DESC",
        )
        .bind(empresa_id)
        .fetch_all(self.pool())
        .await?;
        let mut vistos = HashSet::new();
        let mut lista = Vec::new();
        for linha in linhas {
            // Modelo ilegível só deixa de sugerir: a sugestão não pode travar a emissão.
            let Ok(dps) = serde_json::from_str::<Dps>(linha.get::<&str, _>(0)) else {
                continue;
            };
            let do_tomador = dps.tomador.as_ref().is_some_and(|t| match &t.documento {
                Documento::Cpf(c) => c.as_str() == documento,
                Documento::Cnpj(c) => c.as_str() == documento,
            });
            if let Some(d) = dps.destinatario.filter(|_| do_tomador)
                && vistos.insert(d.cpf.clone())
            {
                lista.push(d);
            }
        }
        Ok(lista)
    }

    /// NFS-e da empresa (de qualquer situação e ambiente) com a data do pagamento de `de` a `ate`,
    /// em ordem de data. Quem exporta escolhe o que entra e diz o motivo do que fica de fora.
    pub async fn notas_receita_saude(
        &self,
        empresa_id: i64,
        de: NaiveDate,
        ate: NaiveDate,
    ) -> Resultado<Vec<NotaReceitaSaude>> {
        let linhas = sqlx::query(&format!(
            "SELECT d.id, n.id, n.numero, d.situacao, d.ambiente, {DATA_PAGAMENTO}, d.receita_saude_exportada_em,
                 d.modelo_json
             FROM dps d JOIN nfse n ON n.dps_id = d.id
             WHERE d.empresa_id = ? AND d.modelo_json IS NOT NULL AND {DATA_PAGAMENTO} BETWEEN ? AND ?
             ORDER BY 6, d.id"
        ))
        .bind(empresa_id)
        .bind(de.format("%Y-%m-%d").to_string())
        .bind(ate.format("%Y-%m-%d").to_string())
        .fetch_all(self.pool())
        .await?;
        linhas
            .iter()
            .map(|r| {
                let situacao: &str = r.get(3);
                Ok(NotaReceitaSaude {
                    dps_id: r.get(0),
                    nfse_id: r.get(1),
                    numero: r.get(2),
                    situacao: situacao
                        .parse()
                        .map_err(|_| ErroBanco::DadoInvalido(format!("situação {situacao:?}")))?,
                    ambiente: ambiente_de(r.get(4))?,
                    data_pagamento: data_de(r.get(5))?.ok_or(ErroBanco::DadoInvalido("nota sem data".into()))?,
                    exportada_em: r.get(6),
                    modelo: crate::de_json(r.get(7), "modelo da DPS")?,
                })
            })
            .collect()
    }

    /// Marca as DPS como exportadas para o Receita Saúde (R12), numa transação só, depois de todos
    /// os arquivos gravados. `por_empresa`: (empresa, DPS).
    pub async fn marcar_exportadas_receita_saude(&self, por_empresa: &[(i64, Vec<i64>)]) -> Resultado<()> {
        let mut tx = self.transacao().await?;
        let quando = agora();
        for (empresa_id, ids) in por_empresa {
            for id in ids {
                sqlx::query("UPDATE dps SET receita_saude_exportada_em = ? WHERE id = ? AND empresa_id = ?")
                    .bind(&quando)
                    .bind(id)
                    .bind(empresa_id)
                    .execute(&mut *tx)
                    .await?;
            }
            auditar_em(
                &mut tx,
                "receita_saude_exportado",
                *empresa_id,
                &format!("{} nota(s)", ids.len()),
            )
            .await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// Altera a data do pagamento de uma NFS-e autorizada de empresa com Receita Saúde (R7). Só o
    /// banco muda: o XML gravado e o SHA-256 dele ficam como estão (ADR 0022).
    pub async fn definir_data_pagamento(&self, nfse_id: i64, data: NaiveDate) -> Resultado<()> {
        let mut tx = self.transacao().await?;
        let empresa_id: i64 = sqlx::query(
            "UPDATE dps SET pago_em = ?
             WHERE id = (SELECT dps_id FROM nfse WHERE id = ?) AND situacao = 'autorizada'
               AND empresa_id IN (SELECT id FROM empresa WHERE rs_cpf_titular IS NOT NULL)
             RETURNING empresa_id",
        )
        .bind(data.format("%Y-%m-%d").to_string())
        .bind(nfse_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| {
            ErroBanco::Regra("só a nota autorizada de empresa com a seção Receita Saúde tem data do pagamento".into())
        })?
        .get(0);
        auditar_em(
            &mut tx,
            "data_pagamento_alterada",
            empresa_id,
            &format!("NFS-e {nfse_id}: {}", data.format("%d/%m/%Y")),
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }
}
#[cfg(test)]
pub(crate) mod testes {
    use nfse_core::Cpf;
    use nfse_core::modelo::Tomador;

    use super::*;
    use crate::dps::testes::{modelo_para, nfse_recebida};
    use crate::empresas::testes::{banco_com_empresa, nova_empresa, psicologo};

    pub(crate) fn tomador_cpf(cpf: &str) -> Tomador {
        Tomador {
            documento: Documento::Cpf(Cpf::parse(cpf).unwrap()),
            inscricao_municipal: None,
            nome: format!("TOMADOR {cpf}"),
            endereco: None,
            telefone: None,
            email: None,
        }
    }

    pub(crate) fn destinatario(cpf: &str, nome: &str) -> Destinatario {
        Destinatario {
            cpf: Cpf::parse(cpf).unwrap(),
            nome: nome.into(),
        }
    }

    /// Envia uma DPS da empresa com o tomador e o beneficiário dados e a autoriza (ou rejeita).
    /// Devolve `(dps_id, nfse_id)`; a chave da NFS-e termina em `n`.
    pub(crate) async fn nota(
        banco: &Banco,
        empresa_id: i64,
        tomador: &str,
        beneficiario: Option<Destinatario>,
        n: u32,
        autorizar: bool,
    ) -> (i64, Option<i64>) {
        let r = banco.reservar_dps(empresa_id).await.unwrap();
        let mut modelo = modelo_para(&r);
        let cnpj = banco.empresa(empresa_id).await.unwrap().cnpj;
        modelo.prestador.documento = Documento::Cnpj(cnpj);
        modelo.tomador = Some(tomador_cpf(tomador));
        modelo.destinatario = beneficiario;
        banco.registrar_envio(r.id, &modelo, "<DPS/>").await.unwrap();
        if !autorizar {
            banco.registrar_rejeicao(r.id, "E0001").await.unwrap();
            return (r.id, None);
        }
        let mut nfse = nfse_recebida();
        nfse.chave = format!("{}{n:04}", &nfse.chave[..nfse.chave.len() - 4]);
        let gravada = banco.registrar_autorizacao(r.id, &nfse).await.unwrap();
        (r.id, Some(gravada.id))
    }

    pub(crate) async fn de_saude(banco: &Banco, empresa_id: i64) {
        let mut dados = nova_empresa();
        dados.receita_saude = Some(psicologo());
        banco.atualizar_empresa(empresa_id, &dados).await.unwrap();
    }

    #[tokio::test]
    async fn sugere_os_beneficiarios_do_tomador_nesta_empresa() {
        // CA12: B1 e B2 do tomador T; nada de outro tomador, de outra empresa ou de nota rejeitada.
        let (banco, _, empresa) = banco_com_empresa().await;
        let t = crate::recorrencias::testes::tomador_pf(&banco, empresa.id).await; // 529.982.247-25
        let mut outra = nova_empresa();
        outra.cnpj = nfse_core::Cnpj::parse("12ABC34501DE35").unwrap();
        let outra = banco.cadastrar_empresa(&outra).await.unwrap();

        let b1 = destinatario("11144477735", "JOAO");
        let b2 = destinatario("93541134780", "ANA");
        nota(&banco, empresa.id, "52998224725", Some(b1.clone()), 1, true).await;
        nota(&banco, empresa.id, "52998224725", Some(b2.clone()), 2, true).await;
        nota(&banco, empresa.id, "52998224725", None, 3, true).await;
        nota(
            &banco,
            empresa.id,
            "12345678909",
            Some(destinatario("39053344705", "OUTRO TOMADOR")),
            4,
            true,
        )
        .await;
        nota(
            &banco,
            outra.id,
            "52998224725",
            Some(destinatario("39053344705", "OUTRA EMPRESA")),
            5,
            true,
        )
        .await;
        nota(
            &banco,
            empresa.id,
            "52998224725",
            Some(destinatario("39053344705", "REJEITADA")),
            6,
            false,
        )
        .await;
        // O mesmo B1 com o nome corrigido: vale o mais recente.
        nota(
            &banco,
            empresa.id,
            "52998224725",
            Some(destinatario("11144477735", "JOAO SILVA")),
            7,
            true,
        )
        .await;

        let lista = banco.beneficiarios_anteriores(empresa.id, t).await.unwrap();
        assert_eq!(lista, [destinatario("11144477735", "JOAO SILVA"), b2]);
        assert!(banco.beneficiarios_anteriores(outra.id, t).await.unwrap().len() == 1);
        assert!(matches!(
            banco.beneficiarios_anteriores(empresa.id, 999).await,
            Err(ErroBanco::NaoEncontrado(_))
        ));
    }

    #[tokio::test]
    async fn altera_a_data_do_pagamento_sem_mexer_no_xml() {
        // CA13: a data nova é gravada e o XML e o SHA-256 da nota não mudam.
        let (banco, _, empresa) = banco_com_empresa().await;
        let (_, sem_secao) = nota(&banco, empresa.id, "52998224725", None, 1, true).await;
        let dia = NaiveDate::from_ymd_opt(2026, 11, 3).unwrap();
        assert!(matches!(
            banco.definir_data_pagamento(sem_secao.unwrap(), dia).await,
            Err(ErroBanco::Regra(_))
        ));

        de_saude(&banco, empresa.id).await;
        let (dps_id, nfse_id) = nota(&banco, empresa.id, "52998224725", None, 2, true).await;
        let nfse_id = nfse_id.unwrap();
        let antes = banco.nfse(nfse_id).await.unwrap();
        banco.definir_data_pagamento(nfse_id, dia).await.unwrap();
        assert_eq!(banco.pago_em(dps_id).await.unwrap(), Some(dia));
        assert_eq!(banco.data_pagamento_da_nfse(nfse_id).await.unwrap(), Some(dia));
        let depois = banco.nfse(nfse_id).await.unwrap();
        assert_eq!((depois.xml, depois.xml_sha256), (antes.xml, antes.xml_sha256));

        // Nota cancelada não muda mais.
        banco.registrar_cancelamento(nfse_id, "<evento/>").await.unwrap();
        assert!(matches!(
            banco.definir_data_pagamento(nfse_id, dia).await,
            Err(ErroBanco::Regra(_))
        ));
    }

    #[tokio::test]
    async fn sem_data_informada_vale_a_da_emissao() {
        let (banco, _, empresa) = banco_com_empresa().await;
        let (dps_id, nfse_id) = nota(&banco, empresa.id, "52998224725", None, 1, true).await;
        assert_eq!(banco.pago_em(dps_id).await.unwrap(), None);
        let emissao = banco.modelo_dps(dps_id).await.unwrap().unwrap().emissao.date_naive();
        assert_eq!(
            banco.data_pagamento_da_nfse(nfse_id.unwrap()).await.unwrap(),
            Some(emissao)
        );
        // A lista de notas mostra a data efetiva e a marca da exportação.
        let lista = banco.listar_notas(empresa.id, None).await.unwrap();
        assert_eq!(lista[0].data_pagamento, Some(emissao));
        assert_eq!(lista[0].receita_saude_exportada_em, None);
        banco
            .marcar_exportadas_receita_saude(&[(empresa.id, vec![dps_id])])
            .await
            .unwrap();
        let lista = banco.listar_notas(empresa.id, None).await.unwrap();
        assert!(lista[0].receita_saude_exportada_em.is_some());
    }
}
