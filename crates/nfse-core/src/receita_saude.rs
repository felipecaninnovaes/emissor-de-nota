//! Receita Saúde (Carnê-Leão): dados do profissional de saúde e o arquivo de lote que o
//! Carnê-Leão importa (manual Receita Saúde v2.1, pergunta 24; spec 0009).
//!
//! O arquivo é CSV separado por `;`, sem cabeçalho, ASCII, com CRLF, até 1.000 linhas e um ano de
//! pagamento por arquivo. Aqui ficam só as regras; quem escolhe as notas e grava o arquivo é o
//! `nfse-emissor`.

use std::fmt;
use std::str::FromStr;

use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};

use crate::texto::sem_acento;
use crate::{Cnpj, Cpf, Valor};

/// Código do rendimento "Pessoa física: serviços de saúde", fixo no leiaute.
pub const CODIGO_RENDIMENTO: &str = "R01.001.001";
/// Linhas por arquivo, limite da importação do Carnê-Leão.
pub const LINHAS_POR_ARQUIVO: usize = 1000;
/// Maior valor aceito no campo 4 (`99999999999,99`), em centavos.
pub const VALOR_MAXIMO_CENTAVOS: i64 = 9_999_999_999_999;
/// Tamanho máximo da descrição (campo 6).
pub const DESCRICAO_MAXIMA: usize = 255;
/// Tamanho máximo do registro profissional (campo 16).
pub const REGISTRO_MAXIMO: usize = 15;

/// Ocupação do profissional, com o código do leiaute (campo 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum Ocupacao {
    Medico,
    Odontologo,
    Fonoaudiologo,
    Fisioterapeuta,
    TerapeutaOcupacional,
    Psicologo,
}

impl Ocupacao {
    pub const TODAS: [Ocupacao; 6] = [
        Ocupacao::Medico,
        Ocupacao::Odontologo,
        Ocupacao::Fonoaudiologo,
        Ocupacao::Fisioterapeuta,
        Ocupacao::TerapeutaOcupacional,
        Ocupacao::Psicologo,
    ];

    /// O código do leiaute (`225`, `226`...), que também é o valor gravado no banco.
    pub fn como_texto(self) -> &'static str {
        match self {
            Ocupacao::Medico => "225",
            Ocupacao::Odontologo => "226",
            Ocupacao::Fonoaudiologo => "230",
            Ocupacao::Fisioterapeuta => "231",
            Ocupacao::TerapeutaOcupacional => "232",
            Ocupacao::Psicologo => "255",
        }
    }

    pub fn rotulo(self) -> &'static str {
        match self {
            Ocupacao::Medico => "Médico",
            Ocupacao::Odontologo => "Odontólogo",
            Ocupacao::Fonoaudiologo => "Fonoaudiólogo",
            Ocupacao::Fisioterapeuta => "Fisioterapeuta",
            Ocupacao::TerapeutaOcupacional => "Terapeuta ocupacional",
            Ocupacao::Psicologo => "Psicólogo",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("ocupação desconhecida: {0:?}")]
pub struct OcupacaoDesconhecida(pub String);

impl FromStr for Ocupacao {
    type Err = OcupacaoDesconhecida;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ocupacao::TODAS
            .into_iter()
            .find(|o| o.como_texto() == s.trim())
            .ok_or_else(|| OcupacaoDesconhecida(s.to_owned()))
    }
}

impl TryFrom<String> for Ocupacao {
    type Error = OcupacaoDesconhecida;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        s.parse()
    }
}

impl From<Ocupacao> for String {
    fn from(o: Ocupacao) -> String {
        o.como_texto().to_owned()
    }
}

impl fmt::Display for Ocupacao {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} - {}", self.como_texto(), self.rotulo())
    }
}

