//! Exportação e importação de empresas entre máquinas (`.nfemp`, ADR 0015).
//!
//! O arquivo leva só cadastros: a empresa, os serviços ativos, os tomadores vinculados e as
//! recorrências ativas. Notas, numeração, certificados e configurações ficam na origem. O conteúdo
//! (JSON) vai cifrado com uma senha própria da exportação (Argon2id + AES-256-GCM, pelo [`Cofre`]),
//! nunca com a senha mestra: o arquivo é para outro operador abrir.
//!
//! Formato: `NFEMP1`, tamanho do cabeçalho (u32 big-endian), cabeçalho do cofre (JSON, sem segredo)
//! e `nonce || texto cifrado` do pacote.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use sqlx::Row;

use nfse_core::locacao::UnidadeImobiliaria;
use nfse_core::modelo::{Ambiente, Destinatario, Obra, RegimeTributario, Tomador};
use nfse_core::receita_saude::ReceitaSaude;
use nfse_core::{ChavePix, Cnpj, Percentual, Valor};

use crate::empresas::{NovaEmpresa, ambiente_texto, colunas_receita_saude, validar};
use crate::imoveis::{Imovel, gravar_imovel};
use crate::servicos::{Servico, Tributacao, chave_nome, gravar_servico};
use crate::tomadores::{SELECT_TOMADOR, TipoTomador, gravar_tomador, tipo_e_numero, tomador_de};
use crate::{Banco, CabecalhoCofre, Cofre, ErroBanco, ErroCofre, Resultado, agora, auditar_em, de_json, json};

