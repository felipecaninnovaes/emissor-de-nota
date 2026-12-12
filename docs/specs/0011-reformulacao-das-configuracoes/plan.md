# 0011 — Plano técnico

- **Spec:** [spec.md](spec.md)
- **Status:** aprovado <!-- rascunho | aprovado -->

## Abordagem
Só interface (`crates/app/ui/`): HTML, CSS e módulos ES, sem comando Tauri novo. A tela de Configurações continua sendo uma `section[data-tela="configuracoes"]`. Dentro dela, um submenu (`nav.config-menu`) com seis botões `data-secao` e seis painéis `[data-secao-painel]`, um visível por vez. O que não é configuração sai da tela antes da reorganização, para a reorganização mexer só no que fica.

**Pendências no topo (R11, R12).** O novo `js/pendencias.js` recebe `carregarPendentes` e o clique de "Verificar"/"Encerrar sem verificar" (hoje em `js/configuracoes.js:62-95`) e passa a desenhar `#aviso-pendencias` em `#alertas`, como `avisarBackup` (`js/trava.js:115`). O botão "Ver" abre um `<dialog id="dlg-pendencias">` com a tabela. `atualizarAvisoPendencias()` engole a falha do `pendentes` (`.catch(() => [])`, como `avisarVencimentos` em `js/trava.js:128`) e é chamada:
- em `entrar` (`js/trava.js:86`), que cobre a abertura e o destravar, porque o Bloquear recarrega a página;
- no evento `pendencias-verificadas` (`js/trava.js:79`), já que a consulta em segundo plano muda a lista;
- no `finally` da emissão (`js/emitir.js:660`) e depois do "Verificar" do cartão de resultado (`js/emitir.js:751`);
- no `finally` de `emitirTravando` (`js/lote.js:217`), que serve ao lote, às recorrentes e à planilha;
- depois de "Verificar" e "Encerrar" em Notas (`js/notas.js:237`, `:246`).

Quando a ação é feita pelo diálogo, `pendencias.js` dispara `document` → `pendencias-alteradas`, e `notas.js` recarrega a lista se Notas estiver visível. Assim `pendencias.js` não importa `notas.js` e o ciclo de import fica de fora.

**Atalhos (R14).** O `<dialog id="dlg-atalhos">` recebe a `dl.atalhos` atual (`index.html:494`) mais o F1. F1 abre o diálogo no `keydown` de `js/preferencias.js:31`, depois do `if (emDialogo) return`, então não faz nada com outro diálogo aberto. Esc fecha (é `dialog` nativo).

**Seções (R1, R2, R4, R5, R16).** `irPara(tela, focar)` (`js/navegacao.js:16`) passa a aceitar `"configuracoes/<seção>"`: separa a seção, grava `tela` só com a parte da tela (a lista `TELAS` em `js/trava.js:111` continua valendo) e chama `mostrarSecao(seção)`. `mostrarSecao` mostra um painel, marca `aria-current` no botão, grava `config-secao` com `gravarPreferencia` e põe o foco no `h2` do painel. Seção desconhecida cai na lembrada ou em Geral. O `data-ir` existente (`js/tabela.js:173`) já repassa o valor sem mudança. O aviso "Backup desligado" passa a `data-ir="configuracoes/backup"`. As dicas "Configurações > E-mail das notas" (`index.html:272, 1344, 1376`) passam a "Configurações > E-mail", com um link `data-ir="configuracoes/email"`; o clique fecha antes o diálogo em que o link estiver. Layout: grade de duas colunas (submenu + painel). Abaixo da mesma largura em que o menu principal recolhe (`#app.menu-recolhido`, `js/navegacao.js:48`), o submenu vira linha com `flex-wrap`.

