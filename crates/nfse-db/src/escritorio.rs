//! Certificado do escritório (procuração eletrônica) e a escolha, por empresa, entre ele e o certificado
//! próprio (spec 0005, ADR 0021). A escolha é resolvida aqui, num lugar só, para o emissor.

use chrono::{DateTime, Utc};
use sqlx::Row;

use nfse_cert::CertificadoA1;
use nfse_core::Inscricao;

use crate::empresas::{CertificadoImportado, CertificadoUsado, conferir_certificado, data};
use crate::{Banco, Cofre, ErroBanco, Resultado, agora, auditar_em};

/// Contexto (AAD) do cofre para o certificado do escritório: separado do de cada empresa.
fn contexto(thumbprint: &str, parte: &str) -> String {
    format!("certificado:escritorio:{thumbprint}:{parte}")
}

/// Titular e validade de um certificado, sem abrir o cofre.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResumoCertificado {
    /// De onde vem: o certificado próprio da empresa ou o do escritório.
    pub origem: CertificadoUsado,
    pub titular: String,
    /// CNPJ ou CPF do titular. `None` no certificado da empresa importado antes da migração 0012
    /// (era sempre o e-CNPJ da empresa).
    pub documento: Option<Inscricao>,
    pub valido_de: DateTime<Utc>,
    pub valido_ate: DateTime<Utc>,
}

impl ResumoCertificado {
    /// Certificado de pessoa física (e-CPF), em uso experimental (spec 0005, R9).
    pub fn e_cpf(&self) -> bool {
        matches!(self.documento, Some(Inscricao::Cpf(_)))
    }
}

/// O certificado do escritório e as empresas ativas que o usam.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CertificadoEscritorio {
    pub resumo: ResumoCertificado,
    /// `(id, nome)` das empresas ativas em "do escritório", por nome.
    pub empresas: Vec<(i64, String)>,
}

fn resumo_de(r: &sqlx::sqlite::SqliteRow, origem: CertificadoUsado) -> Resultado<ResumoCertificado> {
    let documento: Option<String> = r.get(1);
    Ok(ResumoCertificado {
        origem,
        titular: r.get(0),
        documento: documento
            .map(|d| Inscricao::parse(&d).map_err(|e| ErroBanco::DadoInvalido(format!("documento {d}: {e}"))))
            .transpose()?,
        valido_de: data(r.get(2))?,
        valido_ate: data(r.get(3))?,
    })
}

/// Empresas ativas que usam o certificado do escritório.
async fn empresas_no_escritorio(tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>) -> Resultado<Vec<(i64, String)>> {
    Ok(sqlx::query(
        "SELECT e.id, p.nome FROM empresa e JOIN pessoa p ON p.id = e.pessoa_id
         WHERE e.ativa = 1 AND e.certificado_usado = 'escritorio' ORDER BY p.nome",
    )
    .fetch_all(&mut **tx)
    .await?
    .iter()
    .map(|r| (r.get(0), r.get(1)))
    .collect())
}

