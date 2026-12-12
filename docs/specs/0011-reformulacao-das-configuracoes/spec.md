# 0011 — Reformulação da tela de Configurações

- **Status:** implementada <!-- rascunho | aprovada | implementada | abandonada -->
- **Autor:** Felipe CN
- **Data:** 2026-12-12
- **ADRs relacionados:** [0001](../../decisoes/0001-interface-sem-bundler.md), [0017](../../decisoes/0017-backup-na-nuvem.md)

## Contexto e problema
A tela de Configurações (`crates/app/ui/index.html`, seção `data-tela="configuracoes"`) virou um rolo único de 14 cartões com o mesmo peso visual. O operador que só quer ajustar o e-mail ou o backup precisa passar por leiaute da DPS, diagnóstico e certificados.

Os problemas são três:

1. **Coisas que não são configuração estão misturadas com configuração.** "Envios sem resposta da Sefin" é uma pendência fiscal de todas as empresas e fica escondida aqui. "Certificados vencendo (60 dias)" repete o carimbo da lista de Empresas e o aviso da abertura. "Atalhos de teclado" e "Código-fonte" são material de referência.
2. **Cada cartão explica tudo em parágrafos.** As explicações longas (backup, E1235, log) ocupam mais espaço que os campos.
3. **O jeito de salvar muda de cartão para cartão.** Alguns seletores gravam na hora e cada formulário tem seu "Salvar". O cartão de backup tem dois campos de senha mestra (arquivo e nuvem) e campos soltos de arquivo e destino. A auditoria da UI (nov/2026) também registrou que a tela recarrega por cima do que não foi salvo: trocar de empresa ou voltar à tela apaga o que foi digitado.

## Objetivos
- Deixar em Configurações só o que é configuração, organizado em seções, uma por vez, com um submenu lateral que mostra a situação de cada uma.
- Levar as pendências para onde o operador as vê: os envios sem resposta para um aviso no topo, visível em todas as telas.
- Ter uma regra só para salvar e não perder o que foi digitado sem perguntar.
- Restaurar ou testar um backup, local ou da nuvem, por um único caminho, pedindo a senha mestra uma vez.

## Fora de escopo
- Comando Tauri novo ou mudança no backend. Os comandos atuais são reorganizados na interface, sem mudar a assinatura nem o comportamento.
- Testar a restauração de um backup da nuvem sem restaurar. Hoje só existe para arquivo (`restaurar_backup`); a nuvem continua só com "Restaurar e reiniciar".
- Mudar o limite do carimbo de certificado em Empresas ou o do aviso da abertura (continuam em 30 dias).
- Perguntar sobre alteração não salva ao fechar a janela ou ao bloquear o sistema.
- Testes automatizados de interface (não há infraestrutura de teste de JS no projeto).
- Mudar o conteúdo das configurações: campos, valores padrão, modelos de e-mail e textos de confirmação da restauração continuam os mesmos.

