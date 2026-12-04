-- Imóveis do locador para a nota de locação (subitem 99.03, spec 0007, ADR 0019).
CREATE TABLE imovel (
    id                  INTEGER PRIMARY KEY,
    empresa_id          INTEGER NOT NULL REFERENCES empresa (id),
    descricao           TEXT NOT NULL,
    -- Município do imóvel (IBGE, cMun do grupo imovel).
    municipio           TEXT NOT NULL,
    -- Percentual de copropriedade do locador, em centésimos (10000 = 100,00%).
    copropriedade       INTEGER NOT NULL,
    -- Inquilino padrão; NULL = escolhido na emissão.
    inquilino_pessoa_id INTEGER REFERENCES pessoa (id),
    -- Unidades imobiliárias com os ajustes padrão (UnidadeImobiliaria do nfse-core), em JSON.
    unidades_json       TEXT NOT NULL,
    ativo               INTEGER NOT NULL DEFAULT 1,
    criado_em           TEXT NOT NULL
);
CREATE INDEX imovel_empresa ON imovel (empresa_id);
