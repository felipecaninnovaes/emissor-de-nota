//! Cadastro de imóveis do locador para a nota de locação (subitem 99.03, spec 0007).
//!
//! As unidades e os ajustes padrão ficam em `unidades_json` (ADR 0019). A nota não lê o cadastro
//! depois de emitida: o pedido e a DPS gravada levam uma cópia do imóvel, com `id_cadastro`.

use sqlx::Row;
use sqlx::sqlite::SqliteRow;

use nfse_core::Percentual;
use nfse_core::locacao::UnidadeImobiliaria;

use crate::{Banco, ErroBanco, Resultado, agora, de_json, json};

/// Imóvel do cadastro de uma empresa (o locador).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Imovel {
    /// `None` antes de gravar.
    pub id: Option<i64>,
    pub empresa_id: i64,
    /// Nome para a tela (ex.: "Sala 12 do Edifício Central").
    pub descricao: String,
    /// Município do imóvel (IBGE), o `cMun` do grupo `imovel`.
    pub municipio: String,
    /// Parte do locador, de 0,01 a 100,00%.
    pub copropriedade: Percentual,
    /// `pessoa_id` do inquilino padrão, vinculado à empresa como tomador.
    pub inquilino: Option<i64>,
    /// De 1 a 99 unidades, com os ajustes padrão da base de cálculo.
    pub unidades: Vec<UnidadeImobiliaria>,
}

const SELECT_IMOVEL: &str =
    "SELECT id, empresa_id, descricao, municipio, copropriedade, inquilino_pessoa_id, unidades_json FROM imovel";

fn imovel_de(r: &SqliteRow) -> Resultado<Imovel> {
    Ok(Imovel {
        id: Some(r.get(0)),
        empresa_id: r.get(1),
        descricao: r.get(2),
        municipio: r.get(3),
        copropriedade: Percentual::de_centesimos(r.get(4)),
        inquilino: r.get(5),
        unidades: de_json(r.get(6), "unidades")?,
    })
}

impl Imovel {
    /// Regras de cadastro; o erro começa pelo campo (`copropriedade: ...`, `unidades[2].cib: ...`)
    /// para a tela pôr a mensagem junto dele. A NBS dos ajustes é conferida na nota, que conhece o
    /// serviço.
    pub fn validar(&self) -> Resultado<()> {
        let mut erros = Vec::new();
        let descricao = self.descricao.trim();
        if descricao.is_empty() || descricao.chars().count() > 150 {
            erros.push("descricao: informe de 1 a 150 caracteres".to_owned());
        }
        if self.municipio.len() != 7 || !self.municipio.bytes().all(|b| b.is_ascii_digit()) {
            erros.push("municipio: informe o código IBGE do município, com 7 dígitos".to_owned());
        }
        if !(1..=10_000).contains(&self.copropriedade.centesimos()) {
            erros.push("copropriedade: deve ser maior que 0 e no máximo 100,00%".to_owned());
        }
        erros.extend(nfse_core::modelo::erros_das_unidades(&self.unidades));
        match erros.into_iter().next() {
            Some(erro) => Err(ErroBanco::Regra(erro)),
            None => Ok(()),
        }
    }
}

