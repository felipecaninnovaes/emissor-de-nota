//! Mudanças de esquema que as migrações do sqlx não conseguem fazer. O sqlx 0.8 sempre roda a
//! migração dentro de uma transação, e o SQLite só deixa desligar as chaves estrangeiras fora
//! dela; sem isso não dá para recriar uma tabela referenciada (como `dps`, por `nfse`).
//! Cada ajuste confere o esquema antes e é idempotente.

use sqlx::{Row, SqlitePool};

use crate::{ErroBanco, Resultado};

pub(crate) async fn aplicar(pool: &SqlitePool) -> Resultado<()> {
    dps_unica_por_ambiente(pool).await?;
    dps_enviado_em(pool).await?;
    dps_resposta_sefin(pool).await?;
    dps_chave_recebida(pool).await?;
    dps_situacao_encerrada(pool).await?;
    dps_servico_id(pool).await?;
    dps_pago_em(pool).await?;
    dps_receita_saude_exportada_em(pool).await
}

/// Coluna `dps.pago_em` (`AAAA-MM-DD`): data do pagamento das notas de empresa de saúde, só no banco
/// (ADR 0021). Sem ela, vale a data de emissão. Depois de [`dps_situacao_encerrada`], como as outras.
async fn dps_pago_em(pool: &SqlitePool) -> Resultado<()> {
    acrescentar_coluna_dps(pool, "pago_em").await
}

/// Coluna `dps.receita_saude_exportada_em` (`agora()`): quando a nota entrou num arquivo do Receita
/// Saúde (spec 0009, R12). Só no banco, fora do XML (ADR 0021).
async fn dps_receita_saude_exportada_em(pool: &SqlitePool) -> Resultado<()> {
    acrescentar_coluna_dps(pool, "receita_saude_exportada_em").await
}

/// Acrescenta a coluna de texto `nome` à `dps`, se ainda não existe.
async fn acrescentar_coluna_dps(pool: &SqlitePool, nome: &'static str) -> Resultado<()> {
    let tem_coluna = sqlx::query("SELECT 1 FROM pragma_table_info('dps') WHERE name = ?")
        .bind(nome)
        .fetch_optional(pool)
        .await?
        .is_some();
    if !tem_coluna {
        sqlx::query(&format!("ALTER TABLE dps ADD COLUMN {nome} TEXT"))
            .execute(pool)
            .await?;
    }
    Ok(())
}

/// Coluna `dps.servico_id` (serviço do cadastro usado na emissão, para copiar e refazer a nota com o
/// mesmo serviço). Depois de [`dps_situacao_encerrada`], que recria a tabela sem ela. Sem chave
/// estrangeira: o serviço pode ser excluído junto com a empresa sem nota.
async fn dps_servico_id(pool: &SqlitePool) -> Resultado<()> {
    let tem_coluna = sqlx::query("SELECT 1 FROM pragma_table_info('dps') WHERE name = 'servico_id'")
        .fetch_optional(pool)
        .await?
        .is_some();
    if !tem_coluna {
        sqlx::query("ALTER TABLE dps ADD COLUMN servico_id INTEGER")
            .execute(pool)
            .await?;
    }
    Ok(())
}

/// Situação `encerrada` no CHECK de `dps` (ADR 0020). Recria a tabela por último, com as colunas
/// acrescentadas pelos ajustes anteriores.
async fn dps_situacao_encerrada(pool: &SqlitePool) -> Resultado<()> {
    if esquema_dps(pool).await?.contains("'encerrada'") {
        return Ok(());
    }
    recriar_dps(pool, include_str!("../ajustes/dps_situacao_encerrada.sql")).await
}

/// Coluna `dps.chave_recebida` (chave da NFS-e autorizada que não chegou a ser gravada). Fica aqui, e
/// não numa migração, pelo mesmo motivo de [`dps_enviado_em`].
async fn dps_chave_recebida(pool: &SqlitePool) -> Resultado<()> {
    let tem_coluna = sqlx::query("SELECT 1 FROM pragma_table_info('dps') WHERE name = 'chave_recebida'")
        .fetch_optional(pool)
        .await?
        .is_some();
    if !tem_coluna {
        sqlx::query("ALTER TABLE dps ADD COLUMN chave_recebida TEXT")
            .execute(pool)
            .await?;
    }
    Ok(())
}