## Requisitos
| ID | Requisito | Prioridade |
|---|---|---|
| R1 | Configurações tem um submenu lateral com as seções **Geral**, **E-mail**, **Backup**, **Certificados**, **Avançado** e **Sobre**, nessa ordem. Só a seção escolhida aparece. A seção ativa fica marcada (`aria-current`) e, ao trocar, o foco vai para o título dela. | obrigatório |
| R2 | Conteúdo de cada seção: **Geral**: tamanho do texto, densidade, mês de referência sugerido e pasta das notas. **E-mail**: conexão SMTP, remetente, envio automático, teste, e os modelos em duas abas, "Nota emitida" (assunto e mensagem) e "Nota cancelada" (assunto e mensagem), com as variáveis de cada um. **Backup**: resumo da situação, backup local (pasta, "Fazer backup agora"), backup na nuvem (endereço, token, "Testar conexão", "Enviar agora", situação da assinatura) e o botão "Restaurar ou testar um backup…". **Certificados**: certificado do escritório (procuração), com o selo Experimental. **Avançado**: leiaute da DPS por ambiente e log detalhado. **Sobre**: versão e atualizações, diagnóstico, pasta de logs, botão "Atalhos de teclado" e código-fonte. | obrigatório |
| R3 | Cada item do submenu mostra um selo de situação, com texto acessível (não só cor ou ícone): **E-mail**: "não configurado" sem servidor SMTP salvo. **Backup**: atenção sem pasta de backup, ou com a nuvem configurada e assinatura inativa ou erro de conexão; ok com pasta definida e sem problema na nuvem. **Certificados**: atenção quando o certificado do escritório está vencido ou vence em até 30 dias. **Sobre**: destaque quando há atualização disponível. Os selos são atualizados ao abrir a tela e depois de salvar qualquer seção. | obrigatório |
| R4 | Configurações lembra a última seção aberta (preferência local, como a tela). Sem preferência, abre em Geral. | desejável |
| R5 | Há atalho para uma seção: `data-ir="configuracoes/<seção>"` abre a tela já na seção. O aviso "Backup desligado" leva a Backup. Os textos "configure em Configurações > E-mail das notas" (Notas, cancelamento, reenvio) passam a "Configurações > E-mail" e levam à seção E-mail. | obrigatório |
| R6 | Cada bloco mostra no máximo uma frase de ajuda. A explicação longa de hoje vai para um "Como funciona" recolhível (`details`) no próprio bloco. Nenhuma informação dos textos de ajuda atuais é perdida. | obrigatório |
| R7 | Regra de salvar: preferências simples (tamanho do texto, densidade, mês de referência, leiaute da DPS e log detalhado) gravam ao mudar, com uma confirmação discreta (toast), como hoje. Os formulários (pasta das notas, pasta do backup, nuvem e e-mail) têm um único botão "Salvar" cada, desabilitado enquanto nada mudou em relação ao que foi carregado. | obrigatório |
| R8 | Com alteração não salva num formulário, trocar de seção, de tela (menu, Alt+1…9, Ctrl+N, links `data-ir`) ou de empresa pergunta "Descartar as alterações?". Cancelar mantém a seção e o que foi digitado; confirmar descarta e segue. | obrigatório |
| R9 | Recarregar Configurações (troca de empresa, F5, voltar à tela) não sobrescreve um formulário com alteração não salva. | obrigatório |
| R10 | "Restaurar ou testar um backup…" abre um diálogo em etapas. (1) Origem: "Arquivo de backup (.nfbk)" ou "Backup na nuvem" (esta só com a nuvem configurada). (2) Escolha: o arquivo, pelo seletor; ou um backup da lista do servidor (data, nome, tamanho). (3) Senha mestra, num único campo. (4) Ação: para arquivo, "Testar" (pede o banco a gerar e chama `restaurar_backup`) e "Restaurar e reiniciar" (`restaurar_e_reiniciar`); para nuvem, só "Restaurar e reiniciar" (`restaurar_da_nuvem`). A restauração mantém a confirmação atual. A senha é apagada ao fechar o diálogo. A seção Backup deixa de ter campos de restauração, a lista da nuvem e o campo de senha. | obrigatório |
| R11 | "Envios sem resposta da Sefin" sai de Configurações. Com pelo menos uma DPS pendente (o resultado do comando `pendentes`, de todas as empresas), aparece no topo (`#alertas`) o aviso "N envio(s) sem resposta da Sefin" com o botão "Ver". "Ver" abre um diálogo com empresa, identificador da DPS, erro, e "Verificar" e "Encerrar sem verificar" em cada linha, com o mesmo comportamento de hoje. | obrigatório |
| R12 | O aviso de R11 é recalculado ao abrir ou destravar o sistema e depois de cada emissão, lote, planilha, recorrente, "Verificar" e "Encerrar sem verificar" (no diálogo ou em Notas). Ele some quando a lista fica vazia e mostra a contagem nova quando muda. | obrigatório |
| R13 | O cartão "Certificados vencendo (60 dias)" é removido. O carimbo em Empresas e o aviso na abertura continuam como estão. | obrigatório |
| R14 | A lista de atalhos sai de Configurações para um diálogo "Atalhos de teclado", aberto por F1 em qualquer tela (fora de diálogo aberto) e pelo botão em Sobre. O conteúdo da lista é o de hoje, com F1 acrescentado. | obrigatório |
| R15 | Em Sobre, o diagnóstico fica recolhido: "Copiar diagnóstico" copia sem mostrar o texto; "Ver diagnóstico" mostra o campo de texto. | desejável |
| R16 | Em janela estreita (quando o menu principal recolhe sozinho), o submenu passa para cima do conteúdo, numa linha que quebra, sem rolagem horizontal. | desejável |

