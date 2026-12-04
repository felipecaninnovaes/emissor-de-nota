//! Cadastro de imóveis do locador, para a nota de locação (subitem 99.03, spec 0007).

use serde::{Deserialize, Serialize};
use tauri::State;

use nfse_core::Percentual;
use nfse_core::locacao::UnidadeImobiliaria;
use nfse_db::ErroBanco;
use nfse_db::imoveis::Imovel;

use super::comum::{R, exigir_cofre, texto};
use crate::Estado;

/// Imóvel como a tela o lê e o grava. A empresa vem sempre do argumento do comando, nunca daqui.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImovelDto {
    #[serde(default)]
    id: Option<i64>,
    descricao: String,
    municipio: String,
    copropriedade: Percentual,
    #[serde(default)]
    inquilino: Option<i64>,
    /// "Nome — documento" do inquilino padrão, só para mostrar; ignorado ao gravar.
    #[serde(default, skip_deserializing)]
    inquilino_nome: Option<String>,
    unidades: Vec<UnidadeImobiliaria>,
}

impl ImovelDto {
    fn de(i: Imovel, inquilino_nome: Option<String>) -> Self {
        Self {
            id: i.id,
            descricao: i.descricao,
            municipio: i.municipio,
            copropriedade: i.copropriedade,
            inquilino: i.inquilino,
            inquilino_nome,
            unidades: i.unidades,
        }
    }

    fn para_cadastro(self, empresa_id: i64) -> Imovel {
        Imovel {
            id: self.id,
            empresa_id,
            descricao: self.descricao.trim().to_owned(),
            municipio: self.municipio,
            copropriedade: self.copropriedade,
            inquilino: self.inquilino,
            unidades: self.unidades,
        }
    }
}

/// Imóveis ativos da empresa, com o nome do inquilino padrão.
#[tauri::command]
pub async fn listar_imoveis(estado: State<'_, Estado>, empresa_id: i64) -> R<Vec<ImovelDto>> {
    exigir_cofre(&estado).await?;
    let banco = estado.banco()?;
    let mut lista = Vec::new();
    for i in banco.imoveis(empresa_id).await.map_err(texto)? {
        let nome = match i.inquilino {
            Some(p) => match banco.tomador(empresa_id, p).await {
                Ok(t) => Some(t.tomador.nome),
                // Vínculo desfeito depois do cadastro: o imóvel aparece sem inquilino.
                Err(ErroBanco::NaoEncontrado(_)) => None,
                Err(e) => return Err(texto(e)),
            },
            None => None,
        };
        lista.push(ImovelDto::de(i, nome));
    }
    Ok(lista)
}

/// Grava o imóvel (novo sem `id`). O erro de regra vem como `campo: motivo`, que a tela leva para
/// junto do campo.
#[tauri::command]
pub async fn salvar_imovel(estado: State<'_, Estado>, empresa_id: i64, imovel: ImovelDto) -> R<i64> {
    exigir_cofre(&estado).await?;
    estado
        .banco()?
        .salvar_imovel(&imovel.para_cadastro(empresa_id))
        .await
        .map_err(texto)
}

/// Tira o imóvel do cadastro (as notas emitidas guardam a cópia dele e não mudam).
#[tauri::command]
pub async fn desativar_imovel(estado: State<'_, Estado>, empresa_id: i64, id: i64) -> R<()> {
    exigir_cofre(&estado).await?;
    let banco = estado.banco()?;
    if banco.imovel(id).await.map_err(texto)?.empresa_id != empresa_id {
        return Err("O imóvel não é desta empresa.".into());
    }
    banco.desativar_imovel(id).await.map_err(texto)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn empresa_vem_do_comando_e_nome_do_inquilino_e_ignorado() {
        let json = r#"{
            "id": 7, "descricao": "  Sala 12  ", "municipio": "3550308", "copropriedade": "50,00",
            "inquilino": 3, "inquilino_nome": "não vale", "empresa_id": 99,
            "unidades": [{ "identificacao": { "cib": "ABCD1234" },
                           "ajustes": [{ "tipo": "condominio", "valor": "500,00" }] }]
        }"#;
        let dto: ImovelDto = serde_json::from_str(json).unwrap();
        assert_eq!(dto.inquilino_nome, None);
        let i = dto.clone().para_cadastro(1);
        assert_eq!(i.empresa_id, 1);
        assert_eq!(i.descricao, "Sala 12");
        assert_eq!(i.copropriedade, Percentual::parse("50").unwrap());
        assert_eq!(i.unidades.len(), 1);
        let volta = ImovelDto::de(i, Some("Fulano".into()));
        assert_eq!(volta.inquilino_nome.as_deref(), Some("Fulano"));
        assert_eq!(volta.unidades, dto.unidades);
    }
}
