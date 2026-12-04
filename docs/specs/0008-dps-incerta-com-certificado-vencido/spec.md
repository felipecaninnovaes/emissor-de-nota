# 0008 — DPS incerta presa com certificado vencido

- **Status:** implementada <!-- rascunho | aprovada | implementada | abandonada -->
- **Autor:** Felipe
- **Data:** 2026-12-03
- **ADRs relacionados:** novo ADR (exceção à regra "nenhum caminho libera DPS sem prova da Sefin": encerrar sem verificar)

## Contexto e problema
Uma DPS que fica `incerta` (ou `enviando`, se o programa foi fechado no envio) é consultada na Sefin a cada abertura do sistema (`preparar_pendentes` + `reconciliar_em_segundo_plano`, em `crates/app/src/comandos/cofre.rs`) e pelo botão "Verificar". A consulta usa o certificado ativo da empresa, por mTLS. Com o certificado vencido, a conexão falha, a DPS continua `incerta` e o aviso "será verificada na próxima abertura" volta em toda abertura.

Quem sofre: o escritório cuja empresa ficou com o certificado vencido. Muitas vezes o usuário já emitiu a nota pelo portal nacional, mas o app não oferece nenhuma forma de parar a verificação: "Verificar" falha do mesmo jeito, e não existe ação para encerrar a pendência.

Origem provável da DPS presa: a validade do certificado só é conferida ao importá-lo (`nfse-db`, `empresas.rs`), não ao emitir. Uma emissão com certificado vencido reserva o número, envia, falha no TLS e cai no caminho incerto.

## Objetivos
- A abertura não tenta mais consultar a Sefin com um certificado vencido, e avisa uma vez por empresa.
- O usuário consegue encerrar uma DPS incerta sem verificar, consciente do risco, sem que o número volte para uso.
- Nenhuma DPS nova fica incerta por causa de certificado vencido.

## Fora de escopo
- Liberar a DPS para reenvio (reutilizar o número) sem prova da Sefin. A decisão da auditoria continua valendo para a liberação.
- Bloquear o cancelamento ou outros eventos com certificado vencido.
- Buscar ou importar automaticamente a nota emitida pelo portal.
- Tratar a empresa sem certificado ativo (o comportamento atual continua).
- Mudar a janela de reconciliação (`JANELA_RECONCILIACAO`) ou a regra do 404 com E2404.

## Requisitos
| ID | Requisito | Prioridade |
|---|---|---|
| R1 | Na abertura, as DPS pendentes de empresas cujo certificado ativo está vencido (fora de `valido_de`..`valido_ate`) não são consultadas na Sefin. As demais continuam sendo consultadas como hoje. | obrigatório |
| R2 | Para cada empresa pulada pelo R1, o aviso de pendências da abertura traz uma linha com o nome da empresa, a quantidade de envios não verificados e a data de vencimento do certificado. | obrigatório |
| R3 | "Verificar" (nas notas e nos pendentes) com o certificado vencido não tenta a conexão e devolve uma mensagem com a data de vencimento, orientando a importar o certificado novo ou encerrar sem verificar. | obrigatório |
| R4 | Uma DPS `incerta`, ou `enviando` fora da janela de reconciliação, pode ser encerrada sem verificar, qualquer que seja o estado do certificado. | obrigatório |
| R5 | Antes de encerrar, a interface mostra uma confirmação que explica o risco: se a Sefin tiver autorizado a DPS, a nota existe e não estará no sistema; e o número não será reutilizado. Só encerra depois do clique de confirmação. | obrigatório |
| R6 | A DPS encerrada passa à situação própria "encerrada sem verificar", aparece na lista de notas com selo próprio, sai da verificação automática da abertura e da lista de pendentes, e o número dela não volta para uso. | obrigatório |
| R7 | "Verificar" continua disponível na DPS encerrada. Se a Sefin tiver a nota, ela é gravada como autorizada (como na reconciliação de hoje); se a Sefin não tiver (404 com E2404), a DPS continua encerrada e o número não é liberado. | obrigatório |
| R8 | O encerramento é registrado na auditoria. | obrigatório |
| R9 | A emissão com o certificado ativo vencido é recusada em `Emissor::validar`, antes de reservar número, com mensagem que traz a data de vencimento. Vale para Emitir, planilha, lote, pedidos por e-mail e substituição, e as prévias já mostram o erro. | obrigatório |

## Critérios de aceite
Cada critério vira pelo menos um teste.

