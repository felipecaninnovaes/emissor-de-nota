# Changelog

Histórico das versões do aplicativo (`emissor-nfse`), reconstruído a partir das tags e dos commits. Para quem acompanha o que mudou entre instalações. As versões até a 0.2.9 saíram em 17/10/2026; a 1.0.0, a 1.1.0, a 1.2.0, a 1.3.0 e a 1.4.0, em 18/10/2026, a 1.5.0 e a 1.6.0, em 19/10/2026, a 1.7.0 e a 1.7.1, em 20/10/2026, a 1.8.0 e a 1.8.1, em 22/10/2026, a 1.9.0, em 22/10/2026, a 1.10.0, em 23/10/2026, a 1.11.0 e a 1.11.1, em 26/10/2026, a 1.12.0, em 27/10/2026, a 1.13.0 e a 1.14.0, em 28/10/2026, a 1.15.0 e a 1.15.1, em 29/10/2026, a 1.16.0, em 07/11/2026, a 1.17.0 e a 1.17.1, em 08/11/2026, a 1.18.0, em 10/11/2026, a 1.19.0, em 13/11/2026, a 1.20.0, em 17/11/2026, a 1.21.0, em 19/11/2026, a 1.22.0, em 05/12/2026, a 1.22.1, em 07/12/2026, e a 1.23.0, em 10/12/2026; a versão vem de `crates/app/Cargo.toml`. A seção **Não publicado** junta o que já está na `main` e ainda não saiu em versão.

## Não publicado

- Configurações → Geral: mudar o tamanho do texto ou a densidade mostra uma confirmação, como os outros ajustes; em janela estreita com texto grande, as linhas com vários botões quebram em vez de rolar para o lado.
- Configurações: o submenu mostra a situação de cada seção num selo: e-mail não configurado, backup sem pasta ou com problema na nuvem, certificado do escritório vencendo e versão nova disponível. A seção Backup abre com um resumo da situação do backup local e da nuvem.
- Configurações → Backup: testar e restaurar um backup, de arquivo ou da nuvem, passa a ser um diálogo em etapas (origem, backup, senha mestra e ação), aberto por **Restaurar ou testar um backup…**. Senha errada volta à etapa da senha, com o erro junto do campo, e a senha é apagada ao fechar.
- Configurações: cada formulário (pasta das notas, pasta do backup, nuvem e e-mail) tem um **Salvar** só, habilitado quando algo mudou. Com alteração não salva, trocar de seção, de tela ou de empresa pergunta antes de descartar, e recarregar a tela com `F5` não apaga mais o que foi digitado.
- Configurações: cada bloco mostra uma frase de ajuda, com a explicação completa em **Como funciona**. Os modelos de e-mail ficam em duas abas, **Nota emitida** e **Nota cancelada**; ao salvar, um erro na aba escondida abre a aba e aparece junto do campo. Em Sobre, o diagnóstico fica recolhido: **Copiar diagnóstico** copia sem mostrar, e **Ver diagnóstico** abre o texto.
- Configurações: a tela passa a ter um submenu com as seções Geral, E-mail, Backup, Certificados, Avançado e Sobre, uma por vez, e abre na última seção usada. O aviso **Backup desligado** leva direto a Backup, e as dicas de e-mail em Notas emitidas e no cancelamento levam a Configurações > E-mail. Em janela estreita, o submenu fica acima do conteúdo.
- Atalhos de teclado: a lista sai de Configurações e abre num diálogo com **F1**, em qualquer tela, ou pelo botão **Atalhos de teclado**. O cartão "Certificados vencendo (60 dias)" de Configurações foi retirado: o carimbo em Empresas e o aviso na abertura continuam mostrando os que vencem em 30 dias.
- Envios sem resposta da Sefin: saem de Configurações e viram um aviso no topo de todas as telas, com a contagem de todas as empresas. **Ver** abre a lista com **Verificar** e **Encerrar sem verificar**, como antes. O aviso é recalculado ao abrir e depois de cada emissão, lote, planilha, verificação ou encerramento.
- Configurações → Certificado do escritório (procuração), experimental: um e-CNPJ ou e-CPF A1 do escritório, importado uma vez e usado pelas empresas que outorgaram a ele procuração eletrônica no e-CAC. Cada empresa escolhe em Empresas → Editar → Certificado usado (próprio ou do escritório); as existentes continuam no próprio. A emissão, as consultas, o cancelamento e os alertas de vencimento seguem a escolha, e a coluna Certificado em Empresas mostra quando é o do escritório. O certificado só pode ser removido quando nenhuma empresa o usa. A consulta de nota sem resposta e o cancelamento nesse modo ainda não foram confirmados na Sefin.
- Empresas → Certificado: a empresa pode usar como certificado próprio o e-CPF do responsável legal ou de um procurador, em uso experimental. A importação avisa que o emissor não confere o vínculo do CPF com a empresa; quem decide é a Sefin, no envio (rejeição E0718). O e-CNPJ continua tendo de ser da empresa (mesma raiz do CNPJ). Muda o esquema do banco: migração 0012.
- Nota ou cancelamento rejeitado com E0718 ("Assinatura deve ser do emitente da DPS"): a mensagem orienta conforme o certificado usado. Com o e-CPF, o CPF precisa ser do responsável legal da empresa ou ter procuração dela; com o e-CNPJ, confira se ele é da empresa. A nota fica rejeitada e nada é reenviado.
- Produção Restrita: a Sefin passou a aceitar só o leiaute 1.02 (NT 009) e recusava toda nota com E1235 ("The value '1.01' is invalid"), qualquer que fosse o leiaute escolhido. O leiaute NT 009 agora envia a versão 1.02, inclusive no cancelamento; a NT 004 continua na 1.01, a da Produção. Configurações → Leiaute da DPS mostra a versão de cada opção, e a nota de locação aceita até 10 ajustes da base de cálculo por unidade, o limite do leiaute 1.02.
- Receita Saúde (Carnê-Leão), para profissional de saúde pessoa física: em **Empresas**, a seção **Receita Saúde** (CPF do titular, ocupação e registro profissional). Em **Notas emitidas**, o botão **Receita Saúde** gera o arquivo de lote que o Carnê-Leão importa, com as notas autorizadas em Produção pagas no período: um arquivo por empresa e por ano, até 1000 recibos cada, com prévia das notas que ficam de fora e do motivo. As notas exportadas ficam marcadas e só entram de novo com **Incluir as notas já exportadas**, com o aviso de rendimento em dobro; as exportadas e depois canceladas ou substituídas aparecem na prévia para excluir o recibo no Carnê-Leão. Muda o esquema do banco: migração 0013 (colunas da seção na tabela `empresa` e o beneficiário na `recorrencia`) e as colunas `pago_em` e `receita_saude_exportada_em` na tabela `dps`, criadas ao abrir o banco.
- Emitir, Recorrentes e Importar planilha: na empresa com a seção Receita Saúde, o beneficiário (paciente que não é o tomador), que vai na nota no grupo do destinatário (`dest`, com `indDest` 1), e a data do pagamento (em branco, a da emissão). Ao escolher o tomador, a tela sugere os beneficiários das notas anteriores dele. Na planilha, as colunas CPF beneficiario, Nome beneficiario e Data pagamento.
- Notas emitidas → **Data do pagamento**: muda a data que vai para o arquivo do Carnê-Leão sem mexer na nota.
- Empresas → Exportar e Importar: o arquivo `.nfemp` leva a seção Receita Saúde e o beneficiário das recorrências; arquivos gerados antes desta versão continuam importando.
- DANFSe: o destinatário da operação aparece também nas notas do leiaute NT 009.
- DANFSe no modelo v2.1 da NT 008 v1.03: o título passa a "DANFSe v2.1"; no IBS/CBS, "Ajustes da Base de Cálculo" passa a ser, nas notas com IBS/CBS, a soma que a NT define (descontos incondicionados, ajuste calculado pela Sefin, ISSQN, PIS, COFINS e ajuste do comércio exterior, sem sinal; antes só o ajuste da locação) e "Base de Cálculo Após Ajustes" substitui o rótulo antigo; no ISSQN, "Total de Ajustes (Deduções/Reduções)"; os totais aproximados do Simples saem como "Alíquota no Simples Nacional: X%"; e, nas Informações Complementares, a obra sai como "Inf. Obra - Cód. Obra/CIB/CEP/CEP Ext.:" e o imóvel fora da locação como "Inf. Imóvel - CIB/CEP:", com a inscrição imobiliária em "Insc. Imob.:". Quando as Informações Complementares não cabem, o texto do contribuinte (Inf. Cont.) é abreviado antes dos outros campos, e a chave substituída, o pedido e os totais aproximados saem inteiros. Para o Simples Nacional, a linha do prestador ganha "Reg. Apur. Tributária pelo SN para IBS/CBS", o serviço ganha a linha "Código da Atividade do Simples Nacional" (só quando a nota a traz) e, entre o IBS/CBS e o valor total, entra o bloco "Simples Nacional" (receita bruta e alíquotas e valores do IBS e da CBS no SN), suprimido para o não optante; os campos saem com traço enquanto a Sefin não os envia.