impl Banco {
    /// Importa o certificado do escritório (e-CNPJ ou e-CPF de qualquer documento), com as mesmas
    /// conferências do certificado da empresa, e o torna o ativo (o anterior fica no histórico).
    /// Avisa quando o documento muda: as procurações apontam para o documento antigo.
    pub async fn importar_certificado_escritorio(
        &self,
        cofre: &Cofre,
        pfx: &[u8],
        senha: &str,
    ) -> Resultado<CertificadoImportado> {
        let cert = CertificadoA1::carregar(pfx, senha)?;
        let info = cert.info().clone();
        let documento = conferir_certificado(&info)?;
        let pfx_cifrado = cofre.cifrar(pfx, &contexto(&info.thumbprint, "pfx"))?;
        let senha_cifrada = cofre.cifrar(senha.as_bytes(), &contexto(&info.thumbprint, "senha"))?;

        let mut tx = self.transacao().await?;
        let anterior: Option<String> = sqlx::query("SELECT documento FROM certificado_escritorio WHERE ativo = 1")
            .fetch_optional(&mut *tx)
            .await?
            .map(|r| r.get(0));
        sqlx::query("UPDATE certificado_escritorio SET ativo = 0")
            .execute(&mut *tx)
            .await?;
        sqlx::query(
            "INSERT INTO certificado_escritorio (pfx_cifrado, senha_cifrada, thumbprint, titular, documento, emissor,
                 valido_de, valido_ate, ativo, importado_em)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, 1, ?)
             ON CONFLICT (thumbprint) DO UPDATE SET pfx_cifrado = excluded.pfx_cifrado,
                 senha_cifrada = excluded.senha_cifrada, ativo = 1, importado_em = excluded.importado_em",
        )
        .bind(pfx_cifrado)
        .bind(senha_cifrada)
        .bind(&info.thumbprint)
        .bind(&info.titular)
        .bind(documento.as_str())
        .bind(&info.emissor)
        .bind(crate::data_gravada(info.valido_de))
        .bind(crate::data_gravada(info.valido_ate))
        .bind(agora())
        .execute(&mut *tx)
        .await?;
        auditar_em(
            &mut tx,
            "certificado_escritorio_importado",
            None,
            &format!("{} {}", info.thumbprint, documento.as_str()),
        )
        .await?;
        tx.commit().await?;

        let mut avisos = Vec::new();
        if let Some(antigo) = anterior.filter(|a| a != documento.as_str()) {
            let antigo = Inscricao::parse(&antigo).map_or(antigo, |d| d.to_string());
            avisos.push(format!(
                "O certificado anterior do escritório era de {antigo}. As procurações eletrônicas das empresas \
                 precisam ser refeitas para o {documento}."
            ));
        }
        Ok(CertificadoImportado { info, avisos })
    }

    /// Abre o certificado ativo do escritório (decifrado só em memória).
    pub async fn certificado_escritorio_ativo(&self, cofre: &Cofre) -> Resultado<CertificadoA1> {
        let linha =
            sqlx::query("SELECT thumbprint, pfx_cifrado, senha_cifrada FROM certificado_escritorio WHERE ativo = 1")
                .fetch_optional(self.pool())
                .await?
                .ok_or(ErroBanco::NaoEncontrado("certificado do escritório"))?;
        let thumbprint: String = linha.get(0);
        let pfx = cofre.decifrar(linha.get(1), &contexto(&thumbprint, "pfx"))?;
        let senha = cofre.decifrar(linha.get(2), &contexto(&thumbprint, "senha"))?;
        let senha = std::str::from_utf8(&senha).map_err(|_| ErroBanco::DadoInvalido("senha do certificado".into()))?;
        Ok(CertificadoA1::carregar(&pfx, senha)?)
    }

    /// O certificado do escritório (sem abrir o cofre) e as empresas que o usam.
    pub async fn certificado_escritorio(&self) -> Resultado<Option<CertificadoEscritorio>> {
        // Só leitura: transação comum (DEFERRED), para não esperar as gravações de um lote em curso.
        let mut tx = self.pool().begin().await?;
        let Some(linha) =
            sqlx::query("SELECT titular, documento, valido_de, valido_ate FROM certificado_escritorio WHERE ativo = 1")
                .fetch_optional(&mut *tx)
                .await?
        else {
            return Ok(None);
        };
        let resumo = resumo_de(&linha, CertificadoUsado::Escritorio)?;
        let empresas = empresas_no_escritorio(&mut tx).await?;
        tx.commit().await?;
        Ok(Some(CertificadoEscritorio { resumo, empresas }))
    }

    /// Remove o certificado do escritório (fica no histórico, inativo). Recusa enquanto alguma
    /// empresa o usa, e diz quais.
    pub async fn remover_certificado_escritorio(&self) -> Resultado<()> {
        let mut tx = self.transacao().await?;
        let empresas = empresas_no_escritorio(&mut tx).await?;
        if !empresas.is_empty() {
            let nomes: Vec<_> = empresas.into_iter().map(|(_, nome)| nome).collect();
            return Err(ErroBanco::Regra(format!(
                "o certificado do escritório é usado por {}; passe essas empresas para o certificado próprio antes \
                 de removê-lo",
                nomes.join(", ")
            )));
        }
        let thumbprint: String = sqlx::query("SELECT thumbprint FROM certificado_escritorio WHERE ativo = 1")
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(ErroBanco::NaoEncontrado("certificado do escritório"))?
            .get(0);
        sqlx::query("UPDATE certificado_escritorio SET ativo = 0")
            .execute(&mut *tx)
            .await?;
        auditar_em(&mut tx, "certificado_escritorio_removido", None, &thumbprint).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Escolhe o certificado que a empresa usa na Sefin. "Do escritório" só com ele cadastrado.
    pub async fn definir_certificado_usado(&self, empresa_id: i64, usado: CertificadoUsado) -> Resultado<()> {
        let mut tx = self.transacao().await?;
        let atual = crate::empresas::empresa_em(&mut tx, empresa_id)
            .await?
            .certificado_usado;
        if atual == usado {
            return Ok(());
        }
        if usado == CertificadoUsado::Escritorio {
            let tem: i64 = sqlx::query("SELECT COUNT(*) FROM certificado_escritorio WHERE ativo = 1")
                .fetch_one(&mut *tx)
                .await?
                .get(0);
            if tem == 0 {
                return Err(ErroBanco::Regra(
                    "o escritório ainda não tem certificado; importe-o em Configurações → Certificado do escritório"
                        .into(),
                ));
            }
        }
        sqlx::query("UPDATE empresa SET certificado_usado = ? WHERE id = ?")
            .bind(usado.como_texto())
            .bind(empresa_id)
            .execute(&mut *tx)
            .await?;
        auditar_em(
            &mut tx,
            "certificado_usado_alterado",
            empresa_id,
            &format!("{} → {}", atual.como_texto(), usado.como_texto()),
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Titular e validade do certificado próprio ativo da empresa, sem abrir o cofre.
    pub async fn certificado_proprio(&self, empresa_id: i64) -> Resultado<Option<ResumoCertificado>> {
        sqlx::query(
            "SELECT titular, documento, valido_de, valido_ate FROM certificado WHERE empresa_id = ? AND ativo = 1",
        )
        .bind(empresa_id)
        .fetch_optional(self.pool())
        .await?
        .map(|r| resumo_de(&r, CertificadoUsado::Proprio))
        .transpose()
    }

    /// O certificado que a empresa usa na Sefin (próprio ou do escritório), sem abrir o cofre. `None`
    /// quando o escolhido não está cadastrado.
    pub async fn certificado_escolhido(&self, empresa_id: i64) -> Resultado<Option<ResumoCertificado>> {
        match self.empresa(empresa_id).await?.certificado_usado {
            CertificadoUsado::Proprio => self.certificado_proprio(empresa_id).await,
            CertificadoUsado::Escritorio => Ok(self.certificado_escritorio().await?.map(|c| c.resumo)),
        }
    }

    /// Abre o certificado que a empresa usa na Sefin: o único ponto que resolve a escolha para o mTLS e a
    /// assinatura (spec 0005, R4).
    pub async fn abrir_certificado_escolhido(
        &self,
        cofre: &Cofre,
        empresa_id: i64,
    ) -> Resultado<(CertificadoA1, CertificadoUsado)> {
        let usado = self.empresa(empresa_id).await?.certificado_usado;
        let cert = match usado {
            CertificadoUsado::Proprio => self.certificado_ativo(cofre, empresa_id).await?,
            CertificadoUsado::Escritorio => self.certificado_escritorio_ativo(cofre).await?,
        };
        Ok((cert, usado))
    }

    /// Troca a validade gravada do certificado do escritório, para os testes simularem um vencido.
    #[cfg(any(test, feature = "teste"))]
    pub async fn definir_validade_certificado_escritorio(&self, valido_de: &str, valido_ate: &str) -> Resultado<()> {
        sqlx::query("UPDATE certificado_escritorio SET valido_de = ?, valido_ate = ? WHERE ativo = 1")
            .bind(valido_de)
            .bind(valido_ate)
            .execute(self.pool())
            .await?;
        Ok(())
    }
}

#[cfg(test)]
mod testes {
    use chrono::Duration;
    use nfse_cert::teste::PfxDeTeste;

    use super::*;
    use crate::empresas::Empresa;
    use crate::empresas::testes::{PFX, banco_com_empresa, nova_empresa};

    async fn outra_empresa(banco: &Banco, cnpj: &str, nome: &str) -> Empresa {
        let mut nova = nova_empresa();
        nova.cnpj = nfse_core::Cnpj::parse(cnpj).unwrap();
        nova.nome = nome.into();
        banco.cadastrar_empresa(&nova).await.unwrap()
    }

    async fn acoes(banco: &Banco) -> Vec<(String, Option<i64>, Option<String>)> {
        banco
            .auditoria(100)
            .await
            .unwrap()
            .into_iter()
            .map(|(_, acao, empresa, detalhe)| (acao, empresa, detalhe))
            .collect()
    }

    /// CA1 e CA1b: e-CNPJ de CNPJ sem empresa cadastrada e e-CPF são aceitos.
    #[tokio::test]
    async fn escritorio_aceita_ecnpj_de_qualquer_cnpj_e_ecpf() {
        let (banco, cofre, _) = banco_com_empresa().await;
        assert_eq!(banco.certificado_escritorio().await.unwrap(), None);

        let ecnpj = PfxDeTeste::ecnpj("12ABC34501DE35").gerar("1234");
        let importado = banco
            .importar_certificado_escritorio(&cofre, &ecnpj, "1234")
            .await
            .unwrap();
        assert!(importado.avisos.is_empty());
        let resumo = banco.certificado_escritorio().await.unwrap().unwrap().resumo;
        assert_eq!(resumo.titular, importado.info.titular);
        assert_eq!(resumo.documento.as_ref().unwrap().as_str(), "12ABC34501DE35");
        assert_eq!(
            resumo.valido_ate,
            crate::empresas::data(&crate::data_gravada(importado.info.valido_ate)).unwrap()
        );
        assert!(!resumo.e_cpf());

        // Troca por um e-CPF: avisa que as procurações precisam ser refeitas.
        let ecpf = PfxDeTeste::ecpf("52998224725").gerar("1234");
        let importado = banco
            .importar_certificado_escritorio(&cofre, &ecpf, "1234")
            .await
            .unwrap();
        assert_eq!(importado.avisos.len(), 1, "{:?}", importado.avisos);
        assert!(
            importado.avisos[0].contains("CNPJ 12.ABC.345/01DE-35")
                && importado.avisos[0].contains("CPF 529.982.247-25")
        );
        let resumo = banco.certificado_escritorio().await.unwrap().unwrap().resumo;
        assert!(resumo.e_cpf());
        let ativos: i64 = sqlx::query("SELECT COUNT(*) FROM certificado_escritorio WHERE ativo = 1")
            .fetch_one(banco.pool())
            .await
            .unwrap()
            .get(0);
        assert_eq!(ativos, 1);
        let cert = banco.certificado_escritorio_ativo(&cofre).await.unwrap();
        assert_eq!(cert.info().thumbprint, importado.info.thumbprint);
    }

    /// CA2: as recusas são as mesmas do certificado da empresa.
    #[tokio::test]
    async fn escritorio_recusa_com_as_mensagens_do_certificado_da_empresa() {
        let (banco, cofre, empresa) = banco_com_empresa().await;
        let casos = [
            (PfxDeTeste::ecpf("52998224725").vencido().gerar("1234"), "1234"),
            (PfxDeTeste::ecpf("52998224725").sem_client_auth().gerar("1234"), "1234"),
            (PfxDeTeste::ecpf("52998224725").gerar("1234"), "errada"),
            (PfxDeTeste::sem_documento().gerar("1234"), "1234"),
        ];
        for (pfx, senha) in casos {
            let do_escritorio = banco
                .importar_certificado_escritorio(&cofre, &pfx, senha)
                .await
                .unwrap_err()
                .to_string();
            let da_empresa = banco
                .importar_certificado(&cofre, empresa.id, &pfx, senha)
                .await
                .unwrap_err()
                .to_string();
            assert_eq!(do_escritorio, da_empresa);
        }
        assert_eq!(banco.certificado_escritorio().await.unwrap(), None);
    }

    /// CA3: decifra com a mesma senha mestra; com outra, não.
    #[tokio::test]
    async fn escritorio_cifrado_no_cofre() {
        let (banco, cofre, _) = banco_com_empresa().await;
        let pfx = PfxDeTeste::ecnpj("12ABC34501DE35").gerar("1234");
        banco
            .importar_certificado_escritorio(&cofre, &pfx, "1234")
            .await
            .unwrap();
        let blob: Vec<u8> = sqlx::query("SELECT pfx_cifrado FROM certificado_escritorio")
            .fetch_one(banco.pool())
            .await
            .unwrap()
            .get(0);
        assert!(!blob.windows(64).any(|j| j == &pfx[..64]));
        assert!(banco.certificado_escritorio_ativo(&cofre).await.is_ok());
        let (outro_cofre, _) = crate::cofre::testes::cofre_rapido("outra-senha!");
        assert!(matches!(
            banco.certificado_escritorio_ativo(&outro_cofre).await,
            Err(ErroBanco::Cofre(_))
        ));
    }

    /// CA5 e CA12: "do escritório" só com o certificado cadastrado; importação e troca auditadas.
    #[tokio::test]
    async fn escolha_do_escritorio_exige_o_certificado_e_fica_na_auditoria() {
        let (banco, cofre, empresa) = banco_com_empresa().await;
        let erro = banco
            .definir_certificado_usado(empresa.id, CertificadoUsado::Escritorio)
            .await
            .unwrap_err();
        assert!(
            matches!(&erro, ErroBanco::Regra(m) if m.contains("Configurações")),
            "{erro}"
        );
        assert_eq!(
            banco.empresa(empresa.id).await.unwrap().certificado_usado,
            CertificadoUsado::Proprio
        );

        let pfx = PfxDeTeste::ecnpj("12ABC34501DE35").gerar("1234");
        banco
            .importar_certificado_escritorio(&cofre, &pfx, "1234")
            .await
            .unwrap();
        // Sem certificado próprio, a empresa pode usar o do escritório.
        banco
            .definir_certificado_usado(empresa.id, CertificadoUsado::Escritorio)
            .await
            .unwrap();
        assert_eq!(
            banco.empresa(empresa.id).await.unwrap().certificado_usado,
            CertificadoUsado::Escritorio
        );
        // Repetir a escolha não registra nada.
        banco
            .definir_certificado_usado(empresa.id, CertificadoUsado::Escritorio)
            .await
            .unwrap();

        let acoes = acoes(&banco).await;
        assert!(
            acoes
                .iter()
                .any(|(a, e, _)| a == "certificado_escritorio_importado" && e.is_none())
        );
        let trocas: Vec<_> = acoes
            .iter()
            .filter(|(a, _, _)| a == "certificado_usado_alterado")
            .collect();
        assert_eq!(trocas.len(), 1);
        assert_eq!(trocas[0].1, Some(empresa.id));
        assert_eq!(trocas[0].2.as_deref(), Some("proprio → escritorio"));
    }

    /// R4: a escolha decide qual certificado é aberto, e o resumo do escolhido segue a escolha.
    #[tokio::test]
    async fn certificado_escolhido_segue_a_opcao_da_empresa() {
        let (banco, cofre, empresa) = banco_com_empresa().await;
        assert_eq!(banco.certificado_escolhido(empresa.id).await.unwrap(), None);
        let proprio = banco
            .importar_certificado(&cofre, empresa.id, PFX, "1234")
            .await
            .unwrap()
            .info;
        let escritorio = PfxDeTeste::ecnpj("12ABC34501DE35").gerar("1234");
        let escritorio = banco
            .importar_certificado_escritorio(&cofre, &escritorio, "1234")
            .await
            .unwrap()
            .info;

        let (cert, usado) = banco.abrir_certificado_escolhido(&cofre, empresa.id).await.unwrap();
        assert_eq!(
            (cert.info().thumbprint.as_str(), usado),
            (proprio.thumbprint.as_str(), CertificadoUsado::Proprio)
        );
        assert_eq!(
            banco.certificado_escolhido(empresa.id).await.unwrap().unwrap().origem,
            CertificadoUsado::Proprio
        );

        banco
            .definir_certificado_usado(empresa.id, CertificadoUsado::Escritorio)
            .await
            .unwrap();
        let (cert, usado) = banco.abrir_certificado_escolhido(&cofre, empresa.id).await.unwrap();
        assert_eq!(
            (cert.info().thumbprint.as_str(), usado),
            (escritorio.thumbprint.as_str(), CertificadoUsado::Escritorio)
        );
        let escolhido = banco.certificado_escolhido(empresa.id).await.unwrap().unwrap();
        assert_eq!(
            (escolhido.origem, escolhido.titular),
            (CertificadoUsado::Escritorio, escritorio.titular)
        );
    }

    /// CA11 (R7): o certificado do escritório entra nos vencimentos, com quantas empresas o usam; o
    /// próprio de uma empresa que usa o do escritório não alerta.
    #[tokio::test]
    async fn vencimento_do_escritorio_diz_quantas_empresas_o_usam() {
        let (banco, cofre, empresa) = banco_com_empresa().await;
        let agora = Utc::now();
        let pfx = PfxDeTeste::ecnpj("12ABC34501DE35")
            .validade(
                agora - Duration::days(300),
                agora + Duration::days(10) + Duration::hours(1),
            )
            .gerar("1234");
        banco
            .importar_certificado_escritorio(&cofre, &pfx, "1234")
            .await
            .unwrap();
        let proprio = PfxDeTeste::ecpf("52998224725")
            .validade(agora - Duration::days(300), agora + Duration::days(5))
            .gerar("1234");
        banco
            .importar_certificado(&cofre, empresa.id, &proprio, "1234")
            .await
            .unwrap();
        let mut ids = vec![empresa.id];
        for (cnpj, nome) in [("11444777000161", "SEGUNDA LTDA"), ("45723174000110", "TERCEIRA LTDA")] {
            ids.push(outra_empresa(&banco, cnpj, nome).await.id);
        }
        for id in &ids {
            banco
                .definir_certificado_usado(*id, CertificadoUsado::Escritorio)
                .await
                .unwrap();
        }

        let vencendo = banco.certificados_vencendo(30).await.unwrap();
        assert_eq!(vencendo.len(), 1, "{vencendo:?}");
        let v = &vencendo[0];
        assert_eq!((v.empresa_id, v.usado_por), (None, Some(3)));
        assert_eq!(v.empresa, "Certificado do escritório (usado por 3 empresas)");
        assert_eq!((v.valido_ate - agora).num_days(), 10);

        // Voltando ao próprio, a empresa alerta pelo dela e o escritório passa a 2 empresas.
        banco
            .definir_certificado_usado(empresa.id, CertificadoUsado::Proprio)
            .await
            .unwrap();
        let vencendo = banco.certificados_vencendo(30).await.unwrap();
        assert_eq!(vencendo.len(), 2, "{vencendo:?}");
        assert_eq!(vencendo[0].empresa_id, Some(empresa.id), "o mais urgente primeiro");
        assert_eq!(vencendo[1].usado_por, Some(2));
    }

    /// CA13 (R10): remover é recusado enquanto alguma empresa o usa, e a mensagem diz qual.
    /// Empresa arquivada em "do escritório" volta em "próprio", como um cadastro novo, e a troca fica na
    /// auditoria.
    #[tokio::test]
    async fn empresa_reativada_volta_ao_certificado_proprio() {
        let (banco, cofre, _) = banco_com_empresa().await;
        let pfx = PfxDeTeste::ecnpj("12ABC34501DE35").gerar("1234");
        banco
            .importar_certificado_escritorio(&cofre, &pfx, "1234")
            .await
            .unwrap();
        let empresa = outra_empresa(&banco, "45723174000110", "TERCEIRA LTDA").await;
        banco
            .definir_certificado_usado(empresa.id, CertificadoUsado::Escritorio)
            .await
            .unwrap();
        sqlx::query("UPDATE empresa SET ativa = 0 WHERE id = ?")
            .bind(empresa.id)
            .execute(banco.pool())
            .await
            .unwrap();

        let reativada = outra_empresa(&banco, "45723174000110", "TERCEIRA LTDA").await;
        assert_eq!(reativada.id, empresa.id);
        assert_eq!(reativada.certificado_usado, CertificadoUsado::Proprio);
        let auditoria = banco.auditoria(100).await.unwrap();
        assert!(
            auditoria.iter().any(|(_, a, _, d)| a == "certificado_usado_alterado"
                && d.as_deref() == Some("escritorio → proprio (empresa reativada)")),
            "{auditoria:?}"
        );
    }

    /// Sem nenhuma empresa usando, o certificado do escritório vencendo não alerta.
    #[tokio::test]
    async fn certificado_do_escritorio_sem_uso_nao_alerta() {
        let (banco, cofre, _) = banco_com_empresa().await;
        let agora = Utc::now();
        let pfx = PfxDeTeste::ecnpj("12ABC34501DE35")
            .validade(agora - Duration::days(300), agora + Duration::days(5))
            .gerar("1234");
        banco
            .importar_certificado_escritorio(&cofre, &pfx, "1234")
            .await
            .unwrap();
        assert!(banco.certificados_vencendo(30).await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn remocao_recusada_lista_as_empresas() {
        let (banco, cofre, empresa) = banco_com_empresa().await;
        assert!(matches!(
            banco.remover_certificado_escritorio().await,
            Err(ErroBanco::NaoEncontrado(_))
        ));
        let pfx = PfxDeTeste::ecnpj("12ABC34501DE35").gerar("1234");
        banco
            .importar_certificado_escritorio(&cofre, &pfx, "1234")
            .await
            .unwrap();
        banco
            .definir_certificado_usado(empresa.id, CertificadoUsado::Escritorio)
            .await
            .unwrap();
        let erro = banco.remover_certificado_escritorio().await.unwrap_err();
        assert!(
            matches!(&erro, ErroBanco::Regra(m) if m.contains(&empresa.nome)),
            "{erro}"
        );
        assert!(banco.certificado_escritorio().await.unwrap().is_some());

        banco
            .definir_certificado_usado(empresa.id, CertificadoUsado::Proprio)
            .await
            .unwrap();
        banco.remover_certificado_escritorio().await.unwrap();
        assert_eq!(banco.certificado_escritorio().await.unwrap(), None);
        assert!(
            acoes(&banco)
                .await
                .iter()
                .any(|(a, _, _)| a == "certificado_escritorio_removido")
        );
    }
}