/// Coluna `dps.resposta_sefin` (corpo da última resposta da Sefin, para diagnóstico). Fica aqui, e não
/// numa migração, pelo mesmo motivo de [`dps_enviado_em`].
async fn dps_resposta_sefin(pool: &SqlitePool) -> Resultado<()> {
    let tem_coluna = sqlx::query("SELECT 1 FROM pragma_table_info('dps') WHERE name = 'resposta_sefin'")
        .fetch_optional(pool)
        .await?
        .is_some();
    if !tem_coluna {
        sqlx::query("ALTER TABLE dps ADD COLUMN resposta_sefin TEXT")
            .execute(pool)
            .await?;
    }
    Ok(())
}

/// Coluna `dps.enviado_em` e o índice da migração 0005. Ficam aqui, e não numa migração, porque
/// [`dps_unica_por_ambiente`] recria a tabela depois das migrações num banco novo e perderia os dois.
async fn dps_enviado_em(pool: &SqlitePool) -> Resultado<()> {
    let tem_coluna = sqlx::query("SELECT 1 FROM pragma_table_info('dps') WHERE name = 'enviado_em'")
        .fetch_optional(pool)
        .await?
        .is_some();
    if !tem_coluna {
        sqlx::query("ALTER TABLE dps ADD COLUMN enviado_em TEXT")
            .execute(pool)
            .await?;
    }
    sqlx::query("CREATE INDEX IF NOT EXISTS dps_empresa_id ON dps (empresa_id, id DESC)")
        .execute(pool)
        .await?;
    Ok(())
}

/// `dps.id_dps` deixa de ser único no banco todo e passa a ser único por ambiente.
async fn dps_unica_por_ambiente(pool: &SqlitePool) -> Resultado<()> {
    if esquema_dps(pool).await?.contains("UNIQUE (ambiente, id_dps)") {
        return Ok(());
    }
    recriar_dps(pool, include_str!("../ajustes/dps_unica_por_ambiente.sql")).await
}

/// O `CREATE TABLE` de `dps` como está no banco.
async fn esquema_dps(pool: &SqlitePool) -> Resultado<String> {
    Ok(
        sqlx::query("SELECT sql FROM sqlite_master WHERE type = 'table' AND name = 'dps'")
            .fetch_one(pool)
            .await?
            .get(0),
    )
}

/// Roda o `sql` que recria a tabela `dps` com as chaves estrangeiras desligadas, numa transação, e só
/// confirma se nenhuma referência ficou quebrada.
async fn recriar_dps(pool: &SqlitePool, sql: &'static str) -> Resultado<()> {
    let mut conexao = pool.acquire().await?;
    sqlx::query("PRAGMA foreign_keys = OFF").execute(&mut *conexao).await?;
    let resultado = async {
        let mut tx = sqlx::Connection::begin(&mut *conexao).await?;
        sqlx::raw_sql(sql).execute(&mut *tx).await?;
        let problemas = sqlx::query("PRAGMA foreign_key_check").fetch_all(&mut *tx).await?;
        if !problemas.is_empty() {
            // Sai sem commit: a transação é desfeita e o esquema antigo continua.
            return Err(ErroBanco::DadoInvalido(format!(
                "{} referência(s) quebrada(s) ao recriar a tabela dps",
                problemas.len()
            )));
        }
        tx.commit().await?;
        Ok(())
    }
    .await;
    sqlx::query("PRAGMA foreign_keys = ON").execute(&mut *conexao).await?;
    resultado
}

#[cfg(test)]
mod testes {
    use std::str::FromStr;

