# 0005 — Certificado do escritório por procuração eletrônica

- **Status:** rascunho <!-- rascunho | aprovada | implementada | abandonada -->
- **Autor:** Felipe CN
- **Data:** 2026-12-02
- **ADRs relacionados:** [0009](../../decisoes/0009-certificado-a1-e-senha-mestra.md) (certificado A1 e senha mestra); pede ADR novo (ver Questões em aberto)

## Contexto e problema
Hoje cada empresa precisa do próprio certificado A1: `importar_certificado` recusa um `.pfx` cujo CNPJ não seja o da empresa (`InfoCertificado::pertence_a`), e a emissão usa `certificado_ativo(empresa_id)` para o mTLS e para assinar a DPS. O escritório que emite para várias empresas precisa obter, guardar e renovar um certificado por cliente.

O FAQ oficial da NFS-e (gov.br/nfse/pt-br/perguntas-frequentes, versão 1.5 de 23/11/2026, itens 17.2, 17.7, 19.3, 26.4 e 28.6) passou a dizer que um terceiro com **procuração eletrônica** do prestador, outorgada no Portal de Serviços da Receita para o serviço da NFS-e, pode conectar-se às APIs (mTLS) e assinar a DPS com o próprio certificado. O `<emit>` continua com o CNPJ do prestador, o leiaute não muda, a procuração cobre os eventos da nota e vale também na Produção Restrita. Sem procuração vigente, a Sefin rejeita com **E0718** ("Assinatura deve ser do emitente da DPS").

O FAQ não confirma tudo: o item 26.4 libera a consulta `GET /dps/{id}` só aos "atores da nota", sem citar procuração, e essa consulta é a que resolve uma resposta incerta antes de reenviar ([fiscal.md](../../fiscal.md)). Por isso a opção nasce **experimental** e só perde essa marca depois de um teste real feito pelo usuário (R9).

## Objetivos
- Cadastrar uma vez o certificado do escritório e permitir que cada empresa o use, em vez de um certificado próprio.
- Manter todas as garantias da emissão (validar antes de reservar, `enviando` antes do envio, consultar antes de reenviar).
- Explicar claramente a rejeição E0718 (falta de procuração).

## Fora de escopo
- Vários certificados de procurador (um só do escritório).
- Consultar ou cadastrar a procuração na Receita: o app não tem como saber se ela existe antes do envio; descobre pela E0718.
- Trocar de certificado sozinho (por exemplo, reenviar com o próprio depois de uma E0718).
- Certificado A3 (continua fora, ADR 0009).
- Levar o certificado do escritório na exportação de empresas (`.nfemp`), que já não leva certificados.
- Qualquer mudança no XML da DPS ou dos eventos.

## Requisitos
| ID | Requisito | Prioridade |
|---|---|---|
| R1 | Em Configurações há um cadastro do **certificado do escritório**: importar `.pfx`/`.p12` com senha, mostrar titular, CNPJ e validade, e trocar por outro. Aceita qualquer CNPJ (não exige que seja de uma empresa cadastrada) e aplica as mesmas conferências do certificado da empresa: abre com a senha, tem CNPJ (OID 2.16.76.1.3.3), uso Client Authentication e não está vencido. Fica cifrado no cofre como os demais. | obrigatório |
| R2 | Cada empresa tem a opção **Certificado usado: próprio / do escritório (procuração)**, com "próprio" como padrão. Empresas existentes continuam em "próprio". | obrigatório |
| R3 | Escolher "do escritório" só é possível com o certificado do escritório cadastrado. A empresa pode usá-lo sem ter certificado próprio. | obrigatório |
| R4 | Todo acesso à Sefin de uma empresa (emissão, consultas, conferência de numeração, cancelamento e demais eventos) usa o certificado escolhido em R2, tanto no mTLS quanto na assinatura. A escolha é feita num ponto só (hoje `Emissor::conectar`). | obrigatório |
| R5 | A validação antes da emissão (`Emissor::validar`) acusa, junto dos outros problemas, a falta do certificado escolhido ou o certificado escolhido vencido, sem reservar número. | obrigatório |
| R6 | A rejeição E0718 de uma empresa em "do escritório" mostra, além da mensagem da Sefin, uma orientação: cadastrar no Portal de Serviços da Receita a procuração eletrônica da empresa para o CNPJ do escritório, no serviço da NFS-e. A nota fica rejeitada como qualquer rejeição; nada é reenviado sozinho. | obrigatório |
| R7 | O alerta de vencimento (ao abrir e em Configurações) inclui o certificado do escritório, dizendo quantas empresas o usam. | obrigatório |
| R8 | A auditoria registra a importação do certificado do escritório e cada mudança da opção R2 de uma empresa. | obrigatório |
| R9 | Enquanto a confirmação real não acontecer, a opção "do escritório" aparece como **experimental**, com uma dica dizendo que a consulta de nota incerta ainda não foi confirmada com procuração. A marca sai por mudança de código depois de o usuário confirmar, numa empresa real, emissão, consulta por DPS (`GET /dps/{id}`), consulta por chave e cancelamento com o certificado do escritório. | obrigatório |
| R10 | Remover o certificado do escritório só é possível quando nenhuma empresa o usa; senão a mensagem lista as empresas. | desejável |

