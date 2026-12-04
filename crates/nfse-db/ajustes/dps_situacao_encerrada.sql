-- Ajuste aplicado por `ajustes::dps_situacao_encerrada`, depois dos anteriores: acrescenta a
-- situação `encerrada` (DPS encerrada sem prova da Sefin, ADR 0020) ao CHECK de `dps`.
-- O SQLite não altera CHECK, então a tabela é recriada com todas as colunas que os ajustes
-- anteriores acrescentaram (enviado_em, resposta_sefin, chave_recebida) e os dois índices.

CREATE TABLE dps_nova (
    id             INTEGER PRIMARY KEY,
    empresa_id     INTEGER NOT NULL REFERENCES empresa (id),
    ambiente       TEXT NOT NULL,
    serie          TEXT NOT NULL,
    numero         INTEGER NOT NULL,
    id_dps         TEXT NOT NULL,
    situacao       TEXT NOT NULL CHECK (situacao IN
                     ('reservada', 'enviando', 'autorizada', 'rejeitada', 'incerta', 'cancelada', 'substituida',
                      'encerrada')),
    versao_leiaute TEXT NOT NULL,
    modelo_json    TEXT,
    xml_assinado   TEXT,
    tentativas     INTEGER NOT NULL DEFAULT 0,
    ultimo_erro    TEXT,
    criado_em      TEXT NOT NULL,
    atualizado_em  TEXT NOT NULL,
    enviado_em     TEXT,
    resposta_sefin TEXT,
    chave_recebida TEXT,
    UNIQUE (empresa_id, ambiente, serie, numero),
    UNIQUE (ambiente, id_dps)
);

INSERT INTO dps_nova (id, empresa_id, ambiente, serie, numero, id_dps, situacao, versao_leiaute, modelo_json,
                      xml_assinado, tentativas, ultimo_erro, criado_em, atualizado_em, enviado_em,
                      resposta_sefin, chave_recebida)
SELECT id, empresa_id, ambiente, serie, numero, id_dps, situacao, versao_leiaute, modelo_json,
       xml_assinado, tentativas, ultimo_erro, criado_em, atualizado_em, enviado_em,
       resposta_sefin, chave_recebida
FROM dps;

DROP TABLE dps;
ALTER TABLE dps_nova RENAME TO dps;
CREATE INDEX dps_situacao ON dps (situacao);
CREATE INDEX dps_empresa_id ON dps (empresa_id, id DESC);