## 1.23.0

O aplicativo passa a se chamar FCN Emissor NFS-e, a emissão copiada de uma nota traz o serviço usado nela, a troca do serviço em Emitir pergunta antes de apagar a descrição e a alíquota do ISS 0% vale como "sem alíquota". Muda o esquema do banco: coluna `servico_id` na tabela `dps`, criada ao abrir o banco, sem nova migração.

- O aplicativo passa a se chamar FCN Emissor NFS-e: janela, tela da senha, menu, instalador (`FCN-Emissor-NFS-e_<versão>_...`), e-mail de teste e diagnóstico. O repositório passa a ser `felipecaninnovaes/fcn-emissor-nfse`, e o atualizador procura as versões novas nele. A instalação atualiza a anterior no lugar e continua usando a mesma pasta de dados e o mesmo banco.
- Notas emitidas → Copiar, Corrigir e emitir e Substituir nota: a emissão abre com o serviço usado na nota. Antes, com dois serviços de mesmo código no cadastro (por exemplo, um com e outro sem retenção), vinha o primeiro da lista. Nas notas emitidas antes desta versão continua vindo um serviço com o mesmo código. Muda o esquema do banco: coluna `servico_id` na tabela `dps`, criada ao abrir o banco.
- Emitir: ao trocar o serviço, a descrição mudada na tela (ou trazida da nota copiada) não é mais apagada sem aviso: o sistema pergunta se substitui pela do serviço novo ou mantém a atual.
- Serviços: Alíquota ISS 0% vale como "sem alíquota". Antes, no Simples Nacional sem retenção, a nota ia com a alíquota zerada e a Sefin a recusava; o campo explica que pode ficar em branco.

## 1.22.1

Correção da consulta da DPS na Sefin, recusada com E2400. Sem nova migração nem mudança no esquema do banco.

- Empresas → Numeração / IM → "Consultar na Sefin" e Verificar de DPS sem resposta: a consulta da DPS na Sefin era recusada com E2400 ("O ID da DPS deve conter 42 números"). Agora o emissor envia o identificador no formato que a Sefin aceita.

## 1.22.0

Nota de locação de bens imóveis e móveis (subitens 99.03 e 99.04) com o cadastro de imóveis, prévia da nota em PDF antes da emissão, encerramento de envios sem resposta quando o certificado venceu e o indicador do destinatário no leiaute NT 009 exigido pelos esquemas da Sefin de 24/11/2026. Muda o esquema do banco: migração 0011 (tabela `imovel`) e a situação `encerrada` no CHECK da tabela `dps`, aplicada ao abrir o banco; uma versão anterior do aplicativo não lê um banco com DPS encerrada.