## Critérios de aceite
Cada critério vira pelo menos um teste.

- **CA1 (R1)** — Dado um `.pfx` válido cujo CNPJ não é de nenhuma empresa, quando importado como certificado do escritório, então é aceito e o titular, CNPJ e validade ficam disponíveis.
- **CA2 (R1)** — Dado um `.pfx` vencido, sem Client Authentication ou com senha errada, quando importado como certificado do escritório, então é recusado com a mesma mensagem do certificado da empresa.
- **CA3 (R1)** — Dado o certificado do escritório gravado, quando o banco é reaberto com a mesma senha mestra, então ele decifra; com outra senha, não.
- **CA4 (R2)** — Dado um banco existente com empresas, quando atualizado, então todas ficam em "próprio" e emitem como antes.
- **CA5 (R3)** — Dado nenhum certificado do escritório, quando uma empresa tenta mudar para "do escritório", então a mudança é recusada com a orientação de cadastrá-lo.
- **CA6 (R4)** — Dado uma empresa em "do escritório" sem certificado próprio e um conector simulado, quando emite, consulta a DPS, consulta a nota e cancela, então o conector recebe sempre o certificado do escritório e a DPS sai assinada por ele.
- **CA7 (R4)** — Dado uma empresa em "próprio", quando emite, então o conector recebe o certificado da empresa (comportamento atual).
- **CA8 (R5)** — Dado uma empresa em "do escritório" com o certificado do escritório vencido, quando o pedido é validado, então a validação acusa o vencimento e nenhum número é reservado.
- **CA9 (R6)** — Dado um conector simulado que rejeita com E0718, quando uma empresa em "do escritório" emite, então a nota fica rejeitada, a mensagem traz a orientação sobre a procuração e não há segundo envio.
- **CA10 (R6)** — Dado a mesma E0718 numa empresa em "próprio", quando emite, então a mensagem não fala em procuração.
- **CA11 (R7)** — Dado o certificado do escritório vencendo em 10 dias e usado por 3 empresas, quando os certificados a vencer em 30 dias são listados, então ele aparece com "usado por 3 empresas".
- **CA12 (R8)** — Dado a importação do certificado do escritório e a troca da opção de uma empresa, então cada uma gera um registro de auditoria.
- **CA13 (R10)** — Dado uma empresa usando o certificado do escritório, quando se tenta removê-lo, então a remoção é recusada e lista a empresa.
- **CA14 (DPS)** — Dado uma DPS assinada com o certificado do escritório, então ela valida no XSD da NT 004 e da NT 009 e o `<emit>` traz o CNPJ da empresa.

## Casos de borda e erros
- Certificado do escritório que também é de uma empresa cadastrada (o escritório emite para si mesmo): aceito; para essa empresa tanto faz a opção.
- Troca do certificado do escritório por outro de CNPJ diferente: as procurações apontam para o CNPJ antigo; mostrar aviso de que as procurações precisam ser para o novo CNPJ.
- Nota enviada com um certificado e consultada ou cancelada depois que a empresa trocou de opção: usa a opção atual (R4); se a Sefin recusar, a mensagem dela aparece normalmente.
- Resposta incerta com o certificado do escritório e `GET /dps/{id}` negado (403 ou outra resposta que não seja o 404 com E2404): a DPS continua `incerta`, como hoje (`resultado_consulta_dps`), e nunca é liberada para reenvio.
- Procuração vencida na Receita: tratada como E0718 (R6).

## Invariantes (o que não pode mudar)
- As garantias da emissão de [fiscal.md](../../fiscal.md): validar antes de reservar número, `enviando` antes do envio e, em resposta incerta, consultar antes de reenviar; só o 404 com E2404 libera o reenvio.
- O XML da DPS e dos eventos (leiautes NT 004 e NT 009).
- O certificado da empresa continua exigindo o CNPJ da empresa (`pertence_a`).
- Certificados só decifrados em memória; nunca em log.
- Empresas existentes emitem exatamente como antes até alguém mudar a opção.

## Restrições
- Migração de banco (tabela ou coluna nova): versão no mínimo minor. Coluna nova na tabela `dps` não é necessária.
- Segurança: o certificado do escritório dá acesso a todas as empresas com procuração; fica no mesmo cofre e sob a mesma senha mestra dos demais.
- Testes reais com o certificado do escritório são feitos pelo usuário (regra **Produção** do AGENTS.md).

## Questões em aberto
- [ ] `GET /dps/{id}` aceita o certificado do procurador? (FAQ 26.4 não cita procuração.) Resolve-se no teste real do R9.
- [ ] O vínculo societário sem procuração (FAQ 28.4: mesma raiz de CNPJ, responsável legal) vale para a API? Não muda esta spec, que pede procuração.
- [ ] Registrar em ADR a decisão "um certificado do escritório, escolha explícita por empresa, sem troca automática".

## Histórico de mudanças
| Data | Mudança | Motivo |
|---|---|---|
| 2026-12-02 | Criação | FAQ NFS-e v1.5 liberou procuração eletrônica nas APIs |