    use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};

    use super::*;

    #[tokio::test]
    async fn recria_dps_sem_perder_notas_nem_eventos() {
        let opcoes = SqliteConnectOptions::from_str("sqlite::memory:")
            .unwrap()
            .foreign_keys(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(opcoes)
            .await
            .unwrap();
        // Esquema antigo (só a migração inicial) com uma nota autorizada e um evento.
        sqlx::raw_sql(include_str!("../migrations/0001_inicial.sql"))
            .execute(&pool)
            .await
            .unwrap();
        sqlx::raw_sql(
            "INSERT INTO pessoa (id, tipo, documento, nome, atualizado_em) VALUES (1, 'cnpj', '11222333000181', 'X', 'a');
             INSERT INTO empresa (id, pessoa_id, municipio_emissor, regime_json, ambiente, serie, criado_em)
                 VALUES (1, 1, '3511102', '{}', 'producao', '1', 'a');
             INSERT INTO dps (id, empresa_id, ambiente, serie, numero, id_dps, situacao, versao_leiaute, criado_em, atualizado_em)
                 VALUES (7, 1, 'homologacao', '1', 1, 'DPS-1', 'rejeitada', '1.01', 'a', 'a'),
                        (8, 1, 'producao', '1', 2, 'DPS-2', 'autorizada', '1.01', 'a', 'a');
             INSERT INTO nfse (id, dps_id, chave, xml, xml_sha256, valor_servico, competencia, autorizada_em)
                 VALUES (3, 8, 'CHAVE', '<NFSe/>', 'h', 100, '2026-10-16', 'a');
             INSERT INTO evento (nfse_id, tipo, xml, criado_em) VALUES (3, 'cancelamento', '<e/>', 'a');",
        )
        .execute(&pool)
        .await
        .unwrap();

        aplicar(&pool).await.unwrap();
        aplicar(&pool).await.unwrap(); // idempotente

        let ids: Vec<i64> = sqlx::query("SELECT id FROM dps ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap()
            .iter()
            .map(|r| r.get(0))
            .collect();
        assert_eq!(ids, vec![7, 8]);
        // Banco antigo também ganha as colunas do Receita Saúde, vazias.
        let receita_saude: (Option<String>, Option<String>) =
            sqlx::query("SELECT pago_em, receita_saude_exportada_em FROM dps WHERE id = 8")
                .fetch_one(&pool)
                .await
                .map(|r| (r.get(0), r.get(1)))
                .unwrap();
        assert_eq!(receita_saude, (None, None));
        let dps_da_nota: i64 = sqlx::query("SELECT d.id FROM nfse n JOIN dps d ON d.id = n.dps_id")
            .fetch_one(&pool)
            .await
            .unwrap()
            .get(0);
        assert_eq!(dps_da_nota, 8);
        assert!(
            sqlx::query("PRAGMA foreign_key_check")
                .fetch_all(&pool)
                .await
                .unwrap()
                .is_empty()
        );
        let fk: i64 = sqlx::query("PRAGMA foreign_keys")
            .fetch_one(&pool)
            .await
            .unwrap()
            .get(0);
        assert_eq!(fk, 1, "chaves estrangeiras religadas");

        // Mesmo Id em outro ambiente agora é aceito; no mesmo ambiente, não.
        let inserir = |id: i64, ambiente: &'static str, numero: i64| {
            sqlx::query(
                "INSERT INTO dps (id, empresa_id, ambiente, serie, numero, id_dps, situacao, versao_leiaute, criado_em, atualizado_em)
                 VALUES (?, 1, ?, '1', ?, 'DPS-1', 'reservada', '1.01', 'a', 'a')",
            )
            .bind(id)
            .bind(ambiente)
            .bind(numero)
        };
        inserir(9, "producao", 1).execute(&pool).await.unwrap();
        assert!(inserir(10, "homologacao", 5).execute(&pool).await.is_err());
        // E a nota continua protegida pela chave estrangeira.
        assert!(
            sqlx::query("DELETE FROM dps WHERE id = 8")
                .execute(&pool)
                .await
                .is_err()
        );
    }
    #[tokio::test]
    async fn situacao_encerrada_entra_sem_perder_colunas_nem_notas() {
        let opcoes = SqliteConnectOptions::from_str("sqlite::memory:")
            .unwrap()
            .foreign_keys(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(opcoes)
            .await
            .unwrap();
        // Banco como estava antes da situação `encerrada`: migração inicial e os ajustes anteriores.
        sqlx::raw_sql(include_str!("../migrations/0001_inicial.sql"))
            .execute(&pool)
            .await
            .unwrap();
        dps_unica_por_ambiente(&pool).await.unwrap();
        dps_enviado_em(&pool).await.unwrap();
        dps_resposta_sefin(&pool).await.unwrap();
        dps_chave_recebida(&pool).await.unwrap();
        sqlx::raw_sql(
            "INSERT INTO pessoa (id, tipo, documento, nome, atualizado_em) VALUES (1, 'cnpj', '11222333000181', 'X', 'a');
             INSERT INTO empresa (id, pessoa_id, municipio_emissor, regime_json, ambiente, serie, criado_em)
                 VALUES (1, 1, '3511102', '{}', 'producao', '1', 'a');
             INSERT INTO dps (id, empresa_id, ambiente, serie, numero, id_dps, situacao, versao_leiaute, criado_em,
                              atualizado_em, enviado_em, resposta_sefin, chave_recebida)
                 VALUES (7, 1, 'producao', '1', 1, 'DPS-1', 'incerta', '1.01', 'a', 'a', 'env', 'resp', 'CHAVE-7'),
                        (8, 1, 'producao', '1', 2, 'DPS-2', 'autorizada', '1.01', 'a', 'a', NULL, NULL, NULL);
             INSERT INTO nfse (id, dps_id, chave, xml, xml_sha256, valor_servico, competencia, autorizada_em)
                 VALUES (3, 8, 'CHAVE', '<NFSe/>', 'h', 100, '2026-10-16', 'a');
             INSERT INTO evento (nfse_id, tipo, xml, criado_em) VALUES (3, 'cancelamento', '<e/>', 'a');",
        )
        .execute(&pool)
        .await
        .unwrap();
        let encerrar = || sqlx::query("UPDATE dps SET situacao = 'encerrada' WHERE id = 7");
        assert!(encerrar().execute(&pool).await.is_err(), "o CHECK antigo recusa");

        aplicar(&pool).await.unwrap();
        aplicar(&pool).await.unwrap(); // idempotente

        let linha = sqlx::query("SELECT enviado_em, resposta_sefin, chave_recebida FROM dps WHERE id = 7")
            .fetch_one(&pool)
            .await
            .unwrap();
        let colunas: (String, String, String) = (linha.get(0), linha.get(1), linha.get(2));
        assert_eq!(colunas, ("env".into(), "resp".into(), "CHAVE-7".into()));
        let dps_da_nota: i64 = sqlx::query("SELECT d.id FROM nfse n JOIN dps d ON d.id = n.dps_id")
            .fetch_one(&pool)
            .await
            .unwrap()
            .get(0);
        assert_eq!(dps_da_nota, 8);
        for indice in ["dps_situacao", "dps_empresa_id"] {
            assert!(
                sqlx::query("SELECT 1 FROM sqlite_master WHERE type = 'index' AND name = ?")
                    .bind(indice)
                    .fetch_optional(&pool)
                    .await
                    .unwrap()
                    .is_some(),
                "índice {indice}"
            );
        }
        let fk: i64 = sqlx::query("PRAGMA foreign_keys")
            .fetch_one(&pool)
            .await
            .unwrap()
            .get(0);
        assert_eq!(fk, 1, "chaves estrangeiras religadas");

        encerrar().execute(&pool).await.unwrap();
        assert!(
            sqlx::query("UPDATE dps SET situacao = 'outra' WHERE id = 7")
                .execute(&pool)
                .await
                .is_err(),
            "o CHECK continua recusando situação desconhecida"
        );
        // A unicidade por ambiente continua valendo.
        assert!(
            sqlx::query(
                "INSERT INTO dps (empresa_id, ambiente, serie, numero, id_dps, situacao, versao_leiaute, criado_em, atualizado_em)
                 VALUES (1, 'producao', '1', 9, 'DPS-1', 'reservada', '1.01', 'a', 'a')",
            )
            .execute(&pool)
            .await
            .is_err()
        );
    }

    #[tokio::test]
    async fn banco_novo_aceita_dps_encerrada() {
        let banco = crate::Banco::em_memoria().await.unwrap();
        let sql: String = sqlx::query("SELECT sql FROM sqlite_master WHERE type = 'table' AND name = 'dps'")
            .fetch_one(banco.pool())
            .await
            .unwrap()
            .get(0);
        assert!(sql.contains("'encerrada'"));
        assert_eq!(
            "encerrada".parse::<crate::dps::SituacaoDps>().unwrap(),
            crate::dps::SituacaoDps::Encerrada
        );
        assert_eq!(crate::dps::SituacaoDps::Encerrada.como_texto(), "encerrada");
    }

    #[tokio::test]
    async fn banco_novo_tem_enviado_em_e_indice_por_empresa() {
        let banco = crate::Banco::em_memoria().await.unwrap();
        let pool = banco.pool();
        aplicar(pool).await.unwrap(); // idempotente
        let tem = |sql: &'static str| async move { sqlx::query(sql).fetch_optional(pool).await.unwrap().is_some() };
        assert!(tem("SELECT 1 FROM pragma_table_info('dps') WHERE name = 'enviado_em'").await);
        assert!(tem("SELECT 1 FROM pragma_table_info('dps') WHERE name = 'chave_recebida'").await);
        assert!(tem("SELECT 1 FROM pragma_table_info('dps') WHERE name = 'servico_id'").await);
        assert!(tem("SELECT 1 FROM pragma_table_info('dps') WHERE name = 'pago_em'").await);
        assert!(tem("SELECT 1 FROM pragma_table_info('dps') WHERE name = 'receita_saude_exportada_em'").await);
        assert!(tem("SELECT 1 FROM sqlite_master WHERE type = 'index' AND name = 'dps_empresa_id'").await);
    }
}