- Empresas → Exportar e Importar: o arquivo `.nfemp` passa a levar os imóveis da empresa, com as unidades, os ajustes da base e o inquilino padrão. Na importação, o imóvel de mesma descrição é atualizado, sem duplicar. Arquivos gerados antes desta versão continuam importando.
- Prévia em PDF e DANFSe da nota de locação: as Informações Complementares mostram o município do imóvel, a copropriedade, o total da operação, os descontos totais, o vencimento original e cada unidade (CIB ou endereço, inscrição imobiliária e ajustes da base), ou a lista de bens móveis. No DANFSe da nota autorizada, o ajuste da base calculado pela Sefin aparece em "Exclusões" no quadro do IBS/CBS.
- Recorrências, lote do mês, planilha e pedidos por e-mail: um serviço de locação (subitens 99.03 e 99.04) é recusado só naquele item, com a mensagem de que a nota de locação, por enquanto, só sai pela tela Emitir. Os demais itens seguem normalmente.
- Notas emitidas: copiar, refazer e substituir uma nota de locação trazem o imóvel como foi na nota (unidades, ajustes, descontos e vencimento) ou os bens móveis, mesmo que o cadastro do imóvel tenha mudado depois. Na nota 99.03, o valor volta a ser o total da operação.
- Emitir: nota de locação. Com um serviço de subitem 99.03 (bens imóveis), a tela pede o imóvel do cadastro e traz as unidades com os ajustes da base, que podem ser mudados só naquela nota. Também pede, se houver, os descontos totais e o vencimento original. O valor digitado é o total da operação, e a revisão mostra o total, a copropriedade e a parte do locador, que é o valor da nota. Sem tomador escolhido, o inquilino padrão do imóvel vira o tomador. Com um serviço 99.04 (bens móveis), a nota leva a lista de bens, com NCM, descrição e quantidade. Esses blocos só aparecem nos serviços de locação.
- Tela **Imóveis**: cadastro, por empresa, dos imóveis que ela aluga, para a nota de locação (subitem 99.03). Cada imóvel tem descrição, município, a parte do locador (copropriedade, 100% por padrão), um inquilino padrão opcional e de 1 a 99 unidades imobiliárias, identificadas pelo CIB ou pelo endereço, com os ajustes da base de cálculo (IPTU, condomínio etc.) que serão sugeridos na emissão. O erro de cadastro aparece junto do campo. Um imóvel com nota ainda sem resposta da Sefin não pode ser excluído.
- Cadastro de serviços: a Lista de Serviços Nacional embutida passa a ter os subitens de locação 99.03.01 a 99.03.05 (bens imóveis) e 99.04.01 (bens móveis), do anexo VIII da Reforma Tributária. O serviço de locação só é salvo com o ISS de não incidência.
- Leiaute NT 009: a DPS passa a levar o indicador do destinatário (`indDest`) fora do grupo do IBS/CBS, como exigem os esquemas da Sefin de 24/11/2026, que entram em Produção em 07/12/2026. Sem essa mudança, a DPS no leiaute NT 009 é recusada pelo novo esquema.
- Emitir: botão **Prévia em PDF** na revisão. Gera um PDF no leiaute do DANFSe, com a marca d'água "PRÉVIA", sem QR code nem chave e com o aviso "sem valor fiscal", para o cliente conferir a nota antes da emissão. Não gasta número, não grava nada no banco nem fala com a Sefin; o PDF é salvo onde você escolher e abre no visualizador. Fica desabilitado enquanto a revisão tiver erros.
- Revisão da emissão e variável `{valor_liquido}`: o valor líquido passa a sair da mesma conta da prévia em PDF. Com ISS retido numa operação que não é tributável (imunidade, exportação, não incidência), o `{valor_liquido}` deixa de descontar o ISS, como a revisão já mostrava: nessas operações não há ISS.
- Envios sem resposta com o certificado vencido: ao abrir o sistema, as empresas com o certificado fora da validade não são mais consultadas na Sefin (a consulta falharia), e o aviso diz, por empresa, quantos envios ficaram sem verificar e a data do vencimento. O **Verificar** dessas DPS explica o motivo sem tentar a conexão. Nova ação **Encerrar sem verificar**, em Notas emitidas e em Configurações > Envios sem resposta da Sefin: depois de uma confirmação que explica o risco, a DPS sai das pendências com o selo "Encerrada sem verificar", e o número dela não é usado de novo. O **Verificar** continua disponível: se a Sefin tiver a nota, ela é gravada. A emissão com o certificado vencido (ou ainda não válido) passa a ser recusada na revisão, antes de reservar o número. O banco ganha a situação nova da DPS na abertura; uma versão anterior do aplicativo não lê um banco com DPS encerrada.

## 1.21.0

Cancelamento em lote e envio do e-mail de várias notas de uma vez em Notas emitidas, com aviso ao tomador por e-mail no cancelamento e texto próprio para o e-mail da nota cancelada. Sem nova migração nem mudança no esquema do banco.

- Notas emitidas: cancelamento em lote. Marque as notas autorizadas e use **Cancelar selecionadas (N)**: um motivo e uma justificativa para todas, cancelamento uma nota por vez com o andamento e, no fim, um resumo com as canceladas, as não canceladas (com a mensagem da Sefin) e as sem confirmação (repetir é seguro). A justificativa é conferida antes de qualquer envio.
- Cancelamento (individual e em lote): opção **Avisar o tomador por e-mail**, marcada por padrão quando o e-mail está configurado. A falha no e-mail não desfaz o cancelamento e aparece no aviso ou no resumo.
- Configurações > E-mail das notas: assunto e mensagem próprios da nota cancelada, editáveis.
- Notas emitidas: envio do e-mail de várias notas de uma vez. Marque as notas (autorizadas ou canceladas) e use **Enviar e-mail (N)**: o diálogo mostra para quem vai cada nota e quais já tinham sido enviadas, os e-mails saem um de cada vez com o andamento e, no fim, um resumo mostra as enviadas e as não enviadas, com o motivo. A caixa de marcação passa a valer também para notas canceladas; **Cancelar selecionadas** continua agindo só nas autorizadas.
- E-mail de nota cancelada: passa a ter texto próprio, com o motivo e a justificativa do cancelamento (variáveis `{motivo}` e `{justificativa}`, lidas do evento gravado, inclusive na nota cancelada no portal nacional), no lugar do texto da emissão com "CANCELADA -" no assunto. Os anexos continuam o PDF com a marca d'água de cancelada e o XML.

## 1.20.0

Busca do município pelo nome em Emitir, Tomadores e Empresas, com a tabela de municípios do IBGE embutida. Sem nova migração nem mudança no esquema do banco.

- Emitir, Tomadores e Empresas: o município (local da prestação, município do tomador e município emissor) pode ser buscado pelo nome, sem saber o código IBGE nem o CEP: digite parte do nome, com ou sem acento e com a UF no fim se quiser ("ribeirao preto sp"), e escolha na lista. O nome e a UF do município aparecem abaixo do campo, venha o código da busca, do CEP ou do cadastro; código fora da tabela de municípios embutida (DTB 2025 do IBGE) só gera aviso. A nota continua levando só o código IBGE.

## 1.19.0

Pedidos de nota por e-mail (.eml, .msg ou texto colado) e arrastar o arquivo na tela Importar planilha, chave PIX no cadastro da empresa e emissão mais protegida contra nota repetida e resposta incerta da Sefin. Muda o esquema do banco: migração 0010 (coluna `chave_pix` na tabela `empresa`) e coluna `chave_recebida` na tabela `dps`, criada ao abrir o banco.

