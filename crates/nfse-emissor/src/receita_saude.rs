//! Exportação das NFS-e para o Receita Saúde (Carnê-Leão), spec 0009: a prévia por empresa e a
//! gravação dos arquivos de lote. As regras do arquivo ficam em `nfse_core::receita_saude`; aqui,
//! a escolha das notas (R9, R12, R14), a gravação na pasta (R15) e a marca de exportada, só depois
//! de todos os arquivos gravados (R13).
//!
//! CPF e nome dos pacientes não vão para o log.

use std::path::Path;

use chrono::NaiveDate;
use nfse_core::Valor;
use nfse_core::modelo::Documento;
use nfse_core::receita_saude::{Parte, Recibo, dividir_em_arquivos, linha_csv, valor_aceito};
use nfse_db::dps::SituacaoDps;
use nfse_db::receita_saude::NotaReceitaSaude;

use crate::{Conector, Emissor, ErroEmissao};

/// A nota como a prévia mostra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotaResumo {
    pub dps_id: i64,
    pub numero: Option<String>,
    pub data_pagamento: NaiveDate,
    /// Nome do tomador, se a nota tem.
    pub tomador: Option<String>,
    /// Valor do serviço menos o desconto incondicionado.
    pub valor: Valor,
}

/// Por que a nota não entra no arquivo (R9, R12).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotivoFora {
    Cancelada,
    Substituida,
    Homologacao,
    SemTomador,
    TomadorCnpj,
    ValorZero,
    AcimaDoTeto,
    JaExportada,
}

impl MotivoFora {
    pub fn como_texto(self) -> &'static str {
        match self {
            MotivoFora::Cancelada => "cancelada",
            MotivoFora::Substituida => "substituída",
            MotivoFora::Homologacao => "emitida em Homologação",
            MotivoFora::SemTomador => "sem tomador",
            MotivoFora::TomadorCnpj => "tomador pessoa jurídica (o Receita Saúde só aceita pagamento de pessoa física)",
            MotivoFora::ValorZero => "valor zero",
            MotivoFora::AcimaDoTeto => "valor acima de 99.999.999.999,99",
            MotivoFora::JaExportada => "já exportada (marque \"incluir já exportadas\" para gerar de novo)",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotaDeFora {
    pub nota: NotaResumo,
    pub motivo: MotivoFora,
}

/// Um arquivo que a exportação grava.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArquivoPrevia {
    pub nome: String,
    pub ano: i32,
    pub notas: usize,
    pub total: Valor,
}

/// O que a exportação faria com uma empresa (R13).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviaEmpresa {
    pub empresa_id: i64,
    pub empresa: String,
    pub arquivos: Vec<ArquivoPrevia>,
    pub de_fora: Vec<NotaDeFora>,
    /// Já exportadas que entram de novo ("incluir já exportadas"): o rendimento pode ficar em dobro
    /// no Carnê-Leão (R12).
    pub reexportadas: Vec<NotaResumo>,
    /// Exportadas e depois canceladas ou substituídas: o recibo deve ser cancelado no Carnê-Leão (R14).
    pub cancelar_no_carne_leao: Vec<NotaResumo>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PreviaReceitaSaude {
    pub empresas: Vec<PreviaEmpresa>,
}

impl PreviaReceitaSaude {
    /// Notas que vão nos arquivos, somadas todas as empresas.
    pub fn notas(&self) -> usize {
        self.empresas.iter().flat_map(|e| &e.arquivos).map(|a| a.notas).sum()
    }
}

/// Desfecho de [`Emissor::exportar_receita_saude`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResultadoExportacao {
    /// Arquivos com esses nomes já estão na pasta: nada foi gravado, falta a confirmação (R15).
    ArquivosExistentes(Vec<String>),
    Gravada {
        arquivos: Vec<String>,
        notas: usize,
    },
}

/// Uma empresa planejada: a prévia e as linhas de cada arquivo (com a DPS de cada uma).
struct Planejada {
    previa: PreviaEmpresa,
    partes: Vec<Parte<(i64, String)>>,
}

