# 0009 — Exportação para o Receita Saúde (Carnê-Leão)

- **Status:** aprovada <!-- rascunho | aprovada | implementada | abandonada -->
- **Autor:** Felipe
- **Data:** 2026-12-11
- **ADRs relacionados:** avaliar no `/plan` se o beneficiário no grupo `dest` da DPS pede ADR

## Contexto e problema
A partir de 01/01/2027, o profissional de saúde que atende como pessoa física passa a emitir NFS-e com o CNPJ técnico (LC 214/2025), que o emissor já suporta. Ele continua obrigado a emitir os recibos do Receita Saúde, que registram o pagamento para o Imposto de Renda (Carnê-Leão). Os dois sistemas convivem: a nota documenta o serviço (IBS/CBS, ISS) e o recibo, o rendimento da pessoa física.

O Receita Saúde não tem API. O único caminho em lote é importar um arquivo CSV no Carnê-Leão (e-CAC → Carnê-Leão → Escrituração → Importar Escrituração → Analisar Arquivo → Importar), no leiaute da pergunta 24 do manual Receita Saúde v2.1 (RFB, out/2025). Hoje o escritório redigita no Carnê-Leão cada atendimento que já está na nota.

Quem sofre: o escritório que emite notas para clínicas e profissionais de saúde com CNPJ técnico (médico, odontólogo, fonoaudiólogo, fisioterapeuta, terapeuta ocupacional, psicólogo).

Para o arquivo sair completo, faltam dados que a nota não tem: o CPF de quem foi atendido quando não é quem pagou (o filho do tomador, por exemplo) e a data do pagamento.

### Leiaute oficial (manual v2.1, pergunta 24)
CSV separado por `;`, sem cabeçalho, até 1000 linhas, todos os pagamentos do mesmo ano. Campos, na ordem:

| # | Campo | Conteúdo |
|---|---|---|
| 1 | Data do pagamento | `DD/MM/AAAA` |
| 2 | Código do rendimento | fixo `R01.001.001` |
| 3 | Código da ocupação | `225` médico, `226` odontólogo, `230` fonoaudiólogo, `231` fisioterapeuta, `232` terapeuta ocupacional, `255` psicólogo |
| 4 | Valor do pagamento | maior que zero, vírgula decimal, sem separador de milhar, até `99999999999,99` |
| 5 | Valor da dedução | vazio |
| 6 | Descrição | até 255 caracteres |
| 7 | Recebido de | fixo `PF` |
| 8 | CPF do pagador | 11 dígitos |
| 9 | CPF do beneficiário | 11 dígitos |
| 10 | Ind. CPF não informado | vazio |
| 11 | CNPJ | vazio |
| 12 | Indicador de IRRF | vazio |
| 13 | Valor IRRF | vazio |
| 14 | Indicador de recibo | fixo `S` |
| 15 | CPF do profissional | 11 dígitos, o do login no Carnê-Leão |
| 16 | Registro profissional | até 15 caracteres; vazio se o profissional tem um só registro ativo |

## Objetivos
- Gerar, a partir das NFS-e autorizadas, o arquivo de lote que o Carnê-Leão importa sem erro.
- Levar na nota o beneficiário do serviço quando ele não é o tomador, no grupo `dest` da DPS.
- Registrar a data do pagamento de cada nota, com a data de emissão como padrão.
- Impedir que a mesma nota seja exportada duas vezes sem o usuário perceber.

## Fora de escopo
- Enviar ou importar no e-CAC: o usuário importa o arquivo no Carnê-Leão.
- Emitir recibo do Receita Saúde para pagamento sem NFS-e.
- Pagamento feito por pessoa jurídica (convênio, plano de saúde): o Receita Saúde só aceita `PF`.
- Notas de empresas que não são profissional de saúde pessoa física (clínica Ltda/SLU).
- Beneficiário vindo da importação de pedidos por e-mail (spec 0001) e da cópia de nota.
- Cadastro de dependentes no tomador: o beneficiário só é sugerido a partir das notas anteriores.
- Cancelar no Carnê-Leão o recibo de nota cancelada: o app só avisa.
- Destinatário com CNPJ, NIF ou endereço: só CPF e nome.