/// INSERT ou UPDATE do imóvel já validado, no pool ou numa transação. Só atualiza imóvel ativo da
/// própria empresa: o id que vem da tela não muda o dono.
pub(crate) async fn gravar_imovel<'e, E: sqlx::SqliteExecutor<'e>>(executor: E, i: &Imovel) -> Resultado<i64> {
    let consulta = match i.id {
        None => sqlx::query(
            "INSERT INTO imovel (empresa_id, descricao, municipio, copropriedade, inquilino_pessoa_id,
                 unidades_json, criado_em) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7) RETURNING id",
        ),
        Some(_) => sqlx::query(
            "UPDATE imovel SET descricao = ?2, municipio = ?3, copropriedade = ?4, inquilino_pessoa_id = ?5,
                 unidades_json = ?6 WHERE id = ?8 AND empresa_id = ?1 AND ativo = 1 RETURNING id",
        ),
    };
    let mut consulta = consulta
        .bind(i.empresa_id)
        .bind(i.descricao.trim())
        .bind(&i.municipio)
        .bind(i.copropriedade.centesimos())
        .bind(i.inquilino)
        .bind(json(&i.unidades))
        .bind(agora());
    if let Some(id) = i.id {
        consulta = consulta.bind(id);
    }
    let id = consulta
        .fetch_optional(executor)
        .await?
        .ok_or(ErroBanco::NaoEncontrado("imóvel"))?
        .get(0);
    Ok(id)
}

impl Banco {
    /// Insere (sem `id`) ou atualiza o imóvel. Devolve o id.
    pub async fn salvar_imovel(&self, i: &Imovel) -> Resultado<i64> {
        i.validar()?;
        if let Some(pessoa) = i.inquilino {
            self.tomador(i.empresa_id, pessoa).await.map_err(|e| match e {
                ErroBanco::NaoEncontrado(_) => {
                    ErroBanco::Regra("inquilino: escolha um tomador cadastrado nesta empresa".into())
                }
                outro => outro,
            })?;
        }
        gravar_imovel(self.pool(), i).await
    }

    /// Imóveis ativos da empresa, pela descrição.
    pub async fn imoveis(&self, empresa_id: i64) -> Resultado<Vec<Imovel>> {
        sqlx::query(&format!(
            "{SELECT_IMOVEL} WHERE empresa_id = ? AND ativo = 1 ORDER BY descricao"
        ))
        .bind(empresa_id)
        .fetch_all(self.pool())
        .await?
        .iter()
        .map(imovel_de)
        .collect()
    }

    /// O imóvel, mesmo desativado (a nota copiada pode ser de um imóvel que saiu do cadastro).
    pub async fn imovel(&self, id: i64) -> Resultado<Imovel> {
        let linha = sqlx::query(&format!("{SELECT_IMOVEL} WHERE id = ?"))
            .bind(id)
            .fetch_optional(self.pool())
            .await?
            .ok_or(ErroBanco::NaoEncontrado("imóvel"))?;
        imovel_de(&linha)
    }