fn valor_da_nota(nota: &NotaReceitaSaude) -> Valor {
    let v = &nota.modelo.valores;
    let desconto = v.desconto_incondicionado.unwrap_or(Valor::ZERO);
    Valor::de_centesimos(v.servico.centesimos() - desconto.centesimos())
}

fn resumo(nota: &NotaReceitaSaude) -> NotaResumo {
    NotaResumo {
        dps_id: nota.dps_id,
        numero: nota.numero.clone(),
        data_pagamento: nota.data_pagamento,
        tomador: nota.modelo.tomador.as_ref().map(|t| t.nome.clone()),
        valor: valor_da_nota(nota),
    }
}

/// O que fazer com a nota: o recibo, ou o motivo de ficar de fora. `Ignorada`: nem entra nem
/// aparece (situação sem NFS-e válida para o Receita Saúde, como a encerrada).
enum Destino {
    Entra(Recibo),
    Fora(MotivoFora),
    CancelarNoCarneLeao,
    Ignorada,
}

fn destino(nota: &NotaReceitaSaude, incluir_exportadas: bool) -> Destino {
    let exportada = nota.exportada_em.is_some();
    match nota.situacao {
        SituacaoDps::Autorizada => {}
        SituacaoDps::Cancelada | SituacaoDps::Substituida if exportada => return Destino::CancelarNoCarneLeao,
        SituacaoDps::Cancelada => return Destino::Fora(MotivoFora::Cancelada),
        SituacaoDps::Substituida => return Destino::Fora(MotivoFora::Substituida),
        _ => return Destino::Ignorada,
    }
    if nota.ambiente != nfse_core::modelo::Ambiente::Producao {
        return Destino::Fora(MotivoFora::Homologacao);
    }
    let pagador = match nota.modelo.tomador.as_ref().map(|t| &t.documento) {
        None => return Destino::Fora(MotivoFora::SemTomador),
        Some(Documento::Cnpj(_)) => return Destino::Fora(MotivoFora::TomadorCnpj),
        Some(Documento::Cpf(c)) => c.clone(),
    };
    let valor = valor_da_nota(nota);
    if valor.centesimos() <= 0 {
        return Destino::Fora(MotivoFora::ValorZero);
    }
    if !valor_aceito(valor) {
        return Destino::Fora(MotivoFora::AcimaDoTeto);
    }
    if exportada && !incluir_exportadas {
        return Destino::Fora(MotivoFora::JaExportada);
    }
    Destino::Entra(Recibo {
        data_pagamento: nota.data_pagamento,
        valor,
        descricao: nota.modelo.servico.descricao.clone(),
        cpf_beneficiario: nota
            .modelo
            .destinatario
            .as_ref()
            .map_or_else(|| pagador.clone(), |d| d.cpf.clone()),
        cpf_pagador: pagador,
    })
}

impl<C: Conector> Emissor<C> {
    /// Prévia da exportação das empresas de saúde dadas, com a data do pagamento de `de` a `ate`
    /// (R8, R13). Não grava nada.
    pub async fn previa_receita_saude(
        &self,
        empresas: &[i64],
        de: NaiveDate,
        ate: NaiveDate,
        incluir_exportadas: bool,
    ) -> Result<PreviaReceitaSaude, ErroEmissao> {
        let planejadas = self
            .planejar_receita_saude(empresas, de, ate, incluir_exportadas)
            .await?;
        Ok(PreviaReceitaSaude {
            empresas: planejadas.into_iter().map(|p| p.previa).collect(),
        })
    }