## Critérios de aceite
Não há teste automatizado de interface no projeto. Cada critério vira um passo de um roteiro manual, conferido com `just run` (ou no navegador de preview). `just check` continua obrigatório.

- **CA1 (R1, R2)**: Dado Configurações aberta, quando o operador clica em cada item do submenu, então só aquela seção aparece, o item fica marcado e o foco vai para o título. Cada campo e botão da tela atual está em uma das seis seções, menos o que R11, R13 e R14 tiram.
- **CA2 (R3)**: Dado o e-mail sem servidor salvo, quando a tela abre, então o item E-mail mostra "não configurado". Salvo o servidor, o selo some sem reabrir a tela.
- **CA3 (R3)**: Dado a pasta de backup vazia, quando a tela abre, então Backup mostra o selo de atenção. Com pasta salva e nuvem não configurada, Backup mostra ok.
- **CA4 (R4)**: Dado o operador saindo de Configurações na seção Backup, quando volta à tela (mesmo depois de reabrir o app), então ela abre em Backup.
- **CA5 (R5)**: Dado o aviso "Backup desligado" no topo, quando o operador clica em "Configurar backup", então Configurações abre na seção Backup. Dado o e-mail não configurado, o texto da dica em Notas leva a Configurações > E-mail.
- **CA6 (R6)**: Dado cada bloco, então há no máximo uma frase de ajuda visível, e cada trecho dos textos de ajuda atuais aparece na frase ou no "Como funciona" do mesmo bloco.
- **CA7 (R7)**: Dado o formulário de e-mail recém-carregado, então "Salvar" está desabilitado. Ao mudar um campo, fica habilitado. Ao desfazer a mudança ou salvar, volta a ficar desabilitado.
- **CA8 (R7)**: Dado o tamanho do texto mudado em Geral, então a mudança vale na hora e aparece a confirmação, sem botão "Salvar".
- **CA9 (R8)**: Dado o assunto do e-mail alterado e não salvo, quando o operador clica em outra seção, em outra tela do menu ou usa Alt+1, então aparece "Descartar as alterações?". Cancelar mantém o texto digitado e a seção; confirmar segue e, ao voltar, o campo mostra o valor salvo.
- **CA10 (R9)**: Dado o endereço da nuvem alterado e não salvo, quando o operador troca de empresa e confirma o descarte, então a troca acontece. Se cancelar, a empresa não muda e o texto continua.
- **CA11 (R10)**: Dado um arquivo `.nfbk` válido, quando o operador percorre o diálogo (Arquivo → escolher → senha → Testar → banco a gerar), então aparece "Backup aberto e íntegro". Com a senha errada, o erro aparece junto do campo de senha e o diálogo continua aberto.
- **CA12 (R10)**: Dado a nuvem não configurada, quando o diálogo abre, então a origem "Backup na nuvem" está desabilitada, com a dica de configurar a nuvem. Com a nuvem configurada, a lista do servidor aparece na etapa 2 e só há "Restaurar e reiniciar".
- **CA13 (R10)**: Dado a senha digitada no diálogo, quando ele é fechado e reaberto, então o campo de senha está vazio.
- **CA14 (R11, R12)**: Dado uma DPS em situação `incerta`, quando o sistema abre, então o aviso "1 envio(s) sem resposta da Sefin" aparece em todas as telas. "Ver" lista a DPS, e "Verificar" com resposta definitiva faz o aviso sumir.
- **CA15 (R12)**: Dado nenhuma pendência, quando uma emissão termina com resposta incerta, então o aviso aparece sem reabrir o sistema. Dado uma pendência encerrada pela tela Notas, então o aviso some.
- **CA16 (R13)**: Dado Configurações, então não há mais lista de certificados vencendo. Em Empresas, o carimbo de até 30 dias continua.
- **CA17 (R14)**: Dado qualquer tela sem diálogo aberto, quando o operador aperta F1, então abre o diálogo de atalhos. Esc fecha. O botão "Atalhos de teclado" em Sobre abre o mesmo diálogo.
- **CA18 (R15)**: Dado Sobre aberta, então o texto do diagnóstico não aparece. "Copiar diagnóstico" copia o texto atualizado, e "Ver diagnóstico" o mostra.
- **CA19 (R16)**: Dado a janela estreitada até o menu principal recolher, então o submenu fica acima do conteúdo, sem rolagem horizontal, com zoom de 100% e de 150%.