    /// Exclusão lógica. Recusada enquanto houver nota do imóvel em `enviando` ou `incerta` (R14):
    /// a resposta da Sefin ainda pode chegar, e o imóvel tem de continuar na tela.
    pub async fn desativar_imovel(&self, id: i64) -> Resultado<()> {
        // Conferência e escrita na mesma transação: uma emissão não passa a `enviando` no meio.
        let mut tx = self.transacao().await?;
        let pendentes: i64 = sqlx::query(
            "SELECT COUNT(*) FROM dps
             WHERE situacao IN ('enviando', 'incerta')
               AND json_extract(modelo_json, '$.ibs_cbs.imovel.id_cadastro') = ?",
        )
        .bind(id)
        .fetch_one(&mut *tx)
        .await?
        .get(0);
        if pendentes > 0 {
            return Err(ErroBanco::Regra(
                "há nota deste imóvel sem resposta da Sefin; verifique-a em Notas emitidas antes de excluir o imóvel"
                    .into(),
            ));
        }
        sqlx::query("UPDATE imovel SET ativo = 0 WHERE id = ?")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;
    use crate::dps::testes::{modelo_para, nfse_recebida};
    use crate::empresas::testes::banco_com_empresa;
    use nfse_core::Valor;
    use nfse_core::locacao::{AjusteBc, EnderecoImovel, IdentificacaoUnidade, TipoAjusteBc};

    /// Imóvel fictício com uma unidade por CIB (condomínio e IPTU) e outra por endereço.
    pub(crate) fn imovel(empresa_id: i64) -> Imovel {
        let ajuste = |tipo, valor: &str| AjusteBc {
            tipo,
            descricao: None,
            valor: Valor::parse(valor).unwrap(),
        };
        Imovel {
            id: None,
            empresa_id,
            descricao: "Sala comercial de teste".into(),
            municipio: "3511102".into(),
            copropriedade: Percentual::parse("50").unwrap(),
            inquilino: None,
            unidades: vec![
                UnidadeImobiliaria {
                    inscricao_imobiliaria: Some("01.02.003".into()),
                    identificacao: IdentificacaoUnidade::Cib("ABCD1234".into()),
                    ajustes: vec![
                        ajuste(TipoAjusteBc::Tributos, "120"),
                        ajuste(TipoAjusteBc::Condominio, "500"),
                    ],
                },
                UnidadeImobiliaria {
                    inscricao_imobiliaria: None,
                    identificacao: IdentificacaoUnidade::Endereco(EnderecoImovel {
                        cep: "15800000".into(),
                        logradouro: "RUA EXEMPLO".into(),
                        numero: "10".into(),
                        complemento: Some("FUNDOS".into()),
                        bairro: None,
                    }),
                    ajustes: Vec::new(),
                },
            ],
        }
    }

    fn regra(r: Resultado<i64>) -> String {
        match r {
            Err(ErroBanco::Regra(m)) => m,
            outro => panic!("esperava erro de regra, veio {outro:?}"),
        }
    }

    #[tokio::test]
    async fn salva_e_le_igual() {
        // CA2 (R2)
        let (banco, _, empresa) = banco_com_empresa().await;
        let mut i = imovel(empresa.id);
        let id = banco.salvar_imovel(&i).await.unwrap();
        i.id = Some(id);
        assert_eq!(banco.imovel(id).await.unwrap(), i);
        assert_eq!(banco.imoveis(empresa.id).await.unwrap(), vec![i.clone()]);

        i.unidades[0].ajustes[1].valor = Valor::parse("520").unwrap();
        assert_eq!(banco.salvar_imovel(&i).await.unwrap(), id);
        assert_eq!(banco.imovel(id).await.unwrap(), i);
    }

    #[tokio::test]
    async fn recusa_unidades_e_copropriedade_fora_do_limite() {
        // CA3 (R2): o erro começa pelo campo, para a tela pôr a mensagem junto dele.
        let (banco, _, empresa) = banco_com_empresa().await;
        let mut sem_unidade = imovel(empresa.id);
        sem_unidade.unidades.clear();
        assert!(regra(banco.salvar_imovel(&sem_unidade).await).starts_with("unidades:"));

        let mut cem = imovel(empresa.id);
        cem.unidades = vec![cem.unidades[1].clone(); 100];
        assert!(regra(banco.salvar_imovel(&cem).await).starts_with("unidades:"));
        cem.unidades.pop();
        banco.salvar_imovel(&cem).await.expect("99 unidades é o limite");

        for p in ["0", "100.01"] {
            let mut i = imovel(empresa.id);
            i.copropriedade = Percentual::parse(p).unwrap();
            assert!(
                regra(banco.salvar_imovel(&i).await).starts_with("copropriedade:"),
                "{p}"
            );
        }

        let mut cib = imovel(empresa.id);
        cib.unidades[0].identificacao = IdentificacaoUnidade::Cib("ABC".into());
        assert!(regra(banco.salvar_imovel(&cib).await).starts_with("unidades[1].cib:"));

        let mut outros = imovel(empresa.id);
        outros.unidades[1].ajustes = vec![AjusteBc {
            tipo: TipoAjusteBc::Outros,
            descricao: None,
            valor: Valor::parse("10").unwrap(),
        }];
        assert!(regra(banco.salvar_imovel(&outros).await).starts_with("unidades[2].ajustes[1]:"));

        let mut municipio = imovel(empresa.id);
        municipio.municipio = "351110".into();
        assert!(regra(banco.salvar_imovel(&municipio).await).starts_with("municipio:"));
        assert_eq!(banco.imoveis(empresa.id).await.unwrap().len(), 1, "só o de 99 unidades");
    }

    #[tokio::test]
    async fn recusa_inquilino_e_imovel_de_outra_empresa() {
        let (banco, _, empresa) = banco_com_empresa().await;
        let mut i = imovel(empresa.id);
        i.inquilino = Some(999);
        assert!(regra(banco.salvar_imovel(&i).await).starts_with("inquilino:"));

        let mut outra = crate::empresas::testes::nova_empresa();
        outra.cnpj = nfse_core::Cnpj::parse("11222333000262").unwrap();
        let outra = banco.cadastrar_empresa(&outra).await.unwrap();
        i.inquilino = None;
        let id = banco.salvar_imovel(&i).await.unwrap();
        let mut alheio = imovel(outra.id);
        alheio.id = Some(id);
        assert!(matches!(
            banco.salvar_imovel(&alheio).await,
            Err(ErroBanco::NaoEncontrado(_))
        ));
        assert_eq!(banco.imovel(id).await.unwrap().empresa_id, empresa.id);
    }

    #[tokio::test]
    async fn nao_desativa_com_nota_incerta() {
        // CA19 (R14): a nota guarda a própria cópia; o imóvel só sai depois da resposta da Sefin.
        let (banco, _, empresa) = banco_com_empresa().await;
        let mut i = imovel(empresa.id);
        let id = banco.salvar_imovel(&i).await.unwrap();
        i.id = Some(id);

        let r = banco.reservar_dps(empresa.id).await.unwrap();
        let mut modelo = modelo_para(&r);
        let ibs_cbs = modelo.ibs_cbs.get_or_insert_with(|| nfse_core::modelo::IbsCbs {
            consumo_pessoal: None,
            indicador_operacao: "020101".into(),
            destinatario_diferente_do_tomador: false,
            cst: "200".into(),
            classificacao_tributaria: "200027".into(),
            governamental: None,
            imovel: None,
            bens_moveis: Vec::new(),
        });
        ibs_cbs.imovel = Some(nfse_core::locacao::Imovel {
            id_cadastro: Some(id),
            municipio: i.municipio.clone(),
            locacao: nfse_core::locacao::Locacao {
                copropriedade: i.copropriedade,
                total_operacao: Valor::parse("3000").unwrap(),
                desconto_incondicionado_total: None,
                desconto_condicionado_total: None,
                vencimento_original: None,
            },
            unidades: i.unidades.clone(),
        });
        banco.registrar_envio(r.id, &modelo, "<DPS/>").await.unwrap();
        banco.registrar_incerta(r.id, "timeout").await.unwrap();
        let gravado = || async {
            sqlx::query("SELECT modelo_json FROM dps WHERE id = ?")
                .bind(r.id)
                .fetch_one(banco.pool())
                .await
                .unwrap()
                .get::<String, _>(0)
        };
        let antes = gravado().await;

        i.unidades[0].ajustes.clear();
        banco.salvar_imovel(&i).await.unwrap();
        assert_eq!(gravado().await, antes, "a DPS gravada não muda com o cadastro");
        assert!(matches!(
            banco.desativar_imovel(id).await,
            Err(ErroBanco::Regra(m)) if m.contains("sem resposta")
        ));
        assert_eq!(banco.imoveis(empresa.id).await.unwrap().len(), 1);

        banco.registrar_autorizacao(r.id, &nfse_recebida()).await.unwrap();
        banco.desativar_imovel(id).await.unwrap();
        assert!(banco.imoveis(empresa.id).await.unwrap().is_empty());
        assert_eq!(
            banco.imovel(id).await.unwrap().id,
            Some(id),
            "desativado continua legível"
        );
    }
}
