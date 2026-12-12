# Guia do operador

Como usar o FCN Emissor NFS-e no dia a dia, tela por tela. Para quem opera o sistema no dia a dia. A instalação está no [README](../README.md); as regras fiscais, em [fiscal.md](fiscal.md). O sistema não substitui a validação contábil e fiscal: alíquotas, códigos, retenções e regime são responsabilidade de quem configura (ver o [aviso no README](../README.md#aviso)).

## Primeira abertura

1. O sistema pede para **criar a senha mestra** (com confirmação, mínimo de 10 caracteres; senhas previsíveis, como só números, sequências ou "Senha@2026", são recusadas) e a marcação **Anotei a senha mestra em lugar seguro**. Ela cifra o banco inteiro e **não pode ser recuperada**: se for perdida, os dados e os certificados não abrem mais (só um backup feito antes não ajuda, porque usa a mesma senha).
2. Nas aberturas seguintes, digite a senha para destravar. O botão **Bloquear** descarta a chave e volta à tela de senha.
3. Ao abrir, o sistema mostra as notas pendentes (sem resposta da Sefin), os certificados que vencem em 30 dias e, enquanto não houver pasta de backup, o aviso **Backup desligado** (com o botão **Configurar backup**), e procura versão nova.
4. Enquanto houver envio sem resposta da Sefin, de qualquer empresa, o aviso **N envio(s) sem resposta da Sefin** fica no topo de todas as telas. **Ver** abre a lista com a empresa, a DPS e o último erro: **Verificar** consulta a Sefin pelo identificador da DPS antes de qualquer reenvio, e **Encerrar sem verificar** é para quando a consulta não é mais possível (ADR 0020). O aviso é recalculado ao abrir e depois de cada emissão, lote, planilha, verificação ou encerramento, e some quando não há mais pendência.
5. Na tela **Emitir nota**, a lista **Primeiros passos** mostra o que falta para a primeira nota, na ordem: cadastrar a empresa, importar o certificado, conferir a numeração (só para empresa importada ou banco restaurado) e cadastrar o serviço. Só o passo atual tem botão; a lista some quando tudo está pronto.

O menu lateral tem nove telas: Emitir nota, Notas emitidas, Lote do mês, Importar planilha, Recorrentes, Tomadores, Serviços, Empresas e Configurações. A empresa escolhida no topo vale para todas as telas e fica lembrada; o selo mostra o ambiente (Produção em destaque) e a validade do certificado. Em Homologação aparece também a faixa amarela **MODO TESTE** em todas as telas: as notas não têm valor fiscal.

## Cadastros

1. **Empresas → Nova empresa**: informe o CNPJ e use **Consultar** para preencher razão social, município e regime. A inscrição municipal é obrigatória (também ao editar uma empresa cadastrada sem ela). Em **Chave PIX**, a chave que vai na nota pela variável `{pix}`: CPF, CNPJ, e-mail, telefone com +55 (ex.: `+55 17 99999-8888`) ou chave aleatória; o formato é conferido ao salvar. A seção **Receita Saúde (Carnê-Leão)** é só para profissional de saúde pessoa física que declara os recibos no Carnê-Leão: CPF do titular, ocupação (médico, odontólogo, fonoaudiólogo, fisioterapeuta, terapeuta ocupacional ou psicólogo) e, opcional, o registro profissional; deixe em branco nas outras empresas ([Receita Saúde](#receita-saúde-carnê-leão)). Depois importe o certificado A1 (`.pfx`) com a senha, escolhendo o arquivo em **Escolher arquivo…**. O sistema recusa certificado cujo CNPJ não seja da empresa.
2. Em **Numeração e inscrição municipal**: confira o próximo número por ambiente e, se a série já foi usada por outro emissor, use **Consultar na Sefin** para achar o primeiro número livre. A inscrição municipal pode ir ou não na DPS, por ambiente.
3. **Tomadores**: PJ com consulta de CNPJ, PF com CPF validado. O tomador é global e cada empresa o vincula, com e-mails de envio e o **Tipo de tomador** (empresa privada, órgão da União, estadual, do Distrito Federal ou município/prefeitura; só a União retém CSLL, PIS e COFINS, e para órgão público a nota leva também o tipo de ente) e as opções **Retém impostos federais** e **Retém ISS**. Na busca (em Emitir nota e em Tomadores), tomadores já cadastrados por outras empresas aparecem marcados "de outra empresa": **Vincular** (ou escolher na emissão) usa o mesmo cadastro, sem digitar de novo; os e-mails começam vazios e o tipo e as retenções vêm do cadastro feito na outra empresa; confira por empresa. A lista mostra 25 tomadores por página (**Anterior** e **Próxima** embaixo da tabela, com a contagem); a busca filtra todas as páginas. Para migrar de outro sistema, **Importar tomadores** lê uma planilha (.xlsx, .xls, .ods ou .csv; **Baixar modelo** traz as colunas): obrigatórios só CNPJ/CPF e Nome; o município vai pelo código IBGE e as retenções com Sim ou Não. Com **Completar pela consulta de CNPJ** marcado (o padrão), a planilha pode ser só uma lista de CNPJs, com ou sem os nomes: cada CNPJ sem nome ou sem endereço é consultado na BrasilAPI (dados da Receita), um por vez, com o andamento na tela, e só as células vazias são preenchidas (o endereço entra inteiro, e só na linha que não tem nenhuma parte dele); CNPJ já cadastrado usa o cadastro gravado, sem consulta. A importação espera a consulta terminar; desmarcar a opção a interrompe. Cada linha aparece com o erro encontrado, e só as marcadas são gravadas, na empresa escolhida. Tomador já cadastrado é atualizado; célula vazia mantém o que está gravado, e num vínculo novo sem retenção na planilha valem as da outra empresa.
4. **Serviços**: no topo do cadastro, **Impostos conforme o regime** preenche com o padrão do regime da empresa (só aparecem os do regime dela) o total de tributos, o PIS/COFINS próprio e o IBS/CBS: Simples Nacional (ME/EPP: % do Simples, a preencher com a alíquota da faixa), MEI (total não informado), Lucro Presumido (PIS 0,65% e COFINS 3%, CST 01, IBS/CBS informado) e Lucro Real (PIS 1,65% e COFINS 7,6%). No serviço novo de ME/EPP ou MEI ele já vem aplicado; retenções e ISS não mudam. Esses três grupos ficam recolhidos em **Opções avançadas**, com um resumo no título; um erro num campo de lá abre o bloco. O total de tributos é conferido com o regime ao salvar (ME/EPP: % do Simples; fora do Simples: percentuais; MEI: percentuais ou não informar). O tipo de retenção de PIS/COFINS/CSLL (tpRetPisCofins) não é mais escolhido: sai dos percentuais retidos preenchidos, como na emissão. Também: descrição padrão, códigos de tributação (nos campos **Cód. tributação nacional** e **NBS**, digite o código ou parte do nome, como "contabilidade", e escolha na lista que aparece, da Lista de Serviços Nacional ou da NBS; abaixo do campo aparece a descrição oficial do código), ISSQN, PIS/COFINS, retenções em percentual (cada uma vale "sempre" ou "só para tomador que retém"), total de tributos e valor sugerido. Para cadastrar outro serviço com o mesmo código e outra descrição ou outras alíquotas, use **Mais ▾ → Duplicar** na linha do serviço: o cadastro abre preenchido, com "(cópia)" no nome, e salvar cria um serviço novo sem mudar o original. Dá para **Importar serviços** de uma planilha ou de outra empresa e **Exportar planilha**. Na planilha, escreva os percentuais como número (2 para 2%; 0,65 para o PIS): célula formatada como porcentagem no Excel chega como fração (2% vira 0,02), e valores abaixo de 0,5% são recusados com essa explicação.
5. **Levar empresas para outra máquina**: em **Empresas → Exportar…**, marque as empresas e defina uma senha só para o arquivo (não a senha mestra), com pelo menos 10 caracteres. O arquivo `.nfemp` leva o cadastro, os serviços, os tomadores (com e-mails e retenções), as recorrências e os imóveis (com unidades, ajustes e o inquilino padrão). Notas, numeração e certificado ficam na máquina de origem. Na outra máquina, use **Empresas → Importar…**: escolha o arquivo, informe a senha, clique em **Ler arquivo** e marque o que importar.
   - **Empresa nova:** aparece com o selo "Conferir numeração" (o mesmo selo aparece em todas as empresas depois de restaurar um backup). Importe o certificado e use **Numeração / IM → Consultar na Sefin** antes da primeira nota, porque a outra máquina pode ter usado a série. Até lá, a emissão é recusada.
   - **Empresa já cadastrada:** os dados cadastrais, serviços, tomadores e recorrências são atualizados, sem duplicar. Ambiente, série, numeração, certificado e notas não mudam.
   - **Duas máquinas emitindo pela mesma empresa:** cada uma deve usar uma série própria.
   - **Mover todas as empresas com o histórico:** use o backup do banco (Configurações).
6. **Imóveis** (para a nota de locação, subitem 99.03): **Novo imóvel** pede a descrição, o município do imóvel (nome ou código IBGE), a **Copropriedade do locador** (a parte da empresa, 100% por padrão), um **Inquilino padrão** opcional, entre os tomadores da empresa, e de 1 a 99 unidades. Cada unidade é identificada pelo **CIB** ou pelo **Endereço** (com CEP) e pode ter a inscrição imobiliária e os ajustes da base de cálculo incluídos no aluguel: 01 Tributos (IPTU etc.), 02 Emolumentos, 03 Condomínio, 04 Redutor social (só imóvel residencial) e 99 Outros, com descrição. Os ajustes do cadastro são sugeridos na emissão. O erro aparece junto do campo. A nota leva uma cópia do imóvel: mudar o cadastro não muda as notas já emitidas. Um imóvel com nota ainda sem resposta da Sefin não pode ser excluído.

## Emitir uma nota

1. Escolha o tomador (busca por nome ou documento), o serviço (ao trocar o serviço, a descrição passa a ser a do serviço novo; se ela foi mudada na tela ou veio da nota copiada, o sistema pergunta se substitui ou mantém), o valor (`1.500,00`) e o mês de referência (padrão: o mês atual, ou o anterior se escolhido em Configurações → Geral; só muda o texto das variáveis como `{mes_ref}`, a competência da nota é a data da emissão). Se o serviço foi prestado fora do município da empresa, informe o **CEP do local** (o município é preenchido sozinho; sem o CEP, use **Não sei o CEP**, ou **Usar o endereço do tomador** quando o serviço foi feito no endereço cadastrado dele) ou busque o **município** pelo nome (com ou sem acento, com a UF no fim se houver homônimos, como "bom jesus rs") ou pelo código IBGE; o nome e a UF do município escolhido aparecem abaixo do campo. Em branco, vale o município da empresa. O município do tomador e o da empresa aceitam a mesma busca.
2. **Revisar** mostra no topo, em quadros, o valor da nota, quanto o cliente desconta de retenções e quanto a empresa recebe. Abaixo vêm a DPS completa (a série e a base estimada do IBS/CBS ficam em **Detalhes técnicos**), cada retenção, o PIS/COFINS próprio, os códigos e a base estimada do IBS/CBS e o valor líquido (descontando o ISS retido quando o serviço tem a alíquota do ISS), além do **Ver XML da DPS** (sem assinatura) para conferir o que será enviado, e aponta erros antes de gastar número. Retenção federal com tomador pessoa física **bloqueia** a emissão (desmarque a retenção da nota). Retenção de até R$ 10,00 não é feita (IRRF sozinho; PIS, COFINS e CSLL somados): com as alíquotas usuais, nota de até R$ 666,66 sem IRRF e de até R$ 215,05 sem PIS/COFINS/CSLL. Quando outras notas do mesmo período, somadas, passam do limite, marque na revisão, em **Retenção de até R$ 10,00**, "Reter o IRRF" ou "Reter PIS/COFINS/CSLL" para reter nesta nota. Avisos amarelos não bloqueiam: retenção federal em empresa optante pelo Simples Nacional e retenção dispensada por não passar de R$ 10,00.
   **Prévia em PDF** (na revisão, desabilitado enquanto houver erros) gera um PDF sem valor fiscal, no leiaute do DANFSe, para o cliente conferir antes da emissão: marca d'água "PRÉVIA", sem número da NFS-e, chave nem QR code, e no rodapé a data da geração e o aviso de valores estimados. Os dados do prestador vêm do cadastro da empresa; o endereço, da última nota autorizada da empresa no mesmo ambiente (sem nota, sai "-"). Não gasta número nem fala com a Sefin. O sistema pergunta onde salvar (nome sugerido `Previa-<CNPJ ou CPF do tomador>-<data>.pdf`) e abre o arquivo; cancelar não grava nada.
3. **Emitir nota** envia à Sefin. Em seguida aparecem o PDF, o e-mail e **Emitir outra para este tomador** (mantém tomador e serviço) e **Tornar recorrente**.
   - **Rejeitada:** junto do erro aparece a orientação e, para as rejeições conhecidas, o botão que resolve: **Ajustar a numeração pela Sefin** (E0014; depois é só clicar de novo em **Emitir nota**), **Abrir Numeração / IM** (E0116, E0120), **Editar a empresa** (E0084, E0116), **Editar o serviço** (E0312, E0710, E0712, E0713) ou **Importar o certificado de novo** (E0714, E0717). O que foi digitado continua na tela; depois de corrigir um cadastro, revise de novo.
   - **Sem resposta definitiva:** **Verificar agora** consulta a Sefin; nunca emita de novo antes. Nos primeiros minutos a Sefin pode ainda não mostrar a nota: tente de novo depois do horário indicado.

Nota autorizada fica em `<pasta>/<EMPRESA - CNPJ>/<AAAA-MM>/` com XML e PDF.

Na empresa com a seção Receita Saúde no cadastro, a tela mostra o bloco **Receita Saúde**: **CPF** e **Nome do beneficiário**, só quando o paciente não é o tomador (o filho de quem paga, por exemplo), e a **Data do pagamento** (em branco, vale a data da emissão). O beneficiário vai na nota, no grupo do destinatário, e aparece na revisão. Ao escolher o tomador, os campos sugerem os beneficiários das notas anteriores dele nesta empresa. Substituir e Corrigir e emitir trazem o beneficiário e a data; Copiar não.

### Nota de locação

Vale para os serviços dos subitens 99.03 (locação, cessão onerosa e arrendamento de bens imóveis) e 99.04 (locação de bens móveis), que só saem no leiaute NT 009. O serviço precisa do ISS de não incidência e do grupo IBS/CBS com NBS, indicador da operação e classificação tributária de uma combinação aceita pela Sefin; a revisão diz qual é aceita.

- **99.03:** a tela mostra o bloco **Imóvel alugado**. Escolha o imóvel do cadastro (sem tomador escolhido, o inquilino padrão vira o tomador). As unidades vêm com os ajustes do cadastro, que podem ser mudados só nesta nota. Informe, se houver, o **Desconto incond. total**, o **Desconto cond. total** e o **Vencimento original**. O valor digitado é o total da operação (o aluguel do imóvel inteiro); a nota sai com a parte do locador, pela copropriedade, e a revisão mostra o total, a copropriedade e essa parte.
- **99.04:** o bloco **Bens móveis alugados** pede de 1 a 1.000 bens, com NCM de 8 dígitos, descrição e quantidade.
- A prévia em PDF e o DANFSe mostram o imóvel (município, copropriedade, unidades e ajustes) ou os bens nas Informações Complementares. No DANFSe, o ajuste da base calculado pela Sefin aparece em "Exclusões", no quadro do IBS/CBS.
- **Copiar**, **Corrigir e emitir** e **Substituir nota** trazem o imóvel como foi na nota, mesmo que o cadastro tenha mudado depois.
- Por enquanto, a nota de locação só sai por esta tela: recorrência, lote do mês, planilha e pedidos por e-mail recusam o serviço de locação.

### Variáveis na descrição

A descrição e as informações complementares aceitam variáveis que são trocadas na emissão; uma variável desconhecida (por exemplo `{tomadr}`) é barrada antes do envio.

| Variável | Resultado |
| --- | --- |
| `{mes_ref}` | `09/2026` |
| `{mes_ref_extenso}` | `setembro de 2026` |
| `{ano_ref}` | `2026` |
| `{competencia}` | mês e ano da emissão (`10/2026`) |
| `{data_emissao}` | `17/10/2026` |
| `{tomador}` | nome do tomador |
| `{empresa}` | nome da empresa |
| `{valor}` | valor da nota (`1.500,00`) |
| `{valor_liquido}` | valor menos as retenções; exige a alíquota do ISS no serviço quando o ISS é retido |
| `{pix}` | chave PIX do cadastro da empresa; sem chave cadastrada, a emissão é barrada |

## Notas emitidas

Filtro por mês, situação de cada nota, contagem e total. A ação principal de cada linha fica visível (PDF para autorizada, **Corrigir e emitir** para rejeitada, **Verificar** para incerta) e as outras ficam em **Mais ▾**: cancelar, enviar por e-mail, **Copiar** (autorizada ou cancelada; leva tomador, serviço (o mesmo da nota, mesmo com outro serviço de mesmo código no cadastro; nas notas emitidas antes da versão 1.23, um serviço com o mesmo código), valor e informações para a emissão, com a descrição refeita pelo modelo do serviço e o mês atual) e **Substituir nota** (só autorizada; leva os mesmos dados, com a descrição enviada, e abre no topo da emissão o bloco **Substituição** com o motivo e a descrição opcional do motivo; corrija o que precisa, clique em **Revisar** e emita: a nova nota sai com o próximo número e, quando a Sefin a autoriza, a original passa a **Substituída**, com o PDF marcado. **Desistir da substituição** volta à emissão comum).

- **Corrigir e emitir**: refaz uma rejeitada com o próximo número.
- **Verificar**: consulta a Sefin para uma nota incerta (sem resposta). Nunca emita de novo antes de verificar. Nos primeiros 5 minutos depois do envio, se a Sefin ainda não mostrar a nota, ela continua incerta: verifique de novo depois do horário indicado.
- **Diagnóstico** (rejeitada, incerta ou enviando): copia para a área de transferência o erro, a resposta da Sefin e a DPS enviada, com CNPJ/CPF, nomes, endereço, telefone, e-mail e a descrição do serviço omitidos. Cole no chamado ou na conversa de suporte.
- **Cancelar**: escolha o motivo e escreva a justificativa (15 a 255 caracteres, numa linha só, sem travessão nem aspas curvas). O PDF é regerado com a marca d'água. Com **Avisar o tomador por e-mail** marcado (o padrão quando o e-mail está configurado), a nota cancelada vai em seguida para os e-mails do tomador, com o texto de cancelamento de Configurações. Uma falha no e-mail não desfaz o cancelamento: o aviso diz o motivo, e a nota pode ser reenviada pela ação **E-mail**, que para nota cancelada também usa o texto de cancelamento.
- **Marcar notas**: a caixa da primeira coluna vale para as notas autorizadas e as canceladas (a do cabeçalho marca todas essas da lista). Cada botão da barra age só nas marcadas que servem para ele e mostra quantas são. Trocar o mês ou a empresa limpa as marcações.
- **Cancelar selecionadas**: com notas autorizadas marcadas, clique em **Cancelar selecionadas (N)** (as canceladas marcadas ficam de fora). O diálogo mostra as notas, a quantidade e o total, e pede um motivo e uma justificativa, que valem para todas. As notas são canceladas uma de cada vez, com o andamento ("Cancelando 2 de 5…"); a recusa de uma não interrompe as outras. No fim, o resumo separa as canceladas, as não canceladas (com a mensagem da Sefin), as sem confirmação da Sefin (repetir o cancelamento delas é seguro: não duplica) e as canceladas cujo e-mail não foi enviado. Cada nota é cancelada no ambiente em que foi emitida.
- **Enviar e-mail**: com notas marcadas, clique em **Enviar e-mail (N)**. Sem o e-mail configurado em Configurações, o botão fica desabilitado, com a dica. O diálogo mostra, para cada nota, para quem vai (os e-mails de envio do tomador ou, sem eles, o e-mail do cadastro) e quando foi o último envio, e avisa quantas já tinham sido enviadas (elas vão de novo; para não reenviar, desmarque). Nota cujo tomador não tem e-mail cadastrado não é enviada. Os e-mails saem um de cada vez, com o andamento ("Enviando 2 de 5…"); a falha de um não interrompe os outros, e a nota cancelada vai com o texto de cancelamento. No fim, o resumo separa as enviadas e as não enviadas, com o motivo. Para mandar a outro endereço, use a ação **E-mail** da nota.
- **Data do pagamento** (em **Mais ▾**, nota autorizada de empresa com a seção Receita Saúde): muda a data que vai para o arquivo do Carnê-Leão; a nota emitida não muda. O detalhe da linha mostra a data e se a nota já foi exportada.
- **Conferir na Sefin** (em **Mais ▾**, nota autorizada) e **Conferir cancelamentos** (barra da tela, todas as autorizadas da lista): consultam se a nota foi cancelada fora do sistema, por exemplo no portal nacional. Se foi, o cancelamento é registrado aqui, com o XML do evento e o PDF com a marca d'água. O sistema não confere sozinho: depois de cancelar no portal, use um dos dois.

### Receita Saúde (Carnê-Leão)

**Receita Saúde**, na barra da tela (aparece quando alguma empresa tem a seção no cadastro), gera o arquivo de lote que o Carnê-Leão importa, em vez de digitar cada recibo. Marque as empresas, o período do pagamento (sugere o mês da lista) e a pasta (o padrão é a pasta das notas). **Ver prévia** mostra, por empresa, os arquivos (um por empresa e por ano, com até 1000 recibos cada: `receita-saude-<CNPJ>-<ano>.csv`, com `-parte-N` quando passa de 1000), quantas notas e o total de cada um, e as notas que ficam de fora com o motivo: cancelada, substituída, emitida em Homologação, sem tomador, tomador pessoa jurídica, valor zero ou já exportada. O valor do recibo é o do serviço menos o desconto incondicionado; o pagador é o tomador, e o beneficiário, o da nota ou, sem ele, o próprio tomador. **Exportar** fica disponível depois da prévia (mudar o período, as empresas, a pasta ou a opção pede a prévia de novo); ele grava os arquivos e marca as notas como exportadas; se um arquivo de mesmo nome já está na pasta, pergunta antes de substituir, e uma falha na gravação não marca nenhuma nota.

- Nota já exportada fica de fora da próxima exportação. **Incluir as notas já exportadas** as põe de novo, com o aviso: se o arquivo anterior já foi importado, exclua os recibos antigos no Carnê-Leão antes, ou o rendimento fica em dobro.
- Nota exportada e depois cancelada ou substituída aparece na prévia para você excluir o recibo no Carnê-Leão.

## Recorrentes e lote do mês

- **Recorrentes → Nova recorrência**: modelo de uma mensalidade (tomador, serviço, valor, descrição com variáveis). Se o serviço é de construção civil, o diálogo pede os dados da obra (CNO, CIB ou endereço), que vão em todas as notas da recorrência; recorrência de obra salva antes desta versão precisa ser editada para incluir a obra. Na empresa com a seção Receita Saúde, o diálogo também pede o beneficiário, que vai em todas as notas da recorrência.
- **Lote do mês**: lista as recorrências de todas as empresas; **Marcar pendentes** e **Emitir selecionadas**. Emite uma nota por recorrência e mês, mostra o andamento e não para o lote em caso de falha. Se a Sefin limitar as requisições (429), o lote espera e tenta mais uma vez. Recorrência de serviço de locação (99.03 ou 99.04) aparece com erro e não é emitida: essa nota só sai pela tela Emitir.

## Importar planilha (convênios)

Aceita XLSX, XLS, ODS e CSV, uma nota por linha; escolha o arquivo em **Escolher arquivo…** (o seletor do sistema) ou arraste-o do Explorador de Arquivos e solte na tela, que fica destacada enquanto o arquivo passa por cima. Soltar vale como escolher (inclusive para o **Ler de novo**); solte um arquivo só, de planilha ou de e-mail. Durante a emissão ou uma leitura, soltar só avisa "Espere terminar…". **Baixar modelo** dá o formato. **Ler de novo** refaz a leitura; **Marcar prontas** e **Emitir selecionadas** emitem. Reimportar a mesma planilha não repete notas já autorizadas. Se o tomador não existe, dá para cadastrá-lo direto da linha. CNPJ ou CPF digitado como número perde os zeros à esquerda; o sistema completa e, quando o número serve como CPF e como CNPJ, usa o que estiver cadastrado. Valor com mais de duas casas decimais é recusado (não é arredondado). Para empresa com a seção Receita Saúde, as colunas **CPF beneficiario**, **Nome beneficiario** e **Data pagamento** (`24/10/2027`) são opcionais; o CPF e o nome vão juntos. Linha de serviço de locação (99.03 ou 99.04) é recusada, só ela: essa nota só sai pela tela Emitir. Durante a emissão, o mês e o "Ler de novo" ficam travados.

### Pedidos por e-mail

A mesma tela lê pedidos de nota recebidos por e-mail: escolha o arquivo `.eml` ou `.msg` (salvo do Outlook ou do webmail) em **Escolher arquivo…** ou arrastando o arquivo salvo para a tela, ou cole o texto em **Ou cole o texto do e-mail** e use **Ler texto colado**. Escolha o **Serviço** (com um só serviço na empresa, ele já vem escolhido); sem serviço, as linhas ficam com "escolha o serviço". Arrastar a mensagem direto do Outlook (clássico ou novo) ou do webmail não funciona, porque eles não entregam um arquivo: salve o e-mail como `.eml` ou `.msg` e arraste o arquivo, ou cole o texto.

- **Pedidos em blocos:** cada **PACIENTE** abre uma linha, com **CPF** (ou CNPJ), **ENDEREÇO**, **BAIRRO**, **CEP**, **CIDADE**, **VALOR** e **colocar no corpo da nota** (vira a descrição, mesmo escrito "PS. Colocar no corpo da nota" e com o texto no parágrafo de baixo; sem ele, vale a descrição padrão do serviço). Maiúsculas, acentos, espaços e um ponto antes dos dois-pontos (`CEP.:`) não importam; "VALOR R$ 100,00" vale sem os dois-pontos.
- **Texto corrido:** sem PACIENTE, o tomador é o primeiro CNPJ ou CPF válido do texto que não seja de uma empresa cadastrada, o valor é o primeiro "R$" e o mês é o primeiro MM/AAAA.
- **Mês:** o MM/AAAA do e-mail vale para todas as linhas; sem ele, vale o mês padrão.
- **Tomador:** o já cadastrado é usado como está, e a linha avisa ("Pronta, confira") se o nome ou o CEP do e-mail são diferentes. O paciente (CPF) sem cadastro é cadastrado nesta empresa só quando a linha é emitida, com o município tirado da consulta do CEP (ViaCEP; o andamento aparece na tela). Sem CEP, ou com CEP não encontrado, a linha fica com "endereço sem município: confira o CEP". CNPJ sem cadastro usa **Cadastrar tomador**, como na planilha.
- **Repetidos:** um bloco igual a outro do mesmo e-mail (o histórico citado numa resposta) fica como "repetido" e não emite. Reimportar o e-mail mostra as notas já emitidas.
- **Ler de novo:** abre o arquivo outra vez; no texto colado, relê o campo.

O texto do e-mail não é guardado: a nota registra só o nome do arquivo (ou "texto colado") e o número da linha.

## Configurações

A tela tem um submenu com seis seções, uma por vez: **Geral**, **E-mail**, **Backup**, **Certificados**, **Avançado** e **Sobre**. Ela abre na última seção usada nesta máquina (na primeira vez, Geral). O aviso **Backup desligado** leva direto a Backup, e as dicas "Configurações > E-mail" de Notas emitidas e do cancelamento levam a E-mail. Em janela estreita, o submenu fica acima do conteúdo. Ao lado do nome, um selo resume a situação: **E-mail** "não configurado" sem servidor SMTP salvo; **Backup** "atenção" sem pasta de backup ou com a nuvem configurada e a assinatura inativa ou sem conexão, e "ok" quando está tudo certo; **Certificados** "atenção" com o certificado do escritório vencido ou vencendo em até 30 dias; **Sobre** "nova versão" quando há atualização. Cada bloco tem uma frase de ajuda; a explicação completa fica em **Como funciona**, embaixo dela.

Tamanho do texto, densidade, mês de referência sugerido, leiaute da DPS e log detalhado gravam ao mudar, com uma confirmação no canto da tela. A pasta das notas, a pasta do backup, a nuvem e o e-mail têm um botão **Salvar** cada, que só fica habilitado quando algo mudou. Com alteração não salva, trocar de seção, de tela (menu, `Alt` + número, `Ctrl` + `N` ou um link) ou de empresa pergunta **Descartar as alterações?**: **Continuar editando** mantém o que foi digitado, e **Descartar** volta ao valor salvo e segue. `F5` não apaga o que foi digitado.

**Geral**

- **Aparência**: tamanho do texto e densidade.
- **Emissão**: **Mês de referência sugerido**, mês atual (padrão) ou mês anterior (para quem cobra o mês que passou, como mensalidades). Vale para Emitir nota, Importar planilha, Lote do mês e Recorrentes, e também quando o campo do mês fica em branco na emissão.
- **Pasta das notas**: onde XML e PDF são gravados. Digite o caminho ou use **Escolher pasta…** (abre o seletor do sistema, começando na pasta atual); depois clique em **Salvar**. Cancelar o seletor não muda nada. Se a pasta atual tiver arquivos, o aplicativo pergunta se deve movê-los para a nova: sem mover, as notas já emitidas deixam de abrir pelo aplicativo (o caminho de cada nota é montado a partir da pasta). Ao mover, os arquivos são copiados primeiro e só saem da pasta antiga depois de a pasta nova ser gravada; arquivo que já existe na pasta nova com outro conteúdo não é sobrescrito e fica na antiga. A pasta nova não pode ficar dentro da atual, nem a atual dentro da nova. O mesmo vale para a pasta do backup.

**E-mail**

- **Conta**: servidor SMTP da conta que envia as notas; **Enviar teste**. Pode enviar sozinho depois de cada emissão.
- **Modelos**, em duas abas: **Nota emitida** e **Nota cancelada**. A nota cancelada tem assunto e mensagem próprios, com as mesmas variáveis e também `{motivo}` e `{justificativa}`, lidos do evento de cancelamento (inclusive da nota cancelada no portal e registrada por **Conferir cancelamentos**). Segurança "Nenhuma" (sem cifra) só serve para servidor da rede local sem login: com usuário preenchido é recusada, porque a senha iria aberta pela rede.

**Backup**

No topo, um resumo mostra a situação do backup local (desligado, sem backup ainda ou a data do último) e da nuvem (não configurada, assinatura ativa ou inativa, ou sem conexão com o servidor).

- **Backup local**: defina uma pasta fora da máquina (unidade externa ou pasta sincronizada). O sistema faz um backup cifrado ao abrir, no máximo uma vez por dia, e guarda os 10 mais recentes; "Fazer backup agora" força um. O backup só abre com a senha mestra.
- **Restaurar ou testar um backup…** abre um diálogo em quatro etapas: de onde vem o backup (arquivo `.nfbk` ou nuvem, que só fica disponível com endereço e token salvos), qual backup (o arquivo, digitado ou escolhido com **Escolher arquivo…**, ou um da lista do servidor), a senha mestra do backup e a ação. **Testar** (só para arquivo) pede onde gravar o banco novo, gera-o a partir do backup e confere a integridade, sem mexer no banco em uso. **Restaurar e reiniciar** troca os dados em uso pelos do backup e reinicia o sistema; o banco anterior fica guardado na pasta de dados como `emissor-antes-da-restauracao-<data>.db`. Senha errada volta à etapa da senha, com o erro junto do campo; a senha é apagada ao fechar o diálogo. Na volta, abra com a senha mestra do backup: o que foi feito depois dele não está no sistema, e todas as empresas ficam com "Conferir numeração" até a consulta à Sefin em **Numeração / IM**.
- **Backup na nuvem** (serviço contratado à parte): informe o **Endereço do servidor** (`https://`) e o **Token** recebidos do suporte e clique em **Salvar**; o token fica guardado cifrado e, depois, o campo pode ficar em branco para mantê-lo. **Testar conexão** mostra o cliente e se a assinatura está ativa. Com o token salvo, o sistema envia um backup ao abrir, no máximo uma vez por dia (falha, como sem internet, não atrapalha o uso e fica na auditoria); **Enviar agora** força um. O backup vai cifrado com a senha mestra, e o servidor não consegue abri-lo. Para voltar a um backup guardado no servidor, use **Restaurar ou testar um backup…** com a origem **Backup na nuvem**: o sistema lista os backups do servidor, baixa o escolhido, confere e restaura como um arquivo (reinicia e pede a conferência da numeração). Com a assinatura inativa, novos backups não são enviados, mas os anteriores continuam disponíveis para restaurar.

**Certificados**

- **Certificado do escritório (procuração)**, experimental: importar, trocar ou remover o e-CNPJ ou e-CPF A1 do escritório que as empresas com procuração usam (cada empresa escolhe em Empresas → Editar).

**Avançado**

- **Leiaute da DPS** por ambiente (Produção Restrita e Produção): versão do esquema XML enviado à Sefin. Vale para as próximas emissões.
- **Log detalhado**: acrescenta eventos internos ao log (use só para investigar um problema).

**Sobre**

- **Versão e atualizações**: **Procurar atualizações**, **Atualizar agora** e o botão **Atalhos de teclado**.
- **Diagnóstico**: versão, sistema, leiautes da DPS e as últimas linhas do log, com **Copiar diagnóstico** (copia sem mostrar o texto), **Ver diagnóstico** e **Abrir pasta de logs**. O log é um arquivo por dia (os 14 mais recentes) com o ciclo de cada emissão e as respostas da Sefin, sem senhas nem o XML completo.
- **Código-fonte**: endereço do código da versão instalada (licença AGPL-3.0).

## Atalhos

A lista abre com **F1** em qualquer tela (fora de diálogo aberto) e pelo botão **Atalhos de teclado** em Configurações.

| Atalho | Ação |
| --- | --- |
| `F1` | Lista de atalhos |
| `Alt` + `1` … `9` | Ir para a tela, na ordem do menu |
| `Ctrl` + `N` | Nova nota |
| `Ctrl` + `Enter` | Na emissão, revisa; com a revisão aberta, emite; nos diálogos, salva |
| `Enter` | Nos diálogos, salva; no campo de CNPJ, consulta |
| `Ctrl` + `F` | Busca do tomador (em Emitir nota e em Tomadores) |
| `F5` | Atualiza a lista da tela |
| `Esc` | Fecha listas, menus e diálogos (pede confirmação se houver alteração) |
| `Ctrl` + `+` / `−` / `0` | Tamanho do texto |
