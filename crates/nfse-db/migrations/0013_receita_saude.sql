-- Receita Saúde (spec 0009, ADR 0022). Profissional de saúde pessoa física da empresa: CPF do
-- titular no Carnê-Leão, código da ocupação do leiaute (225, 226...) e registro profissional.
-- Empresa com CPF e ocupação é "de saúde"; os três NULL = sem a seção.
ALTER TABLE empresa ADD COLUMN rs_cpf_titular TEXT;
ALTER TABLE empresa ADD COLUMN rs_ocupacao TEXT;
ALTER TABLE empresa ADD COLUMN rs_registro TEXT;
-- Beneficiário das notas da recorrência (Destinatario do nfse-core: CPF e nome), em JSON.
ALTER TABLE recorrencia ADD COLUMN beneficiario_json TEXT;
