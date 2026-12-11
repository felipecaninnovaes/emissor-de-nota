//! Gerador de `.pfx` para os testes: e-CNPJ, e-CPF ou certificado sem documento, com a validade e o
//! uso Client Authentication escolhidos. O certificado é autoassinado e nunca é de alguém real
//! (repositório público); serve para importar, assinar e conferir, não para conectar à Sefin.

use std::sync::OnceLock;

use chrono::{DateTime, Duration, Utc};
use der::asn1::{Any, BitString, ObjectIdentifier, OctetString};
use der::{Encode, Tag};
use rsa::pkcs8::{EncodePrivateKey, EncodePublicKey};
use rsa::{Pkcs1v15Sign, RsaPrivateKey};
use sha1::{Digest, Sha1};
use x509_cert::Certificate;
use x509_cert::certificate::{TbsCertificate, Version};
use x509_cert::ext::Extension;
use x509_cert::ext::pkix::name::{GeneralName, OtherName};
use x509_cert::ext::pkix::{ExtendedKeyUsage, SubjectAltName};
use x509_cert::name::Name;
use x509_cert::serial_number::SerialNumber;
use x509_cert::spki::{AlgorithmIdentifierOwned, SubjectPublicKeyInfoOwned};
use x509_cert::time::{Time, Validity};

use crate::{OID_CLIENT_AUTH, OID_EKU, OID_ICP_CNPJ, OID_ICP_CPF, OID_ICP_RESPONSAVEL, OID_SAN};

/// sha1WithRSAEncryption.
const OID_SHA1_RSA: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113549.1.1.5");
/// ICP-Brasil, otherName com os dados do responsável pelo e-CNPJ (nascimento + CPF + ...).
const OID_ICP_DADOS_RESPONSAVEL: ObjectIdentifier = ObjectIdentifier::new_unwrap("2.16.76.1.3.4");
/// serverAuth, para o certificado sem Client Authentication ainda ter um EKU.
const OID_SERVER_AUTH: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.3.6.1.5.5.7.3.1");

/// Descrição do certificado a gerar. Os construtores dão um certificado válido por um ano.
#[derive(Debug, Clone)]
pub struct PfxDeTeste {
    titular: String,
    outros_nomes: Vec<(ObjectIdentifier, String)>,
    valido_de: DateTime<Utc>,
    valido_ate: DateTime<Utc>,
    client_auth: bool,
    serie: u32,
}

/// Chave RSA única por processo: gerar uma a cada certificado deixaria os testes lentos.
fn chave() -> &'static RsaPrivateKey {
    static CHAVE: OnceLock<RsaPrivateKey> = OnceLock::new();
    CHAVE.get_or_init(|| RsaPrivateKey::new(&mut rsa::rand_core::OsRng, 1024).expect("chave RSA de teste"))
}

impl PfxDeTeste {
    fn novo(titular: String, outros_nomes: Vec<(ObjectIdentifier, String)>) -> Self {
        let agora = Utc::now();
        static SERIE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
        Self {
            titular,
            outros_nomes,
            valido_de: agora - Duration::days(1),
            valido_ate: agora + Duration::days(365),
            client_auth: true,
            serie: SERIE.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        }
    }

    /// e-CNPJ, com o CNPJ (14 caracteres, sem pontuação) e o responsável, como as ACs gravam.
    pub fn ecnpj(cnpj: &str) -> Self {
        Self::novo(
            format!("EMPRESA DE TESTE LTDA:{cnpj}"),
            vec![
                (OID_ICP_RESPONSAVEL, "FULANO DE TESTE".into()),
                (OID_ICP_CNPJ, cnpj.into()),
                // Dados do responsável: o CPF que vem aqui não é o titular do certificado.
                (
                    OID_ICP_DADOS_RESPONSAVEL,
                    format!("01011980{}{}", "52998224725", "0".repeat(26)),
                ),
            ],
        )
    }

    /// e-CPF, com o CPF (11 dígitos) depois da data de nascimento, seguido de NIS, RG e órgão.
    pub fn ecpf(cpf: &str) -> Self {
        Self::novo(
            format!("FULANO DE TESTE:{cpf}"),
            vec![(
                OID_ICP_CPF,
                format!("01011980{cpf}{}{}SSPSP ", "0".repeat(11), "0".repeat(15)),
            )],
        )
    }

    /// Certificado sem CNPJ nem CPF ICP-Brasil.
    pub fn sem_documento() -> Self {
        Self::novo("SEM DOCUMENTO".into(), Vec::new())
    }