pub const EXTENSAO: &str = "nfemp";
const MAGICO: &[u8] = b"NFEMP1";
const VERSAO: u32 = 1;
const CONTEXTO: &str = "exportacao-empresas:v1";
const TETO_CABECALHO: usize = 4096;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PacoteEmpresas {
    pub versao: u32,
    pub gerado_em: String,
    pub empresas: Vec<EmpresaExportada>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EmpresaExportada {
    pub cnpj: String,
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
    /// Ausente nos arquivos gerados antes da versão que trouxe a chave PIX.
    #[serde(default)]
    pub chave_pix: Option<String>,
    pub servicos: Vec<ServicoExportado>,
    pub tomadores: Vec<TomadorExportado>,
    pub recorrencias: Vec<RecorrenciaExportada>,
    /// Ausente nos arquivos gerados antes do cadastro de imóveis (spec 0007).
    #[serde(default)]
    pub imoveis: Vec<ImovelExportado>,
    /// Seção Receita Saúde (spec 0009, R16). Ausente nos arquivos anteriores a ela: a do destino fica.
    #[serde(default)]
    pub receita_saude: Option<ReceitaSaude>,
}

/// Imóvel do locador (spec 0007, R15), com as unidades e os ajustes padrão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImovelExportado {
    pub descricao: String,
    pub municipio: String,
    /// Centésimos de ponto percentual (10000 = 100,00%).
    pub copropriedade: i64,
    /// Documento do inquilino padrão (um dos `tomadores` do pacote).
    pub documento_inquilino: Option<String>,
    pub unidades: Vec<UnidadeImobiliaria>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ServicoExportado {
    pub nome: String,
    pub descricao: String,
    pub codigo_trib_nac: String,
    pub codigo_trib_mun: Option<String>,
    pub nbs: Option<String>,
    pub tributacao: Tributacao,
    /// Centésimos.
    pub valor_sugerido: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TomadorExportado {
    pub tomador: Tomador,
    pub emails: Option<String>,
    pub observacao: Option<String>,
    pub retem_federais: bool,
    pub retem_iss: bool,
    /// Pacotes antigos não têm o campo: tomador privado.
    #[serde(default)]
    pub tipo: TipoTomador,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecorrenciaExportada {
    /// Documento do tomador (um dos `tomadores` do pacote); `None` = nota sem tomador.
    pub documento_tomador: Option<String>,
    /// Nome do serviço (um dos `servicos` do pacote).
    pub servico: String,
    /// Centésimos; `None` = valor sugerido do serviço.
    pub valor: Option<i64>,
    pub descricao: Option<String>,
    pub informacoes_complementares: Option<String>,
    pub obra: Option<Obra>,
    /// Ausente nos arquivos anteriores à spec 0009: sem beneficiário.
    #[serde(default)]
    pub beneficiario: Option<Destinatario>,
}

/// Como a empresa do arquivo entra nesta máquina.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SituacaoImportacao {
    /// Não existe aqui: é cadastrada e a numeração precisa ser conferida na Sefin.
    Nova,
    /// Já existe: atualiza os dados cadastrais; ambiente, série e numeração ficam.
    Existente,
    /// Existe arquivada (tinha notas): volta ativa com o histórico.
    Arquivada,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PreviaEmpresa {
    pub cnpj: String,
    pub nome: String,
    pub situacao: SituacaoImportacao,
    pub servicos: usize,
    pub tomadores: usize,
    pub recorrencias: usize,
    pub imoveis: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct ResumoImportacaoEmpresa {
    pub cnpj: String,
    pub nome: String,
    pub nova: bool,
    pub servicos_novos: usize,
    pub servicos_atualizados: usize,
    pub tomadores: usize,
    pub recorrencias_novas: usize,
    pub recorrencias_atualizadas: usize,
    pub imoveis_novos: usize,
    pub imoveis_atualizados: usize,
}

fn erro_senha(e: ErroCofre) -> ErroBanco {
    ErroBanco::Regra(match e {
        ErroCofre::SenhaCurta => "a senha da exportação precisa ter pelo menos 10 caracteres".into(),
        ErroCofre::SenhaFraca => {
            "senha da exportação fácil de adivinhar (só números, sequência ou palavra comum); use uma frase".into()
        }
        ErroCofre::SenhaIncorreta => "senha incorreta para este arquivo".into(),
        ErroCofre::Corrompido => "arquivo de exportação corrompido ou alterado".into(),
        ErroCofre::Parametros(p) => format!("arquivo de exportação inválido: {p}"),
    })
}

fn arquivo_invalido() -> ErroBanco {
    ErroBanco::Regra("o arquivo não é uma exportação de empresas deste emissor".into())
}

/// Texto aparado; vazio vira `None` (como as recorrências são gravadas).
fn vazio(t: &Option<String>) -> Option<String> {
    t.as_deref().map(str::trim).filter(|t| !t.is_empty()).map(str::to_owned)
}

/// Cifra o pacote com a senha da exportação (Argon2id com os parâmetros do cofre; demora: chamar
/// fora do runtime assíncrono). Recusa senha curta ou previsível.
pub fn cifrar_pacote(pacote: &PacoteEmpresas, senha: &str) -> Resultado<Vec<u8>> {
    let (cofre, cabecalho) = Cofre::criar(senha).map_err(erro_senha)?;
    cifrar_com(pacote, &cofre, &cabecalho)
}

fn cifrar_com(pacote: &PacoteEmpresas, cofre: &Cofre, cabecalho: &CabecalhoCofre) -> Resultado<Vec<u8>> {
    let cabecalho = serde_json::to_vec(cabecalho).expect("cabeçalho serializa");
    let conteudo = zeroize::Zeroizing::new(serde_json::to_vec(pacote).expect("pacote serializa"));
    let cifrado = cofre.cifrar(&conteudo, CONTEXTO).map_err(erro_senha)?;
    let mut saida = Vec::with_capacity(MAGICO.len() + 4 + cabecalho.len() + cifrado.len());
    saida.extend_from_slice(MAGICO);
    saida.extend_from_slice(&(cabecalho.len() as u32).to_be_bytes());
    saida.extend_from_slice(&cabecalho);
    saida.extend_from_slice(&cifrado);
    Ok(saida)
}

/// Abre o arquivo com a senha da exportação (também demora, como [`cifrar_pacote`]).
pub fn decifrar_pacote(bytes: &[u8], senha: &str) -> Resultado<PacoteEmpresas> {
    let resto = bytes.strip_prefix(MAGICO).ok_or_else(arquivo_invalido)?;
    let (tamanho, resto) = resto.split_first_chunk::<4>().ok_or_else(arquivo_invalido)?;
    let tamanho = u32::from_be_bytes(*tamanho) as usize;
    if tamanho > TETO_CABECALHO || tamanho > resto.len() {
        return Err(arquivo_invalido());
    }
    let (cabecalho, cifrado) = resto.split_at(tamanho);
    let cabecalho: CabecalhoCofre = serde_json::from_slice(cabecalho).map_err(|_| arquivo_invalido())?;
    let cofre = Cofre::abrir(senha, &cabecalho).map_err(erro_senha)?;
    let conteudo = cofre.decifrar(cifrado, CONTEXTO).map_err(erro_senha)?;
    let pacote: PacoteEmpresas = serde_json::from_slice(&conteudo)
        .map_err(|e| ErroBanco::Regra(format!("conteúdo da exportação inválido: {e}")))?;
    if pacote.versao != VERSAO {
        return Err(ErroBanco::Regra(format!(
            "exportação feita por uma versão mais nova do emissor (formato {}); atualize este",
            pacote.versao
        )));
    }
    Ok(pacote)
}

impl Banco {
    /// Monta o pacote das empresas (ativas) dadas, com serviços, tomadores e recorrências ativos.
    pub async fn exportar_empresas(&self, empresa_ids: &[i64]) -> Resultado<PacoteEmpresas> {
        if empresa_ids.is_empty() {
            return Err(ErroBanco::Regra("escolha ao menos uma empresa para exportar".into()));
        }
        let mut empresas = Vec::new();
        for &id in empresa_ids {
            let e = self.empresa(id).await?;
            let receita_saude = e.receita_saude.clone();
            if !e.ativa {
                return Err(ErroBanco::NaoEncontrado("empresa"));
            }
            let servicos = self
                .servicos(id)
                .await?
                .into_iter()
                .map(|s| ServicoExportado {
                    nome: s.nome,
                    descricao: s.descricao,
                    codigo_trib_nac: s.codigo_trib_nac,
                    codigo_trib_mun: s.codigo_trib_mun,
                    nbs: s.nbs,
                    tributacao: s.tributacao,
                    valor_sugerido: s.valor_sugerido.map(|v| v.centesimos()),
                })
                .collect();
            let tomadores = sqlx::query(&format!("{SELECT_TOMADOR} WHERE v.empresa_id = ? ORDER BY p.nome"))
                .bind(id)
                .fetch_all(self.pool())
                .await?
                .iter()
                .map(|r| {
                    tomador_de(r).map(|t| TomadorExportado {
                        tomador: t.tomador,
                        emails: t.emails,
                        observacao: t.observacao,
                        retem_federais: t.retem_federais,
                        retem_iss: t.retem_iss,
                        tipo: t.tipo,
                    })
                })
                .collect::<Resultado<Vec<_>>>()?;
            // Recorrência de serviço desativado não sai: o serviço não vai no pacote.
            let recorrencias = sqlx::query(
                "SELECT p.documento, s.nome, r.valor, r.descricao, r.informacoes_complementares, r.obra_json,
                     r.beneficiario_json
                 FROM recorrencia r JOIN servico s ON s.id = r.servico_id LEFT JOIN pessoa p ON p.id = r.pessoa_id
                 WHERE r.empresa_id = ? AND r.ativa = 1 AND s.ativo = 1 ORDER BY r.id",
            )
            .bind(id)
            .fetch_all(self.pool())
            .await?
            .iter()
            .map(|r| {
                Ok(RecorrenciaExportada {
                    documento_tomador: r.get(0),
                    servico: r.get(1),
                    valor: r.get(2),
                    descricao: r.get(3),
                    informacoes_complementares: r.get(4),
                    obra: r.get::<Option<String>, _>(5).map(|o| de_json(&o, "obra")).transpose()?,
                    beneficiario: r
                        .get::<Option<String>, _>(6)
                        .map(|b| de_json(&b, "beneficiário"))
                        .transpose()?,
                })
            })
            .collect::<Resultado<Vec<_>>>()?;
            // O inquilino só vai se ainda for tomador da empresa, para estar entre os `tomadores`.
            let imoveis = sqlx::query(
                "SELECT i.descricao, i.municipio, i.copropriedade, p.documento, i.unidades_json
                 FROM imovel i
                 LEFT JOIN empresa_tomador v ON v.empresa_id = i.empresa_id AND v.pessoa_id = i.inquilino_pessoa_id
                 LEFT JOIN pessoa p ON p.id = v.pessoa_id
                 WHERE i.empresa_id = ? AND i.ativo = 1 ORDER BY i.descricao",
            )
            .bind(id)
            .fetch_all(self.pool())
            .await?
            .iter()
            .map(|r| {
                Ok(ImovelExportado {
                    descricao: r.get(0),
                    municipio: r.get(1),
                    copropriedade: r.get(2),
                    documento_inquilino: r.get(3),
                    unidades: de_json(r.get(4), "unidades")?,
                })
            })
            .collect::<Resultado<Vec<_>>>()?;
            empresas.push(EmpresaExportada {
                cnpj: e.cnpj.as_str().to_owned(),
                nome: e.nome,
                inscricao_municipal: e.inscricao_municipal,
                im_na_dps_producao: e.im_na_dps_producao,
                im_na_dps_homologacao: e.im_na_dps_homologacao,
                municipio_emissor: e.municipio_emissor,
                regime: e.regime,
                ambiente: e.ambiente,
                serie: e.serie,
                telefone: e.telefone,
                email: e.email,
                chave_pix: e.chave_pix.map(String::from),
                servicos,
                tomadores,
                recorrencias,
                imoveis,
                receita_saude,
            });
        }
        Ok(PacoteEmpresas {
            versao: VERSAO,
            gerado_em: agora(),
            empresas,
        })
    }

    /// O que a importação faria com cada empresa do pacote (sem gravar nada).
    pub async fn previa_importacao(&self, pacote: &PacoteEmpresas) -> Resultado<Vec<PreviaEmpresa>> {
        let mut previa = Vec::new();
        for e in &pacote.empresas {
            let ativa: Option<bool> =
                sqlx::query("SELECT e.ativa FROM empresa e JOIN pessoa p ON p.id = e.pessoa_id WHERE p.documento = ?")
                    .bind(&e.cnpj)
                    .fetch_optional(self.pool())
                    .await?
                    .map(|r| r.get(0));
            previa.push(PreviaEmpresa {
                cnpj: e.cnpj.clone(),
                nome: e.nome.clone(),
                situacao: match ativa {
                    None => SituacaoImportacao::Nova,
                    Some(true) => SituacaoImportacao::Existente,
                    Some(false) => SituacaoImportacao::Arquivada,
                },
                servicos: e.servicos.len(),
                tomadores: e.tomadores.len(),
                recorrencias: e.recorrencias.len(),
                imoveis: e.imoveis.len(),
            });
        }
        Ok(previa)
    }

    /// Importa as empresas do pacote com os CNPJs dados, tudo ou nada (ADR 0015). Empresa nova
    /// fica marcada para conferir a numeração na Sefin; existente mantém ambiente, série,
    /// numeração, certificados e notas.
    pub async fn importar_empresas(
        &self,
        pacote: &PacoteEmpresas,
        cnpjs: &[String],
    ) -> Resultado<Vec<ResumoImportacaoEmpresa>> {
        let escolhidas: Vec<&EmpresaExportada> = pacote.empresas.iter().filter(|e| cnpjs.contains(&e.cnpj)).collect();
        if escolhidas.is_empty() {
            return Err(ErroBanco::Regra("marque ao menos uma empresa para importar".into()));
        }
        // Valida tudo antes de abrir a transação: a mensagem diz qual empresa e qual item.
        let mut validadas = Vec::new();
        for e in &escolhidas {
            let nova = nova_empresa(e)?;
            let servicos = servicos_de(e)?;
            for t in &e.tomadores {
                if t.tomador.nome.trim().is_empty() {
                    return Err(ErroBanco::Regra(format!("{}: tomador sem nome", e.nome)));
                }
            }
            let imoveis = imoveis_de(e)?;
            validadas.push((*e, nova, servicos, imoveis));
        }

        let mut tx = self.transacao().await?;
        let mut resumos = Vec::new();
        for (e, nova, servicos, imoveis) in validadas {
            let mut resumo = ResumoImportacaoEmpresa {
                cnpj: e.cnpj.clone(),
                nome: e.nome.clone(),
                ..Default::default()
            };
            let (empresa_id, criada) = gravar_empresa(&mut tx, e, &nova).await?;
            resumo.nova = criada;

            let mut existentes: HashMap<String, (i64, Option<i64>)> =
                sqlx::query("SELECT id, nome, valor_sugerido FROM servico WHERE empresa_id = ? AND ativo = 1")
                    .bind(empresa_id)
                    .fetch_all(&mut *tx)
                    .await?
                    .iter()
                    .map(|r| (chave_nome(r.get::<&str, _>(1)), (r.get(0), r.get(2))))
                    .collect();
            for s in servicos {
                let chave = chave_nome(&s.nome);
                let id = existentes.get(&chave).map(|(id, _)| *id);
                let gravado = gravar_servico(
                    &mut *tx,
                    &Servico {
                        id,
                        empresa_id,
                        ..s.clone()
                    },
                )
                .await?;
                match id {
                    Some(_) => resumo.servicos_atualizados += 1,
                    None => resumo.servicos_novos += 1,
                }
                existentes.insert(chave, (gravado, s.valor_sugerido.map(|v| v.centesimos())));
            }

            let mut pessoas: HashMap<String, i64> = HashMap::new();
            for t in &e.tomadores {
                let pessoa_id = gravar_tomador(&mut tx, empresa_id, &t.tomador, "importacao").await?;
                sqlx::query(
                    "UPDATE empresa_tomador SET emails = ?, observacao = ?, retem_federais = ?, retem_iss = ?, tipo = ?
                     WHERE empresa_id = ? AND pessoa_id = ?",
                )
                .bind(vazio(&t.emails))
                .bind(vazio(&t.observacao))
                .bind(t.retem_federais)
                .bind(t.retem_iss)
                .bind(t.tipo.como_texto())
                .bind(empresa_id)
                .bind(pessoa_id)
                .execute(&mut *tx)
                .await?;
                pessoas.insert(tipo_e_numero(&t.tomador.documento).1.to_owned(), pessoa_id);
                resumo.tomadores += 1;
            }

            for r in &e.recorrencias {
                let (servico_id, sugerido) = *existentes.get(&chave_nome(&r.servico)).ok_or_else(|| {
                    ErroBanco::Regra(format!(
                        "{}: recorrência do serviço \"{}\", que não veio no arquivo",
                        e.nome, r.servico
                    ))
                })?;
                let pessoa_id = match &r.documento_tomador {
                    None => None,
                    Some(doc) => Some(*pessoas.get(doc).ok_or_else(|| {
                        ErroBanco::Regra(format!(
                            "{}: recorrência do tomador {doc}, que não veio no arquivo",
                            e.nome
                        ))
                    })?),
                };
                if r.beneficiario.is_some() && pessoa_id.is_none() {
                    return Err(ErroBanco::Regra(format!(
                        "{}: recorrência de \"{}\" com beneficiário e sem tomador",
                        e.nome, r.servico
                    )));
                }
                if r.valor.or(sugerido).is_none() {
                    return Err(ErroBanco::Regra(format!(
                        "{}: recorrência de \"{}\" sem valor (o serviço não tem valor sugerido)",
                        e.nome, r.servico
                    )));
                }
                let descricao = vazio(&r.descricao);
                // O beneficiário (pelo CPF) também identifica a recorrência: a mesma tomadora paga
                // as sessões de dois filhos, uma recorrência para cada um (spec 0009).
                let cpf_beneficiario = r.beneficiario.as_ref().map(|b| b.cpf.as_str().to_owned());
                let existente: Option<i64> = sqlx::query(
                    "SELECT id FROM recorrencia WHERE empresa_id = ? AND ativa = 1 AND pessoa_id IS ?
                         AND servico_id = ? AND descricao IS ?
                         AND json_extract(beneficiario_json, '$.cpf') IS ? ORDER BY id LIMIT 1",
                )
                .bind(empresa_id)
                .bind(pessoa_id)
                .bind(servico_id)
                .bind(&descricao)
                .bind(&cpf_beneficiario)
                .fetch_optional(&mut *tx)
                .await?
                .map(|l| l.get(0));
                let obra = r.obra.as_ref().map(json);
                let beneficiario = r.beneficiario.as_ref().map(json);
                let complementares = vazio(&r.informacoes_complementares);
                match existente {
                    Some(id) => {
                        sqlx::query(
                            "UPDATE recorrencia SET valor = ?, informacoes_complementares = ?, obra_json = ?,
                                 beneficiario_json = ? WHERE id = ?",
                        )
                        .bind(r.valor)
                        .bind(&complementares)
                        .bind(&obra)
                        .bind(&beneficiario)
                        .bind(id)
                        .execute(&mut *tx)
                        .await?;
                        resumo.recorrencias_atualizadas += 1;
                    }
                    None => {
                        sqlx::query(
                            "INSERT INTO recorrencia (empresa_id, pessoa_id, servico_id, valor, descricao,
                                 informacoes_complementares, obra_json, beneficiario_json, criado_em)
                             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
                        )
                        .bind(empresa_id)
                        .bind(pessoa_id)
                        .bind(servico_id)
                        .bind(r.valor)
                        .bind(&descricao)
                        .bind(&complementares)
                        .bind(&obra)
                        .bind(&beneficiario)
                        .bind(agora())
                        .execute(&mut *tx)
                        .await?;
                        resumo.recorrencias_novas += 1;
                    }
                }
            }
            gravar_imoveis(&mut tx, e, empresa_id, imoveis, &pessoas, &mut resumo).await?;
            resumos.push(resumo);
        }
        tx.commit().await?;
        Ok(resumos)
    }
}

fn nova_empresa(e: &EmpresaExportada) -> Resultado<NovaEmpresa> {
    let nova = NovaEmpresa {
        cnpj: Cnpj::parse(&e.cnpj).map_err(|err| ErroBanco::Regra(format!("{}: CNPJ {}: {err}", e.nome, e.cnpj)))?,
        nome: e.nome.clone(),
        inscricao_municipal: vazio(&e.inscricao_municipal),
        municipio_emissor: e.municipio_emissor.clone(),
        regime: e.regime.clone(),
        ambiente: e.ambiente,
        serie: e.serie.clone(),
        telefone: vazio(&e.telefone),
        email: vazio(&e.email),
        chave_pix: vazio(&e.chave_pix)
            .map(|c| ChavePix::parse(&c))
            .transpose()
            .map_err(|err| ErroBanco::Regra(format!("{}: {err}", e.nome)))?,
        receita_saude: e.receita_saude.clone(),
    };
    validar(&nova).map_err(|err| ErroBanco::Regra(format!("{}: {err}", e.nome)))?;
    Ok(nova)
}

fn servicos_de(e: &EmpresaExportada) -> Resultado<Vec<Servico>> {
    e.servicos
        .iter()
        .map(|s| {
            let servico = Servico {
                id: None,
                empresa_id: 0,
                nome: s.nome.clone(),
                descricao: s.descricao.clone(),
                codigo_trib_nac: s.codigo_trib_nac.clone(),
                codigo_trib_mun: s.codigo_trib_mun.clone(),
                nbs: s.nbs.clone(),
                tributacao: s.tributacao.clone(),
                valor_sugerido: s.valor_sugerido.map(Valor::de_centesimos),
            };
            servico
                .validar()
                .map_err(|err| ErroBanco::Regra(format!("{}: serviço \"{}\": {err}", e.nome, s.nome.trim())))?;
            Ok(servico)
        })
        .collect()
}

/// Imóveis do pacote conferidos pelas regras do cadastro, antes da transação (o inquilino é
/// resolvido na gravação, depois dos tomadores).
fn imoveis_de(e: &EmpresaExportada) -> Resultado<Vec<Imovel>> {
    e.imoveis
        .iter()
        .map(|i| {
            let imovel = Imovel {
                id: None,
                empresa_id: 0,
                descricao: i.descricao.clone(),
                municipio: i.municipio.clone(),
                copropriedade: Percentual::de_centesimos(i.copropriedade),
                inquilino: None,
                unidades: i.unidades.clone(),
            };
            imovel
                .validar()
                .map_err(|err| ErroBanco::Regra(format!("{}: imóvel \"{}\": {err}", e.nome, i.descricao.trim())))?;
            Ok(imovel)
        })
        .collect()
}

/// Grava os imóveis da empresa importada: o de mesma descrição é atualizado, o resto é criado. O
/// inquilino vem pelo documento, entre os tomadores do pacote (`pessoas`).
async fn gravar_imoveis(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    e: &EmpresaExportada,
    empresa_id: i64,
    imoveis: Vec<Imovel>,
    pessoas: &HashMap<String, i64>,
    resumo: &mut ResumoImportacaoEmpresa,
) -> Resultado<()> {
    let existentes: HashMap<String, i64> =
        sqlx::query("SELECT id, descricao FROM imovel WHERE empresa_id = ? AND ativo = 1")
            .bind(empresa_id)
            .fetch_all(&mut **tx)
            .await?
            .iter()
            .map(|r| (chave_nome(r.get::<&str, _>(1)), r.get(0)))
            .collect();
    for (exportado, imovel) in e.imoveis.iter().zip(imoveis) {
        let inquilino = match &exportado.documento_inquilino {
            None => None,
            Some(doc) => Some(*pessoas.get(doc).ok_or_else(|| {
                ErroBanco::Regra(format!(
                    "{}: imóvel \"{}\" do inquilino {doc}, que não veio no arquivo",
                    e.nome,
                    imovel.descricao.trim()
                ))
            })?),
        };
        let id = existentes.get(&chave_nome(&imovel.descricao)).copied();
        gravar_imovel(
            &mut **tx,
            &Imovel {
                id,
                empresa_id,
                inquilino,
                ..imovel
            },
        )
        .await?;
        match id {
            Some(_) => resumo.imoveis_atualizados += 1,
            None => resumo.imoveis_novos += 1,
        }
    }
    Ok(())
}

/// Cadastra a empresa nova (marcada para conferir a numeração) ou atualiza a existente sem mexer
/// em ambiente, série e numeração. Devolve (id, criada).
async fn gravar_empresa(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    e: &EmpresaExportada,
    nova: &NovaEmpresa,
) -> Resultado<(i64, bool)> {
    let pessoa_id: i64 = sqlx::query(
        "INSERT INTO pessoa (tipo, documento, nome, telefone, email, fonte, atualizado_em)
         VALUES ('cnpj', ?, ?, ?, ?, 'importacao', ?)
         ON CONFLICT (documento) DO UPDATE SET nome = excluded.nome,
             telefone = COALESCE(excluded.telefone, telefone), email = COALESCE(excluded.email, email),
             atualizado_em = excluded.atualizado_em
         RETURNING id",
    )
    .bind(nova.cnpj.as_str())
    .bind(nova.nome.trim())
    .bind(&nova.telefone)
    .bind(&nova.email)
    .bind(agora())
    .fetch_one(&mut **tx)
    .await?
    .get(0);
    let existente: Option<i64> = sqlx::query("SELECT id FROM empresa WHERE pessoa_id = ?")
        .bind(pessoa_id)
        .fetch_optional(&mut **tx)
        .await?
        .map(|r| r.get(0));
    if let Some(id) = existente {
        sqlx::query(
            "UPDATE empresa SET inscricao_municipal = ?, im_na_dps_producao = ?, im_na_dps_homologacao = ?,
                 municipio_emissor = ?, regime_json = ?, chave_pix = COALESCE(?, chave_pix), ativa = 1 WHERE id = ?",
        )
        .bind(&nova.inscricao_municipal)
        .bind(e.im_na_dps_producao)
        .bind(e.im_na_dps_homologacao)
        .bind(&nova.municipio_emissor)
        .bind(json(&nova.regime))
        .bind(nova.chave_pix.as_ref().map(ChavePix::as_str))
        .bind(id)
        .execute(&mut **tx)
        .await?;
        if nova.receita_saude.is_some() {
            let rs = colunas_receita_saude(nova.receita_saude.as_ref());
            sqlx::query("UPDATE empresa SET rs_cpf_titular = ?, rs_ocupacao = ?, rs_registro = ? WHERE id = ?")
                .bind(rs.0)
                .bind(rs.1)
                .bind(rs.2)
                .bind(id)
                .execute(&mut **tx)
                .await?;
        }
        auditar_em(tx, "empresa_importada", id, "dados cadastrais atualizados").await?;
        return Ok((id, false));
    }
    let rs = colunas_receita_saude(nova.receita_saude.as_ref());
    let id: i64 = sqlx::query(
        "INSERT INTO empresa (pessoa_id, inscricao_municipal, im_na_dps_producao, im_na_dps_homologacao,
             municipio_emissor, regime_json, ambiente, serie, chave_pix, rs_cpf_titular, rs_ocupacao, rs_registro,
             conferir_numeracao, criado_em)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 1, ?) RETURNING id",
    )
    .bind(pessoa_id)
    .bind(&nova.inscricao_municipal)
    .bind(e.im_na_dps_producao)
    .bind(e.im_na_dps_homologacao)
    .bind(&nova.municipio_emissor)
    .bind(json(&nova.regime))
    .bind(ambiente_texto(nova.ambiente))
    .bind(&nova.serie)
    .bind(nova.chave_pix.as_ref().map(ChavePix::as_str))
    .bind(rs.0)
    .bind(rs.1)
    .bind(rs.2)
    .bind(agora())
    .fetch_one(&mut **tx)
    .await?
    .get(0);
    auditar_em(tx, "empresa_importada", id, "cadastrada; numeração a conferir na Sefin").await?;
    Ok((id, true))
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::empresas::testes::{banco_com_empresa, nova_empresa};
    use crate::recorrencias::Recorrencia;
    use nfse_core::modelo::{Documento, EnderecoNacional};

    fn convenio() -> Tomador {
        Tomador {
            documento: Documento::Cnpj(Cnpj::parse("12ABC34501DE35").unwrap()),
            inscricao_municipal: None,
            nome: "CONVENIO SAUDE EXEMPLO".into(),
            endereco: Some(EnderecoNacional {
                municipio: "3511102".into(),
                cep: "15800000".into(),
                logradouro: "RUA A".into(),
                numero: "1".into(),
                complemento: None,
                bairro: "CENTRO".into(),
            }),
            telefone: None,
            email: Some("faturamento@convenio.exemplo".into()),
        }
    }

    /// Banco de origem com empresa, serviço, tomador (e-mails e retenção) e recorrência.
    async fn origem() -> (Banco, i64) {
        let (banco, _, empresa) = banco_com_empresa().await;
        let servico_id = crate::recorrencias::testes::servico(&banco, empresa.id, Some("850")).await;
        let pessoa = banco
            .salvar_tomador_vinculado(
                empresa.id,
                &convenio(),
                "manual",
                Some("a@convenio.exemplo"),
                crate::tomadores::RetencaoDoVinculo {
                    federais: true,
                    tipo: TipoTomador::Federal,
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        banco
            .salvar_recorrencia(&Recorrencia {
                id: None,
                empresa_id: empresa.id,
                tomador: Some(pessoa),
                servico_id,
                valor: Some(Valor::parse("1200").unwrap()),
                descricao: Some("PLANO {mes_ref}".into()),
                informacoes_complementares: None,
                obra: None,
                beneficiario: None,
            })
            .await
            .unwrap();
        (banco, empresa.id)
    }

    /// Cifra com Argon2 leve, para os testes não demorarem.
    fn cifrar_rapido(pacote: &PacoteEmpresas, senha: &str) -> Vec<u8> {
        let (cofre, cabecalho) = Cofre::criar_com(senha, 1024, 1, 1).unwrap();
        cifrar_com(pacote, &cofre, &cabecalho).unwrap()
    }

    #[tokio::test]
    async fn exporta_e_importa_em_banco_novo() {
        let (banco, id) = origem().await;
        let mut dados = nova_empresa();
        dados.chave_pix = Some(ChavePix::parse("financeiro@exemplo.com.br").unwrap());
        banco.atualizar_empresa(id, &dados).await.unwrap();
        let pacote = banco.exportar_empresas(&[id]).await.unwrap();
        let arquivo = cifrar_rapido(&pacote, "frase da exportacao");
        let lido = decifrar_pacote(&arquivo, "frase da exportacao").unwrap();
        assert_eq!(lido, pacote);

        let destino = Banco::em_memoria().await.unwrap();
        let previa = destino.previa_importacao(&lido).await.unwrap();
        assert_eq!(previa[0].situacao, SituacaoImportacao::Nova);
        assert_eq!(
            (previa[0].servicos, previa[0].tomadores, previa[0].recorrencias),
            (1, 1, 1)
        );

        let cnpj = vec![pacote.empresas[0].cnpj.clone()];
        let resumo = destino.importar_empresas(&lido, &cnpj).await.unwrap();
        assert!(resumo[0].nova);
        assert_eq!(
            (
                resumo[0].servicos_novos,
                resumo[0].tomadores,
                resumo[0].recorrencias_novas
            ),
            (1, 1, 1)
        );

        let empresa = &destino.empresas().await.unwrap()[0];
        assert_eq!(empresa.cnpj, nova_empresa().cnpj);
        assert!(empresa.conferir_numeracao);
        assert_eq!(empresa.chave_pix, dados.chave_pix);
        let t = &destino.buscar_tomadores(empresa.id, "convenio").await.unwrap()[0];
        assert_eq!(t.emails.as_deref(), Some("a@convenio.exemplo"));
        assert!(t.retem_federais && !t.retem_iss);
        assert_eq!(t.tipo, TipoTomador::Federal);
        let recorrencias = destino.recorrencias(Some(empresa.id), "2026-10").await.unwrap();
        assert_eq!(recorrencias.len(), 1);

        // A numeração só libera depois da consulta à Sefin.
        let erro = destino.reservar_dps(empresa.id).await.unwrap_err();
        assert!(erro.to_string().contains("Consultar na Sefin"), "{erro}");
        destino.marcar_numeracao_conferida(empresa.id).await.unwrap();
        assert_eq!(destino.reservar_dps(empresa.id).await.unwrap().numero, 1);

        // Importar de novo atualiza em vez de duplicar.
        let resumo = destino.importar_empresas(&lido, &cnpj).await.unwrap();
        assert!(!resumo[0].nova);
        assert_eq!(
            (resumo[0].servicos_atualizados, resumo[0].recorrencias_atualizadas),
            (1, 1)
        );
        assert_eq!(destino.servicos(empresa.id).await.unwrap().len(), 1);
        assert_eq!(
            destino.recorrencias(Some(empresa.id), "2026-10").await.unwrap().len(),
            1
        );
        assert!(!destino.empresa(empresa.id).await.unwrap().conferir_numeracao);
    }

    #[tokio::test]
    async fn empresa_existente_mantem_ambiente_serie_e_numeracao() {
        let (banco, id) = origem().await;
        let mut pacote = banco.exportar_empresas(&[id]).await.unwrap();
        pacote.empresas[0].nome = "NOME NOVO LTDA".into();
        pacote.empresas[0].serie = "9".into();
        pacote.empresas[0].ambiente = Ambiente::Producao;

        // Arquivo de uma versão anterior, sem a chave PIX: a do destino fica.
        let mut json = serde_json::to_value(&pacote).unwrap();
        json["empresas"][0].as_object_mut().unwrap().remove("chave_pix");
        let pacote: PacoteEmpresas = serde_json::from_value(json).unwrap();
        assert_eq!(pacote.empresas[0].chave_pix, None);

        let (destino, _, empresa) = banco_com_empresa().await;
        let mut com_pix = nova_empresa();
        com_pix.chave_pix = Some(ChavePix::parse("11.222.333/0001-81").unwrap());
        destino.atualizar_empresa(empresa.id, &com_pix).await.unwrap();
        destino.reservar_dps(empresa.id).await.unwrap();
        assert_eq!(
            destino.previa_importacao(&pacote).await.unwrap()[0].situacao,
            SituacaoImportacao::Existente
        );
        destino
            .importar_empresas(&pacote, &[pacote.empresas[0].cnpj.clone()])
            .await
            .unwrap();

        let depois = destino.empresa(empresa.id).await.unwrap();
        assert_eq!(depois.nome, "NOME NOVO LTDA");
        assert_eq!((depois.ambiente, depois.serie.as_str()), (Ambiente::Homologacao, "1"));
        assert!(!depois.conferir_numeracao);
        assert_eq!(depois.chave_pix, com_pix.chave_pix);
        assert_eq!(
            destino
                .proximo_numero(empresa.id, Ambiente::Homologacao, "1")
                .await
                .unwrap(),
            2
        );
    }

    #[tokio::test]
    async fn exporta_e_importa_a_secao_receita_saude_e_o_beneficiario() {
        // CA18 (R16): CPF do titular, ocupação, registro e o beneficiário da recorrência voltam iguais.
        let (banco, _, empresa) = banco_com_empresa().await;
        let mut dados = nova_empresa();
        dados.receita_saude = Some(crate::empresas::testes::psicologo());
        banco.atualizar_empresa(empresa.id, &dados).await.unwrap();
        let servico_id = crate::recorrencias::testes::servico(&banco, empresa.id, Some("180")).await;
        let pessoa = crate::recorrencias::testes::tomador_pf(&banco, empresa.id).await;
        banco
            .salvar_recorrencia(&Recorrencia {
                id: None,
                empresa_id: empresa.id,
                tomador: Some(pessoa),
                servico_id,
                valor: None,
                descricao: None,
                informacoes_complementares: None,
                obra: None,
                beneficiario: Some(crate::recorrencias::testes::beneficiario()),
            })
            .await
            .unwrap();
        let pacote = banco.exportar_empresas(&[empresa.id]).await.unwrap();
        let lido = decifrar_pacote(&cifrar_rapido(&pacote, "frase da exportacao"), "frase da exportacao").unwrap();
        assert_eq!(lido, pacote);

        let destino = Banco::em_memoria().await.unwrap();
        destino
            .importar_empresas(&lido, &[pacote.empresas[0].cnpj.clone()])
            .await
            .unwrap();
        let importada = &destino.empresas().await.unwrap()[0];
        assert_eq!(importada.receita_saude, dados.receita_saude);
        let recorrencias = destino.recorrencias(Some(importada.id), "2027-10").await.unwrap();
        assert_eq!(
            recorrencias[0].recorrencia.beneficiario,
            Some(crate::recorrencias::testes::beneficiario())
        );

        // Pacote de versão anterior, sem os campos: a seção do destino fica e a recorrência vem
        // sem beneficiário.
        let mut json = serde_json::to_value(&pacote).unwrap();
        json["empresas"][0].as_object_mut().unwrap().remove("receita_saude");
        json["empresas"][0]["recorrencias"][0]
            .as_object_mut()
            .unwrap()
            .remove("beneficiario");
        let antigo: PacoteEmpresas = serde_json::from_value(json).unwrap();
        assert_eq!(antigo.empresas[0].receita_saude, None);
        let outro = Banco::em_memoria().await.unwrap();
        outro
            .importar_empresas(&antigo, &[pacote.empresas[0].cnpj.clone()])
            .await
            .unwrap();
        let sem_secao = &outro.empresas().await.unwrap()[0];
        assert_eq!(sem_secao.receita_saude, None);
        destino
            .importar_empresas(&antigo, &[pacote.empresas[0].cnpj.clone()])
            .await
            .unwrap();
        assert_eq!(
            destino.empresa(importada.id).await.unwrap().receita_saude,
            dados.receita_saude
        );
    }

    #[tokio::test]
    async fn recorrencias_que_so_diferem_no_beneficiario_continuam_separadas() {
        let (banco, _, empresa) = banco_com_empresa().await;
        let mut dados = nova_empresa();
        dados.receita_saude = Some(crate::empresas::testes::psicologo());
        banco.atualizar_empresa(empresa.id, &dados).await.unwrap();
        let servico_id = crate::recorrencias::testes::servico(&banco, empresa.id, Some("180")).await;
        let pessoa = crate::recorrencias::testes::tomador_pf(&banco, empresa.id).await;
        let filho = |cpf: &str, nome: &str| nfse_core::modelo::Destinatario {
            cpf: nfse_core::Cpf::parse(cpf).unwrap(),
            nome: nome.into(),
        };
        for b in [
            filho("11144477735", "PRIMEIRO FILHO"),
            filho("93541134780", "SEGUNDO FILHO"),
        ] {
            banco
                .salvar_recorrencia(&Recorrencia {
                    id: None,
                    empresa_id: empresa.id,
                    tomador: Some(pessoa),
                    servico_id,
                    valor: None,
                    descricao: None,
                    informacoes_complementares: None,
                    obra: None,
                    beneficiario: Some(b),
                })
                .await
                .unwrap();
        }
        let mut pacote = banco.exportar_empresas(&[empresa.id]).await.unwrap();
        let cnpj = pacote.empresas[0].cnpj.clone();
        let destino = Banco::em_memoria().await.unwrap();
        let nomes = async |destino: &Banco| {
            let id = destino.empresas().await.unwrap()[0].id;
            let mut nomes: Vec<String> = destino
                .recorrencias(Some(id), "2027-10")
                .await
                .unwrap()
                .into_iter()
                .map(|r| r.recorrencia.beneficiario.unwrap().nome)
                .collect();
            nomes.sort();
            nomes
        };
        destino
            .importar_empresas(&pacote, std::slice::from_ref(&cnpj))
            .await
            .unwrap();
        assert_eq!(nomes(&destino).await, ["PRIMEIRO FILHO", "SEGUNDO FILHO"]);

        // De novo, com o nome corrigido: atualiza a mesma recorrência, sem duplicar.
        pacote.empresas[0].recorrencias[0].beneficiario.as_mut().unwrap().nome = "PRIMEIRO FILHO JR".into();
        destino.importar_empresas(&pacote, &[cnpj]).await.unwrap();
        assert_eq!(nomes(&destino).await, ["PRIMEIRO FILHO JR", "SEGUNDO FILHO"]);
    }

    #[tokio::test]
    async fn exporta_e_importa_imoveis() {
        // CA20 (R15): dois imóveis, um com o inquilino padrão, voltam com unidades e ajustes.
        let (banco, id) = origem().await;
        let inquilino = banco.buscar_tomadores(id, "convenio").await.unwrap()[0].pessoa_id;
        let sala = crate::imoveis::testes::imovel(id);
        let mut casa = crate::imoveis::testes::imovel(id);
        casa.descricao = "Casa de teste".into();
        casa.inquilino = Some(inquilino);
        casa.unidades.truncate(1);
        for i in [&sala, &casa] {
            banco.salvar_imovel(i).await.unwrap();
        }
        let pacote = banco.exportar_empresas(&[id]).await.unwrap();
        let arquivo = cifrar_rapido(&pacote, "frase da exportacao");
        let lido = decifrar_pacote(&arquivo, "frase da exportacao").unwrap();
        assert_eq!(lido, pacote);

        let destino = Banco::em_memoria().await.unwrap();
        assert_eq!(destino.previa_importacao(&lido).await.unwrap()[0].imoveis, 2);
        let cnpj = vec![pacote.empresas[0].cnpj.clone()];
        let resumo = destino.importar_empresas(&lido, &cnpj).await.unwrap();
        assert_eq!((resumo[0].imoveis_novos, resumo[0].imoveis_atualizados), (2, 0));

        let empresa = destino.empresas().await.unwrap()[0].id;
        let pessoa = destino.buscar_tomadores(empresa, "convenio").await.unwrap()[0].pessoa_id;
        let importados = destino.imoveis(empresa).await.unwrap();
        let sem_ids = |i: &crate::imoveis::Imovel| crate::imoveis::Imovel {
            id: None,
            empresa_id: 0,
            ..i.clone()
        };
        assert_eq!(
            importados.iter().map(sem_ids).collect::<Vec<_>>(),
            [
                crate::imoveis::Imovel {
                    inquilino: Some(pessoa),
                    ..sem_ids(&casa)
                },
                sem_ids(&sala),
            ]
        );

        // Reimportar atualiza pela descrição, sem duplicar.
        let resumo = destino.importar_empresas(&lido, &cnpj).await.unwrap();
        assert_eq!((resumo[0].imoveis_novos, resumo[0].imoveis_atualizados), (0, 2));
        assert_eq!(destino.imoveis(empresa).await.unwrap().len(), 2);

        // Arquivo de uma versão anterior, sem imóveis: continua importando.
        let mut json = serde_json::to_value(&pacote).unwrap();
        json["empresas"][0].as_object_mut().unwrap().remove("imoveis");
        let antigo: PacoteEmpresas = serde_json::from_value(json).unwrap();
        assert!(antigo.empresas[0].imoveis.is_empty());
        let outro = Banco::em_memoria().await.unwrap();
        let resumo = outro.importar_empresas(&antigo, &cnpj).await.unwrap();
        assert_eq!((resumo[0].imoveis_novos, resumo[0].servicos_novos), (0, 1));
    }

    #[tokio::test]
    async fn importacao_de_imovel_invalido_nao_grava_nada() {
        let (banco, id) = origem().await;
        banco.salvar_imovel(&crate::imoveis::testes::imovel(id)).await.unwrap();
        let pacote = banco.exportar_empresas(&[id]).await.unwrap();
        let cnpj = vec![pacote.empresas[0].cnpj.clone()];

        let mut sem_unidades = pacote.clone();
        sem_unidades.empresas[0].imoveis[0].unidades.clear();
        let destino = Banco::em_memoria().await.unwrap();
        let erro = destino.importar_empresas(&sem_unidades, &cnpj).await.unwrap_err();
        assert!(
            erro.to_string().contains("imóvel \"Sala comercial de teste\""),
            "{erro}"
        );
        assert!(destino.empresas().await.unwrap().is_empty());

        let mut inquilino_ausente = pacote;
        inquilino_ausente.empresas[0].imoveis[0].documento_inquilino = Some("52998224725".into());
        let erro = destino.importar_empresas(&inquilino_ausente, &cnpj).await.unwrap_err();
        assert!(erro.to_string().contains("não veio no arquivo"), "{erro}");
        assert!(destino.empresas().await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn importacao_invalida_nao_grava_nada() {
        let (banco, id) = origem().await;
        let mut pacote = banco.exportar_empresas(&[id]).await.unwrap();
        pacote.empresas[0].recorrencias[0].servico = "Serviço que não veio".into();
        let destino = Banco::em_memoria().await.unwrap();
        let erro = destino
            .importar_empresas(&pacote, &[pacote.empresas[0].cnpj.clone()])
            .await
            .unwrap_err();
        assert!(erro.to_string().contains("não veio no arquivo"), "{erro}");
        assert!(destino.empresas().await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn recusa_senha_errada_e_arquivo_alterado() {
        let (banco, id) = origem().await;
        let pacote = banco.exportar_empresas(&[id]).await.unwrap();
        let mut arquivo = cifrar_rapido(&pacote, "frase da exportacao");
        assert!(
            decifrar_pacote(&arquivo, "outra frase qualquer")
                .unwrap_err()
                .to_string()
                .contains("senha incorreta")
        );
        let ultimo = arquivo.len() - 1;
        arquivo[ultimo] ^= 1;
        assert!(
            decifrar_pacote(&arquivo, "frase da exportacao")
                .unwrap_err()
                .to_string()
                .contains("corrompido")
        );
        assert!(decifrar_pacote(b"PK\x03\x04qualquer", "frase da exportacao").is_err());
        assert!(cifrar_pacote(&pacote, "curta").is_err());
    }
}
