//! Tipos de domínio e regras do emissor de NFS-e, sem I/O.

pub mod class_trib;
pub mod documento;
pub mod dps;
pub mod ind_operacao;
pub mod lista_servicos;
pub mod locacao;
pub mod modelo;
pub mod municipios;
pub mod nbs;
pub mod pix;
pub mod receita_saude;
pub mod tabela_codigos;
pub mod texto;
pub mod valor;

pub use documento::{Cnpj, Cpf, DocumentoInvalido};
pub use dps::{DpsId, Inscricao};
pub use modelo::Dps;
pub use pix::{ChavePix, ChavePixInvalida, TipoChavePix};
pub use valor::{Percentual, Valor};