/// Seção "Receita Saúde" do cadastro da empresa. A empresa que a tem é "de saúde" (R2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReceitaSaude {
    /// CPF do login no Carnê-Leão (campo 15).
    pub cpf_titular: Cpf,
    pub ocupacao: Ocupacao,
    /// Registro profissional (campo 16); vazio quando o profissional tem um só registro ativo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub registro: Option<String>,
}

impl ReceitaSaude {
    /// Confere os campos do formulário (R1). Tudo vazio é empresa sem a seção (`Ok(None)`). Os
    /// erros vêm como `receita_saude.<campo>: motivo`, para a tela mostrar junto do campo.
    pub fn de_campos(cpf_titular: &str, ocupacao: &str, registro: &str) -> Result<Option<ReceitaSaude>, Vec<String>> {
        let (cpf_titular, ocupacao, registro) = (cpf_titular.trim(), ocupacao.trim(), registro.trim());
        if cpf_titular.is_empty() && ocupacao.is_empty() && registro.is_empty() {
            return Ok(None);
        }
        let mut erros = Vec::new();
        let cpf = if cpf_titular.is_empty() {
            erros.push("receita_saude.cpf_titular: informe o CPF do titular junto com a ocupação".to_owned());
            None
        } else {
            Cpf::parse(cpf_titular)
                .map_err(|e| erros.push(format!("receita_saude.cpf_titular: CPF inválido ({e})")))
                .ok()
        };
        let ocupacao = if ocupacao.is_empty() {
            erros.push("receita_saude.ocupacao: escolha a ocupação junto com o CPF do titular".to_owned());
            None
        } else {
            ocupacao
                .parse::<Ocupacao>()
                .map_err(|e| erros.push(format!("receita_saude.ocupacao: {e}")))
                .ok()
        };
        if let Some(motivo) = conferir_registro(registro) {
            erros.push(format!("receita_saude.registro: {motivo}"));
        }
        match (cpf, ocupacao) {
            (Some(cpf_titular), Some(ocupacao)) if erros.is_empty() => Ok(Some(ReceitaSaude {
                cpf_titular,
                ocupacao,
                registro: (!registro.is_empty()).then(|| registro.to_owned()),
            })),
            _ => Err(erros),
        }
    }
}

impl ReceitaSaude {
    /// Confere a seção já montada (vinda de outro lugar que não o formulário, como a exportação de
    /// empresas), com as mesmas regras de [`ReceitaSaude::de_campos`].
    pub fn validar(&self) -> Vec<String> {
        conferir_registro(self.registro.as_deref().unwrap_or(""))
            .map(|motivo| vec![format!("receita_saude.registro: {motivo}")])
            .unwrap_or_default()
    }
}

fn conferir_registro(registro: &str) -> Option<String> {
    let n = registro.chars().count();
    if n > REGISTRO_MAXIMO {
        return Some(format!("deve ter até {REGISTRO_MAXIMO} caracteres (tem {n})"));
    }
    if registro.chars().any(|c| !c.is_ascii_graphic() && c != ' ' || c == ';') {
        return Some("use só letras sem acento, números e pontuação simples, sem ';'".to_owned());
    }
    None
}

/// Uma linha do arquivo: um pagamento de uma nota.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recibo {
    pub data_pagamento: NaiveDate,
    /// Valor do serviço menos o desconto incondicionado.
    pub valor: Valor,
    /// Discriminação do serviço, como está na nota; a limpeza é feita na linha.
    pub descricao: String,
    /// O tomador.
    pub cpf_pagador: Cpf,
    /// O beneficiário da nota, ou o tomador quando não há.
    pub cpf_beneficiario: Cpf,
}

/// O valor cabe no campo 4: maior que zero e até `99999999999,99`.
pub fn valor_aceito(valor: Valor) -> bool {
    (1..=VALOR_MAXIMO_CENTAVOS).contains(&valor.centesimos())
}

/// Campo 4: vírgula decimal, sem separador de milhar (`1200,00`).
pub fn valor_csv(valor: Valor) -> String {
    valor.to_string().replace('.', ",")
}

