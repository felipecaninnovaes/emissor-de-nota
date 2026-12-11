//! Identificador da DPS, que também é a chave de idempotência na Sefin Nacional.
//!
//! Formato (45 caracteres): `DPS` + código IBGE do município emissor (7)
//! + tipo de inscrição (1: `1` = CPF, `2` = CNPJ) + inscrição federal (14, CPF com zeros à esquerda)
//! + série (5) + número da DPS (15).
//!
//! Conferir contra o leiaute vigente (anexo I do manual de integração) a cada nova versão.

use std::fmt;

use crate::{Cnpj, Cpf};

/// Chave de acesso da NFS-e: 50 posições, dígitos ou letras maiúsculas (CNPJ alfanumérico).
/// A chave vem da Sefin e vira nome de arquivo e caminho de URL: conferir antes de usar.
pub fn chave_de_acesso_valida(chave: &str) -> bool {
    chave.len() == 50 && chave.bytes().all(|b| b.is_ascii_digit() || b.is_ascii_uppercase())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inscricao {
    Cnpj(Cnpj),
    Cpf(Cpf),
}

impl Inscricao {
    /// CNPJ (14 caracteres) ou CPF (11 dígitos) sem pontuação, como vai para o banco.
    pub fn parse(entrada: &str) -> Result<Self, crate::DocumentoInvalido> {
        match Cnpj::parse(entrada) {
            Ok(c) => Ok(Inscricao::Cnpj(c)),
            Err(erro_cnpj) => Cpf::parse(entrada).map(Inscricao::Cpf).map_err(|erro_cpf| {
                // O erro do documento com o tamanho certo diz mais do que o de tamanho.
                if matches!(erro_cpf, crate::DocumentoInvalido::Tamanho { .. }) {
                    erro_cnpj
                } else {
                    erro_cpf
                }
            }),
        }
    }

    /// O documento sem pontuação.
    pub fn as_str(&self) -> &str {
        match self {
            Inscricao::Cnpj(c) => c.as_str(),
            Inscricao::Cpf(c) => c.as_str(),
        }
    }

    fn tipo(&self) -> char {
        match self {
            Inscricao::Cpf(_) => '1',
            Inscricao::Cnpj(_) => '2',
        }
    }

    fn com_14_posicoes(&self) -> String {
        match self {
            Inscricao::Cnpj(c) => c.as_str().to_owned(),
            Inscricao::Cpf(c) => format!("000{}", c.as_str()),
        }
    }
}

/// "CNPJ 11.222.333/0001-81" ou "CPF 529.982.247-25".
impl fmt::Display for Inscricao {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Inscricao::Cnpj(c) => write!(f, "CNPJ {c}"),
            Inscricao::Cpf(c) => write!(f, "CPF {c}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DpsIdInvalido {
    #[error("código IBGE do município deve ter 7 dígitos")]
    Municipio,
    #[error("série deve ter de 1 a 5 dígitos")]
    Serie,
    #[error("número da DPS deve estar entre 1 e 999999999999999")]
    Numero,
    #[error("Id da DPS deve ter 45 caracteres (\"DPS\" + 42), recebido {0}")]
    Tamanho(usize),
    #[error("Id da DPS deve começar com \"DPS\"")]
    Prefixo,
    #[error("tipo de inscrição deve ser 1 (CPF) ou 2 (CNPJ)")]
    TipoInscricao,
    #[error("inscrição federal inválida no Id: {0}")]
    Inscricao(crate::DocumentoInvalido),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DpsId(String);

impl DpsId {
    pub fn novo(cod_municipio: &str, emitente: &Inscricao, serie: &str, numero: u64) -> Result<Self, DpsIdInvalido> {
        if cod_municipio.len() != 7 || !cod_municipio.bytes().all(|b| b.is_ascii_digit()) {
            return Err(DpsIdInvalido::Municipio);
        }
        if serie.is_empty() || serie.len() > 5 || !serie.bytes().all(|b| b.is_ascii_digit()) {
            return Err(DpsIdInvalido::Serie);
        }
        if numero == 0 || numero > 999_999_999_999_999 {
            return Err(DpsIdInvalido::Numero);
        }
        Ok(Self(format!(
            "DPS{}{}{}{:0>5}{:015}",
            cod_municipio,
            emitente.tipo(),
            emitente.com_14_posicoes(),
            serie,
            numero
        )))
    }

    /// Lê um Id existente (digitado ou vindo de XML), conferindo cada parte antes de enviar à Sefin.
    pub fn parse(entrada: &str) -> Result<Self, DpsIdInvalido> {
        let s = entrada.trim();
        if !s.is_ascii() || s.len() != 45 {
            return Err(DpsIdInvalido::Tamanho(s.chars().count()));
        }
        let corpo = s.strip_prefix("DPS").ok_or(DpsIdInvalido::Prefixo)?;
        let (municipio, resto) = corpo.split_at(7);
        let (tipo, resto) = resto.split_at(1);
        let (inscricao, resto) = resto.split_at(14);
        let (serie, numero) = resto.split_at(5);

        let emitente = match tipo {
            "2" => Inscricao::Cnpj(Cnpj::parse(inscricao).map_err(DpsIdInvalido::Inscricao)?),
            "1" => {
                let cpf = inscricao.strip_prefix("000").ok_or(DpsIdInvalido::Inscricao(
                    crate::DocumentoInvalido::Tamanho {
                        esperado: 11,
                        recebido: 14,
                    },
                ))?;
                Inscricao::Cpf(Cpf::parse(cpf).map_err(DpsIdInvalido::Inscricao)?)
            }
            _ => return Err(DpsIdInvalido::TipoInscricao),
        };
        if !numero.bytes().all(|b| b.is_ascii_digit()) {
            return Err(DpsIdInvalido::Numero);
        }
        let numero: u64 = numero.parse().map_err(|_| DpsIdInvalido::Numero)?;
        Self::novo(municipio, &emitente, serie, numero)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for DpsId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn inscricao_em_texto() {
        let cnpj = Inscricao::parse("11.222.333/0001-81").unwrap();
        assert_eq!(cnpj.as_str(), "11222333000181");
        assert_eq!(cnpj.to_string(), "CNPJ 11.222.333/0001-81");
        let cpf = Inscricao::parse("52998224725").unwrap();
        assert_eq!(cpf, Inscricao::Cpf(Cpf::parse("52998224725").unwrap()));
        assert_eq!(cpf.to_string(), "CPF 529.982.247-25");
        assert_eq!(
            Inscricao::parse("52998224700"),
            Err(crate::DocumentoInvalido::DigitoVerificador)
        );
        assert!(Inscricao::parse("123").is_err());
    }

    #[test]
    fn id_cnpj() {
        let emitente = Inscricao::Cnpj(Cnpj::parse("11222333000181").unwrap());
        let id = DpsId::novo("3511102", &emitente, "1", 42).unwrap();
        assert_eq!(id.as_str(), "DPS351110221122233300018100001000000000000042");
        assert_eq!(id.as_str().len(), 45);
    }

    #[test]
    fn id_cpf() {
        let emitente = Inscricao::Cpf(Cpf::parse("52998224725").unwrap());
        let id = DpsId::novo("3511102", &emitente, "900", 1).unwrap();
        assert_eq!(id.as_str(), "DPS351110210005299822472500900000000000000001");
    }

    #[test]
    fn parse_ida_e_volta() {
        for id in [
            "DPS351110221122233300018100001000000000000042",
            "DPS351110210005299822472500900000000000000001",
        ] {
            assert_eq!(DpsId::parse(id).unwrap().as_str(), id);
        }
    }

    #[test]
    fn parse_invalido() {
        // Um zero a mais no número (43 dígitos): o erro E2400 que a Sefin devolve.
        assert_eq!(
            DpsId::parse("DPS3511102211222333000181000010000000000000001"),
            Err(DpsIdInvalido::Tamanho(46))
        );
        assert_eq!(
            DpsId::parse("XPS351110221122233300018100001000000000000042"),
            Err(DpsIdInvalido::Prefixo)
        );
        assert_eq!(
            DpsId::parse("DPS351110231122233300018100001000000000000042"),
            Err(DpsIdInvalido::TipoInscricao)
        );
        assert!(matches!(
            DpsId::parse("DPS351110221122233300018200001000000000000042"),
            Err(DpsIdInvalido::Inscricao(_))
        ));
        assert_eq!(
            DpsId::parse("DPS351110221122233300018100001000000000000000"),
            Err(DpsIdInvalido::Numero)
        );
    }

    #[test]
    fn id_invalido() {
        let emitente = Inscricao::Cnpj(Cnpj::parse("11222333000181").unwrap());
        assert_eq!(DpsId::novo("351110", &emitente, "1", 1), Err(DpsIdInvalido::Municipio));
        assert_eq!(
            DpsId::novo("3511102", &emitente, "123456", 1),
            Err(DpsIdInvalido::Serie)
        );
        assert_eq!(DpsId::novo("3511102", &emitente, "1", 0), Err(DpsIdInvalido::Numero));
    }
}