    /// Grava os arquivos da prévia na `pasta` e marca as notas como exportadas. Arquivo de mesmo
    /// nome na pasta só é substituído com `sobrescrever` (R15); falha ao gravar não marca nenhuma
    /// nota (R13).
    pub async fn exportar_receita_saude(
        &self,
        empresas: &[i64],
        de: NaiveDate,
        ate: NaiveDate,
        incluir_exportadas: bool,
        pasta: &Path,
        sobrescrever: bool,
    ) -> Result<ResultadoExportacao, ErroEmissao> {
        if !pasta.is_dir() {
            return Err(ErroEmissao::Regra(format!(
                "a pasta {} não existe; escolha outra",
                pasta.display()
            )));
        }
        let planejadas = self
            .planejar_receita_saude(empresas, de, ate, incluir_exportadas)
            .await?;
        let partes: Vec<&Parte<(i64, String)>> = planejadas.iter().flat_map(|p| &p.partes).collect();
        let existentes: Vec<String> = partes
            .iter()
            .filter(|p| pasta.join(&p.nome).exists())
            .map(|p| p.nome.clone())
            .collect();
        if !existentes.is_empty() && !sobrescrever {
            return Ok(ResultadoExportacao::ArquivosExistentes(existentes));
        }

        for parte in &partes {
            let conteudo: String = parte.itens.iter().map(|(_, linha)| linha.as_str()).collect();
            crate::arquivo::gravar(&pasta.join(&parte.nome), conteudo).map_err(|e| {
                ErroEmissao::Regra(format!(
                    "não foi possível gravar {} ({e}); nenhuma nota foi marcada como exportada",
                    parte.nome
                ))
            })?;
        }
        let por_empresa: Vec<(i64, Vec<i64>)> = planejadas
            .iter()
            .map(|p| {
                let ids = p.partes.iter().flat_map(|parte| parte.itens.iter().map(|(id, _)| *id));
                (p.previa.empresa_id, ids.collect())
            })
            .filter(|(_, ids): &(i64, Vec<i64>)| !ids.is_empty())
            .collect();
        self.banco.marcar_exportadas_receita_saude(&por_empresa).await?;
        let notas = por_empresa.iter().map(|(_, ids)| ids.len()).sum();
        tracing::info!(arquivos = partes.len(), notas, "Receita Saúde: arquivos gravados");
        Ok(ResultadoExportacao::Gravada {
            arquivos: partes.iter().map(|p| p.nome.clone()).collect(),
            notas,
        })
    }

    async fn planejar_receita_saude(
        &self,
        empresas: &[i64],
        de: NaiveDate,
        ate: NaiveDate,
        incluir_exportadas: bool,
    ) -> Result<Vec<Planejada>, ErroEmissao> {
        if empresas.is_empty() {
            return Err(ErroEmissao::Regra("escolha ao menos uma empresa".into()));
        }
        if de > ate {
            return Err(ErroEmissao::Regra("a data inicial do período é depois da final".into()));
        }
        let mut planejadas = Vec::with_capacity(empresas.len());
        for &id in empresas {
            let empresa = self.banco.empresa(id).await?;
            let Some(profissional) = &empresa.receita_saude else {
                return Err(ErroEmissao::Regra(format!(
                    "{} não tem a seção Receita Saúde no cadastro",
                    empresa.nome
                )));
            };
            let mut previa = PreviaEmpresa {
                empresa_id: empresa.id,
                empresa: empresa.nome.clone(),
                arquivos: Vec::new(),
                de_fora: Vec::new(),
                reexportadas: Vec::new(),
                cancelar_no_carne_leao: Vec::new(),
            };
            let mut linhas: Vec<(NaiveDate, Valor, i64, String)> = Vec::new();
            for nota in self.banco.notas_receita_saude(empresa.id, de, ate).await? {
                match destino(&nota, incluir_exportadas) {
                    Destino::Entra(recibo) => {
                        if nota.exportada_em.is_some() {
                            previa.reexportadas.push(resumo(&nota));
                        }
                        linhas.push((
                            recibo.data_pagamento,
                            recibo.valor,
                            nota.dps_id,
                            linha_csv(profissional, &recibo),
                        ));
                    }
                    Destino::Fora(motivo) => previa.de_fora.push(NotaDeFora {
                        nota: resumo(&nota),
                        motivo,
                    }),
                    Destino::CancelarNoCarneLeao => previa.cancelar_no_carne_leao.push(resumo(&nota)),
                    Destino::Ignorada => {}
                }
            }
            let partes = dividir_em_arquivos(&empresa.cnpj, linhas, |(data, ..)| *data);
            previa.arquivos = partes
                .iter()
                .map(|p| ArquivoPrevia {
                    nome: p.nome.clone(),
                    ano: p.ano,
                    notas: p.itens.len(),
                    total: Valor::de_centesimos(p.itens.iter().map(|(_, v, ..)| v.centesimos()).sum()),
                })
                .collect();
            let partes = partes
                .into_iter()
                .map(|p| Parte {
                    nome: p.nome,
                    ano: p.ano,
                    itens: p.itens.into_iter().map(|(_, _, id, linha)| (id, linha)).collect(),
                })
                .collect();
            planejadas.push(Planejada { previa, partes });
        }
        Ok(planejadas)
    }
}