- Importar planilha: aceita arrastar a planilha ou o e-mail (`.eml`/`.msg`) do Explorador de Arquivos e soltar na tela, com o mesmo efeito de **Escolher arquivo…**, inclusive o **Ler de novo**. A mensagem arrastada direto do Outlook ou do webmail não chega como arquivo: salve-a antes.
- Importar planilha: aceita também pedidos de nota por e-mail, num arquivo `.eml` ou `.msg` (Outlook) ou com o texto colado no campo novo. Cada bloco com PACIENTE vira uma linha; sem esses rótulos, vale o primeiro CNPJ/CPF, o primeiro valor em R$ e o primeiro mês do texto. O serviço é escolhido na tela, e o mês do e-mail, quando há, vale no lugar do mês padrão. O paciente sem cadastro é cadastrado ao emitir, com o município pela consulta do CEP; o paciente já cadastrado mantém o cadastro, e a linha avisa se o nome ou o CEP do e-mail são outros. Um pedido repetido no mesmo e-mail (histórico citado) não vira segunda nota, e reimportar o e-mail não emite de novo. O texto do e-mail não é guardado.
- Importação por planilha: "Ler de novo" abre o arquivo outra vez do disco; antes relia o conteúdo da hora da escolha e não via as correções feitas na planilha depois.
- Emitir: durante o envio à Sefin, "Revisar" fica desabilitado e o Ctrl+Enter (inclusive com a tecla segurada) não revisa nem emite de novo; antes, revisar durante o envio reabilitava "Emitir nota" e um segundo Ctrl+Enter emitia a mesma nota outra vez, com outro número.
- Empresas: campo **Chave PIX** no cadastro, com o formato conferido ao salvar (CPF, CNPJ, e-mail, telefone com +55 ou chave aleatória). A variável `{pix}` leva a chave para a nota, e as variáveis passam a valer também nas informações complementares. A chave vai junto na exportação de empresas. Nova coluna `chave_pix` na tabela `empresa` (migração 0010).
- Emitir: mudar o formulário depois de revisar a nota fecha a revisão, e "Emitir nota" recusa enviar se os dados não forem os revisados; antes, uma alteração feita com a revisão aberta podia sair na nota sem ser conferida.
- Importação por planilha: o tomador vinculado à empresa pela planilha herda a retenção e o tipo (órgão público etc.) que já tem em outra empresa, como no cadastro pela tela; antes entrava sem retenção.
- Substituição: aceita a nota de prestador com CNPJ alfanumérico, cuja chave de acesso tem letras; antes a substituição era recusada antes do envio.
- DANFSe: quando as Informações Complementares não cabem no PDF, o corte é feito antes dos totais aproximados dos tributos (Lei 12.741), que continuam aparecendo.
- Emitir: textos com os caracteres invisíveis U+FFFE ou U+FFFF são recusados antes do envio, sem gastar número; antes a nota falhava só na assinatura, depois de reservar o número.
- Sefin: só o 404 da própria Sefin ("não há NFS-e para esta DPS", E2404) libera uma nota incerta; um 404 de gateway ou de manutenção a mantém incerta. Erro 5xx no envio deixa a nota incerta, com consulta à Sefin, em vez de dá-la como rejeitada.
- Emissão: quando a Sefin autoriza e a nota não é gravada, a chave fica guardada e o Verificar busca a nota por ela, sem nunca liberar a DPS. Falha do banco depois do envio deixa a nota incerta (usar Verificar) em vez de um erro que permitia emitir de novo. Uma NFS-e devolvida para outra DPS não é gravada, e uma troca de ambiente ou série no meio da emissão cancela o envio. Nova coluna `chave_recebida` na tabela `dps`, criada ao abrir o banco.
- Abertura: sem o arquivo `emissor.db` ao lado do `emissor.cofre`, o sistema avisa para restaurar os dois juntos em vez de criar um banco vazio (com a numeração voltando a 1); a mensagem de senha mestra errada só aparece quando é mesmo a senha ou o cofre, e os demais erros (disco cheio, arquivo preso) aparecem como são.
- Banco: gravações feitas ao mesmo tempo (por exemplo, um lote emitindo enquanto se edita um cadastro) esperam a vez em vez de falhar com "banco ocupado".
- Backup na nuvem: o endereço do servidor é recusado se tiver usuário, senha, `?` ou `#`; um endereço como `http://localhost:1@servidor` passava como local e mandava o token sem cifra para outro servidor.
- Abertura: a tela abre logo depois da senha mestra; a verificação na Sefin das notas pendentes e o backup automático rodam depois, e o resultado da verificação aparece no topo quando termina. Antes, com a Sefin fora do ar, a tela de senha podia ficar presa vários minutos.
- Prévias (Emitir, planilha e lote do mês): conferem a nota com a mesma regra da emissão; antes, uma prévia sem erro podia ter o envio recusado (por exemplo, com o serviço de outra empresa).

## 1.18.0

Empresa sem inscrição municipal deixa de ser rejeitada com E0120. Sem nova migração nem mudança no esquema do banco.

- Empresa sem inscrição municipal: nova opção "Sem inscrição municipal" no cadastro, que desativa o campo; "-" ou "0" já cadastrados também não vão mais na DPS (rejeição E0120).

## 1.17.1

Correção da troca da pasta das notas no Windows. Sem nova migração nem mudança no esquema do banco.

- Windows: mover os arquivos ao trocar a pasta das notas funciona; na 1.17.0 a cópia falhava com acesso negado (sem apagar nada nem trocar a pasta).

## 1.17.0

Substituição de nota de ME/EPP conferida antes do envio (E0063), descrição inteira no DANFSe e troca da pasta das notas levando os arquivos. Sem nova migração nem mudança no esquema do banco.

- Substituição: a nota substituta fica na data de competência da original, e a substituição de nota de ME/EPP do Simples que muda o valor, o tomador ou a competência é recusada antes do envio, com a orientação de cancelar e emitir outra (rejeição E0063 da Sefin).
- DANFSe: a descrição do serviço sai inteira no PDF (até 2.000 caracteres); antes era cortada em 1.300 com reticências, embora a nota no portal tivesse o texto completo.
- Configurações: ao trocar a pasta das notas, o aplicativo pergunta se deve mover os arquivos da pasta atual, para as notas já emitidas continuarem abrindo.
- Linux: a pasta padrão das notas segue a pasta de documentos do sistema (`~/Documentos/NFS-e` em português); quem já tem `~/Documents/NFS-e` continua nela.
- Linux: abrir a nota, o XML ou a pasta funciona sem o `xdg-open` instalado (usa o `gio open`), e o erro passa a dizer qual programa faltou em vez de parecer que o arquivo não existe.

## 1.16.0

Tomadores completados pela consulta de CNPJ na importação e contador de caracteres na descrição do serviço. Sem nova migração nem mudança no esquema do banco.

- Emissão: contador de caracteres embaixo da descrição do serviço (até 2.000), que também deixa de aceitar texto além do limite.
- Importar tomadores: planilha só com CNPJs (com ou sem os nomes) é completada pela consulta de CNPJ, com nome, endereço e contato da Receita, em lote e com o andamento na tela.

## 1.15.1

Local da prestação tirado do endereço do tomador. Sem nova migração nem mudança no esquema do banco.

- Local da prestação: botão "Usar o endereço do tomador" preenche o CEP e o município com o endereço cadastrado do tomador.

## 1.15.0

Local da prestação na emissão, retenção de até R$ 10,00 por escolha e códigos do IBS/CBS no resumo da revisão. Sem nova migração nem mudança no esquema do banco.