**Módulos.** `js/configuracoes.js` tem 565 linhas e ficaria com mais coisa. Ele fica com as seções, os selos, Geral, Avançado, Certificados e Sobre. Os assuntos com formulário vão para `js/config_email.js` e `js/config_backup.js` (backup local, nuvem e o diálogo de restauração). O controle de alteração vai para um módulo pequeno, `js/alteracoes.js`, que importam `navegacao.js`, `preferencias.js`, `tabela.js` e os módulos de config, sem ciclo. Código de topo de módulo não usa `const`/`let` de outro módulo do ciclo existente (TDZ): os registros acontecem por chamada de função depois de abrir o cofre.

**Regra de salvar (R7, R8, R9).** `alteracoes.js` expõe:
- `rastrear({ ler, botao, recarregar })`: `ler()` devolve o objeto dos campos (o `lerForm` de `js/formularios.js:383` para o e-mail; os `value` dos campos para pasta, backup e nuvem). Guarda a fotografia ao carregar, liga `input`/`change` do bloco para habilitar ou desabilitar `botao` e devolve `{ marcarSalvo(), mudou() }`.
- `temAlteracao()`: algum formulário rastreado mudou.
- `liberarSaida()`: sem alteração, devolve `true`. Com alteração, pergunta `confirmar("Descartar as alterações?", { ok: "Descartar", cancelar: "Continuar editando" })` (`js/formularios.js:283`). Ao confirmar, roda `recarregar()` de cada formulário alterado e devolve `true`.

Pontos de saída que passam por `liberarSaida()`:
- clique no submenu;
- `nav button[data-tela]` (`js/navegacao.js:43`);
- Alt+1…9 e Ctrl+N (`js/preferencias.js:41`, `:51`);
- `data-ir` (`js/tabela.js:173`);
- troca de empresa (`js/navegacao.js:102`): ao cancelar, o `select` volta ao valor de `estado.empresa.id`.

R9: cada carregador (`carregarEmail`, `carregarBackup`, `carregarNuvem`, pasta das notas) não preenche um bloco com `mudou()` verdadeiro, então F5 e a recarga da troca de empresa não apagam o que foi digitado. Salvar com sucesso chama `marcarSalvo()`. Erro mantém a alteração. "Enviar teste" e "Testar conexão" salvam antes (como hoje) e marcam salvo. As preferências simples continuam gravando no `change`, com toast (`js/preferencias.js:150`, `js/configuracoes.js:104`, `:250`, `:292`).

**Abas dos modelos de e-mail (R2).** `role="tablist"` com dois `role="tab"` e dois `role="tabpanel"` dentro do mesmo `form#form-email`; o painel escondido usa `hidden`. `validarCampos` ignora campo escondido (`js/formularios.js:209`), por isso, ao salvar, `config_email.js` mostra uma aba por vez e valida as duas. Se houver erro na escondida, ela fica visível e o erro aparece junto do campo.

**Ajuda curta (R6).** Cada bloco fica com um `p.ajuda` de uma frase e um `<details class="como-funciona"><summary>Como funciona</summary>…</details>` com o resto do texto atual, sem cortar informação. O `details` só tem texto, então não interfere na validação.

**Restauração em diálogo (R10).** `<dialog id="dlg-restaurar" class="estreito">` com um formulário em quatro etapas, mostradas uma por vez com "Voltar"/"Continuar":
1. Origem (rádios "Arquivo de backup (.nfbk)" / "Backup na nuvem"). A da nuvem fica `disabled`, com a dica, sem endereço e token salvos (`obter_nuvem`).
2. Escolha: o arquivo, pelo `escolher_arquivo` atual (`js/configuracoes.js:338`), ou a lista do `listar_backups_nuvem` em rádios (data, nome, tamanho).
3. Senha mestra.
4. Botões: "Testar" (só para arquivo), que pede o destino com `salvar_arquivo` e chama `restaurar_backup`; e "Restaurar e reiniciar", com a mesma pergunta de hoje (`js/configuracoes.js:397`, `:542`), que chama `restaurar_e_reiniciar` ou `restaurar_da_nuvem`.

