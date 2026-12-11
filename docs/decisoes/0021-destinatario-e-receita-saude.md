# 0021 — Beneficiário no grupo `dest` da DPS; dados do Receita Saúde só no banco

Estado: aceita (11/12/2026).

**Contexto.** A partir de 2027, o profissional de saúde com CNPJ técnico emite NFS-e e continua obrigado aos recibos do Receita Saúde. O emissor passa a gerar o arquivo de lote do Carnê-Leão a partir das notas ([spec 0009](../specs/0009-exportacao-receita-saude/spec.md)). Para isso faltam três dados que a nota não tem:
- o CPF de quem foi atendido, quando não é o tomador;
- a data do pagamento;
- a marca de que a nota já foi exportada.

O leiaute da DPS já prevê o destinatário: `indDest` e o grupo `dest`. Na NT 009 os dois ficam em `infDPS`, depois de `toma`; na NT 004, dentro de `IBSCBS`. Hoje o modelo só tem o booleano `IbsCbs::destinatario_diferente_do_tomador`. Ele não tem tela e gera `indDest` = 1 sem `dest`.

A data do pagamento pode mudar depois da autorização (R7). O XML autorizado é o documento fiscal, guardado com o SHA-256.

**Decisão.**
- **Destinatário no modelo.** O `Dps` ganha `destinatario: Option<Destinatario { cpf, nome }>`, fora de `IbsCbs`. O gerador escreve o `dest` logo depois do `indDest`, na posição de cada leiaute.
- **`indDest` derivado.** O `indDest` é 1 quando há destinatário e 0 quando não há. O `IbsCbs::destinatario_diferente_do_tomador` sai do modelo. O serde ignora o campo nos JSON já gravados.
- **Só CPF e nome.** O destinatário leva só CPF e nome. CNPJ, NIF e endereço ficam de fora até haver necessidade.
- **Regras na validação da DPS.** O destinatário exige tomador, CPF diferente do CPF do tomador e, na NT 004, o grupo `IBSCBS`. As regras ficam em `Dps::validar`, antes de reservar número.
- **Data do pagamento e exportação fora do XML.** As duas ficam só na tabela `dps`, nas colunas `pago_em` e `receita_saude_exportada_em`, criadas pelo ajuste (`crates/nfse-db/src/ajustes.rs`). Não vão no `Dps`, no `modelo_json` nem no XML. Sem `pago_em`, vale a data local do `dhEmi`.

**Por quê.**
- **Por que derivar o `indDest`.** Com o valor derivado do destinatário, não há como mandar `indDest` = 1 sem `dest`, nem dois campos que discordam. O booleano nunca foi gravado como `true`.
- **Por que o destinatário fica fora de `IbsCbs`.** Na NT 009 o `dest` é filho de `infDPS` e vale também sem `IBSCBS`, como no optante do Simples até 2026.
- **Por que a data fica fora do `Dps`.** O `Dps` é o modelo do XML. Uma data que muda depois da autorização não pode ficar nele, porque o XML gravado e o SHA-256 não mudam.
- **Por que as colunas vão no ajuste.** A data é informada na emissão, antes de a NFS-e existir, e as colunas novas da `dps` seguem o ajuste. Uma migração as perderia quando o ajuste `dps_situacao_encerrada` recria a tabela num banco novo.

**Consequências.**
- **Mais um grupo opcional no XML.** O XML com beneficiário ganha `dest`. Sem beneficiário, o XML continua igual, nos dois leiautes. O DANFSe passa a ler o `dest` também em `infDPS`.
- **Validação só por XSD.** A Sefin pode ter regra própria para o `dest` que o XSD não mostra. Isso só aparece na primeira emissão real, e um código de rejeição vira correção.
- **JSON antigo.** Uma DPS antiga com `destinatario_diferente_do_tomador` = `true` em JSON, se existisse, perderia o indicador. Nenhuma foi gravada assim, porque o campo nunca teve tela.
- **Dado pessoal de saúde.** O CPF e o nome do paciente ficam no `modelo_json`, no XML da nota e no arquivo exportado. Não vão em log nem na auditoria.
- **Banco e versão.** As colunas de `dps` seguem a regra dos ajustes. Os campos da empresa e da recorrência entram na migração 0012, o que pede versão minor e impede voltar à versão anterior do app sem restaurar o backup.
