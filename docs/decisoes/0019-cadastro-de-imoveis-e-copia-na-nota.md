# 0019 — Cadastro de imóveis em JSON e cópia do imóvel na nota de locação

Estado: aceita (03/12/2026).

**Contexto.** A nota de locação de imóvel (subitem 99.03, NT 009, [spec 0007](../specs/0007-locacao-de-bens-imoveis-e-moveis/spec.md)) leva o grupo `IBSCBS/imovel` (`imovel` dentro de `IBSCBS`). Esse grupo tem:
- o município do imóvel;
- os dados da locação: copropriedade e valor total;
- de 1 a 99 unidades imobiliárias, cada uma com CIB ou endereço e até 1.000 ajustes da base de cálculo.

Os mesmos imóveis voltam todo mês, então o escritório quer cadastrá-los uma vez. Em cada nota, porém, os ajustes (condomínio, IPTU, por exemplo) mudam. A nota autorizada também não pode mudar se o cadastro mudar, e copiar, refazer e substituir precisam trazer os dados da nota original. O cadastro de imóveis exige uma tabela nova, o que significa migração.

**Decisão.**
- **Cadastro:** uma tabela `imovel` por empresa (migração 0011), com descrição, município, copropriedade, inquilino padrão opcional e `ativo`. As unidades e os ajustes padrão ficam numa coluna `unidades_json`, como `servico.tributacao_json` e `recorrencia.obra_json`, e não em tabelas filhas.
- **Nota:** o pedido de emissão e a DPS gravada (`dps.modelo_json`) levam uma **cópia completa** do imóvel (`IbsCbs.imovel`), com os ajustes daquela nota. A cópia leva também o `id_cadastro`, que não vai para o XML, como `Dps.leiaute`. O backend confere que o `id_cadastro` é da empresa da nota.
- **Exclusão:** a exclusão do imóvel é lógica (`ativo = 0`). Ela é recusada enquanto houver DPS em `enviando` ou `incerta` com esse `id_cadastro`, procurada com `json_extract(modelo_json, '$.ibs_cbs.imovel.id_cadastro')`, como em `substituta_em_andamento`.

**Por quê.**
- **Tabelas filhas** (`unidade_imobiliaria`, `ajuste_bc`) dariam integridade referencial a dados que só existem dentro do imóvel e que nunca são consultados sozinhos. Também complicariam a gravação, a exportação `.nfemp` e a cópia para a nota. O JSON segue o padrão dos outros cadastros com subestrutura.
- **Pedido só com `imovel_id`** e os ajustes alterados, com o backend montando o resto, deixaria a nota dependente do cadastro. Copiar ou refazer quebraria quando as unidades mudassem, e uma DPS `incerta` reenviada poderia sair diferente. Com a cópia, a nota autorizada não muda, e copiar e refazer funcionam sem lógica nova.
- **Coluna ou tabela de ligação `dps → imovel`:** uma coluna na tabela `dps` passaria por `ajustes.rs`, porque a recriação da tabela apaga colunas de migração. O `json_extract` já tem precedente.

**Consequências.**
- Positivas:
  - A migração é aditiva, e as DPS de outros subitens não mudam (os campos novos têm `serde(default)` e são omitidos quando vazios).
  - O `.nfemp` leva os imóveis com um campo novo opcional, sem mudar a versão do arquivo.
- Negativas:
  - O banco não garante a estrutura das unidades: a validação fica em `Imovel::validar` (`nfse-db`) e em `Dps::validar` (`nfse-core`).
  - Não dá para consultar "notas da unidade X" com SQL simples.
  - Mudar o formato do JSON exige ler os formatos antigos.
  - O `modelo_json` das notas de locação cresce com as unidades (até 99), o que é aceitável.