/// Campo 6 (R11): sem acentos nem outros caracteres fora do ASCII, sem `;`, sem quebras de linha
/// e sem espaços repetidos, cortado em 255 caracteres.
pub fn descricao_limpa(discriminacao: &str) -> String {
    let ascii = sem_acento(discriminacao);
    let palavras = ascii
        .split(|c: char| c == ';' || c.is_ascii_whitespace() || c.is_ascii_control())
        .filter(|p| !p.is_empty());
    let mut limpa = String::with_capacity(DESCRICAO_MAXIMA);
    for p in palavras {
        if !limpa.is_empty() {
            limpa.push(' ');
        }
        limpa.push_str(p);
        if limpa.len() >= DESCRICAO_MAXIMA {
            break;
        }
    }
    // Só ASCII aqui, então cortar por byte não parte caractere.
    limpa.truncate(DESCRICAO_MAXIMA);
    limpa.trim_end().to_owned()
}

/// A linha do leiaute (R10), com os 16 campos e CRLF no fim.
pub fn linha_csv(profissional: &ReceitaSaude, recibo: &Recibo) -> String {
    let campos: [&str; 16] = [
        &recibo.data_pagamento.format("%d/%m/%Y").to_string(),
        CODIGO_RENDIMENTO,
        profissional.ocupacao.como_texto(),
        &valor_csv(recibo.valor),
        "",
        &descricao_limpa(&recibo.descricao),
        "PF",
        recibo.cpf_pagador.as_str(),
        recibo.cpf_beneficiario.as_str(),
        "",
        "",
        "",
        "",
        "S",
        profissional.cpf_titular.as_str(),
        profissional.registro.as_deref().unwrap_or(""),
    ];
    let mut linha = campos.join(";");
    linha.push_str("\r\n");
    linha
}

/// Um arquivo a gravar: um ano de pagamentos de uma empresa, até 1.000 linhas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parte<T> {
    pub nome: String,
    pub ano: i32,
    pub itens: Vec<T>,
}

/// `receita-saude-<CNPJ>-<ano>.csv`, ou `...-<ano>-parte-<N>.csv` quando o ano tem mais de um
/// arquivo (R15).
pub fn nome_do_arquivo(cnpj: &Cnpj, ano: i32, parte: Option<usize>) -> String {
    match parte {
        None => format!("receita-saude-{}-{ano}.csv", cnpj.as_str()),
        Some(n) => format!("receita-saude-{}-{ano}-parte-{n}.csv", cnpj.as_str()),
    }
}

/// Agrupa os itens pelo ano do pagamento, em ordem de data (estável: empate mantém a ordem de
/// entrada), e divide cada ano em partes de até 1.000 linhas (R8, R15).
pub fn dividir_em_arquivos<T>(cnpj: &Cnpj, mut itens: Vec<T>, data: impl Fn(&T) -> NaiveDate) -> Vec<Parte<T>> {
    itens.sort_by_key(|i| data(i));
    let mut por_ano: Vec<(i32, Vec<T>)> = Vec::new();
    for item in itens {
        let ano = data(&item).year();
        match por_ano.last_mut() {
            Some((a, lista)) if *a == ano => lista.push(item),
            _ => por_ano.push((ano, vec![item])),
        }
    }
    let mut partes = Vec::new();
    for (ano, lista) in por_ano {
        let total = lista.len().div_ceil(LINHAS_POR_ARQUIVO);
        let mut resto = lista.into_iter().peekable();
        let mut n = 0;
        while resto.peek().is_some() {
            n += 1;
            let itens: Vec<T> = resto.by_ref().take(LINHAS_POR_ARQUIVO).collect();
            let parte = (total > 1).then_some(n);
            partes.push(Parte {
                nome: nome_do_arquivo(cnpj, ano, parte),
                ano,
                itens,
            });
        }
    }
    partes
}

#[cfg(test)]
mod testes {
    use super::*;