Erro do comando aparece junto do campo de senha quando o texto do erro diz "senha" (o `ErroCofre::SenhaIncorreta` vira "senha mestra incorreta"). Fora disso, aparece no `.erro` do diálogo, que continua aberto. No `close`, o diálogo limpa a senha e volta à etapa 1. Os campos `#restaurar-*`, `#nuvem-senha` e `#lista-nuvem` saem da seção Backup.

**Selos (R3).** Cada botão do submenu tem um `span.selo-secao` com texto ("não configurado", "atenção", "ok", "nova versão") e classe de cor, para o estado não depender só da cor. Na implementação, em vez de um `atualizarSelos()` central (que importaria todos os módulos de config), o módulo `js/selos.js` exporta `marcarSelo(secao, situacao)`, e cada carregador marca o selo da própria seção com o que acabou de ler. Como todo salvar recarrega a seção, isso cobre "ao abrir a tela e depois de salvar":
- e-mail: `config.servidor` vazio;
- backup: pasta, mais `mostrarSituacaoNuvem` com `ativo` ou erro, também quando a resposta assíncrona da nuvem chega depois;
- certificados: `dias_para_vencer <= 30`;
- sobre: `procurarAtualizacao` (`js/atualizacao.js`) marca o selo quando a resposta chega.

**Diagnóstico recolhido (R15).** `#texto-diagnostico` fica `hidden`. "Ver diagnóstico" o mostra (`aria-expanded`); "Copiar diagnóstico" continua chamando `carregarDiagnostico` e copiando, sem mostrar.

## Alternativas descartadas
| Alternativa | Por que não |
|---|---|
| Pendências numa seção de Configurações ou só em Notas | Ficariam escondidas, ou presas a uma empresa e um mês (decidido na spec) |
| Abas no topo ou blocos recolhíveis num rolo só | O usuário preferiu o submenu lateral (spec) |
| Detectar alteração com `MutationObserver` ou flag `dirty` em cada `input` | Desfazer a mudança não desabilitaria o "Salvar" (CA7); comparar a fotografia resolve, como em `abrirDialogo` (`js/formularios.js:318`) |
| Guarda dentro do próprio `irPara` | `irPara` é síncrono e também é chamado por recargas (F5, troca de empresa), que não devem perguntar (R9); a guarda fica nos pontos de entrada do operador |
| Diálogo de restauração com uma página por etapa em diálogos separados | Quatro diálogos para um fluxo; um formulário com etapas mantém a senha num lugar só e o Esc fecha tudo |
| Guardar a seção no banco | Preferência de máquina, como `tela` e `menu` (`gravarPreferencia`) |
| Testes de JS com `node --test` ou jsdom no projeto | Fora de escopo (spec); o jsdom fica só como smoke test no scratchpad, sem entrar no repositório |

## Mudanças
| Módulo / arquivo | Mudança | Requisitos |
|---|---|---|
| `crates/app/ui/js/pendencias.js` (novo) | aviso, diálogo e recálculo das pendências | R11, R12 |
| `crates/app/ui/js/alteracoes.js` (novo) | rastreio de alteração e `liberarSaida` | R7, R8, R9 |
| `crates/app/ui/js/config_email.js` (novo) | e-mail saído de `configuracoes.js`, abas, rastreio | R2, R7 |
| `crates/app/ui/js/config_backup.js` (novo) | backup local, nuvem, diálogo de restauração | R2, R7, R10 |
| `crates/app/ui/js/configuracoes.js` | seções, submenu, selos, Geral/Avançado/Certificados/Sobre, diagnóstico recolhido; sai vencimentos e pendências | R1–R4, R13, R15 |
| `crates/app/ui/js/navegacao.js` | `irPara("configuracoes/<seção>")`, guarda no menu e na troca de empresa | R5, R8 |
| `crates/app/ui/js/preferencias.js` | F1, guarda em Alt+N e Ctrl+N | R8, R14 |
| `crates/app/ui/js/tabela.js` | guarda no `data-ir` | R8 |
| `crates/app/ui/js/trava.js`, `emitir.js`, `lote.js`, `notas.js` | chamadas de `atualizarAvisoPendencias`; aviso de backup com seção | R5, R12 |
| `crates/app/ui/js/atualizacao.js`, `crates/app/ui/js/selos.js` (novo) | `marcarSelo` e o selo de Sobre ao procurar atualização | R3 |
| `crates/app/ui/index.html` | seção reorganizada; `dlg-pendencias`, `dlg-atalhos`, `dlg-restaurar`; textos de "Configurações > E-mail" | R1, R2, R5, R6, R10, R11, R14 |
| `crates/app/ui/app.js` | importa os módulos novos | — |
| `crates/app/ui/estilo.css` | submenu, selos, painel, abas, `.como-funciona`, linha estreita | R1, R3, R16 |
| `docs/usuario.md`, `docs/configuracao.md`, `docs/nuvem.md`, `CHANGELOG.md` | onde fica cada configuração; restaurar pela nuvem | Restrições |

