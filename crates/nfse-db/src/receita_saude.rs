//! Dados do Receita Saúde guardados só no banco (ADR 0021, spec 0009): a data do pagamento de
//! cada nota (`dps.pago_em`) e a marca de exportação (`dps.receita_saude_exportada_em`). Nada aqui
//! muda o XML gravado nem o seu SHA-256.

use chrono::NaiveDate;
use sqlx::Row;

use crate::{Banco, ErroBanco, Resultado};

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
}
