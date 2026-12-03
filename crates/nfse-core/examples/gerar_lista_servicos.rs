//! Gera `dados/lista-servicos-nacional.tsv` (aba `LISTA.SERV.NAC.`) e `dados/nbs.tsv` (aba
//! `LISTA.NBS_v2.0`) a partir do Anexo B da documentação técnica da NFS-e Nacional e, do Anexo VIII
//! (tabela de correlação, aba `tabela geral`), os subitens de locação 99.03 e 99.04, que o Anexo B
//! não tem, e `dados/correlacao-locacao.tsv`. Uso:
//!
//! ```text
//! cargo run -p nfse-core --example gerar_lista_servicos -- caminho/anexo_b-...xlsx caminho/anexo_viii-...xlsx
//! ```
//!
//! O nome dos arquivos de origem vai para a primeira linha de cada TSV (`# fonte: ...`) e aparece na
//! tela como versão da lista. Ver docs/desenvolvimento.md.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use calamine::{Data, Reader};

const ABA: &str = "LISTA.SERV.NAC.";
const ABA_NBS: &str = "LISTA.NBS_v2.0";
const ABA_CORRELACAO: &str = "tabela geral";
/// Subitens de locação que vêm do Anexo VIII (spec 0007).
const SUBITENS_LOCACAO: [&str; 2] = ["9903", "9904"];

fn main() -> Result<(), String> {
    let origem = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .ok_or("informe o caminho da planilha do Anexo B (.xlsx)")?;
    let anexo_viii = std::env::args_os()
        .nth(2)
        .map(PathBuf::from)
        .ok_or("informe o caminho da planilha do Anexo VIII (.xlsx), com os subitens de locação")?;
    let destino = Path::new(env!("CARGO_MANIFEST_DIR")).join("dados/lista-servicos-nacional.tsv");

    let mut pasta = calamine::open_workbook_auto(&origem).map_err(|e| format!("{}: {e}", origem.display()))?;
    let aba = pasta.worksheet_range(ABA).map_err(|e| format!("aba {ABA}: {e}"))?;

    let nome = origem
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut linhas: Vec<(String, String)> = Vec::new();
    let mut grupos: HashMap<u32, String> = HashMap::new();
    let mut grupo = String::new();
    // cabeçalho: CÓDIGO | ITEM | SUBITEM | DESDOBRO | DESCRIÇÃO
    for (i, linha) in aba.rows().enumerate().skip(1) {
        let campo = |c: usize| linha.get(c).map(celula).unwrap_or_default();
        let (item, subitem, desdobro) = (numero(&campo(1)), numero(&campo(2)), numero(&campo(3)));
        let descricao = campo(4).split_whitespace().collect::<Vec<_>>().join(" ");
        let (Some(item), Some(subitem), Some(desdobro)) = (item, subitem, desdobro) else {
            if linha.iter().all(|d| matches!(d, Data::Empty)) {
                continue;
            }
            return Err(format!("linha {}: item/subitem/desdobro não numéricos", i + 1));
        };
        if subitem == 0 {
            grupos.insert(item, descricao.clone());
            grupo = descricao;
            continue;
        }
        if desdobro == 0 {
            continue; // o subitem da LC 116; a nota usa o desdobro
        }
        let codigo = format!("{item:02}{subitem:02}{desdobro:02}");
        let informado = campo(0);
        if !informado.is_empty() && format!("{informado:0>6}") != codigo {
            return Err(format!("linha {}: código {informado} não bate com {codigo}", i + 1));
        }
        linhas.push((codigo, format!("{descricao}\t{grupo}")));
    }

    let nome_viii = anexo_viii
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let locacao = ler_anexo_viii(&anexo_viii)?;
    for (codigo, descricao) in &locacao.subitens {
        if linhas.iter().any(|(c, _)| c == codigo) {
            continue; // um Anexo B mais novo que já traga o código prevalece
        }
        let item: u32 = codigo[..2].parse().expect("código com 6 dígitos");
        let grupo = grupos
            .get(&item)
            .ok_or_else(|| format!("item {item} do código {codigo} não está no Anexo B"))?;
        linhas.push((codigo.clone(), format!("{descricao}\t{grupo}")));
    }
    linhas.sort_by(|a, b| a.0.cmp(&b.0));

    let mut tsv = format!("# fonte: {nome}; {nome_viii}\n");
    for (codigo, resto) in &linhas {
        writeln!(tsv, "{codigo}\t{resto}").expect("escrever em String");
    }
    std::fs::write(&destino, tsv).map_err(|e| format!("{}: {e}", destino.display()))?;
    println!("{} códigos gravados em {}", linhas.len(), destino.display());

    let destino_correlacao = Path::new(env!("CARGO_MANIFEST_DIR")).join("dados/correlacao-locacao.tsv");
    let mut tsv = format!("# fonte: {nome_viii}\n");
    for c in &locacao.combinacoes {
        writeln!(tsv, "{}", c.join("\t")).expect("escrever em String");
    }
    std::fs::write(&destino_correlacao, tsv).map_err(|e| format!("{}: {e}", destino_correlacao.display()))?;
    println!(
        "{} combinações de locação gravadas em {}",
        locacao.combinacoes.len(),
        destino_correlacao.display()
    );

    let aba = pasta
        .worksheet_range(ABA_NBS)
        .map_err(|e| format!("aba {ABA_NBS}: {e}"))?;
    gerar_nbs(&aba, &nome)
}