- **CA1 (R1)** — Dado uma DPS `incerta` da empresa A, com certificado vencido, e outra da empresa B, com certificado válido, quando o sistema abre, então só a DPS de B é consultada na Sefin e a de A continua `incerta`.
- **CA2 (R2)** — Dado duas DPS pendentes da empresa A, com certificado vencido em 10/11/2026, quando o sistema abre, então as pendências trazem uma única linha da empresa A com "2" e "10/11/2026".
- **CA3 (R3)** — Dado uma DPS `incerta` de empresa com certificado vencido, quando o usuário clica em "Verificar", então nenhuma conexão com a Sefin é aberta e o erro traz a data de vencimento.
- **CA4 (R4, R6)** — Dado uma DPS `incerta`, quando é encerrada sem verificar, então fica na situação "encerrada sem verificar", não aparece em `dps_pendentes` e a próxima emissão da mesma série usa o número seguinte, não o dela.
- **CA5 (R4)** — Dado uma DPS `enviando` dentro da janela de reconciliação, quando se tenta encerrá-la, então a ação é recusada (o envio está em curso).
- **CA6 (R4)** — Dado uma DPS em situação diferente de `incerta`/`enviando` (por exemplo, `autorizada` ou `rejeitada`), quando se tenta encerrá-la, então a ação é recusada e a situação não muda.
- **CA7 (R4)** — Dado uma DPS `incerta` com `chave_recebida` (a Sefin já devolveu a chave), quando se tenta encerrá-la, então a ação é recusada, porque a nota existe e deve ser buscada pela chave.
- **CA8 (R7)** — Dado uma DPS encerrada que a Sefin tem, quando o usuário clica em "Verificar" com certificado válido, então a NFS-e é gravada e a DPS fica `autorizada`.
- **CA9 (R7)** — Dado uma DPS encerrada que a Sefin não tem (404 com E2404), quando o usuário clica em "Verificar", então a DPS continua encerrada e não é liberada para reenvio.
- **CA10 (R8)** — Dado uma DPS encerrada sem verificar, então existe um registro de auditoria do encerramento para ela.
- **CA11 (R9)** — Dado uma empresa com certificado ativo vencido, quando se valida um pedido de emissão, então a validação falha com a data de vencimento e nenhum número é reservado.
- **CA12 (R5)** — Na tela, "Encerrar sem verificar" abre a confirmação com o texto do risco, e cancelar não altera a DPS (conferência manual no app).

## Casos de borda e erros
- Certificado ainda não válido (`valido_de` no futuro): tratado como vencido em R1, R3 e R9, como já faz `vencido_em`.
- Empresa sem certificado ativo: fora de escopo; o comportamento atual continua.
- Certificado renovado (importado o novo do mesmo CNPJ): as DPS ainda `incertas` voltam a ser consultadas na abertura seguinte, e as encerradas podem ser verificadas manualmente (R7).
- DPS da Produção Restrita: as mesmas regras, usando o ambiente gravado na DPS.
- Encerrar duas vezes, ou encerrar enquanto uma verificação está em curso: a transição é condicional à situação atual, e a segunda tentativa é recusada sem alterar nada.
- O cofre bloqueado no meio da verificação em segundo plano: o comportamento atual continua (para).

## Invariantes (o que não pode mudar)
- Nenhum caminho libera uma DPS para reenvio sem a prova da Sefin (404 com E2404, fora da janela). Encerrar não libera o número.
- A DPS é validada antes de reservar número e gravada como `enviando` antes do envio; em resposta incerta, a Sefin é consultada antes de reenviar.
- DPS com `chave_recebida` nunca é liberada nem encerrada.
- A reconciliação das empresas com certificado válido continua igual, inclusive a janela de 5 minutos.
- Bancos existentes continuam abrindo; a nova situação entra sem editar migração já aplicada (alteração na tabela `dps` vai em `ajustes.rs`).

## Restrições
- Mudança de esquema do banco: versão no mínimo minor.
- A abertura não fica mais lenta: a conferência do certificado é local, sem rede.
- Mensagens sem dados de cliente em log.

## Questões em aberto
- [x] Nome técnico da nova situação: `encerrada`, no `CHECK` da tabela `dps` por um ajuste em `ajustes.rs` que recria a tabela (decidido no `/plan`).

## Histórico de mudanças
| Data | Mudança | Motivo |
|---|---|---|
| 2026-12-03 | Criação | DPS incerta presa com certificado vencido, sem forma de parar a verificação |
| 2026-12-04 | R6: "no filtro de situações" trocado por "com selo próprio"; questão em aberto fechada (`encerrada`) | A lista de notas não tem filtro de situações (só por mês); decidido no `/plan` com o usuário |
| 2026-12-04 | Status `implementada` | T1–T8 concluídas; decisão no ADR 0020 |
