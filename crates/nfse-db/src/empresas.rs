//! Empresas (prestadores) e seus certificados.

use chrono::{DateTime, Utc};
use sqlx::Row;
use sqlx::sqlite::SqliteRow;

use nfse_cert::{CertificadoA1, InfoCertificado};
use nfse_core::modelo::{Ambiente, RegimeTributario};
use nfse_core::receita_saude::{Ocupacao, ReceitaSaude};
use nfse_core::{ChavePix, Cnpj, Cpf, Inscricao};

use crate::{Banco, Cofre, ErroBanco, Resultado, agora, auditar_em, de_json, json};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NovaEmpresa {
    pub cnpj: Cnpj,
    pub nome: String,
    pub inscricao_municipal: Option<String>,
    /// Código IBGE do município onde a empresa emite (`cLocEmi`).
    pub municipio_emissor: String,
    pub regime: RegimeTributario,
    pub ambiente: Ambiente,
    /// Série da DPS deste emissor. Não usar a do Emissor Web (70000).
    pub serie: String,
    pub telefone: Option<String>,
    pub email: Option<String>,
    /// Chave PIX padrão, usada nas descrições pela variável `{pix}`.
    pub chave_pix: Option<ChavePix>,
    /// Seção Receita Saúde: preenchida, a empresa é `de saúde` (spec 0009, R1 e R2).
    pub receita_saude: Option<ReceitaSaude>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Empresa {
    pub id: i64,
    pub cnpj: Cnpj,
    pub nome: String,
    pub inscricao_municipal: Option<String>,
    pub im_na_dps_producao: bool,
    pub im_na_dps_homologacao: bool,
    pub municipio_emissor: String,
    pub regime: RegimeTributario,
    pub ambiente: Ambiente,
    pub serie: String,
    pub telefone: Option<String>,
    pub email: Option<String>,
    pub ativa: bool,
    /// Importada de outra máquina: a reserva de número espera "Consultar na Sefin" (ADR 0015).
    pub conferir_numeracao: bool,
    pub chave_pix: Option<ChavePix>,
    /// Certificado usado no mTLS e na assinatura (spec 0005, ADR 0021).
    pub certificado_usado: CertificadoUsado,
    pub receita_saude: Option<ReceitaSaude>,
}

/// Qual certificado a empresa usa na Sefin: o próprio (e-CNPJ da empresa ou e-CPF do responsável) ou o
/// do escritório, por procuração eletrônica (ADR 0021).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CertificadoUsado {
    #[default]
    Proprio,
    Escritorio,
}

impl CertificadoUsado {
    pub fn como_texto(self) -> &'static str {
        match self {
            CertificadoUsado::Proprio => "proprio",
            CertificadoUsado::Escritorio => "escritorio",
        }
    }
}

impl std::str::FromStr for CertificadoUsado {
    type Err = ErroBanco;

    fn from_str(s: &str) -> Resultado<Self> {
        Ok(match s {
            "proprio" => CertificadoUsado::Proprio,
            "escritorio" => CertificadoUsado::Escritorio,
            outro => return Err(ErroBanco::DadoInvalido(format!("certificado usado {outro:?}"))),
        })
    }
}

impl Empresa {
    /// IM a informar na DPS no ambiente dado (a Sefin rejeita com E0120 quando o CNC não a tem).
    pub fn im_para_dps(&self, ambiente: Ambiente) -> Option<&str> {
        let informar = match ambiente {
            Ambiente::Producao => self.im_na_dps_producao,
            Ambiente::Homologacao => self.im_na_dps_homologacao,
        };
        // "-", "0" e afins são marcadores de "sem IM" digitados no cadastro: não vão na DPS (E0120).
        self.inscricao_municipal
            .as_deref()
            .map(str::trim)
            .filter(|im| informar && im.chars().any(|c| c.is_ascii_alphanumeric() && c != '0'))
    }
}

pub(crate) fn ambiente_texto(a: Ambiente) -> &'static str {
    match a {
        Ambiente::Producao => "producao",
        Ambiente::Homologacao => "homologacao",
    }
}

pub(crate) fn ambiente_de(s: &str) -> Resultado<Ambiente> {
    match s {
        "producao" => Ok(Ambiente::Producao),
        "homologacao" => Ok(Ambiente::Homologacao),
        outro => Err(ErroBanco::DadoInvalido(format!("ambiente {outro:?}"))),
    }
}

const SELECT_EMPRESA: &str = "SELECT e.id, p.documento, p.nome, e.inscricao_municipal, e.im_na_dps_producao,
    e.im_na_dps_homologacao, e.municipio_emissor, e.regime_json, e.ambiente, e.serie, p.telefone, p.email, e.ativa,
    e.conferir_numeracao, e.chave_pix, e.certificado_usado, e.rs_cpf_titular, e.rs_ocupacao,
    e.rs_registro FROM empresa e JOIN pessoa p ON p.id = e.pessoa_id";

fn empresa_de(r: &SqliteRow) -> Resultado<Empresa> {
    let documento: String = r.get(1);
    Ok(Empresa {
        id: r.get(0),
        cnpj: Cnpj::parse(&documento).map_err(|e| ErroBanco::DadoInvalido(format!("CNPJ {documento}: {e}")))?,
        nome: r.get(2),
        inscricao_municipal: r.get(3),
        im_na_dps_producao: r.get(4),
        im_na_dps_homologacao: r.get(5),
        municipio_emissor: r.get(6),
        regime: de_json(r.get(7), "regime")?,
        ambiente: ambiente_de(r.get(8))?,
        serie: r.get(9),
        telefone: r.get(10),
        email: r.get(11),
        ativa: r.get(12),
        conferir_numeracao: r.get(13),
        chave_pix: r
            .get::<Option<&str>, _>(14)
            .map(|c| ChavePix::parse(c).map_err(|e| ErroBanco::DadoInvalido(e.to_string())))
            .transpose()?,
        certificado_usado: r.get::<&str, _>(15).parse()?,
        receita_saude: receita_saude_de(r.get(16), r.get(17), r.get(18))?,
    })
}

