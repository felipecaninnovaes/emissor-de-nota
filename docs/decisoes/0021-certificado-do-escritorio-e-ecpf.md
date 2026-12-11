# 0021 — Um certificado do escritório, escolhido por empresa, e e-CPF como certificado próprio

Estado: aceita (11/12/2026).

**Contexto.** Até aqui cada empresa precisava do próprio e-CNPJ A1, da mesma raiz do CNPJ dela ([ADR 0009](0009-certificado-a1-e-senha-mestra.md)). Isso causava dois problemas:
- o escritório que emite para várias empresas tinha de obter, guardar e renovar um certificado por cliente;
- quem tem só e-CPF, como médicos e outros profissionais, não conseguia emitir pelas próprias empresas.

Desde 01/11/2026 a Sefin Nacional aceita conexão (mTLS) e assinatura da DPS com o certificado de quem tem procuração eletrônica do prestador ou é o responsável legal no cadastro do CNPJ (FAQ NFS-e v1.5, itens 17.7 e 28.x). Sem esse vínculo, ela rejeita com E0718. O app não tem como consultar a procuração nem o vínculo antes do envio, e o FAQ não confirma a consulta `GET /dps/{id}` por procurador. Essa consulta resolve a resposta incerta ([spec 0005](../specs/0005-certificado-do-escritorio-por-procuracao/spec.md)).

**Decisão.**
- **Um só certificado do escritório**, e-CNPJ ou e-CPF, cadastrado em Configurações. Fica numa tabela própria, cifrado no mesmo cofre e sob a mesma senha mestra dos demais.
- **Escolha explícita por empresa.** Cada empresa diz qual certificado usa: "próprio" (o padrão, e o de todas as empresas existentes) ou "do escritório". Só se escolhe "do escritório" com ele cadastrado, e a troca fica na auditoria.
- **Um ponto só.** `Emissor::conectar` decide qual certificado vale, e todo acesso da empresa à Sefin usa o escolhido, no mTLS e na assinatura: emissão, consultas, numeração, cancelamento e eventos. A validação antes da emissão e as conferências de validade da [spec 0008](../specs/0008-dps-incerta-com-certificado-vencido/spec.md) também olham o escolhido.
- **Sem troca automática.** Uma E0718 deixa a nota rejeitada, com uma orientação conforme o certificado usado. O app nunca reenvia com o outro certificado.
- **e-CPF como certificado próprio.**
  - A empresa pode importar como certificado próprio um e-CPF (CPF do otherName ICP-Brasil 2.16.76.1.3.1) sem conferir se o CPF é do responsável legal ou tem procuração. A importação avisa que quem decide é a Sefin, no envio.
  - O e-CNPJ continua exigindo a raiz do CNPJ da empresa.
  - Um certificado sem CNPJ e sem CPF ICP-Brasil é recusado.
- **Experimental.** As duas formas novas aparecem como experimentais até o usuário confirmar, numa empresa real, a emissão, a consulta por DPS, a consulta por chave e o cancelamento.

**Por quê.**
- **Por que escolha explícita.** Sem como saber de antemão se a procuração existe, uma escolha automática só poderia se basear em rejeições, ou seja, em envios. A escolha explícita deixa visível qual certificado cada empresa usa. O certificado que assina é sempre o que o usuário escolheu.
- **Por que não reenviar sozinho.** A rejeição não autoriza um segundo envio. Reenviar com outro certificado seria uma nova emissão que ninguém pediu.
- **Por que um só certificado do escritório.** O caso é o escritório que opera em nome dos clientes com um certificado. Quem tem um e-CPF usado em várias empresas o importa em cada uma, como certificado próprio, e não precisa de um cadastro compartilhado.
- **Por que aceitar o e-CPF sem conferir.** O vínculo do CPF com o CNPJ e a procuração ficam na Receita, fora do alcance do app. Exigir a conferência impediria o uso. Quem decide é a Sefin, e a E0718 explica o que falta.

**Consequências.**
- **Acesso amplo.** O certificado do escritório dá acesso a todas as empresas com procuração. Ele fica no mesmo cofre, nunca vai para log nem para a exportação de empresas (`.nfemp`), e removê-lo só é possível quando nenhuma empresa o usa.
- **Erro só no envio.** A falta de procuração ou de vínculo só aparece no envio, como E0718. A DPS rejeitada gasta o número, como qualquer rejeição.
- **Nota incerta.** Se a Sefin recusar a consulta `GET /dps/{id}` ao procurador, uma DPS incerta continua `incerta` e nunca é liberada para reenvio (só o 404 com E2404 libera). Por isso a marca experimental fica até o teste real.
- **Troca de documento.** Trocar o certificado do escritório por outro de documento diferente obriga a refazer as procurações para o novo documento; a importação avisa.
- **Sem volta de versão.** O esquema do banco muda (migração 0012), e uma versão anterior do app não abre o banco migrado.