#[cfg(test)]
mod testes {
    use std::path::PathBuf;
    use std::time::Instant;

    use nfse_core::modelo::{Ambiente, ApuracaoSimples, Destinatario, RegimeTributario, SituacaoSimples, Tomador};
    use nfse_core::receita_saude::{Ocupacao, ReceitaSaude};
    use nfse_core::{Cnpj, Cpf, Dps};
    use nfse_db::Banco;
    use nfse_db::dps::NfseRecebida;
    use nfse_db::empresas::NovaEmpresa;

    use super::*;
    use crate::ConectorSefin;

    const TITULAR: &str = "39053344705";
    const TOMADOR: &str = "52998224725";
    const PACIENTE: &str = "11144477735";
    const CNPJ: &str = "11222333000181";

    fn dados_empresa(ambiente: Ambiente, saude: bool) -> NovaEmpresa {
        NovaEmpresa {
            cnpj: Cnpj::parse(CNPJ).unwrap(),
            nome: "CONSULTORIO TESTE".into(),
            inscricao_municipal: None,
            municipio_emissor: "3511102".into(),
            regime: RegimeTributario {
                simples: SituacaoSimples::MeEpp,
                apuracao_simples: Some(ApuracaoSimples::TudoNoSimples),
                regime_especial: 0,
            },
            ambiente,
            serie: "1".into(),
            telefone: None,
            email: None,
            chave_pix: None,
            receita_saude: saude.then(|| ReceitaSaude {
                cpf_titular: Cpf::parse(TITULAR).unwrap(),
                ocupacao: Ocupacao::Psicologo,
                registro: None,
            }),
        }
    }

    fn dia(d: u32, m: u32, a: i32) -> NaiveDate {
        NaiveDate::from_ymd_opt(a, m, d).unwrap()
    }

    struct Ctx {
        emissor: Emissor<ConectorSefin>,
        empresa: i64,
        notas: u32,
    }

    async fn ctx() -> Ctx {
        let banco = Banco::em_memoria().await.unwrap();
        let cofre = banco.criar_cofre_rapido("senha-mestra").await.unwrap();
        let empresa = banco
            .cadastrar_empresa(&dados_empresa(Ambiente::Producao, true))
            .await
            .unwrap()
            .id;
        Ctx {
            emissor: Emissor::novo(banco, cofre, ConectorSefin),
            empresa,
            notas: 0,
        }
    }

    impl Ctx {
        fn banco(&self) -> &Banco {
            self.emissor.banco()
        }