/// A seção Receita Saúde gravada: CPF e ocupação juntos, ou nenhum dos dois.
fn receita_saude_de(
    cpf: Option<String>,
    ocupacao: Option<String>,
    registro: Option<String>,
) -> Resultado<Option<ReceitaSaude>> {
    let (Some(cpf), Some(ocupacao)) = (cpf, ocupacao) else {
        return Ok(None);
    };
    Ok(Some(ReceitaSaude {
        cpf_titular: Cpf::parse(&cpf).map_err(|e| ErroBanco::DadoInvalido(format!("CPF do titular: {e}")))?,
        ocupacao: ocupacao
            .parse::<Ocupacao>()
            .map_err(|e| ErroBanco::DadoInvalido(e.to_string()))?,
        registro,
    }))
}

/// Colunas `rs_cpf_titular`, `rs_ocupacao` e `rs_registro` da seção (todas `NULL` sem ela).
pub(crate) fn colunas_receita_saude(rs: Option<&ReceitaSaude>) -> (Option<&str>, Option<&str>, Option<&str>) {
    match rs {
        None => (None, None, None),
        Some(rs) => (
            Some(rs.cpf_titular.as_str()),
            Some(rs.ocupacao.como_texto()),
            rs.registro.as_deref(),
        ),
    }
}

/// Contexto (AAD) do cofre para o certificado: amarra o dado cifrado à empresa e ao certificado.
fn contexto_certificado(empresa_id: i64, thumbprint: &str, parte: &str) -> String {
    format!("certificado:{empresa_id}:{thumbprint}:{parte}")
}

pub(crate) fn data(s: &str) -> Resultado<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(s)
        .map(|d| d.with_timezone(&Utc))
        .map_err(|e| ErroBanco::DadoInvalido(format!("data {s:?}: {e}")))
}

pub(crate) fn validar(nova: &NovaEmpresa) -> Resultado<()> {
    let erros: Vec<String> = [
        (nova.nome.trim().is_empty(), "nome vazio"),
        (
            nova.municipio_emissor.len() != 7 || !nova.municipio_emissor.bytes().all(|b| b.is_ascii_digit()),
            "município IBGE deve ter 7 dígitos",
        ),
        (
            nova.serie == "70000",
            "a série 70000 é usada pelo Emissor Web; escolha outra",
        ),
    ]
    .into_iter()
    .filter(|(erro, _)| *erro)
    .map(|(_, msg)| msg.to_owned())
    .chain(nova.receita_saude.iter().flat_map(ReceitaSaude::validar))
    .collect();
    if !erros.is_empty() {
        return Err(ErroBanco::Regra(erros.join("; ")));
    }
    Ok(())
}

/// O que `excluir_empresa` fez.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exclusao {
    Excluida,
    /// Tinha NFS-e emitidas: saiu da lista, mas as notas continuam no banco.
    Arquivada {
        notas: i64,
    },
}

/// Resultado da importação de um certificado: os dados dele e o que o operador precisa saber.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CertificadoImportado {
    pub info: InfoCertificado,
    pub avisos: Vec<String>,
}

/// O que o certificado da empresa e o do escritório conferem na importação: documento ICP-Brasil
/// (e-CNPJ ou e-CPF), uso Client Authentication e validade. Devolve o documento do titular.
pub(crate) fn conferir_certificado(info: &InfoCertificado) -> Resultado<Inscricao> {
    let documento = info.inscricao().ok_or_else(|| {
        ErroBanco::Regra("o certificado não tem CNPJ nem CPF ICP-Brasil; use um e-CNPJ ou e-CPF A1".into())
    })?;
    if !info.client_auth {
        return Err(ErroBanco::Regra(
            "o certificado não tem uso Client Authentication; a Sefin vai recusar".into(),
        ));
    }
    if info.vencido_em(Utc::now()) {
        return Err(ErroBanco::Regra(format!(
            "certificado vencido em {}",
            info.valido_ate.format("%d/%m/%Y")
        )));
    }
    Ok(documento)
}

/// Linha do painel de vencimentos: o certificado próprio de uma empresa ou o do escritório.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VencimentoCertificado {
    /// `None` no certificado do escritório.
    pub empresa_id: Option<i64>,
    /// Nome da empresa, ou "Certificado do escritório (usado por N empresas)".
    pub empresa: String,
    pub titular: String,
    pub valido_ate: DateTime<Utc>,
    /// Empresas ativas que usam o certificado do escritório; `None` no da empresa.
    pub usado_por: Option<i64>,
}

/// DPS da empresa enviadas e ainda sem resposta da Sefin.
async fn envios_pendentes(tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>, empresa_id: i64) -> Resultado<i64> {
    Ok(
        sqlx::query("SELECT COUNT(*) FROM dps WHERE empresa_id = ? AND situacao IN ('enviando', 'incerta')")
            .bind(empresa_id)
            .fetch_one(&mut **tx)
            .await?
            .get(0),
    )
}

/// A empresa lida dentro de uma transação (o pool tem uma conexão só: ler por fora travaria).
pub(crate) async fn empresa_em(tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>, id: i64) -> Resultado<Empresa> {
    let linha = sqlx::query(&format!("{SELECT_EMPRESA} WHERE e.id = ?"))
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or(ErroBanco::NaoEncontrado("empresa"))?;
    empresa_de(&linha)
}