- Revisão da nota: CST, cClassTrib e cIndOp do IBS/CBS aparecem no resumo, sem precisar abrir os Detalhes técnicos.
- Local da prestação: na emissão, serviço prestado fora do município da empresa pode informar o município do local (pelo CEP ou pelo código IBGE); ele vai na nota e volta ao refazer, copiar ou substituir.
- Retenção de até R$ 10,00: a revisão tem caixas para reter mesmo assim o IRRF ou PIS/COFINS/CSLL nesta nota, quando outras notas do mesmo período, somadas, passam do limite.

## 1.14.0

Dispensa de retenção federal de até R$ 10,00. Sem nova migração nem mudança no esquema do banco.

- Retenção de até R$ 10,00 é dispensada: o IRRF (com 1,5%, nota de até R$ 666,66) e PIS, COFINS e CSLL somados (com 4,65%, nota de até R$ 215,05) deixam de ser retidos, e a revisão avisa o que foi dispensado.

## 1.13.0

Substituição de nota autorizada. Sem nova migração nem mudança no esquema do banco.

- Substituição de nota: em Notas emitidas, "Substituir nota" (no menu Mais de uma nota autorizada) leva os dados para a emissão com o motivo da substituição; a nova nota sai com o próximo número e, autorizada, a original passa a "Substituída", com o PDF marcado.

## 1.12.0

Backup na nuvem, para quem contrata o serviço. Sem nova migração nem mudança no esquema do banco.

- Backup na nuvem (serviço contratado à parte): em Configurações → Backup do banco, informe o endereço do servidor e o token; o sistema envia um backup cifrado ao abrir (no máximo uma vez por dia) ou em "Enviar agora", lista os backups guardados no servidor e restaura qualquer um deles com a senha mestra. Com a assinatura inativa, os envios param, mas a restauração continua.

## 1.11.1

Mesmo conteúdo da 1.11.0, cujos instaladores não chegaram a ser publicados (falha no build do macOS). Sem nova migração nem mudança no esquema do banco.

- Corrigido o build dos instaladores do macOS, que parava ao instalar as ferramentas de empacotamento.

## 1.11.0

PIS e COFINS retidos aparecem no DANFSe como débito de apuração própria. Sem nova migração nem mudança no esquema do banco.

- Nota com PIS/COFINS retidos passa a levar também a base, as alíquotas e os valores de PIS e COFINS: o DANFSe deixava zerados "PIS - Débito Apuração Própria" e "COFINS - Débito Apuração Própria", e a base do IBS/CBS não descontava esses valores.
- Corrigida a mensagem de nota autorizada (e a de nota não emitida) na tela de emissão, que espalhava o título, "Chave:" e a chave em colunas desalinhadas.

## 1.10.0

Importação de tomadores por planilha, paginação de tomadores e duplicação de serviço. Sem nova migração nem mudança no esquema do banco.