        /// NFS-e autorizada de R$ 180,00 para o tomador pessoa física, paga em `pago`; `ajuste`
        /// muda o modelo antes do envio. Devolve `(dps_id, nfse_id)`.
        async fn nota(&mut self, pago: NaiveDate, ajuste: impl FnOnce(&mut Dps)) -> (i64, i64) {
            self.notas += 1;
            let banco = self.emissor.banco();
            let r = banco.reservar_dps(self.empresa).await.unwrap();
            let mut modelo: Dps = serde_json::from_str(include_str!("../../../exemplos/dps-exemplo.json")).unwrap();
            modelo.serie = r.serie.clone();
            modelo.numero = r.numero;
            modelo.prestador.documento = Documento::Cnpj(Cnpj::parse(CNPJ).unwrap());
            modelo.tomador = Some(Tomador {
                documento: Documento::Cpf(Cpf::parse(TOMADOR).unwrap()),
                inscricao_municipal: None,
                nome: "MARIA RESPONSAVEL".into(),
                endereco: None,
                telefone: None,
                email: None,
            });
            modelo.valores.servico = Valor::parse("180").unwrap();
            modelo.valores.desconto_incondicionado = None;
            modelo.servico.descricao = "Sessão de psicoterapia; outubro".into();
            ajuste(&mut modelo);
            banco.registrar_envio(r.id, &modelo, "<DPS/>").await.unwrap();
            banco.registrar_pagamento(r.id, pago).await.unwrap();
            let nfse = banco
                .registrar_autorizacao(
                    r.id,
                    &NfseRecebida {
                        chave: format!("3511102221122233300018100000000000{:016}", self.notas),
                        numero: Some(self.notas.to_string()),
                        xml: "<NFSe/>".into(),
                        valor_servico: modelo.valores.servico,
                        competencia: pago,
                    },
                )
                .await
                .unwrap();
            (r.id, nfse.id)
        }

        async fn trocar_ambiente(&self, ambiente: Ambiente) {
            self.banco()
                .atualizar_empresa(self.empresa, &dados_empresa(ambiente, true))
                .await
                .unwrap();
        }

        async fn previa(&self, incluir: bool) -> PreviaEmpresa {
            self.emissor
                .previa_receita_saude(&[self.empresa], dia(1, 1, 2026), dia(31, 12, 2027), incluir)
                .await
                .unwrap()
                .empresas
                .remove(0)
        }

        async fn exportar(&self, pasta: &Path, sobrescrever: bool) -> Result<ResultadoExportacao, ErroEmissao> {
            self.emissor
                .exportar_receita_saude(
                    &[self.empresa],
                    dia(1, 1, 2026),
                    dia(31, 12, 2027),
                    false,
                    pasta,
                    sobrescrever,
                )
                .await
        }
    }

    fn pasta(nome: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("nfse-receita-saude-{nome}-{}", std::process::id()));
        // Sobra de uma execução anterior interrompida; se não existe, não há o que apagar.
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn arquivo_2026() -> String {
        format!("receita-saude-{CNPJ}-2026.csv")
    }