    /// Acrescenta um otherName com o texto dado (para simular um documento malformado).
    pub fn com_outro_nome(mut self, oid: &str, texto: &str) -> Self {
        self.outros_nomes
            .push((ObjectIdentifier::new_unwrap(oid), texto.into()));
        self
    }

    pub fn validade(mut self, de: DateTime<Utc>, ate: DateTime<Utc>) -> Self {
        self.valido_de = de;
        self.valido_ate = ate;
        self
    }

    /// Vencido há 10 dias.
    pub fn vencido(self) -> Self {
        let agora = Utc::now();
        self.validade(agora - Duration::days(400), agora - Duration::days(10))
    }

    pub fn sem_client_auth(mut self) -> Self {
        self.client_auth = false;
        self
    }

    /// O certificado em DER.
    pub fn certificado_der(&self) -> Vec<u8> {
        let chave = chave();
        let publica = chave
            .to_public_key()
            .to_public_key_der()
            .expect("chave pública de teste");
        let spki = SubjectPublicKeyInfoOwned::try_from(publica.as_bytes()).expect("SPKI de teste");
        let nome: Name = format!("CN={}", self.titular).parse().expect("nome de teste");
        let algoritmo = AlgorithmIdentifierOwned {
            oid: OID_SHA1_RSA,
            parameters: Some(Any::null()),
        };

        let mut extensoes = Vec::new();
        let eku = ExtendedKeyUsage(vec![if self.client_auth {
            OID_CLIENT_AUTH
        } else {
            OID_SERVER_AUTH
        }]);
        extensoes.push(extensao(OID_EKU, eku.to_der().expect("EKU de teste")));
        if !self.outros_nomes.is_empty() {
            let san = SubjectAltName(
                self.outros_nomes
                    .iter()
                    .map(|(oid, texto)| {
                        GeneralName::OtherName(OtherName {
                            type_id: *oid,
                            value: Any::new(Tag::OctetString, texto.as_bytes()).expect("otherName de teste"),
                        })
                    })
                    .collect(),
            );
            extensoes.push(extensao(OID_SAN, san.to_der().expect("SAN de teste")));
        }

        let tbs = TbsCertificate {
            version: Version::V3,
            serial_number: SerialNumber::new(&self.serie.to_be_bytes()).expect("série de teste"),
            signature: algoritmo.clone(),
            issuer: nome.clone(),
            validity: Validity {
                not_before: tempo(self.valido_de),
                not_after: tempo(self.valido_ate),
            },
            subject: nome,
            subject_public_key_info: spki,
            issuer_unique_id: None,
            subject_unique_id: None,
            extensions: Some(extensoes),
        };
        let resumo = Sha1::digest(tbs.to_der().expect("TBS de teste"));
        let assinatura = chave
            .sign(Pkcs1v15Sign::new::<Sha1>(), &resumo)
            .expect("assinatura de teste");
        Certificate {
            tbs_certificate: tbs,
            signature_algorithm: algoritmo,
            signature: BitString::from_bytes(&assinatura).expect("assinatura de teste"),
        }
        .to_der()
        .expect("certificado de teste")
    }

    /// O `.pfx` com a chave e o certificado, protegido por `senha`.
    pub fn gerar(&self, senha: &str) -> Vec<u8> {
        let chave = chave().to_pkcs8_der().expect("PKCS#8 de teste");
        let certificado = p12_keystore::Certificate::from_der(&self.certificado_der()).expect("certificado de teste");
        let cadeia = p12_keystore::PrivateKeyChain::new(
            self.serie.to_be_bytes().to_vec(),
            p12_keystore::PrivateKey::from_der(chave.as_bytes()).expect("chave de teste"),
            [certificado],
        );
        let mut store = p12_keystore::KeyStore::new();
        store.add_entry("teste", p12_keystore::KeyStoreEntry::PrivateKeyChain(cadeia));
        store.writer(senha).write().expect(".pfx de teste")
    }
}

fn extensao(oid: ObjectIdentifier, der: Vec<u8>) -> Extension {
    Extension {
        extn_id: oid,
        critical: false,
        extn_value: OctetString::new(der).expect("extensão de teste"),
    }
}

fn tempo(d: DateTime<Utc>) -> Time {
    let sistema = std::time::UNIX_EPOCH + std::time::Duration::from_secs(d.timestamp().max(0) as u64);
    Time::try_from(sistema).expect("data de teste")
}