/// NBS: só os códigos de 9 dígitos (os do `cNBS`); o grupo é a descrição do nível mais próximo
/// acima (posição, subposição, item ou subitem), achado pelo prefixo dos dígitos, ou vazio.
fn gerar_nbs(aba: &calamine::Range<Data>, nome: &str) -> Result<(), String> {
    let destino = Path::new(env!("CARGO_MANIFEST_DIR")).join("dados/nbs.tsv");
    let mut tsv = format!("# fonte: {nome}\n");
    // níveis acima do código atual: (dígitos, descrição), do mais largo ao mais estreito
    let mut niveis: Vec<(String, String)> = Vec::new();
    let mut quantos = 0;
    // cabeçalho: CÓDIGO NBS | DESCRIÇÃO
    for (i, linha) in aba.rows().enumerate().skip(1) {
        let campo = |c: usize| linha.get(c).map(celula).unwrap_or_default();
        let codigo: String = campo(0).chars().filter(char::is_ascii_digit).collect();
        let descricao = campo(1).split_whitespace().collect::<Vec<_>>().join(" ");
        if codigo.is_empty() {
            if linha.iter().all(|d| matches!(d, Data::Empty)) {
                continue;
            }
            return Err(format!("aba {ABA_NBS}, linha {}: sem código", i + 1));
        }
        if descricao.is_empty() {
            continue; // o fim da aba traz linhas de modelo (`9.9999.99.99`) sem descrição
        }
        niveis.retain(|(d, _)| codigo.starts_with(d.as_str()) && d.len() < codigo.len());
        if codigo.len() < 9 {
            niveis.push((codigo, descricao));
            continue;
        }
        if codigo.len() > 9 {
            return Err(format!(
                "aba {ABA_NBS}, linha {}: código {codigo} com mais de 9 dígitos",
                i + 1
            ));
        }
        // posição sem subdivisões (X.XXXX.00.00) já é o código completo: não tem nível acima na aba
        let grupo = niveis.last().map_or("", |(_, d)| d.as_str());
        writeln!(tsv, "{codigo}\t{descricao}\t{grupo}").expect("escrever em String");
        quantos += 1;
    }
    std::fs::write(&destino, tsv).map_err(|e| format!("{}: {e}", destino.display()))?;
    println!("{quantos} códigos NBS gravados em {}", destino.display());
    Ok(())
}