    #[tokio::test]
    async fn ca1_ca2_grava_a_linha_e_marca_a_nota() {
        let mut c = ctx().await;
        c.nota(dia(24, 10, 2026), |_| {}).await;
        c.nota(dia(25, 10, 2026), |m| {
            m.destinatario = Some(Destinatario {
                cpf: Cpf::parse(PACIENTE).unwrap(),
                nome: "JOAO PACIENTE".into(),
            });
        })
        .await;
        let dir = pasta("ca1");
        let r = c.exportar(&dir, false).await.unwrap();
        assert_eq!(
            r,
            ResultadoExportacao::Gravada {
                arquivos: vec![arquivo_2026()],
                notas: 2
            }
        );
        let conteudo = std::fs::read(dir.join(arquivo_2026())).unwrap();
        assert!(conteudo.is_ascii() && !conteudo.starts_with(&[0xEF, 0xBB, 0xBF]));
        assert_eq!(
            String::from_utf8(conteudo).unwrap(),
            format!(
                "24/10/2026;R01.001.001;255;180,00;;Sessao de psicoterapia outubro;PF;{TOMADOR};{TOMADOR};;;;;S;{TITULAR};\r\n\
                 25/10/2026;R01.001.001;255;180,00;;Sessao de psicoterapia outubro;PF;{TOMADOR};{PACIENTE};;;;;S;{TITULAR};\r\n"
            )
        );

        // CA7: de novo, as já exportadas ficam de fora; com a opção, entram com o aviso.
        let previa = c.previa(false).await;
        assert!(previa.arquivos.is_empty());
        assert!(previa.de_fora.iter().all(|f| f.motivo == MotivoFora::JaExportada));
        assert_eq!(previa.de_fora.len(), 2);
        let com = c.previa(true).await;
        assert_eq!(com.arquivos[0].notas, 2);
        assert_eq!(com.reexportadas.len(), 2);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn ca3_ca6_notas_de_fora_com_o_motivo() {
        let mut c = ctx().await;
        let pago = dia(10, 11, 2026);
        c.nota(pago, |m| {
            m.valores.servico = Valor::parse("1234.56").unwrap();
            m.valores.desconto_incondicionado = Some(Valor::parse("34.56").unwrap());
        })
        .await;
        let (_, cancelada) = c.nota(pago, |_| {}).await;
        c.banco().registrar_cancelamento(cancelada, "<evento/>").await.unwrap();
        let (_, original) = c.nota(pago, |_| {}).await;
        let chave = c.banco().nfse(original).await.unwrap().chave;
        c.nota(pago, |m| {
            m.substituicao = Some(nfse_core::modelo::Substituicao {
                chave_substituida: chave,
                motivo: "99".into(),
                descricao_motivo: Some("valor do serviço informado errado".into()),
            });
        })
        .await;
        c.nota(pago, |m| m.tomador = None).await;
        c.nota(pago, |m| {
            m.tomador.as_mut().unwrap().documento = Documento::Cnpj(Cnpj::parse("12ABC34501DE35").unwrap())
        })
        .await;
        c.nota(pago, |m| m.valores.servico = Valor::ZERO).await;
        c.nota(pago, |m| m.valores.servico = Valor::parse("100000000000").unwrap())
            .await;
        c.trocar_ambiente(Ambiente::Homologacao).await;
        c.nota(pago, |_| {}).await;
        c.trocar_ambiente(Ambiente::Producao).await;

        let previa = c.previa(false).await;
        let motivos: Vec<MotivoFora> = previa.de_fora.iter().map(|f| f.motivo).collect();
        assert_eq!(
            motivos,
            [
                MotivoFora::Cancelada,
                MotivoFora::Substituida,
                MotivoFora::SemTomador,
                MotivoFora::TomadorCnpj,
                MotivoFora::ValorZero,
                MotivoFora::AcimaDoTeto,
                MotivoFora::Homologacao,
            ]
        );
        // Entram a nota com desconto (CA3: 1.234,56 - 34,56) e a substituta.
        assert_eq!(previa.arquivos.len(), 1);
        assert_eq!(previa.arquivos[0].notas, 2);
        assert_eq!(previa.arquivos[0].total, Valor::parse("1380").unwrap());
        let dir = pasta("ca3");
        c.exportar(&dir, false).await.unwrap();
        let conteudo = std::fs::read_to_string(dir.join(arquivo_2026())).unwrap();
        assert!(
            conteudo.starts_with("10/11/2026;R01.001.001;255;1200,00;;"),
            "{conteudo}"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn ca5_partes_de_mil_linhas_dentro_de_dois_segundos() {
        let mut c = ctx().await;
        for i in 0..2050u32 {
            c.nota(dia(1 + i % 28, 1 + i % 12, 2026), |_| {}).await;
        }
        for d in 1..=3 {
            c.nota(dia(d, 2, 2027), |_| {}).await;
        }
        let inicio = Instant::now();
        let previa = c.previa(false).await;
        let resumo: Vec<(String, usize)> = previa.arquivos.iter().map(|a| (a.nome.clone(), a.notas)).collect();
        assert_eq!(
            resumo,
            [
                (format!("receita-saude-{CNPJ}-2026-parte-1.csv"), 1000),
                (format!("receita-saude-{CNPJ}-2026-parte-2.csv"), 1000),
                (format!("receita-saude-{CNPJ}-2026-parte-3.csv"), 50),
                (format!("receita-saude-{CNPJ}-2027.csv"), 3),
            ]
        );
        let dir = pasta("ca5");
        c.exportar(&dir, false).await.unwrap();
        assert!(inicio.elapsed().as_secs_f64() < 2.0, "{:?}", inicio.elapsed());
        let parte = std::fs::read_to_string(dir.join(format!("receita-saude-{CNPJ}-2026-parte-1.csv"))).unwrap();
        assert_eq!(parte.matches("\r\n").count(), 1000);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn ca8_falha_ao_gravar_nao_marca_nenhuma_nota() {
        let mut c = ctx().await;
        c.nota(dia(24, 10, 2026), |_| {}).await;
        let dir = pasta("ca8");
        // Uma pasta com o nome do arquivo: a gravação falha ao trocar o temporário pelo arquivo.
        std::fs::create_dir(dir.join(arquivo_2026())).unwrap();
        let erro = c.exportar(&dir, true).await.unwrap_err();
        assert!(erro.to_string().contains("nenhuma nota foi marcada"), "{erro}");
        let previa = c.previa(false).await;
        assert_eq!(previa.arquivos[0].notas, 1, "continua por exportar");
        assert!(!dir.join(format!("{}.gravando", arquivo_2026())).exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn ca13_a_exportacao_usa_a_data_alterada() {
        let mut c = ctx().await;
        let (_, nfse) = c.nota(dia(30, 12, 2026), |_| {}).await;
        c.banco().definir_data_pagamento(nfse, dia(2, 1, 2027)).await.unwrap();
        let previa = c.previa(false).await;
        assert_eq!(previa.arquivos[0].nome, format!("receita-saude-{CNPJ}-2027.csv"));
    }

    #[tokio::test]
    async fn ca19_exportada_e_depois_cancelada_pede_cancelar_o_recibo() {
        let mut c = ctx().await;
        let (_, nfse) = c.nota(dia(24, 10, 2026), |_| {}).await;
        let dir = pasta("ca19");
        c.exportar(&dir, false).await.unwrap();
        c.banco().registrar_cancelamento(nfse, "<evento/>").await.unwrap();
        let previa = c.previa(false).await;
        assert_eq!(previa.cancelar_no_carne_leao.len(), 1);
        assert!(previa.de_fora.is_empty() && previa.arquivos.is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn ca20_arquivo_existente_so_com_confirmacao() {
        let mut c = ctx().await;
        c.nota(dia(24, 10, 2026), |_| {}).await;
        let dir = pasta("ca20");
        std::fs::write(dir.join(arquivo_2026()), "do usuario").unwrap();
        assert_eq!(
            c.exportar(&dir, false).await.unwrap(),
            ResultadoExportacao::ArquivosExistentes(vec![arquivo_2026()])
        );
        assert_eq!(std::fs::read_to_string(dir.join(arquivo_2026())).unwrap(), "do usuario");
        assert_eq!(c.previa(false).await.arquivos[0].notas, 1, "nada marcado");

        assert!(matches!(
            c.exportar(&dir, true).await.unwrap(),
            ResultadoExportacao::Gravada { notas: 1, .. }
        ));
        assert!(
            std::fs::read_to_string(dir.join(arquivo_2026()))
                .unwrap()
                .starts_with("24/10/2026;")
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn periodo_sem_notas_e_empresa_sem_a_secao() {
        let c = ctx().await;
        let previa = c.previa(false).await;
        assert!(previa.arquivos.is_empty() && previa.de_fora.is_empty());
        let dir = pasta("vazio");
        assert_eq!(
            c.exportar(&dir, false).await.unwrap(),
            ResultadoExportacao::Gravada {
                arquivos: vec![],
                notas: 0
            }
        );
        assert!(std::fs::read_dir(&dir).unwrap().next().is_none(), "nada gravado");
        std::fs::remove_dir_all(dir).unwrap();

        c.banco()
            .atualizar_empresa(c.empresa, &dados_empresa(Ambiente::Producao, false))
            .await
            .unwrap();
        let erro = c
            .emissor
            .previa_receita_saude(&[c.empresa], dia(1, 1, 2026), dia(31, 12, 2026), false)
            .await
            .unwrap_err();
        assert!(erro.to_string().contains("seção Receita Saúde"), "{erro}");
        assert!(
            c.emissor
                .previa_receita_saude(&[c.empresa], dia(2, 1, 2026), dia(1, 1, 2026), false)
                .await
                .is_err()
        );
    }
}