## Casos de borda e erros
- **Validação em aba ou seção escondida:** `validarCampos` ignora campos sem caixa na tela (sem layout), o que inclui a aba de modelo não exibida e um `details` fechado. Ao salvar o e-mail, os campos das duas abas são validados; havendo erro na aba escondida, ela é mostrada e o erro fica junto do campo.
- **"Enviar teste" e "Testar conexão" com alteração:** salvam antes de testar, como hoje. Depois do teste o formulário fica sem alteração pendente.
- **Salvar falha (erro do comando):** o formulário continua com a alteração pendente e "Salvar" habilitado; o erro aparece junto do campo, como hoje.
- **Troca da pasta das notas com arquivos:** continua com as perguntas de mover ou não; cancelar nelas mantém a alteração pendente.
- **Atalho `data-ir` para seção inexistente:** abre Configurações na seção lembrada (ou Geral).
- **Servidor da nuvem fora do ar:** o selo de Backup fica em atenção com o erro na situação. A tela não espera a resposta para abrir (como hoje).
- **Pendências em empresa arquivada:** aparecem no aviso como hoje aparecem na lista (o nome da empresa vem da lista carregada; sem ele, "empresa N").
- **Falha ao consultar `pendentes`:** o aviso não aparece e a falha não bloqueia a abertura (como `certificados_vencendo` na abertura).
- **F1 com diálogo aberto:** não faz nada; o diálogo aberto continua.
- **Restaurar com o diálogo de etapas:** "Restaurar e reiniciar" reinicia o sistema. Erro antes de reiniciar mostra a mensagem e reabilita o botão.

## Invariantes (o que não pode mudar)
- Nenhum `#[tauri::command]` muda de assinatura ou de comportamento; nenhum novo é criado.
- Semântica do backup e da restauração: o banco atual guardado ao restaurar, os textos de confirmação e a exigência da senha mestra.
- Senha do e-mail e token da nuvem: campo vazio mantém o valor guardado, com a dica "Deixe em branco para manter".
- Fluxo da pasta das notas: o seletor só preenche o campo (cancelar não muda nada); a validação e a pergunta de mover arquivos acontecem ao salvar.
- O "Verificar" de uma pendência consulta a Sefin antes de qualquer reenvio ([docs/fiscal.md](../../fiscal.md)).
- O endereço do código-fonte continua como texto (`code`), sem link clicável: o app não tem plugin para abrir o navegador.
- Interface sem bundler ([ADR 0001](../../decisoes/0001-interface-sem-bundler.md)), sem estilo em linha, erros de validação junto do campo, chamadas pela função `chamar`.
- Avisos de "Backup desligado" e de certificados vencendo na abertura continuam.

## Restrições
- Só HTML, CSS e JS em `crates/app/ui/`, sem dependência nova.
- Acessível por teclado: submenu, abas dos modelos e etapas do diálogo navegáveis por Tab e Enter, com foco visível.
- Funciona com zoom de 90% a 150% e nas densidades confortável e compacta.
- Documentos donos atualizados: [docs/usuario.md](../../usuario.md) e [docs/configuracao.md](../../configuracao.md) (onde fica cada configuração) e [docs/nuvem.md](../../nuvem.md) (restaurar pela nuvem). Uma linha em `CHANGELOG.md` → `## Não publicado`.

## Questões em aberto
- [ ] Nenhuma no momento.

## Histórico de mudanças
| Data | Mudança | Motivo |
|---|---|---|
| 2026-12-12 | Rascunho | Entrevista sobre a tela de Configurações poluída |
| 2026-12-12 | Aprovada | Revisão do resumo pelo usuário |
| 2026-12-12 | Renumerada de 0010 para 0011 | O 0010 já estava em uso pela spec do DANFSe na main |
| 2026-12-12 | Implementada | T1–T8 concluídas; roteiro CA1–CA19 conferido e /review sem bloqueante pendente |