/// Subitens de locação (código e descrição) e as combinações `[cTribNac, NBS, cIndOp, cClassTrib]`
/// do Anexo VIII.
struct Locacao {
    subitens: Vec<(String, String)>,
    combinacoes: Vec<[String; 4]>,
}

/// A aba é hierárquica: o código do subitem só aparece na primeira linha do bloco, e cada célula
/// vazia de NBS, `cIndOp` ou `cClassTrib` repete a de cima dentro do bloco.
fn ler_anexo_viii(origem: &Path) -> Result<Locacao, String> {
    let mut pasta = calamine::open_workbook_auto(origem).map_err(|e| format!("{}: {e}", origem.display()))?;
    let aba = pasta
        .worksheet_range(ABA_CORRELACAO)
        .map_err(|e| format!("aba {ABA_CORRELACAO}: {e}"))?;
    let mut locacao = Locacao {
        subitens: Vec::new(),
        combinacoes: Vec::new(),
    };
    // bloco atual: código e os valores herdados
    let mut codigo: Option<String> = None;
    let (mut nbs, mut ind_op, mut class_trib) = (String::new(), String::new(), String::new());
    // cabeçalho: Item LC 116 | Descrição Item | NBS | DESCRIÇÃO NBS | COD_ATIV_SN | DESCRIÇÃO ATIV_SN |
    // INDOP | Local incidência IBS | cClassTrib | nome cClassTrib
    for (i, linha) in aba.rows().enumerate().skip(1) {
        let campo = |c: usize| linha.get(c).map(celula).unwrap_or_default();
        let digitos = |c: usize| campo(c).chars().filter(char::is_ascii_digit).collect::<String>();
        if !campo(0).is_empty() {
            let novo = digitos(0);
            codigo = SUBITENS_LOCACAO.iter().any(|s| novo.starts_with(s)).then_some(novo);
            (nbs, ind_op, class_trib) = (String::new(), String::new(), String::new());
            if let Some(c) = &codigo {
                if c.len() != 6 {
                    return Err(format!("aba {ABA_CORRELACAO}, linha {}: código {c}", i + 1));
                }
                let descricao = campo(1).split_whitespace().collect::<Vec<_>>().join(" ");
                locacao.subitens.push((c.clone(), descricao));
            }
        }
        let Some(c) = &codigo else { continue };
        let (novo_nbs, novo_ind_op, novo_class_trib) = (digitos(2), digitos(6), digitos(8));
        if novo_nbs.is_empty() && novo_ind_op.is_empty() && novo_class_trib.is_empty() {
            continue;
        }
        for (atual, novo) in [
            (&mut nbs, novo_nbs),
            (&mut ind_op, novo_ind_op),
            (&mut class_trib, novo_class_trib),
        ] {
            if !novo.is_empty() {
                *atual = novo;
            }
        }
        if nbs.len() != 9 || ind_op.len() != 6 || class_trib.len() != 6 {
            return Err(format!(
                "aba {ABA_CORRELACAO}, linha {}: NBS {nbs}, cIndOp {ind_op}, cClassTrib {class_trib}",
                i + 1
            ));
        }
        let combinacao = [c.clone(), nbs.clone(), ind_op.clone(), class_trib.clone()];
        if !locacao.combinacoes.contains(&combinacao) {
            locacao.combinacoes.push(combinacao);
        }
    }
    if locacao.subitens.is_empty() {
        return Err(format!("aba {ABA_CORRELACAO}: nenhum subitem 99.03 ou 99.04"));
    }
    Ok(locacao)
}

fn numero(t: &str) -> Option<u32> {
    t.trim().parse().ok()
}

fn celula(dado: &Data) -> String {
    match dado {
        Data::String(s) => s.trim().to_string(),
        Data::Int(i) => i.to_string(),
        Data::Float(f) if f.fract() == 0.0 => format!("{}", *f as i64),
        Data::Float(f) => f.to_string(),
        _ => String::new(),
    }
}