## Requisitos
| ID | Requisito | Prioridade |
|---|---|---|
| R1 | O cadastro da empresa ganha a seção "Receita Saúde" com CPF do titular, ocupação (um dos 6 códigos do leiaute) e registro profissional (opcional, até 15 caracteres). CPF e ocupação são preenchidos juntos ou nenhum dos dois; CPF com dígito verificador válido. | obrigatório |
| R2 | A empresa com a seção preenchida é "de saúde". Só nela a emissão mostra os campos de beneficiário e de data do pagamento, e só ela aparece na exportação. | obrigatório |
| R3 | A nota pode ter um beneficiário (CPF e nome) diferente do tomador, informado na tela Emitir, na planilha (colunas novas de CPF e nome do beneficiário) e na recorrência, que o guarda para as notas geradas. | obrigatório |
| R4 | Com beneficiário, a DPS leva `indDest` = 1 e o grupo `dest` com `CPF` e `xNome`, na posição de cada leiaute (NT 009: em `infDPS`, depois de `toma`; NT 004: em `IBSCBS`). Sem beneficiário, `indDest` = 0 e sem `dest`, como hoje. | obrigatório |
| R5 | `Emissor::validar` recusa, antes de reservar número: beneficiário com CPF inválido ou sem nome; beneficiário com CPF igual ao do tomador; beneficiário em nota sem tomador; beneficiário em leiaute NT 004 sem o grupo `IBSCBS`. | obrigatório |
| R6 | Ao escolher o tomador na tela Emitir, o campo do beneficiário sugere os beneficiários das notas anteriores da mesma empresa com esse tomador. | obrigatório |
| R7 | Toda nota de empresa de saúde tem data do pagamento, gravada só no banco (não vai no XML). Padrão: a data de emissão. Pode ser informada na emissão (Emitir, planilha) e alterada depois de autorizada, na lista de notas. | obrigatório |
| R8 | A exportação recebe empresas de saúde, um intervalo de datas de pagamento e uma pasta. Gera um arquivo por empresa e ano de pagamento, dividido em partes de até 1000 linhas. | obrigatório |
| R9 | Entram só NFS-e autorizadas em Produção. Ficam de fora, com o motivo na prévia: nota cancelada ou substituída, de Homologação, sem tomador, com tomador CNPJ, com valor zero. | obrigatório |
| R10 | Cada linha segue o leiaute oficial: data do pagamento; `R01.001.001`; ocupação da empresa; valor do serviço menos o desconto incondicionado; dedução vazia; descrição; `PF`; CPF do tomador; CPF do beneficiário (o do tomador quando não há); quatro vazios; `S`; CPF do titular; registro profissional. | obrigatório |
| R11 | A descrição é a discriminação do serviço, sem acentos, sem `;`, sem quebras de linha e sem espaços repetidos, cortada em 255 caracteres. O arquivo é ASCII, sem BOM e sem cabeçalho, com CRLF ao fim de cada linha. | obrigatório |
| R12 | Cada nota exportada guarda a data da exportação. Por padrão, a exportação inclui só as notas ainda não exportadas. A opção "incluir já exportadas" as inclui, com aviso de que o rendimento pode ficar em dobro no Carnê-Leão. | obrigatório |
| R13 | Antes de gravar, uma prévia mostra por empresa: quantidade de notas e total por arquivo, as notas de fora com o motivo e as já exportadas. A data de exportação só é gravada depois de o arquivo ser salvo. | obrigatório |
| R14 | A prévia avisa de nota já exportada que depois foi cancelada ou substituída, para o usuário cancelar o recibo no Carnê-Leão. | desejável |
| R15 | Nome do arquivo: `receita-saude-<CNPJ>-<ano>.csv`; com mais de uma parte, `receita-saude-<CNPJ>-<ano>-parte-<N>.csv`. Arquivo de mesmo nome na pasta não é sobrescrito sem confirmação. | obrigatório |
| R16 | A exportação de empresas (ADR 0015) e o backup levam os campos novos da empresa. | obrigatório |