    const TITULAR: &str = "39053344705";
    const TOMADOR: &str = "52998224725";
    const BENEFICIARIO: &str = "11144477735";

    fn cpf(s: &str) -> Cpf {
        Cpf::parse(s).unwrap()
    }

    fn psicologo() -> ReceitaSaude {
        ReceitaSaude {
            cpf_titular: cpf(TITULAR),
            ocupacao: Ocupacao::Psicologo,
            registro: None,
        }
    }

    fn data(d: u32, m: u32, a: i32) -> NaiveDate {
        NaiveDate::from_ymd_opt(a, m, d).unwrap()
    }

    fn recibo(valor: &str, descricao: &str) -> Recibo {
        Recibo {
            data_pagamento: data(24, 10, 2027),
            valor: Valor::parse(valor).unwrap(),
            descricao: descricao.to_owned(),
            cpf_pagador: cpf(TOMADOR),
            cpf_beneficiario: cpf(TOMADOR),
        }
    }

    #[test]
    fn ca1_linha_exata_com_crlf() {
        let linha = linha_csv(&psicologo(), &recibo("180.00", "Sessão de psicoterapia; outubro"));
        assert_eq!(
            linha,
            format!(
                "24/10/2027;R01.001.001;255;180,00;;Sessao de psicoterapia outubro;PF;{TOMADOR};{TOMADOR};;;;;S;{TITULAR};\r\n"
            )
        );
    }

    #[test]
    fn ca2_pagador_e_o_tomador_e_beneficiario_o_paciente() {
        let mut r = recibo("100", "Consulta");
        r.cpf_beneficiario = cpf(BENEFICIARIO);
        let mut prof = psicologo();
        prof.registro = Some("CRP 06/12345".to_owned());
        let linha = linha_csv(&prof, &r);
        let campos: Vec<&str> = linha.trim_end_matches("\r\n").split(';').collect();
        assert_eq!(campos[7], TOMADOR);
        assert_eq!(campos[8], BENEFICIARIO);
        assert_eq!(campos[15], "CRP 06/12345");
    }

    #[test]
    fn ca3_valor_com_virgula_sem_milhar() {
        let bruto = Valor::parse("1234.56").unwrap();
        let desconto = Valor::parse("34.56").unwrap();
        let liquido = Valor::de_centesimos(bruto.centesimos() - desconto.centesimos());
        assert_eq!(valor_csv(liquido), "1200,00");
        assert_eq!(valor_csv(Valor::parse("0.5").unwrap()), "0,50");
    }

    #[test]
    fn ca4_descricao_ascii_sem_quebras_e_com_255_caracteres() {
        let longa = format!("Atendimento à criança\r\nsessão  única;\t{}", "ação ".repeat(60));
        assert!(longa.chars().count() > 300);
        let linha = linha_csv(&psicologo(), &recibo("10", &longa));
        assert!(linha.is_ascii());
        let campos: Vec<&str> = linha.trim_end_matches("\r\n").split(';').collect();
        assert_eq!(campos.len(), 16);
        let descricao = campos[5];
        assert!(descricao.len() <= 255, "{}", descricao.len());
        assert!(descricao.starts_with("Atendimento a crianca sessao unica acao acao"));
        assert!(!descricao.contains("  ") && !descricao.ends_with(' '));
        assert_eq!(linha.matches("\r\n").count(), 1);
    }

    #[test]
    fn descricao_que_some_na_limpeza_fica_vazia() {
        assert_eq!(descricao_limpa(" ;\r\n– ; "), "");
    }

    #[test]
    fn valor_no_teto_e_acima_dele() {
        assert!(valor_aceito(Valor::parse("99999999999.99").unwrap()));
        assert_eq!(valor_csv(Valor::parse("99999999999.99").unwrap()), "99999999999,99");
        assert!(!valor_aceito(Valor::parse("100000000000.00").unwrap()));
        assert!(!valor_aceito(Valor::ZERO));
        assert!(valor_aceito(Valor::parse("0.01").unwrap()));
    }

