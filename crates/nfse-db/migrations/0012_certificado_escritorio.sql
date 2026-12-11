-- Certificado do escritório por procuração e e-CPF como certificado próprio (spec 0005, ADR 0021).

-- Certificado do escritório (e-CNPJ ou e-CPF): um ativo, histórico mantido ao trocar.
-- `documento` é o CNPJ ou o CPF do titular, sem pontuação.
CREATE TABLE certificado_escritorio (
    id            INTEGER PRIMARY KEY,
    pfx_cifrado   BLOB NOT NULL,
    senha_cifrada BLOB NOT NULL,
    thumbprint    TEXT NOT NULL UNIQUE,
    titular       TEXT NOT NULL,
    documento     TEXT NOT NULL,
    emissor       TEXT NOT NULL,
    valido_de     TEXT NOT NULL,
    valido_ate    TEXT NOT NULL,
    ativo         INTEGER NOT NULL DEFAULT 1,
    importado_em  TEXT NOT NULL
);
CREATE UNIQUE INDEX certificado_escritorio_um_ativo ON certificado_escritorio (ativo) WHERE ativo = 1;

-- Certificado usado pela empresa no mTLS e na assinatura. As empresas existentes ficam com o próprio.
ALTER TABLE empresa ADD COLUMN certificado_usado TEXT NOT NULL DEFAULT 'proprio'
    CHECK (certificado_usado IN ('proprio', 'escritorio'));

-- CNPJ ou CPF do titular do certificado da empresa. NULL nos importados antes desta migração, que
-- só podiam ser e-CNPJ da empresa.
ALTER TABLE certificado ADD COLUMN documento TEXT;