- A lista de **Tomadores** passa a mostrar todos os tomadores da empresa, 25 por página, com **Anterior**/**Próxima** e a contagem embaixo da tabela; antes parava nos 20 primeiros e só a busca achava os outros.
- **Serviços → Mais ▾ → Duplicar** abre o cadastro preenchido com os dados de um serviço já cadastrado (nome com "(cópia)"); salvar cria outro serviço, com o mesmo código de tributação e a descrição ou as alíquotas que forem trocadas, sem mudar o original.
- Tomador vinculado de outra empresa passa a vir com o tipo e as retenções (**Retém impostos federais**, **Retém ISS**) do cadastro feito na outra empresa, em vez de vazios.
- A **inscrição municipal** passa a ser obrigatória no cadastro da empresa (também ao editar uma empresa salva sem ela).
- **Tomadores → Importar tomadores**: lê uma planilha (.xlsx, .xls, .ods ou .csv) com CNPJ/CPF, nome, inscrição municipal, endereço, contatos, tipo e retenções, mostra cada linha com o erro encontrado e grava os marcados na empresa, para migrar o cadastro de outro sistema. Tomador já cadastrado é atualizado e célula vazia mantém o que está gravado; **Baixar modelo** traz as colunas aceitas.
- Nota sem tomador deixa de aceitar retenção: a revisão não mostra mais as caixas **Reter nesta nota** e a validação recusa retenção federal ou ISS retido antes de reservar o número, em vez da rejeição da Sefin.

## 1.9.0

Diagnóstico e log para investigar rejeições da Sefin. Sem nova migração; o banco ganha a coluna `dps.resposta_sefin` por ajuste de esquema ao abrir.

- Corrigido o botão **Diagnóstico** que vazava da coluna de ações nas notas rejeitadas (agora fica em **Mais ▾**) e a barra de rolagem vertical que aparecia em várias telas sem haver o que rolar.
- **Configurações → Diagnóstico**: versão, sistema, leiautes da DPS e as últimas linhas do log, com **Copiar diagnóstico**, **Abrir pasta de logs** e **Log detalhado**. O aplicativo passa a gravar um log por dia (14 dias) com o ciclo da emissão e as respostas da Sefin, sem senhas nem o XML completo.
- **Notas → Diagnóstico** (rejeitada, incerta ou enviando): copia o erro, a resposta da Sefin e a DPS enviada, com documentos, nomes, endereço e descrição do serviço omitidos. A resposta da Sefin fica guardada no banco (coluna `dps.resposta_sefin`, sem nova migração).
- A rejeição **E1235** passa a orientar a troca do leiaute da DPS e o **E0617** explica a alíquota para não optante.

## 1.8.1

Correção da DPS para prestador que não é optante do Simples. Sem mudança de esquema do banco.

- A DPS deixa de informar a alíquota do ISS (`pAliq`) quando o prestador não é optante do Simples Nacional: a Sefin calcula a alíquota pelo parâmetro do município ativo no Sistema Nacional e recusava a nota com E0617.

## 1.8.0

DPS no leiaute da NT 009, com escolha do leiaute por ambiente, e correção da soma das retenções federais. Sem mudança de esquema do banco.

**Emissão**

- A DPS sai no leiaute da **NT 009**, que a Produção Restrita passou a exigir (rejeição E1235): o `finNFSe` sai do grupo IBS/CBS e vai para `infDPS`, entre `tpEmit` e `cLocEmi`; o `cNBS` vem antes de `xDescServ`; CST e `cClassTrib` ficam direto em `IBSCBS/valores/trib`.
- **Configurações → Leiaute da DPS** escolhe o leiaute por ambiente, porque a Produção pode receber a NT 009 depois da Produção Restrita. Padrão: NT 009 na Produção Restrita e NT 004 na Produção.
- O PDF da nota lê os campos nos dois leiautes.
- Embutido o XSD de Produção Restrita de 20/10/2026 (NT 009); o pacote anterior continua para validar o leiaute NT 004.

**Retenções**

- Quando o tipo de retenção do cadastro marca PIS e/ou COFINS como retidos (sem percentual de retenção no serviço), os valores entram também na soma de `vRetCSLL`, como na nota do Portal Nacional; `vPis` e `vCofins` continuam na DPS.

**Geral**

- O workflow do instalador deixa de rodar os testes (o CI da `main` já cobre) e aquece o cache das dependências em push na `main` que altere o `Cargo.lock`.

## 1.7.1

Busca de tomador e de CEP mais fácil. Sem mudança de esquema do banco.

- A busca de tomadores ignora maiúsculas e acentos ("saude" acha "Saúde").
- Botão **Não sei o CEP** ao lado do CEP do tomador, da obra na emissão e da obra da recorrência: pede UF, cidade e rua, consulta o ViaCEP e lista os CEPs; escolher um preenche o campo e completa o endereço. Só UF, cidade e rua saem da máquina nessa busca.
- Depois de autorizar a nota, a tela limpa também o valor; se o serviço tem valor sugerido, ele volta preenchido.

## 1.7.0

Mais fácil para quem começa: primeiros passos, cadastro de serviço por regime, correções direto da rejeição e restauração de backup pelo sistema. Sem mudança de esquema do banco.

**Emissão**

- **Primeiros passos** na tela Emitir nota: cadastrar a empresa, importar o certificado, conferir a numeração (empresa importada ou banco restaurado) e cadastrar o serviço, cada passo com o botão que resolve. Sem empresa cadastrada, o sistema abre nessa tela.
- A revisão mostra no topo o valor da nota, quanto o cliente desconta de retenções e quanto a empresa recebe; série e códigos do IBS/CBS foram para **Detalhes técnicos**.
- Nota rejeitada ganha o botão da correção conforme o código: **Ajustar a numeração pela Sefin** (E0014; depois é só emitir de novo), **Abrir Numeração / IM** (E0116, E0120), **Editar a empresa** (E0084, E0116), **Editar o serviço** (E0312, E0710, E0712, E0713) e **Importar o certificado de novo** (E0714, E0717).
- Envio sem resposta definitiva da Sefin ganha **Verificar agora** na própria tela.
- Corrigir o cadastro da empresa ou do serviço não apaga mais o que foi digitado na emissão; só a revisão precisa ser refeita.
- **Mês de referência sugerido** configurável em Configurações → Emissão: mês atual (novo padrão) ou mês anterior (como antes, para mensalidades). Vale para Emitir nota, Importar planilha, Lote do mês e Recorrentes. A competência da nota continua sendo a data da emissão.

**Serviços**

- **Impostos conforme o regime** no topo do cadastro: Simples Nacional (ME/EPP), MEI, Lucro Presumido ou Lucro Real preenchem o total de tributos, o PIS/COFINS próprio e o IBS/CBS. Só aparecem os do regime da empresa; retenções e ISS não mudam.
- Total de tributos, PIS/COFINS próprio e IBS/CBS ficam em **Opções avançadas**, com resumo no título.
- A forma do total de tributos é conferida com o regime ao salvar, antes de virar rejeição E0710, E0712 ou E0713.
- O tipo de retenção de PIS/COFINS/CSLL deixou de ser escolhido numa lista de dez opções: sai dos percentuais retidos, como já acontecia na emissão.

**Segurança dos dados**

- Faixa **MODO TESTE** em todas as telas quando a empresa emite em Homologação.
- Criar a senha mestra exige marcar "Anotei a senha mestra em lugar seguro".
- Aviso **Backup desligado** no topo enquanto não houver pasta de backup.
- **Restaurar backup…** em Configurações: troca os dados em uso pelos do backup e reinicia o sistema; o banco anterior fica guardado na pasta de dados. Depois da restauração, todas as empresas exigem conferir a numeração na Sefin antes de emitir.

**Geral**

- Licença trocada de MIT para AGPL-3.0 (ADR 0016); Configurações mostra o endereço do código-fonte da versão instalada.
- Textos e exemplos genéricos, sem referência a escritório de contabilidade (cadastro de serviço, e-mail, modelo de planilha, documentação).

## 1.6.0

Retenções por tipo de tomador (órgão público), revisão da nota mais completa e campos de ente governamental na DPS. Muda o esquema do banco (migração `0009`).

- **Tipo de tomador** no cadastro (empresa privada, órgão da União, estadual, do Distrito Federal ou município/prefeitura). Para estado, Distrito Federal e município, a nota retém só o IRRF e o INSS: a CSLL, o PIS e a COFINS do serviço são ignorados, porque só órgãos da União retêm as contribuições. Para órgão público a DPS leva também `tpEnteGov` e `tpOper` (1), como o Portal Nacional, e `indFinal` passa a ir sempre. Exige a migração `0009`; os tomadores existentes ficam como privado e o arquivo de empresas (`.nfemp`) leva o tipo (issue #2).
- A revisão da nota (**Revisar**) mostra cada retenção (IRRF, INSS, CSLL/PIS/COFINS), o PIS e a COFINS de apuração própria, os códigos do IBS/CBS com a base estimada o valor líquido já descontando o ISS retido quando o serviço tem a alíquota do ISS e o **Ver XML da DPS** (sem assinatura, com número e hora provisórios).
- No cadastro do serviço, "Federais e retenções" foi separado em **PIS e COFINS apuração própria** e **Retenções na fonte**, com explicação em cada um e um aviso quando PIS ou COFINS estão preenchidos como próprios e como retidos (vale só o retido).
- Corrigido o texto `undefined so_tomador_que_retem%` na coluna de retenções da lista de serviços.

## 1.5.0

Reforma Tributária (IBS/CBS) no cadastro de serviços e PIS/COFINS de apuração própria na nota (sem mudança de esquema do banco).

**IBS/CBS**

- O `cClassTrib` e o `cIndOp` viraram campos com busca por código ou nome, nas tabelas oficiais do Portal DFe (SVRS) embutidas no aplicativo (173 classificações tributárias e 39 indicadores da operação). A descrição do `cClassTrib` mostra o CST e a redução de alíquota (por exemplo, `200029`, serviços de saúde humana: CST 200, redução de 60% no IBS e na CBS).
- Escolher o `cClassTrib` preenche o CST. CST que não é o do `cClassTrib` agora é recusado no cadastro, na importação por planilha e na emissão; na planilha, CST em branco assume o da tabela. Código fora da tabela só gera aviso.
- O `cIndOp` deixou de ser uma lista de 11 opções: o padrão de serviço novo continua `100301` (demais serviços); consulta médica presencial usa `030101`.

**PIS/COFINS**

- Novos campos "PIS próprio %" e "COFINS próprio %" no serviço. Com CST 01 ou 02 e sem retenção de PIS/COFINS, a nota leva a base, as alíquotas e os valores de PIS e COFINS, truncados no centavo como no Emissor Web. A Sefin desconta esses valores da base do IBS/CBS, que antes saía só menos o ISS. Serviços já cadastrados continuam sem alíquota até serem editados.

**Empresas**

- A opção de regime especial 6 passou a se chamar "Sociedade de profissionais (ISS fixo)", com texto de ajuda.

## 1.4.0

Exportação de empresas entre máquinas e seletores de arquivo do sistema. O banco ganha a migração 0008 (coluna `empresa.conferir_numeracao`), aplicada sozinha ao abrir.

**Empresas**

- **Exportar…** gera um arquivo `.nfemp` com as empresas marcadas, seus serviços, tomadores (com e-mails e retenções) e recorrências, cifrado com uma senha própria do arquivo (não a senha mestra). Notas, numeração e certificado ficam na máquina de origem (issue #1, ADR 0015).
- **Importar…** lê o arquivo, mostra o que é empresa nova, já cadastrada ou arquivada e importa as marcadas, tudo ou nada e sem duplicar tomadores, serviços e recorrências. Empresa já cadastrada mantém ambiente, série, numeração, certificado e notas.
- Empresa nova importada aparece com o selo "Conferir numeração" e só emite depois de **Numeração / IM → Consultar na Sefin**, porque a outra máquina pode ter usado a série.

**Arquivos**

- Certificado A1, planilha de notas e planilha de serviços passam a usar o seletor de arquivos do sistema (no Linux, pelo xdg-desktop-portal, com o diálogo do KDE ou do GNOME); o campo mostra o nome do arquivo escolhido (issue #8).
- Testar restauração de backup ganhou **Escolher arquivo…** para o `.nfbk` e **Escolher destino…** para o banco a gerar.

## 1.3.0

Busca de códigos no cadastro de serviços (sem mudança de esquema do banco).

**Serviços**

- O campo Cód. tributação nacional aceita o código ou parte do nome e mostra a lista para escolher, com a descrição oficial embaixo; o campo separado de busca saiu.
- O campo NBS ganhou a mesma busca, com a tabela de códigos NBS de 9 dígitos embutida a partir do Anexo B (issue #9).
- Sair do campo não apaga mais um nome digitado; ao salvar, continua exigindo 6 dígitos no código nacional e 9 na NBS.

## 1.2.0

Robustez do banco e da interface, e reorganização interna do código (sem mudança de esquema do banco).

**Banco**

- Empresas, certificado, numeração, importação de serviços e tomador com vínculo são gravados numa transação só, com a auditoria dentro dela.
- A conferência de envios pendentes e a leitura da empresa ao reservar número acontecem na mesma transação da escrita.
- Alterar serviço ou recorrência confere a empresa dona do cadastro.

**Emissão e DANFSe**

- Cálculo de percentual sobre valor sem risco de estouro; valores negativos aparecem com sinal.
- O DANFSe confere o formato dos campos antes de formatá-los, em vez de falhar com dado inesperado.
- A importação de planilha só vincula o tomador à empresa quando ele ainda não está vinculado.
- Busca de serviço pelo nome na importação acha nomes com qualquer acento (è, ì, ò, ä…).

**Interface**

- Busca e Revisar descartam respostas antigas; Revisar não dispara duas vezes e mostra o erro junto do campo.
- Totais do lote e da planilha somados em centavos.
- O lote só reenvia automaticamente quando a Sefin responde 429 (limite de requisições).
- Atualização do sistema bloqueada durante emissão ou cancelamento.
- "Marcar prontas" na importação de planilha fica desligado durante o envio, como no lote.

**Código**

- Interface dividida em módulos ES nativos (`crates/app/ui/js/`), ainda sem bundler; `nfse-emissor` dividido em submódulos; normalização de texto única no `nfse-core` (issue #10).

## 1.1.0

Correções da revisão do projeto (emissão, segurança, planilhas e interface) e conferência de cancelamentos feitos fora do sistema.

**Atenção ao atualizar**

- O banco ganha a coluna `recorrencia.obra_json` (migração `0007`) e `dps.enviado_em` na primeira abertura. Depois de aberto na 1.1.0, não volte para a 1.0.0.
- E-mail com segurança "Nenhuma" (sem cifra) e usuário preenchido deixa de enviar: troque para STARTTLS ou SSL em Configurações.
- Recorrências de serviço de construção civil precisam ser editadas para incluir os dados da obra.

**Emissão**

- NFS-e autorizada pela Sefin que não pôde ser gravada localmente fica **incerta** (com a chave no motivo) e é buscada de novo na reconciliação, em vez de aparecer como erro e permitir emitir outra.
- Um 404 logo após um envio sem resposta não libera mais a DPS na hora: ela continua incerta por 5 minutos (`JANELA_RECONCILIACAO`), porque a Sefin pode ainda não mostrá-la. "Verificar" num envio ainda em curso é recusado. Resposta de sucesso sem `chaveAcesso` passa a ser erro de formato.
- DPS que ficava presa em `reservada` (falha entre a reserva e o envio, ou programa fechado) passa a `rejeitada` e não bloqueia mais a recorrência ou a linha da planilha.
- Autorização e cancelamento são gravados numa transação só, com a auditoria.
- Textos fora do padrão do XSD (travessão ou aspas curvas coladas de outro programa, quebra de linha, espaço nas pontas) em endereço, e-mail, informações complementares e justificativa são recusados na revisão, antes de reservar número.

**Cancelamento**

- **Conferir na Sefin** (Mais ▾) e **Conferir cancelamentos** (Notas emitidas): registram cancelamentos feitos no portal nacional, com o XML do evento e o PDF com a marca d'água.
- Cancelamento recusado ou sem resposta consulta o evento antes de dar erro: nota já cancelada no portal passa a cancelada.

**Recorrências**

- Dados da obra (CNO, CIB ou endereço) na recorrência, para serviço de construção civil (regra E0370); **Tornar recorrente** leva a obra da nota.

**Planilhas**

- Percentual de célula formatada como % no Excel (2% chega como 0,02) é apontado na importação de serviços, em vez de entrar como 0,02%. Valor com mais de duas casas é recusado, não arredondado.
- Número que pode ser CPF ou CNPJ usa o documento cadastrado.

**Interface**

- Durante a emissão em lote ou da planilha, o mês, os filtros e o "Ler de novo" ficam travados; um erro no meio não deixa mais o botão preso.
- A revisão fecha quando o formulário muda, para o "Emitir nota" (e o Ctrl+Enter) não enviar o pedido antigo.
- Depois de salvar num diálogo, a recarga da lista não reabre o diálogo com erro (evitava e-mail e cadastro duplicados).
- A tela de criação da senha mestra avisa que ela cifra o banco, os certificados e os backups, sem recuperação.

**Segurança**

- Senha mestra de cofre novo: mínimo de 10 caracteres, e senhas previsíveis (só números, sequências, "Senha@2026") são recusadas. Cofres novos usam Argon2id com 64 MiB e 3 passadas; os existentes mantêm os parâmetros.
- Restaurar backup recusa destino que sobrescreveria o `emissor.cofre` em uso.
- Cliente da Sefin sem redirecionamentos e com TLS 1.2 no mínimo; chave de acesso conferida antes de virar nome de arquivo; XML descompactado limitado a 10 MiB; cabeçalho de backup com custo de Argon2 exagerado é recusado.
- CSP sem `'unsafe-inline'`; senhas e chave do banco zeradas da memória depois do uso.

**Diagnóstico**

- `nfse-poc consultar-eventos`: mostra a resposta bruta da consulta de eventos de uma NFS-e.

## 1.0.0

Primeira versão estável: emissão, cancelamento, consultas, cadastros, recorrências, backup cifrado e atualização automática nas quatro plataformas.

- Serviços: busca do código de tributação nacional (cTribNac) pelo nome, com a Lista de Serviços Nacional embutida.
- Linux: o **Escolher pasta…** usa o xdg-desktop-portal e abre o diálogo do ambiente (KDE, GNOME), não o do GTK.
- Linux/KDE com Wayland: o app roda pelo XWayland para a barra de título ser a do KWin (Breeze); `GDK_BACKEND=wayland` desfaz ([configuracao.md](docs/configuracao.md#variáveis-de-ambiente)).

## 0.2.9

- Configurações: botão **Escolher pasta…** para a pasta das notas e a do backup, com o seletor de pastas do sistema.

## 0.2.8

- **Instaladores para macOS e Linux:** a Release passa a trazer DMG e `.app.tar.gz` (Apple Silicon e Intel), AppImage e DEB, além do MSI. O `latest.json` cobre as quatro plataformas e o atualizador funciona em todas (no Linux, só para o AppImage). O macOS ainda não é assinado pela Apple ([deploy.md](docs/deploy.md)).
- macOS: a pasta de dados deixa de ter o sufixo `.app`; a pasta antiga é migrada.

## 0.2.7

- **Banco cifrado em repouso** (SQLCipher): o `emissor.db` inteiro passa a ser cifrado com a chave da senha mestra. O sal e o verificador ficam em `emissor.cofre`, ao lado do banco ([ADR 0013](docs/decisoes/0013-banco-cifrado-sqlcipher.md)).
- **Atualização de bancos existentes:** na primeira abertura com a senha mestra o banco é convertido sem perder dados nem reimportar certificados. O original em claro fica como `emissor.db.legado`; **apague-o depois de conferir**, porque ele continua legível.
- Copiar o banco para outra máquina exige copiar `emissor.db` e `emissor.cofre` juntos. O backup `.nfbk` leva o cabeçalho e a restauração gera os dois arquivos.
- A aparência (zoom e densidade) passa a ficar em `aparencia.json`, fora do banco; volta ao padrão uma vez.

## 0.2.6

- **Backup cifrado do banco** (`.nfbk`), automático ao abrir o sistema e manual, com teste de restauração; guarda as 10 cópias mais recentes.
- Tomador pessoa física não retém tributos federais: a emissão com essa retenção é bloqueada na validação.
- Revisão avisa de retenção federal para optante do Simples Nacional e em nota de até R$ 215,05.
- Vincular um tomador já cadastrado por outra empresa, sem recadastrar.
- Documentação reorganizada (README, guia do operador, ADRs) e aviso de responsabilidade fiscal.

## 0.2.5

- Consulta de CNPJ passa a usar a BrasilAPI.
- Tomador que retém: a retenção do serviço só vale quando o tomador retém (migração `0006`).
- Variáveis na descrição: `{mes_ref_extenso}`, `{ano_ref}`, `{competencia}`, `{data_emissao}`, `{tomador}`, `{empresa}`, `{valor}` e `{valor_liquido}`.
- Confirmações da interface em diálogo próprio (o `confirm()` do webview não funciona).

## 0.2.4

- **Copiar** nota autorizada ou cancelada para a tela de emissão.
- DANFSe com a logomarca oficial da NFS-e; procura as fontes Arial do macOS.
- Abrir arquivos e pastas com `open` no macOS.
- `ler_planilha` passa a exigir o cofre aberto.
- `comandos.rs` dividido em módulos (`crates/app/src/comandos/`), sem mudança de comportamento.

## 0.2.3

- Botão **Bloquear**: descarta a chave do cofre e volta à tela de senha.
- O workspace ignora `crates/graft` (cache de ferramenta).
- A tag `v0.2.3` falhou na conferência de versão do workflow por ter sido criada antes de subir a versão.

## 0.2.2

- Segurança: comandos que acessam dados exigem o cofre aberto; `abrir_arquivo` só abre pdf, xml e csv dentro da pasta de saída.
- Argon2, assinatura XMLDSIG e geração do PDF rodam fora das threads assíncronas (`spawn_blocking`).
- Índice `(empresa_id, id DESC)` em `dps` para a listagem de notas (migração `0005`).
- Abrir arquivos e pastas com `xdg-open` fora do Windows; `HOME` como base da pasta padrão.

## 0.2.1

- Importar serviços de planilha ou de outra empresa; exportar o catálogo.
- IBS/CBS no cadastro de serviço e na planilha.
- Grupo de obra na DPS (regra E0370) e busca de CEP no endereço da obra e do tomador.
- PIS/COFINS retidos somados em `vRetCSLL` (NT 007/2026).
- Migrações do banco sempre em CRLF.
- A versão do aplicativo nos XML vem do app (`emissor-nfse/<versão>`).

## 0.2.0

Primeira versão distribuída por instalador MSI, com atualização automática pelo GitHub Releases. Reúne tudo o que foi feito nas Fases 0 e 1 (16 a 17/10/2026):

- Certificado A1 (inclusive `.pfx` em BER), mTLS e assinatura XMLDSIG aceitos pela Sefin; primeira NFS-e real autorizada em Produção.
- Banco SQLite com cofre de certificados (Argon2id + AES-256-GCM), cadastros e numeração.
- Emissão confiável com reconciliação, cancelamento, "Corrigir e emitir" e "Consultar na Sefin".
- Conferência da assinatura da Sefin e arquivamento em `<empresa>/<AAAA-MM>/`.
- DANFSe v2.0 (NT 008/2026) em PDF.
- Interface desktop Tauri 2 com tema escuro, janela e densidade adaptáveis, tabelas, formulários e acessibilidade revisados.
- Notas recorrentes e lote do mês; importação de planilha para convênios; envio por e-mail ao tomador.