## Critérios de aceite
Cada critério vira pelo menos um teste.

- **CA1 (R10, R11)** — Dado uma NFS-e autorizada em Produção de empresa de saúde (ocupação 255, CPF do titular e sem registro), tomador CPF, sem beneficiário, R$ 180,00, paga em 24/10/2027 e discriminação "Sessão de psicoterapia; outubro", quando exportada, então a linha é `24/10/2027;R01.001.001;255;180,00;;Sessao de psicoterapia outubro;PF;<CPF tomador>;<CPF tomador>;;;;;S;<CPF titular>;` seguida de CRLF.
- **CA2 (R10)** — Dado nota com beneficiário, quando exportada, então o campo 8 é o CPF do tomador e o campo 9 o do beneficiário.
- **CA3 (R10)** — Dado nota de R$ 1.234,56 com desconto incondicionado de R$ 34,56, quando exportada, então o campo 4 é `1200,00`.
- **CA4 (R11)** — Dado discriminação com acentos, quebras de linha e 300 caracteres, quando exportada, então o campo 6 é ASCII, sem quebras, com no máximo 255 caracteres, e a linha continua com 16 campos.
- **CA5 (R8, R15)** — Dado 2.050 notas de uma empresa pagas em 2027 e 3 pagas em 2028, quando exportadas, então saem `...-2027-parte-1.csv` e `-parte-2.csv` com 1000 linhas, `-parte-3.csv` com 50 e `...-2028.csv` com 3.
- **CA6 (R9)** — Dado notas cancelada, substituída, de Homologação, sem tomador, com tomador CNPJ e com valor zero, quando a prévia é montada, então nenhuma entra no arquivo e cada uma aparece de fora com o seu motivo.
- **CA7 (R12, R13)** — Dado uma exportação concluída, quando o usuário exporta de novo o mesmo período, então as notas já exportadas ficam de fora; com "incluir já exportadas", entram e a prévia avisa da duplicidade.
- **CA8 (R13)** — Dado que gravar o arquivo falha (pasta sem permissão), quando a exportação termina, então nenhuma nota é marcada como exportada.
- **CA9 (R4)** — Dado DPS com beneficiário, quando gerada no leiaute NT 009 e no NT 004 (com `IBSCBS`), então o XML tem `indDest` 1 e `dest` com `CPF` e `xNome` e é válido no XSD de cada leiaute (`v1.01-prodrest-20261124` e `v1.01-prodrest-20260727`, com `xmllint`).
- **CA10 (R4)** — Dado DPS sem beneficiário, quando gerada, então o XML é igual ao de hoje (`indDest` 0 e sem `dest`).
- **CA11 (R5)** — Dado beneficiário com CPF inválido, sem nome, com CPF igual ao do tomador, em nota sem tomador ou em NT 004 sem `IBSCBS`, quando validada, então `Emissor::validar` recusa com mensagem junto do campo e nenhum número é reservado.
- **CA12 (R6)** — Dado duas notas anteriores da empresa para o tomador T, com beneficiários B1 e B2, quando o usuário escolhe T na tela Emitir, então o campo sugere B1 e B2 e nada de outros tomadores ou empresas.
- **CA13 (R7)** — Dado nota emitida sem informar a data do pagamento, quando gravada, então a data do pagamento é a data de emissão; quando alterada na lista de notas, a exportação usa a nova data e o XML gravado não muda.
- **CA14 (R3)** — Dado planilha com as colunas de beneficiário preenchidas, quando importada, então cada nota leva o beneficiário; com CPF inválido, a linha mostra erro no campo e não é emitida.
- **CA15 (R3)** — Dado recorrência com beneficiário, quando gera as notas do mês, então cada DPS leva o mesmo beneficiário.
- **CA16 (R1, R2)** — Dado empresa sem a seção Receita Saúde, quando o usuário abre Emitir ou a exportação, então os campos de beneficiário e de data do pagamento não aparecem e a empresa não está na lista da exportação.
- **CA17 (R1)** — Dado CPF do titular preenchido sem ocupação (ou o contrário), ou CPF inválido, quando salva a empresa, então o erro aparece junto do campo e nada é gravado.
- **CA18 (R16)** — Dado empresa de saúde exportada (ADR 0015) e importada em banco novo, quando aberta, então CPF do titular, ocupação e registro são os mesmos.
- **CA19 (R14)** — Dado nota exportada e depois cancelada, quando a prévia é montada, então ela aparece com o aviso de cancelar o recibo no Carnê-Leão.
- **CA20 (R15)** — Dado arquivo de mesmo nome na pasta escolhida, quando o usuário exporta, então o app pede confirmação antes de sobrescrever.

