# 0005 — Certificado do escritório por procuração e e-CPF do responsável

- **Status:** implementada <!-- rascunho | aprovada | implementada | abandonada -->
- **Autor:** Felipe CN
- **Data:** 2026-12-02 (revista em 2026-12-11)
- **ADRs relacionados:** [0009](../../decisoes/0009-certificado-a1-e-senha-mestra.md) (certificado A1 e senha mestra); [0021](../../decisoes/0021-certificado-do-escritorio-e-ecpf.md) (certificado do escritório e e-CPF)

## Contexto e problema
Hoje cada empresa precisa do próprio e-CNPJ A1: `importar_certificado` recusa um `.pfx` cuja raiz de CNPJ não seja a da empresa (`InfoCertificado::pertence_a`; matriz e filiais, de mesma raiz, já são aceitas). A emissão usa `certificado_ativo(empresa_id)` para o mTLS e para assinar a DPS. Isso gera dois problemas:

1. O escritório que emite para várias empresas precisa obter, guardar e renovar um certificado por cliente.
2. Profissionais (médicos e outros) que hoje emitem pelo portal nacional com usuário e senha e têm e-CPF não conseguem usá-lo no app para emitir pelas próprias empresas, porque o certificado precisa ter o CNPJ.

Desde 1º/11/2026 a Sefin Nacional aceita representação nas APIs de Emissão e Distribuição. A [notícia do gov.br de 31/10/2026](https://www.gov.br/nfse/pt-br/noticias/nova-funcionalidade-possibilita-representacao-e-alternancia-de-perfis-na-nfs-e) anunciou a mudança. O [FAQ oficial](https://www.gov.br/nfse/pt-br/perguntas-frequentes) detalha as regras na versão 1.5, de 23/11/2026 (itens 17.2, 17.7, 19.3, 26.4, 28.2 a 28.6):
- quem tem **procuração eletrônica** do prestador, outorgada no Portal de Serviços da Receita para o serviço da NFS-e, conecta (mTLS) e assina a DPS com o próprio certificado, de pessoa física ou jurídica;
- o **responsável legal** no cadastro do CNPJ, e as empresas de mesma raiz, dispensam a procuração;
- a autorização cobre emissão, cancelamento, substituição, manifestação e consultas, e vale também na Produção Restrita;
- o leiaute não muda (`<emit>`/`<prest>` continuam com o CNPJ do prestador);
- sem procuração ou vínculo, a Sefin rejeita com **E0718** ("Assinatura deve ser do emitente da DPS").

O FAQ não confirma tudo. O item 26.4 libera a consulta `GET /dps/{id}` só aos "atores da nota", sem citar procuração, e essa é a consulta que resolve uma resposta incerta antes de reenviar ([fiscal.md](../../fiscal.md)). Há também um relato em fórum, de 04/11/2026, de erro no "CNPJ Autor" ao cancelar uma nota assinada por CPF. Por isso as duas formas novas nascem **experimentais** e só perdem essa marca depois de um teste real feito pelo usuário (R9).

## Objetivos
- Cadastrar uma vez o certificado do escritório (e-CNPJ ou e-CPF) e permitir que cada empresa o use, em vez de um certificado próprio.
- Aceitar como certificado próprio da empresa o e-CPF do responsável ou de um procurador.
- Manter todas as garantias da emissão (validar antes de reservar, `enviando` antes do envio, consultar antes de reenviar), inclusive as da spec [0008](../0008-dps-incerta-com-certificado-vencido/spec.md) sobre certificado vencido.
- Explicar claramente a rejeição E0718 conforme o tipo de certificado.

## Fora de escopo
- Vários certificados de procurador compartilhados: um só certificado do escritório. Um e-CPF usado em várias empresas é importado em cada uma, como certificado próprio.
- Consultar ou cadastrar a procuração na Receita, ou conferir o vínculo do CPF com o CNPJ: o app não tem como saber antes do envio e descobre pela E0718.
- Trocar de certificado sozinho (por exemplo, reenviar com o próprio depois de uma E0718).
- Certificado A3 (continua fora, ADR 0009).
- Levar o certificado do escritório na exportação de empresas (`.nfemp`), que já não leva certificados.
- Qualquer mudança no XML da DPS ou dos eventos.
- A API de Distribuição do ADN (`GET /DFe/{NSU}` com `cnpjConsulta`/`cpfConsulta`), que o app não usa.
- Emissão em nome de prestador pessoa física (CPF no `<prest>`): continua como hoje.

## Requisitos
| ID | Requisito | Prioridade |
|---|---|---|
| R1 | Em Configurações há um cadastro do **certificado do escritório**: importar `.pfx`/`.p12` com senha, mostrar titular, documento (CNPJ ou CPF) e validade, e trocar por outro. Aceita e-CNPJ de qualquer CNPJ e e-CPF (CPF do otherName ICP-Brasil 2.16.76.1.3.1), sem exigir que seja de uma empresa cadastrada. Aplica as mesmas conferências do certificado da empresa: abre com a senha, tem Client Authentication e não está vencido. Fica cifrado no cofre como os demais. | obrigatório |
| R2 | Cada empresa tem a opção **Certificado usado: próprio / do escritório (procuração)**, com "próprio" como padrão. Empresas existentes continuam em "próprio". | obrigatório |
| R3 | Escolher "do escritório" só é possível com o certificado do escritório cadastrado. A empresa pode usá-lo sem ter certificado próprio. | obrigatório |
| R4 | Todo acesso à Sefin de uma empresa usa o certificado escolhido em R2, tanto no mTLS quanto na assinatura: emissão, consultas, conferência de numeração, cancelamento e demais eventos. A escolha é feita num ponto só (hoje `Emissor::conectar`). | obrigatório |
| R5 | A validação antes da emissão (`Emissor::validar`) acusa, junto dos outros problemas, a falta do certificado escolhido ou o certificado escolhido vencido, sem reservar número. A mensagem diz se o vencido é o do escritório. | obrigatório |
| R6 | A rejeição E0718 mostra, além da mensagem da Sefin, uma orientação conforme o certificado usado. Com o do escritório: cadastrar no Portal de Serviços da Receita a procuração eletrônica da empresa para o documento do escritório, no serviço da NFS-e. Com e-CPF próprio: o CPF precisa ser do responsável legal no cadastro do CNPJ ou ter procuração da empresa. Com e-CNPJ próprio, a mensagem não fala em procuração. A nota fica rejeitada como qualquer rejeição; nada é reenviado sozinho. | obrigatório |
| R7 | O alerta de vencimento (ao abrir e em Configurações) inclui o certificado do escritório, dizendo quantas empresas o usam. | obrigatório |
| R8 | A auditoria registra a importação do certificado do escritório e cada mudança da opção R2 de uma empresa. | obrigatório |
| R9 | Enquanto a confirmação real não acontecer, a opção "do escritório" e o e-CPF como certificado próprio aparecem como **experimentais**. Uma dica explica que a consulta de nota incerta e o cancelamento ainda não foram confirmados nesse modo. A marca de cada forma sai por mudança de código, depois de o usuário confirmar numa empresa real a emissão, a consulta por DPS (`GET /dps/{id}`), a consulta por chave e o cancelamento com aquele tipo de certificado. | obrigatório |
| R10 | Remover o certificado do escritório só é possível quando nenhuma empresa o usa; senão a mensagem lista as empresas. | desejável |
| R11 | O certificado próprio da empresa aceita também **e-CPF**, com as mesmas conferências de R1. Na importação, o app avisa que não consegue conferir se o CPF é do responsável legal ou tem procuração e que a Sefin decide no envio. O e-CNPJ continua exigindo a raiz do CNPJ da empresa. Um certificado sem CNPJ e sem CPF ICP-Brasil é recusado. A tela da empresa mostra o titular e o CPF do certificado. | obrigatório |
| R12 | As conferências da spec 0008 usam o certificado escolhido em R2: a abertura que pula DPS pendentes com certificado vencido, o "Verificar" que não conecta com certificado vencido e o aviso de pendências. A mensagem diz se o vencido é o do escritório. | obrigatório |

## Critérios de aceite
Cada critério vira pelo menos um teste.

- **CA1 (R1)** — Dado um e-CNPJ válido cujo CNPJ não é de nenhuma empresa, quando importado como certificado do escritório, então é aceito e o titular, o CNPJ e a validade ficam disponíveis.
- **CA1b (R1)** — Dado um e-CPF válido, quando importado como certificado do escritório, então é aceito e o titular, o CPF e a validade ficam disponíveis.
- **CA2 (R1)** — Dado um `.pfx` vencido, sem Client Authentication ou com senha errada, quando importado como certificado do escritório, então é recusado com a mesma mensagem do certificado da empresa.
- **CA3 (R1)** — Dado o certificado do escritório gravado, quando o banco é reaberto com a mesma senha mestra, então ele decifra; com outra senha, não.
- **CA4 (R2)** — Dado um banco existente com empresas, quando atualizado, então todas ficam em "próprio" e emitem como antes.
- **CA5 (R3)** — Dado nenhum certificado do escritório, quando uma empresa tenta mudar para "do escritório", então a mudança é recusada com a orientação de cadastrá-lo.
- **CA6 (R4)** — Dado uma empresa em "do escritório" sem certificado próprio e um conector simulado, quando emite, consulta a DPS, consulta a nota e cancela, então o conector recebe sempre o certificado do escritório e a DPS sai assinada por ele.
- **CA7 (R4)** — Dado uma empresa em "próprio", quando emite, então o conector recebe o certificado da empresa (comportamento atual).
- **CA8 (R5)** — Dado uma empresa em "do escritório" com o certificado do escritório vencido, quando o pedido é validado, então a validação acusa o vencimento do certificado do escritório e nenhum número é reservado.
- **CA8b (R5)** — Dado uma empresa em "do escritório" com o certificado próprio vencido e o do escritório válido, quando o pedido é validado, então a validade não é acusada.
- **CA9 (R6)** — Dado um conector simulado que rejeita com E0718, quando uma empresa em "do escritório" emite, então a nota fica rejeitada, a mensagem traz a orientação sobre a procuração e não há segundo envio.
- **CA10 (R6)** — Dado a mesma E0718 numa empresa em "próprio" com e-CNPJ, quando emite, então a mensagem não fala em procuração.
- **CA10b (R6)** — Dado a mesma E0718 numa empresa em "próprio" com e-CPF, quando emite, então a mensagem fala em responsável legal ou procuração para o CPF.
- **CA11 (R7)** — Dado o certificado do escritório vencendo em 10 dias e usado por 3 empresas, quando os certificados a vencer em 30 dias são listados, então ele aparece com "usado por 3 empresas".
- **CA12 (R8)** — Dado a importação do certificado do escritório e a troca da opção de uma empresa, então cada uma gera um registro de auditoria.
- **CA13 (R10)** — Dado uma empresa usando o certificado do escritório, quando se tenta removê-lo, então a remoção é recusada e lista a empresa.
- **CA14 (DPS)** — Dado uma DPS assinada com o certificado do escritório (e-CNPJ e e-CPF) ou com o e-CPF próprio, então ela valida no XSD da NT 004 e da NT 009 e o `<prest>` traz o CNPJ da empresa.
- **CA15 (R11)** — Dado um e-CPF válido, quando importado como certificado próprio de uma empresa, então é aceito, o aviso sobre vínculo/procuração é devolvido e a empresa passa a emitir com ele.
- **CA16 (R11)** — Dado um e-CNPJ de outra raiz, quando importado como certificado próprio, então continua recusado (comportamento atual).
- **CA17 (R11)** — Dado um certificado sem CNPJ e sem CPF ICP-Brasil, quando importado como certificado próprio ou do escritório, então é recusado.
- **CA18 (R12)** — Dado uma DPS `incerta` da empresa A, em "do escritório" com o certificado do escritório vencido, e outra da empresa B, em "do escritório" com o certificado próprio vencido e o do escritório válido, quando o sistema abre, então só a DPS de B é consultada.
- **CA19 (R9)** — Na tela, a opção "do escritório" e uma empresa com e-CPF próprio mostram a marca de experimental com a dica (conferência manual no app).

## Casos de borda e erros
- Certificado do escritório que também é de uma empresa cadastrada (o escritório emite para si mesmo): aceito; para essa empresa tanto faz a opção.
- Troca do certificado do escritório por outro de documento diferente: as procurações apontam para o documento antigo; mostrar aviso de que precisam ser refeitas para o novo.
- Nota enviada com um certificado e consultada ou cancelada depois que a empresa trocou de opção ou de certificado: usa o atual (R4); se a Sefin recusar, a mensagem dela aparece normalmente.
- Resposta incerta com o certificado do escritório ou e-CPF e `GET /dps/{id}` negado (403 ou outra resposta que não seja o 404 com E2404): a DPS continua `incerta`, como hoje (`resultado_consulta_dps`), e nunca é liberada para reenvio.
- Procuração vencida na Receita, ou CPF que deixou de ser responsável legal: tratado como E0718 (R6).
- Mesmo e-CPF importado em duas empresas: duas cópias independentes; renovar exige importar em cada uma.
- e-CPF com otherName 2.16.76.1.3.1 malformado ou CPF com dígito inválido: recusado, como certificado sem CPF (CA17).

## Invariantes (o que não pode mudar)
- As garantias da emissão de [fiscal.md](../../fiscal.md): validar antes de reservar número, `enviando` antes do envio e, em resposta incerta, consultar antes de reenviar; só o 404 com E2404 libera o reenvio.
- As regras da spec 0008 (DPS incerta com certificado vencido), agora aplicadas ao certificado escolhido.
- O XML da DPS e dos eventos (leiautes NT 004 e NT 009), inclusive o `CNPJAutor` do cancelamento com o CNPJ da empresa.
- O e-CNPJ próprio continua exigindo a raiz do CNPJ da empresa (`pertence_a`).
- Certificados só decifrados em memória; nunca em log.
- Empresas existentes emitem exatamente como antes até alguém mudar a opção ou o certificado.

## Restrições
- Migração de banco (tabela ou coluna nova): versão no mínimo minor. Coluna nova na tabela `dps` não é necessária.
- Segurança: o certificado do escritório dá acesso a todas as empresas com procuração; fica no mesmo cofre e sob a mesma senha mestra dos demais.
- Testes com e-CPF usam certificado gerado no próprio teste, nunca um real (repositório público).
- Testes reais com o certificado do escritório ou com e-CPF são feitos pelo usuário (regra **Produção** do AGENTS.md).

## Questões em aberto
- [ ] `GET /dps/{id}` aceita o certificado do procurador ou o e-CPF do responsável? (FAQ 26.4 não cita procuração.) Resolve-se no teste real do R9.
- [ ] Cancelamento assinado por e-CPF: a Sefin aceita `CNPJAutor` com o CNPJ da empresa, ou exige `CPFAutor` com o CPF de quem assina? (Relato em fórum de erro no "CNPJ Autor" em 04/11/2026.) Resolve-se no teste real do R9; se exigir, a spec muda antes de mexer no XML.
- [x] Registrar em ADR, no `/plan`, a decisão "um certificado do escritório, escolha explícita por empresa, sem troca automática; e-CPF aceito como certificado próprio sem conferir o vínculo".

## Histórico de mudanças
| Data | Mudança | Motivo |
|---|---|---|
| 2026-12-02 | Criação | FAQ NFS-e v1.5 liberou procuração eletrônica nas APIs |
| 2026-12-11 | e-CPF aceito no certificado do escritório (R1) e como certificado próprio (R11); conferências da 0008 pelo certificado escolhido (R12); E0718 por tipo de certificado (R6); R9 cobre o e-CPF; questão do `CNPJAutor` no cancelamento | Pedido do usuário: profissionais com e-CPF emitindo pelas empresas; spec 0008 implementada depois do rascunho; pesquisa de 11/12 |
| 2026-12-11 | Link para o ADR 0021 e questão do ADR fechada; requisitos sem mudança | T1 do plano |
| 2026-12-11 | Status implementada; R9 (marca experimental) continua até o teste real do usuário | T10 do plano |