    #[test]
    fn ca5_partes_de_mil_linhas_por_ano() {
        let cnpj = Cnpj::parse("11222333000181").unwrap();
        let mut itens: Vec<NaiveDate> = (0..2050).map(|i| data(1 + i % 28, 1 + i % 12, 2027)).collect();
        itens.extend([data(5, 1, 2028), data(2, 1, 2028), data(9, 3, 2028)]);
        let partes = dividir_em_arquivos(&cnpj, itens, |d| *d);
        let resumo: Vec<(&str, usize)> = partes.iter().map(|p| (p.nome.as_str(), p.itens.len())).collect();
        assert_eq!(
            resumo,
            [
                ("receita-saude-11222333000181-2027-parte-1.csv", 1000),
                ("receita-saude-11222333000181-2027-parte-2.csv", 1000),
                ("receita-saude-11222333000181-2027-parte-3.csv", 50),
                ("receita-saude-11222333000181-2028.csv", 3),
            ]
        );
        assert!(partes.iter().all(|p| p.itens.is_sorted()));
        assert!(partes[..3].iter().all(|p| p.ano == 2027));
        assert_eq!(partes[3].itens[0], data(2, 1, 2028));
    }

    #[test]
    fn sem_itens_nao_ha_arquivo() {
        let cnpj = Cnpj::parse("11222333000181").unwrap();
        assert!(dividir_em_arquivos(&cnpj, Vec::<NaiveDate>::new(), |d| *d).is_empty());
    }

    #[test]
    fn ca17_campos_da_empresa() {
        assert_eq!(ReceitaSaude::de_campos("", "", ""), Ok(None));
        assert_eq!(
            ReceitaSaude::de_campos(" 390.533.447-05 ", "255", ""),
            Ok(Some(psicologo()))
        );

        let so_cpf = ReceitaSaude::de_campos(TITULAR, "", "").unwrap_err();
        assert_eq!(so_cpf.len(), 1);
        assert!(so_cpf[0].starts_with("receita_saude.ocupacao: "), "{so_cpf:?}");

        let so_ocupacao = ReceitaSaude::de_campos("", "225", "").unwrap_err();
        assert!(
            so_ocupacao[0].starts_with("receita_saude.cpf_titular: "),
            "{so_ocupacao:?}"
        );

        let invalido = ReceitaSaude::de_campos("11111111112", "225", "").unwrap_err();
        assert!(
            invalido[0].starts_with("receita_saude.cpf_titular: CPF inválido"),
            "{invalido:?}"
        );

        let ocupacao = ReceitaSaude::de_campos(TITULAR, "999", "").unwrap_err();
        assert!(ocupacao[0].starts_with("receita_saude.ocupacao: "), "{ocupacao:?}");

        let registro = ReceitaSaude::de_campos(TITULAR, "225", "1234567890123456").unwrap_err();
        assert_eq!(
            registro,
            ["receita_saude.registro: deve ter até 15 caracteres (tem 16)"]
        );
        assert!(ReceitaSaude::de_campos(TITULAR, "225", "CRM;123").is_err());
        assert!(
            ReceitaSaude::de_campos(TITULAR, "225", "CRM-SP 123456")
                .unwrap()
                .is_some()
        );

        let so_registro = ReceitaSaude::de_campos("", "", "CRM 1").unwrap_err();
        assert_eq!(so_registro.len(), 2);
    }

    #[test]
    fn ocupacao_ida_e_volta() {
        for o in Ocupacao::TODAS {
            assert_eq!(o.como_texto().parse::<Ocupacao>(), Ok(o));
        }
        let json = serde_json::to_string(&psicologo()).unwrap();
        assert_eq!(json, format!(r#"{{"cpf_titular":"{TITULAR}","ocupacao":"255"}}"#));
        assert_eq!(serde_json::from_str::<ReceitaSaude>(&json).unwrap(), psicologo());
    }
}