## Casos de borda e erros
- Entrada vazia / nula / no limite / inválida: período sem notas → prévia vazia e nada gravado; valor `99999999999,99` aceito, acima disso a nota fica de fora com motivo; registro profissional com 16 caracteres é recusado no cadastro; discriminação só com caracteres que somem na limpeza → descrição vazia é aceita pelo leiaute (sem descrição obrigatória no manual), mas a nota já não passa na validação da DPS sem discriminação.
- Pagamento em ano diferente da competência ou da emissão: o ano do arquivo é o da data do pagamento.
- Nota substituída: a substituta entra (autorizada); a original sai (substituída). A data do pagamento da substituta começa igual à da original.
- Falha de dependência externa: não há chamada externa. Falha ao gravar na pasta → nenhuma nota marcada (CA8).
- Concorrência / repetição (idempotência): exportar duas vezes o mesmo período sem "incluir já exportadas" gera arquivo só com as novas; com tudo já exportado, a prévia diz que não há o que exportar.

## Invariantes (o que não pode mudar)
- Nota sem beneficiário gera o mesmo XML de hoje, nos dois leiautes.
- A data do pagamento e a marca de exportação não vão no XML e não mudam o XML gravado nem o seu SHA-256.
- Garantias da emissão: validar antes de reservar número; gravar `enviando` antes do envio; consultar a Sefin em resposta incerta.
- Validação do pedido só em `Emissor::validar`; a interface não repete as regras (CPF, ocupações) em JS.
- Colunas novas da tabela `dps` vão em `crates/nfse-db/src/ajustes.rs`, não em migração; campos da `empresa` vão numa migração nova (`0012`), em CRLF.
- Nenhum dado de paciente (CPF, nome) em log.

## Restrições
- Privacidade: CPF e nome do beneficiário são dado pessoal ligado a atendimento de saúde (sensível, LGPD). Ficam só no banco cifrado, no XML da nota e no arquivo que o usuário escolhe gravar.
- Compatibilidade: a migração da `empresa` pede versão minor; banco de versão anterior aberto pela nova ganha os campos vazios.
- Performance: prévia e geração de um ano de uma empresa (alguns milhares de notas) em menos de 2 s.

## Questões em aberto
- [ ] O DANFSe (PDF) deve mostrar o destinatário? Conferir o leiaute oficial do DANFSe antes do `/plan`.
- [ ] A Sefin recusa `indDest` = 1 sem `dest`? Hoje o campo `IbsCbs::destinatario_diferente_do_tomador` permite isso e não tem tela; o `/plan` decide se ele passa a ser derivado do beneficiário.
- [ ] O Carnê-Leão aceita acentos (UTF-8 ou Latin-1)? Até confirmar, o arquivo vai em ASCII (R11).

## Histórico de mudanças
| Data | Mudança | Motivo |
|---|---|---|
| 2026-12-11 | Criação | Pedido do usuário |
| 2026-12-11 | Aprovada | Revisão do usuário |