## Contratos alterados
Nenhum comando, esquema ou formato muda. Preferências locais novas: `emissor.config-secao` (`localStorage`). A preferência `emissor.tela` continua só com o nome da tela.

## Estratégia de teste
Não há teste de JS no projeto (fora de escopo). Cada tarefa:
1. `just check` verde, como evidência de que o Rust e o restante não mudaram;
2. smoke test no scratchpad (jsdom carregando `index.html` + `app.js` com um `window.__TAURI__.core.invoke` falso). Ele pega erro de módulo e de TDZ, que derrubariam a interface inteira, e não entra no repositório;
3. o roteiro manual dos CA da tarefa, com `just run` (ou no navegador de preview com o mesmo `invoke` falso).

| Requisito / CA | Tipo de teste | Onde |
|---|---|---|
| R11, R12 / CA14, CA15 | manual + smoke (aviso some e aparece com `pendentes` falso) | T1 |
| R13 / CA16 | manual | T2 |
| R14 / CA17 | manual + smoke (F1 abre, com outro diálogo não) | T2 |
| R1, R2, R4, R5, R16 / CA1, CA4, CA5, CA19 | manual | T3 |
| R2 (abas), R6, R15 / CA6, CA18 | manual (CA6: conferência do texto antigo × novo no diff) | T4 |
| R7, R8, R9 / CA7–CA10 | manual + smoke (Salvar desabilitado e reabilitado) | T5 |
| R10 / CA11–CA13 | manual com um `.nfbk` de teste gerado na Homologação | T6 |
| R3 / CA2, CA3 | manual | T7 |

## Riscos e mitigação
- **Ciclo de import ou TDZ derruba a interface inteira.** Módulos novos só importam `util.js`, `formularios.js` e `alteracoes.js`; os registros ficam em funções. O smoke test em jsdom roda a cada tarefa.
- **Guarda esquecida num ponto de saída** (algum `irPara` direto disparado pelo operador). `trail grep "irPara("` lista todos; os de recarga ficam sem guarda de propósito, e os do operador passam por `liberarSaida`.
- **Validação da aba escondida** (`validarCampos` ignora campo sem caixa). Teste manual do caso de borda: erro na aba "Nota cancelada" com "Nota emitida" aberta.
- **Restauração** é a parte mais perigosa. Os comandos e textos de confirmação são os mesmos e a chamada só muda de lugar. O CA11 é testado com um backup de teste, nunca com o banco real.
- **Aviso de pendências duplicado** em `#alertas`: `atualizarAvisoPendencias` substitui o `#aviso-pendencias` existente em vez de acrescentar outro.

## Rollback
Só interface: reverter os commits da branch (ou instalar a versão anterior). Banco e configurações gravadas não mudam; a preferência `config-secao` é ignorada pela versão antiga.

## Decisões que viram ADR
- Nenhuma. A interface sem bundler ([ADR 0001](../../decisoes/0001-interface-sem-bundler.md)) continua valendo.