impl Banco {
    pub async fn cadastrar_empresa(&self, nova: &NovaEmpresa) -> Resultado<Empresa> {
        validar(nova)?;
        let rs = colunas_receita_saude(nova.receita_saude.as_ref());

        let mut tx = self.transacao().await?;
        let agora = agora();
        let pessoa_id: i64 = sqlx::query(
            "INSERT INTO pessoa (tipo, documento, nome, telefone, email, atualizado_em) VALUES ('cnpj', ?, ?, ?, ?, ?)
             ON CONFLICT (documento) DO UPDATE SET nome = excluded.nome,
                 telefone = COALESCE(excluded.telefone, telefone), email = COALESCE(excluded.email, email),
                 atualizado_em = excluded.atualizado_em
             RETURNING id",
        )
        .bind(nova.cnpj.as_str())
        .bind(nova.nome.trim())
        .bind(&nova.telefone)
        .bind(&nova.email)
        .bind(&agora)
        .fetch_one(&mut *tx)
        .await?
        .get(0);

        // Empresa arquivada (tinha notas) volta com o histórico e os dados novos. Como um cadastro novo,
        // volta ao certificado próprio: quem quiser o do escritório escolhe de novo (spec 0005).
        let arquivada: Option<(i64, String)> =
            sqlx::query("SELECT id, certificado_usado FROM empresa WHERE pessoa_id = ? AND ativa = 0")
                .bind(pessoa_id)
                .fetch_optional(&mut *tx)
                .await?
                .map(|r| (r.get(0), r.get(1)));
        if let Some((id, usado)) = arquivada {
            sqlx::query(
                "UPDATE empresa SET inscricao_municipal = ?, municipio_emissor = ?, regime_json = ?, ambiente = ?,
                     serie = ?, chave_pix = ?, certificado_usado = 'proprio', rs_cpf_titular = ?,
                     rs_ocupacao = ?, rs_registro = ?, ativa = 1 WHERE id = ?",
            )
            .bind(&nova.inscricao_municipal)
            .bind(&nova.municipio_emissor)
            .bind(json(&nova.regime))
            .bind(ambiente_texto(nova.ambiente))
            .bind(&nova.serie)
            .bind(nova.chave_pix.as_ref().map(ChavePix::as_str))
            .bind(rs.0)
            .bind(rs.1)
            .bind(rs.2)
            .bind(id)
            .execute(&mut *tx)
            .await?;
            auditar_em(&mut tx, "empresa_reativada", id, nova.cnpj.as_str()).await?;
            if usado != CertificadoUsado::Proprio.como_texto() {
                let detalhe = format!("{usado} → proprio (empresa reativada)");
                auditar_em(&mut tx, "certificado_usado_alterado", id, &detalhe).await?;
            }
            tx.commit().await?;
            return self.empresa(id).await;
        }

        let id: i64 = sqlx::query(
            "INSERT INTO empresa (pessoa_id, inscricao_municipal, municipio_emissor, regime_json, ambiente, serie,
                 chave_pix, rs_cpf_titular, rs_ocupacao, rs_registro, criado_em)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?) RETURNING id",
        )
        .bind(pessoa_id)
        .bind(&nova.inscricao_municipal)
        .bind(&nova.municipio_emissor)
        .bind(json(&nova.regime))
        .bind(ambiente_texto(nova.ambiente))
        .bind(&nova.serie)
        .bind(nova.chave_pix.as_ref().map(ChavePix::as_str))
        .bind(rs.0)
        .bind(rs.1)
        .bind(rs.2)
        .bind(&agora)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| match e {
            sqlx::Error::Database(d) if d.is_unique_violation() => {
                ErroBanco::Regra(format!("a empresa {} já está cadastrada", nova.cnpj))
            }
            outro => outro.into(),
        })?
        .get(0);
        auditar_em(&mut tx, "empresa_cadastrada", id, nova.cnpj.as_str()).await?;
        tx.commit().await?;
        self.empresa(id).await
    }

    pub async fn empresa(&self, id: i64) -> Resultado<Empresa> {
        let linha = sqlx::query(&format!("{SELECT_EMPRESA} WHERE e.id = ?"))
            .bind(id)
            .fetch_optional(self.pool())
            .await?
            .ok_or(ErroBanco::NaoEncontrado("empresa"))?;
        empresa_de(&linha)
    }

    pub async fn empresas(&self) -> Resultado<Vec<Empresa>> {
        sqlx::query(&format!("{SELECT_EMPRESA} WHERE e.ativa = 1 ORDER BY p.nome"))
            .fetch_all(self.pool())
            .await?
            .iter()
            .map(empresa_de)
            .collect()
    }

    /// Atualiza os dados cadastrais. O CNPJ não muda (o certificado é dele). Trocar ambiente ou
    /// série só com todos os envios resolvidos; a numeração de cada ambiente/série é separada.
    pub async fn atualizar_empresa(&self, id: i64, dados: &NovaEmpresa) -> Resultado<Empresa> {
        validar(dados)?;
        let rs = colunas_receita_saude(dados.receita_saude.as_ref());
        let atual = self.empresa(id).await?;
        if atual.cnpj != dados.cnpj {
            return Err(ErroBanco::Regra(
                "o CNPJ não pode ser alterado; exclua e cadastre a outra empresa".into(),
            ));
        }
        let muda_emissao = atual.ambiente != dados.ambiente || atual.serie != dados.serie;
        // A conferência vai na mesma transação da troca: uma emissão não começa entre as duas.
        let mut tx = self.transacao().await?;
        if muda_emissao && envios_pendentes(&mut tx, id).await? > 0 {
            return Err(ErroBanco::Regra(
                "há envio sem resposta da Sefin; verifique-o antes de trocar ambiente ou série".into(),
            ));
        }
        sqlx::query(
            "UPDATE pessoa SET nome = ?, telefone = ?, email = ?, atualizado_em = ?
             WHERE id = (SELECT pessoa_id FROM empresa WHERE id = ?)",
        )
        .bind(dados.nome.trim())
        .bind(&dados.telefone)
        .bind(&dados.email)
        .bind(agora())
        .bind(id)
        .execute(&mut *tx)
        .await?;
        sqlx::query(
            "UPDATE empresa SET inscricao_municipal = ?, municipio_emissor = ?, regime_json = ?, ambiente = ?,
                 serie = ?, chave_pix = ?, rs_cpf_titular = ?, rs_ocupacao = ?, rs_registro = ? WHERE id = ?",
        )
        .bind(&dados.inscricao_municipal)
        .bind(&dados.municipio_emissor)
        .bind(json(&dados.regime))
        .bind(ambiente_texto(dados.ambiente))
        .bind(&dados.serie)
        .bind(dados.chave_pix.as_ref().map(ChavePix::as_str))
        .bind(rs.0)
        .bind(rs.1)
        .bind(rs.2)
        .bind(id)
        .execute(&mut *tx)
        .await?;
        let detalhe = if muda_emissao {
            format!(
                "{} série {} → {} série {}",
                ambiente_texto(atual.ambiente),
                atual.serie,
                ambiente_texto(dados.ambiente),
                dados.serie
            )
        } else {
            "dados cadastrais".into()
        };
        auditar_em(&mut tx, "empresa_atualizada", id, &detalhe).await?;
        tx.commit().await?;
        self.empresa(id).await
    }

    /// Remove a empresa da lista. Sem NFS-e emitida, apaga o cadastro inteiro (certificado,
    /// serviços, vínculos, numeração e DPS não autorizadas); com NFS-e, só arquiva, porque as
    /// notas são documento fiscal e continuam no banco. Recusa se houver envio sem resposta.
    pub async fn excluir_empresa(&self, id: i64) -> Resultado<Exclusao> {
        let empresa = self.empresa(id).await?;
        let mut tx = self.transacao().await?;
        if envios_pendentes(&mut tx, id).await? > 0 {
            return Err(ErroBanco::Regra(
                "há envio sem resposta da Sefin para esta empresa; verifique-o antes de excluir".into(),
            ));
        }
        let notas: i64 =
            sqlx::query("SELECT COUNT(*) FROM nfse n JOIN dps d ON d.id = n.dps_id WHERE d.empresa_id = ?")
                .bind(id)
                .fetch_one(&mut *tx)
                .await?
                .get(0);
        if notas > 0 {
            sqlx::query("UPDATE empresa SET ativa = 0 WHERE id = ?")
                .bind(id)
                .execute(&mut *tx)
                .await?;
            auditar_em(&mut tx, "empresa_arquivada", id, empresa.cnpj.as_str()).await?;
            tx.commit().await?;
            return Ok(Exclusao::Arquivada { notas });
        }
        sqlx::query("DELETE FROM emissao_importada WHERE dps_id IN (SELECT id FROM dps WHERE empresa_id = ?)")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        sqlx::query(
            "DELETE FROM emissao_recorrente WHERE recorrencia_id IN (SELECT id FROM recorrencia WHERE empresa_id = ?)",
        )
        .bind(id)
        .execute(&mut *tx)
        .await?;
        for tabela in [
            "recorrencia",
            "dps",
            "servico",
            "imovel",
            "empresa_tomador",
            "numeracao",
            "certificado",
        ] {
            sqlx::query(&format!("DELETE FROM {tabela} WHERE empresa_id = ?"))
                .bind(id)
                .execute(&mut *tx)
                .await?;
        }
        sqlx::query("DELETE FROM empresa WHERE id = ?")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        auditar_em(&mut tx, "empresa_excluida", id, empresa.cnpj.as_str()).await?;
        tx.commit().await?;
        Ok(Exclusao::Excluida)
    }

    pub async fn definir_im_na_dps(&self, empresa_id: i64, ambiente: Ambiente, informar: bool) -> Resultado<()> {
        let coluna = match ambiente {
            Ambiente::Producao => "im_na_dps_producao",
            Ambiente::Homologacao => "im_na_dps_homologacao",
        };
        sqlx::query(&format!("UPDATE empresa SET {coluna} = ? WHERE id = ?"))
            .bind(informar)
            .bind(empresa_id)
            .execute(self.pool())
            .await?;
        Ok(())
    }

    /// Importa o .pfx: confere senha, documento, EKU Client Authentication e validade; guarda cifrado e
    /// passa a ser o certificado ativo (o anterior fica no histórico). O e-CNPJ tem de ser da mesma
    /// raiz da empresa; o e-CPF é aceito sem conferir o vínculo, com um aviso (ADR 0021).
    pub async fn importar_certificado(
        &self,
        cofre: &Cofre,
        empresa_id: i64,
        pfx: &[u8],
        senha: &str,
    ) -> Resultado<CertificadoImportado> {
        let empresa = self.empresa(empresa_id).await?;
        let cert = CertificadoA1::carregar(pfx, senha)?;
        let info = cert.info().clone();
        if let Some(cnpj) = &info.cnpj
            && !info.pertence_a(&empresa.cnpj)
        {
            return Err(ErroBanco::Regra(format!(
                "o certificado é de {cnpj}, não da empresa {}",
                empresa.cnpj
            )));
        }
        let documento = conferir_certificado(&info)?;
        let mut avisos = Vec::new();
        if let Inscricao::Cpf(cpf) = &documento {
            avisos.push(format!(
                "Certificado e-CPF de {} (CPF {cpf}), em uso experimental: o emissor não confere se o CPF é \
                 do responsável legal da empresa ou tem procuração dela. Quem decide é a Sefin, no envio \
                 (rejeição E0718).",
                info.titular
            ));
        }

        let pfx_cifrado = cofre.cifrar(pfx, &contexto_certificado(empresa_id, &info.thumbprint, "pfx"))?;
        let senha_cifrada = cofre.cifrar(
            senha.as_bytes(),
            &contexto_certificado(empresa_id, &info.thumbprint, "senha"),
        )?;

        let mut tx = self.transacao().await?;
        sqlx::query("UPDATE certificado SET ativo = 0 WHERE empresa_id = ?")
            .bind(empresa_id)
            .execute(&mut *tx)
            .await?;
        sqlx::query(
            "INSERT INTO certificado (empresa_id, pfx_cifrado, senha_cifrada, thumbprint, titular, documento, emissor,
                 valido_de, valido_ate, ativo, importado_em)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, 1, ?)
             ON CONFLICT (empresa_id, thumbprint) DO UPDATE SET pfx_cifrado = excluded.pfx_cifrado,
                 senha_cifrada = excluded.senha_cifrada, documento = excluded.documento, ativo = 1,
                 importado_em = excluded.importado_em",
        )
        .bind(empresa_id)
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
        auditar_em(&mut tx, "certificado_importado", empresa_id, &info.thumbprint).await?;
        tx.commit().await?;
        Ok(CertificadoImportado { info, avisos })
    }

    /// Abre o certificado ativo da empresa (decifrado só em memória).
    pub async fn certificado_ativo(&self, cofre: &Cofre, empresa_id: i64) -> Resultado<CertificadoA1> {
        let linha = sqlx::query(
            "SELECT thumbprint, pfx_cifrado, senha_cifrada FROM certificado WHERE empresa_id = ? AND ativo = 1",
        )
        .bind(empresa_id)
        .fetch_optional(self.pool())
        .await?
        .ok_or(ErroBanco::NaoEncontrado("certificado ativo da empresa"))?;
        let thumbprint: String = linha.get(0);
        let pfx = cofre.decifrar(linha.get(1), &contexto_certificado(empresa_id, &thumbprint, "pfx"))?;
        let senha = cofre.decifrar(linha.get(2), &contexto_certificado(empresa_id, &thumbprint, "senha"))?;
        let senha = std::str::from_utf8(&senha).map_err(|_| ErroBanco::DadoInvalido("senha do certificado".into()))?;
        Ok(CertificadoA1::carregar(&pfx, senha)?)
    }

    /// Troca a validade gravada do certificado ativo, para os testes simularem um certificado vencido
    /// (a conferência lê estas datas, não o `.pfx`).
    #[cfg(any(test, feature = "teste"))]
    pub async fn definir_validade_certificado(
        &self,
        empresa_id: i64,
        valido_de: &str,
        valido_ate: &str,
    ) -> Resultado<()> {
        sqlx::query("UPDATE certificado SET valido_de = ?, valido_ate = ? WHERE empresa_id = ? AND ativo = 1")
            .bind(valido_de)
            .bind(valido_ate)
            .bind(empresa_id)
            .execute(self.pool())
            .await?;
        Ok(())
    }

    /// Certificados em uso que vencem em até `dias` (inclui os já vencidos), do mais urgente ao menos:
    /// o próprio das empresas que o usam e o do escritório, com quantas empresas o usam (spec 0005, R7).
    pub async fn certificados_vencendo(&self, dias: i64) -> Resultado<Vec<VencimentoCertificado>> {
        let limite = crate::data_gravada(Utc::now() + chrono::Duration::days(dias));
        // `datetime()`: certificados importados por versões anteriores têm `+00:00` em vez de `Z`, e
        // como texto as duas formas não se comparam.
        let linhas = sqlx::query(
            "SELECT c.empresa_id, p.nome, c.titular, c.valido_ate FROM certificado c
             JOIN empresa e ON e.id = c.empresa_id JOIN pessoa p ON p.id = e.pessoa_id
             WHERE c.ativo = 1 AND e.ativa = 1 AND e.certificado_usado = 'proprio'
                 AND datetime(c.valido_ate) <= datetime(?)",
        )
        .bind(&limite)
        .fetch_all(self.pool())
        .await?;
        let mut lista = linhas
            .iter()
            .map(|r| {
                Ok(VencimentoCertificado {
                    empresa_id: r.get(0),
                    empresa: r.get(1),
                    titular: r.get(2),
                    valido_ate: data(r.get(3))?,
                    usado_por: None,
                })
            })
            .collect::<Resultado<Vec<_>>>()?;
        // O do escritório só alerta se alguma empresa o usa: sem uso, o vencimento não afeta a emissão.
        if let Some(escritorio) = self.certificado_escritorio().await?
            && !escritorio.empresas.is_empty()
            && escritorio.resumo.valido_ate <= Utc::now() + chrono::Duration::days(dias)
        {
            let n = escritorio.empresas.len() as i64;
            lista.push(VencimentoCertificado {
                empresa_id: None,
                empresa: format!(
                    "Certificado do escritório (usado por {n} {})",
                    if n == 1 { "empresa" } else { "empresas" }
                ),
                titular: escritorio.resumo.titular,
                valido_ate: escritorio.resumo.valido_ate,
                usado_por: Some(n),
            });
        }
        lista.sort_by_key(|v| v.valido_ate);
        Ok(lista)
    }
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;
    use nfse_core::modelo::{ApuracaoSimples, SituacaoSimples};

    pub const PFX: &[u8] = include_bytes!("../../nfse-cert/tests/fixtures/teste-ecnpj-aes.pfx");

    pub fn nova_empresa() -> NovaEmpresa {
        NovaEmpresa {
            cnpj: Cnpj::parse("11222333000181").unwrap(),
            nome: "EMPRESA TESTE LTDA".into(),
            inscricao_municipal: Some("12345".into()),
            municipio_emissor: "3511102".into(),
            regime: RegimeTributario {
                simples: SituacaoSimples::MeEpp,
                apuracao_simples: Some(ApuracaoSimples::TudoNoSimples),
                regime_especial: 0,
            },
            ambiente: Ambiente::Homologacao,
            serie: "1".into(),
            telefone: Some("1733334444".into()),
            email: None,
            chave_pix: None,
            receita_saude: None,
        }
    }

    pub async fn banco_com_empresa() -> (Banco, Cofre, Empresa) {
        let banco = Banco::em_memoria().await.unwrap();
        let cofre = banco.criar_cofre_rapido("senha-mestra").await.unwrap();
        let empresa = banco.cadastrar_empresa(&nova_empresa()).await.unwrap();
        (banco, cofre, empresa)
    }

    #[tokio::test]
    async fn cadastra_e_le_empresa() {
        let (banco, _, empresa) = banco_com_empresa().await;
        assert_eq!(empresa.cnpj.as_str(), "11222333000181");
        assert_eq!(empresa.regime.simples, SituacaoSimples::MeEpp);
        assert_eq!(banco.empresas().await.unwrap(), vec![empresa.clone()]);
        // IM: por padrão vai em Produção e não em Homologação (E0120 na Produção Restrita).
        assert_eq!(empresa.im_para_dps(Ambiente::Producao), Some("12345"));
        assert_eq!(empresa.im_para_dps(Ambiente::Homologacao), None);
        banco
            .definir_im_na_dps(empresa.id, Ambiente::Homologacao, true)
            .await
            .unwrap();
        assert_eq!(
            banco
                .empresa(empresa.id)
                .await
                .unwrap()
                .im_para_dps(Ambiente::Homologacao),
            Some("12345")
        );
        // Marcador de "sem IM" no cadastro não vai na DPS (E0120).
        for marcador in ["-", " - ", "0", "000", "."] {
            let mut sem_im = empresa.clone();
            sem_im.inscricao_municipal = Some(marcador.into());
            assert_eq!(sem_im.im_para_dps(Ambiente::Producao), None, "{marcador:?}");
        }

        assert!(matches!(
            banco.cadastrar_empresa(&nova_empresa()).await,
            Err(ErroBanco::Regra(_))
        ));
        let mut serie_web = nova_empresa();
        serie_web.serie = "70000".into();
        assert!(matches!(banco.cadastrar_empresa(&serie_web).await, Err(ErroBanco::Regra(m)) if m.contains("70000")));
    }

    #[test]
    fn certificado_usado_em_texto() {
        for c in [CertificadoUsado::Proprio, CertificadoUsado::Escritorio] {
            assert_eq!(c.como_texto().parse::<CertificadoUsado>().unwrap(), c);
        }
        assert!("outro".parse::<CertificadoUsado>().is_err());
        assert_eq!(CertificadoUsado::default(), CertificadoUsado::Proprio);
    }

    /// CA4 (spec 0005): o banco de antes da migração 0012, com empresa e certificado, migra com a
    /// empresa no certificado próprio.
    #[tokio::test]
    async fn empresas_existentes_ficam_com_certificado_proprio() {
        use std::str::FromStr;
        let opcoes = sqlx::sqlite::SqliteConnectOptions::from_str("sqlite::memory:")
            .unwrap()
            .foreign_keys(true);
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(opcoes)
            .await
            .unwrap();
        let todas = sqlx::migrate!("./migrations");
        let antes = sqlx::migrate::Migrator {
            migrations: todas.migrations.iter().filter(|m| m.version < 12).cloned().collect(),
            ..todas
        };
        antes.run(&pool).await.unwrap();
        for sql in [
            "INSERT INTO pessoa (id, tipo, documento, nome, atualizado_em) VALUES (1, 'cnpj', '11222333000181', 'EMPRESA', 'x')",
            "INSERT INTO empresa (id, pessoa_id, municipio_emissor, regime_json, ambiente, serie, criado_em)
             VALUES (1, 1, '3511102', '{\"simples\":\"nao_optante\",\"regime_especial\":0}', 'homologacao', '1', 'x')",
            "INSERT INTO certificado (empresa_id, pfx_cifrado, senha_cifrada, thumbprint, titular, emissor, valido_de,
                 valido_ate, importado_em) VALUES (1, x'00', x'00', 'AB', 'T', 'AC', 'x', 'x', 'x')",
        ] {
            sqlx::query(sql).execute(&pool).await.unwrap();
        }

        let banco = Banco::com_pool(pool);
        banco.preparar().await.unwrap();
        assert_eq!(
            banco.empresa(1).await.unwrap().certificado_usado,
            CertificadoUsado::Proprio
        );
        let documento: Option<String> = sqlx::query("SELECT documento FROM certificado")
            .fetch_one(banco.pool())
            .await
            .unwrap()
            .get(0);
        assert_eq!(
            documento, None,
            "o certificado de antes da 0012 fica sem documento (e-CNPJ)"
        );
        // Empresa cadastrada depois da migração também começa no próprio.
        let nova = banco.cadastrar_empresa(&nova_empresa()).await;
        assert!(nova.is_err(), "o CNPJ já existe");
        let mut outra = nova_empresa();
        outra.cnpj = Cnpj::parse("12ABC34501DE35").unwrap();
        assert_eq!(
            banco.cadastrar_empresa(&outra).await.unwrap().certificado_usado,
            CertificadoUsado::Proprio
        );
    }

    #[tokio::test]
    async fn atualiza_dados_cadastrais() {
        let (banco, _, empresa) = banco_com_empresa().await;
        let mut dados = nova_empresa();
        dados.nome = "NOME NOVO LTDA".into();
        dados.ambiente = Ambiente::Producao;
        dados.serie = "2".into();
        dados.inscricao_municipal = None;
        dados.telefone = None;
        dados.chave_pix = Some(ChavePix::parse("+55 17 99999-8888").unwrap());
        let nova = banco.atualizar_empresa(empresa.id, &dados).await.unwrap();
        assert_eq!(nova.chave_pix.as_ref().map(ChavePix::as_str), Some("+5517999998888"));
        assert_eq!(banco.empresa(empresa.id).await.unwrap().chave_pix, nova.chave_pix);
        assert_eq!(nova.nome, "NOME NOVO LTDA");
        assert_eq!(nova.ambiente, Ambiente::Producao);
        assert_eq!(nova.serie, "2");
        assert_eq!(nova.inscricao_municipal, None);
        assert_eq!(nova.telefone, None);

        dados.cnpj = Cnpj::parse("12ABC34501DE35").unwrap();
        assert!(matches!(
            banco.atualizar_empresa(empresa.id, &dados).await,
            Err(ErroBanco::Regra(m)) if m.contains("CNPJ")
        ));
        let mut serie_web = nova_empresa();
        serie_web.serie = "70000".into();
        assert!(banco.atualizar_empresa(empresa.id, &serie_web).await.is_err());
    }

    pub fn psicologo() -> ReceitaSaude {
        ReceitaSaude {
            cpf_titular: Cpf::parse("39053344705").unwrap(),
            ocupacao: Ocupacao::Psicologo,
            registro: Some("CRP 06/12345".into()),
        }
    }

    #[tokio::test]
    async fn secao_receita_saude_e_gravada_lida_e_retirada() {
        let (banco, _, empresa) = banco_com_empresa().await;
        assert_eq!(empresa.receita_saude, None);

        let mut dados = nova_empresa();
        dados.receita_saude = Some(psicologo());
        let saude = banco.atualizar_empresa(empresa.id, &dados).await.unwrap();
        assert_eq!(saude.receita_saude, Some(psicologo()));
        assert_eq!(banco.empresas().await.unwrap()[0].receita_saude, Some(psicologo()));

        let mut sem_registro = psicologo();
        sem_registro.registro = None;
        dados.receita_saude = Some(sem_registro.clone());
        let lida = banco.atualizar_empresa(empresa.id, &dados).await.unwrap();
        assert_eq!(lida.receita_saude, Some(sem_registro));

        // Registro com mais de 15 caracteres não é gravado (CA17).
        let mut longo = psicologo();
        longo.registro = Some("1234567890123456".into());
        dados.receita_saude = Some(longo);
        assert!(matches!(
            banco.atualizar_empresa(empresa.id, &dados).await,
            Err(ErroBanco::Regra(m)) if m.starts_with("receita_saude.registro: ")
        ));
        assert!(banco.empresa(empresa.id).await.unwrap().receita_saude.is_some());

        dados.receita_saude = None;
        let sem = banco.atualizar_empresa(empresa.id, &dados).await.unwrap();
        assert_eq!(sem.receita_saude, None);

        // Cadastro novo já com a seção.
        let mut nova = nova_empresa();
        nova.cnpj = Cnpj::parse("12ABC34501DE35").unwrap();
        nova.receita_saude = Some(psicologo());
        let cadastrada = banco.cadastrar_empresa(&nova).await.unwrap();
        assert_eq!(cadastrada.receita_saude, Some(psicologo()));
    }

    #[tokio::test]
    async fn certificado_cifrado_e_reaberto() {
        let (banco, cofre, empresa) = banco_com_empresa().await;
        let importado = banco
            .importar_certificado(&cofre, empresa.id, PFX, "1234")
            .await
            .unwrap();
        assert!(importado.avisos.is_empty(), "e-CNPJ da empresa não tem aviso");
        let info = importado.info;
        assert!(info.client_auth);

        // O .pfx não fica em claro no banco.
        let blob: Vec<u8> = sqlx::query("SELECT pfx_cifrado FROM certificado")
            .fetch_one(banco.pool())
            .await
            .unwrap()
            .get(0);
        assert!(!blob.windows(PFX.len().min(64)).any(|j| j == &PFX[..PFX.len().min(64)]));

        let cert = banco.certificado_ativo(&cofre, empresa.id).await.unwrap();
        assert_eq!(cert.info().thumbprint, info.thumbprint);

        // Reimportar o mesmo não duplica; continua um ativo só.
        banco
            .importar_certificado(&cofre, empresa.id, PFX, "1234")
            .await
            .unwrap();
        let ativos: i64 = sqlx::query("SELECT COUNT(*) FROM certificado WHERE ativo = 1")
            .fetch_one(banco.pool())
            .await
            .unwrap()
            .get(0);
        assert_eq!(ativos, 1);

        // Vence em ~10 anos: aparece numa janela de 4000 dias, não numa de 30.
        assert!(banco.certificados_vencendo(30).await.unwrap().is_empty());
        assert_eq!(banco.certificados_vencendo(4000).await.unwrap().len(), 1);

        // Gravado por versão anterior (`+00:00` e frações): continua comparado como data.
        let hoje = Utc::now().format("%Y-%m-%d").to_string();
        sqlx::query("UPDATE certificado SET valido_ate = ?")
            .bind(format!("{hoje}T00:00:00.5+00:00"))
            .execute(banco.pool())
            .await
            .unwrap();
        assert_eq!(banco.certificados_vencendo(0).await.unwrap().len(), 1);
        let valido: String = sqlx::query("SELECT valido_de FROM certificado")
            .fetch_one(banco.pool())
            .await
            .unwrap()
            .get(0);
        assert!(valido.ends_with('Z'), "{valido}");
    }

    #[tokio::test]
    async fn validade_do_certificado_ativo_sem_o_cofre() {
        let (banco, cofre, empresa) = banco_com_empresa().await;
        assert!(banco.certificado_proprio(empresa.id).await.unwrap().is_none());
        banco
            .importar_certificado(&cofre, empresa.id, PFX, "1234")
            .await
            .unwrap();
        let resumo = banco.certificado_proprio(empresa.id).await.unwrap().unwrap();
        assert!(resumo.valido_de < Utc::now() && Utc::now() < resumo.valido_ate);
        assert_eq!(resumo.documento, Some(Inscricao::Cnpj(empresa.cnpj.clone())));
        sqlx::query("UPDATE certificado SET valido_ate = '2026-11-10T23:59:59Z'")
            .execute(banco.pool())
            .await
            .unwrap();
        let ate = banco.certificado_proprio(empresa.id).await.unwrap().unwrap().valido_ate;
        assert_eq!(ate.format("%d/%m/%Y").to_string(), "10/11/2026");
        sqlx::query("UPDATE certificado SET ativo = 0")
            .execute(banco.pool())
            .await
            .unwrap();
        assert!(banco.certificado_proprio(empresa.id).await.unwrap().is_none());
    }

    #[tokio::test]
    async fn recusa_certificado_de_outra_empresa() {
        let banco = Banco::em_memoria().await.unwrap();
        let cofre = banco.criar_cofre_rapido("senha-mestra").await.unwrap();
        let mut outra = nova_empresa();
        outra.cnpj = Cnpj::parse("12ABC34501DE35").unwrap();
        let empresa = banco.cadastrar_empresa(&outra).await.unwrap();
        let erro = banco
            .importar_certificado(&cofre, empresa.id, PFX, "1234")
            .await
            .unwrap_err();
        assert!(matches!(erro, ErroBanco::Regra(m) if m.contains("não da empresa")));
    }

    /// CA15 (spec 0005): e-CPF aceito como certificado próprio, com o aviso do vínculo.
    #[tokio::test]
    async fn ecpf_aceito_como_certificado_proprio_com_aviso() {
        let (banco, cofre, empresa) = banco_com_empresa().await;
        let pfx = nfse_cert::teste::PfxDeTeste::ecpf("52998224725").gerar("1234");
        let importado = banco
            .importar_certificado(&cofre, empresa.id, &pfx, "1234")
            .await
            .unwrap();
        assert_eq!(importado.avisos.len(), 1);
        assert!(importado.avisos[0].contains("CPF 529.982.247-25"));
        assert!(importado.avisos[0].contains("responsável legal") && importado.avisos[0].contains("procuração"));
        let cert = banco.certificado_ativo(&cofre, empresa.id).await.unwrap();
        assert_eq!(cert.info().thumbprint, importado.info.thumbprint);
        let documento: Option<String> = sqlx::query("SELECT documento FROM certificado WHERE ativo = 1")
            .fetch_one(banco.pool())
            .await
            .unwrap()
            .get(0);
        assert_eq!(documento.as_deref(), Some("52998224725"));
    }

    /// CA16 e CA17 (spec 0005): e-CNPJ de outra raiz e certificado sem documento continuam recusados.
    #[tokio::test]
    async fn recusa_ecnpj_de_outra_raiz_e_certificado_sem_documento() {
        let (banco, cofre, empresa) = banco_com_empresa().await;
        let outra_raiz = nfse_cert::teste::PfxDeTeste::ecnpj("12ABC34501DE35").gerar("1234");
        let erro = banco
            .importar_certificado(&cofre, empresa.id, &outra_raiz, "1234")
            .await
            .unwrap_err();
        assert!(
            matches!(&erro, ErroBanco::Regra(m) if m.contains("não da empresa")),
            "{erro}"
        );
        let sem = nfse_cert::teste::PfxDeTeste::sem_documento().gerar("1234");
        let erro = banco
            .importar_certificado(&cofre, empresa.id, &sem, "1234")
            .await
            .unwrap_err();
        assert!(matches!(&erro, ErroBanco::Regra(m) if m.contains("nem CPF")), "{erro}");
        let ativos: i64 = sqlx::query("SELECT COUNT(*) FROM certificado")
            .fetch_one(banco.pool())
            .await
            .unwrap()
            .get(0);
        assert_eq!(ativos, 0);
    }

    /// Mensagens da conferência comum (as mesmas do certificado do escritório, CA2).
    #[tokio::test]
    async fn recusa_vencido_sem_client_auth_e_senha_errada() {
        let (banco, cofre, empresa) = banco_com_empresa().await;
        let casos = [
            (
                nfse_cert::teste::PfxDeTeste::ecpf("52998224725")
                    .vencido()
                    .gerar("1234"),
                "1234",
                "vencido em",
            ),
            (
                nfse_cert::teste::PfxDeTeste::ecpf("52998224725")
                    .sem_client_auth()
                    .gerar("1234"),
                "1234",
                "Client Authentication",
            ),
            (
                nfse_cert::teste::PfxDeTeste::ecpf("52998224725").gerar("1234"),
                "errada",
                "senha incorreta",
            ),
        ];
        for (pfx, senha, trecho) in casos {
            let erro = banco
                .importar_certificado(&cofre, empresa.id, &pfx, senha)
                .await
                .unwrap_err();
            assert!(erro.to_string().contains(trecho), "{erro}");
        }
    }

    #[tokio::test]
    async fn senha_mestra_errada_nao_abre_certificado() {
        let (banco, cofre, empresa) = banco_com_empresa().await;
        banco
            .importar_certificado(&cofre, empresa.id, PFX, "1234")
            .await
            .unwrap();
        let (outro_cofre, _) = crate::cofre::testes::cofre_rapido("outra-senha!");
        assert!(matches!(
            banco.certificado_ativo(&outro_cofre, empresa.id).await,
            Err(ErroBanco::Cofre(_))
        ));
    }
}
