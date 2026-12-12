# 0011 — Tarefas

Cada tarefa: um commit, `just check` verde ao terminar, e a prova pelo roteiro manual dos CA citados (`just run`), porque não há teste de JS no projeto. Antes de cada commit, o smoke test em jsdom no scratchpad (carrega `index.html` + `app.js` com `invoke` falso) tem de abrir sem erro de módulo. Toda tarefa visível para quem usa o app acrescenta ou completa a linha de `CHANGELOG.md` → `## Não publicado` e atualiza o documento dono no mesmo commit.

- [x] **T1** — Envios sem resposta da Sefin viram aviso no topo
  - Requisitos: R11, R12
  - Arquivos:
    - `crates/app/ui/js/pendencias.js` (novo: `atualizarAvisoPendencias`, diálogo, evento `pendencias-alteradas`);
    - `crates/app/ui/index.html` (`dlg-pendencias`; sai o cartão "Envios sem resposta da Sefin");
    - `crates/app/ui/js/configuracoes.js` (sai `carregarPendentes` e o clique);
    - `crates/app/ui/js/trava.js` (`entrar`, evento `pendencias-verificadas`);
    - `crates/app/ui/js/emitir.js`, `crates/app/ui/js/lote.js` (`emitirTravando`), `crates/app/ui/js/notas.js`;
    - `crates/app/ui/app.js`;
    - `docs/usuario.md`, `CHANGELOG.md`.
  - Teste: CA14, CA15; smoke com `pendentes` devolvendo 1 e depois 0 (aviso aparece e some, sem duplicar).
  - Verificar: `just check` e o roteiro CA14–CA15.

- [x] **T2** — Atalhos num diálogo (F1) e fim do cartão de certificados vencendo
  - Requisitos: R13, R14
  - Arquivos:
    - `crates/app/ui/index.html` (`dlg-atalhos` com a lista atual mais F1; saem os cartões "Atalhos de teclado" e "Certificados vencendo (60 dias)"; botão "Atalhos de teclado" provisório no cartão de Atualizações, que vai para Sobre na T3);
    - `crates/app/ui/js/preferencias.js` (F1 depois do `if (emDialogo) return`);
    - `crates/app/ui/js/configuracoes.js` (sai `certificados_vencendo`);
    - `docs/usuario.md`, `CHANGELOG.md`.
  - Teste: CA16, CA17.
  - Verificar: `just check` e o roteiro CA16–CA17.

- [x] **T3** — Seções com submenu lateral
  - Requisitos: R1, R2 (distribuição dos blocos), R4, R5, R16
  - Arquivos:
    - `crates/app/ui/index.html` (submenu, seis painéis com os blocos atuais; dicas "Configurações > E-mail" com `data-ir="configuracoes/email"`);
    - `crates/app/ui/js/configuracoes.js` (`mostrarSecao`, preferência `config-secao`);
    - `crates/app/ui/js/config_email.js`, `crates/app/ui/js/config_backup.js` (novos; código movido sem mudar comportamento);
    - `crates/app/ui/js/navegacao.js` (`irPara("configuracoes/<seção>")`);
    - `crates/app/ui/js/tabela.js` (o `data-ir` dentro de diálogo fecha o diálogo antes);
    - `crates/app/ui/js/trava.js` (aviso de backup → `configuracoes/backup`);
    - `crates/app/ui/estilo.css` (grade, submenu, linha que quebra em janela estreita);
    - `crates/app/ui/app.js`;
    - `docs/usuario.md`, `docs/configuracao.md`, `docs/nuvem.md` (onde fica cada configuração), `CHANGELOG.md`.
  - Teste: CA1, CA4, CA5, CA19 (zoom de 100% e 150%, densidade confortável e compacta).
  - Verificar: `just check` e o roteiro CA1, CA4, CA5, CA19.

- [x] **T4** — Ajuda curta, "Como funciona", abas dos modelos de e-mail e diagnóstico recolhido
  - Requisitos: R2 (abas), R6, R15
  - Arquivos:
    - `crates/app/ui/index.html` (uma frase por bloco mais `details.como-funciona`; `tablist` "Nota emitida" / "Nota cancelada"; `#texto-diagnostico` oculto e botão "Ver diagnóstico");
    - `crates/app/ui/js/config_email.js` (abas por teclado; ao salvar, valida as duas abas e mostra a que tem erro);
    - `crates/app/ui/js/configuracoes.js` ("Ver diagnóstico");
    - `crates/app/ui/estilo.css`, `CHANGELOG.md`.
  - Teste: CA6 (confere no diff que cada trecho de ajuda antigo está na frase ou no "Como funciona" do mesmo bloco); CA18; caso de borda da aba escondida (erro no assunto da nota cancelada com a outra aba aberta).
  - Verificar: `just check` e o roteiro CA6, CA18.

- [x] **T5** — Regra de salvar e pergunta antes de descartar
  - Requisitos: R7, R8, R9
  - Arquivos:
    - `crates/app/ui/js/alteracoes.js` (novo: `rastrear`, `temAlteracao`, `liberarSaida`);
    - `crates/app/ui/js/config_email.js`, `crates/app/ui/js/config_backup.js`, `crates/app/ui/js/configuracoes.js` (pasta das notas, pasta do backup, nuvem e e-mail rastreados; um "Salvar" por formulário; os carregadores não sobrescrevem um bloco alterado);
    - `crates/app/ui/js/navegacao.js` (menu e troca de empresa, que volta o `select` ao cancelar);
    - `crates/app/ui/js/preferencias.js` (Alt+1…9, Ctrl+N);
    - `crates/app/ui/js/tabela.js` (`data-ir`);
    - `crates/app/ui/index.html` (botões "Salvar" desabilitados de início);
    - `crates/app/ui/app.js`, `CHANGELOG.md`.
  - Teste: CA7, CA8, CA9, CA10; casos de borda "Enviar teste/Testar conexão com alteração", "Salvar falha" e "Troca da pasta das notas com arquivos" (cancelar mantém a alteração).
  - Verificar: `just check` e o roteiro CA7–CA10.

- [x] **T6** — Restaurar ou testar um backup num diálogo em etapas
  - Requisitos: R10
  - Arquivos:
    - `crates/app/ui/index.html` (`dlg-restaurar`; saem de Backup os campos de restauração, `#nuvem-senha` e `#lista-nuvem`; botão "Restaurar ou testar um backup…");
    - `crates/app/ui/js/config_backup.js` (etapas, origem da nuvem desabilitada sem configuração, senha limpa no `close`, erro de senha junto do campo);
    - `crates/app/ui/estilo.css`;
    - `docs/nuvem.md` (restaurar pela nuvem), `docs/usuario.md`, `CHANGELOG.md`.
  - Teste: CA11 (com um `.nfbk` de teste, nunca o banco real), CA12, CA13; caso de borda "erro antes de reiniciar reabilita o botão".
  - Verificar: `just check` e o roteiro CA11–CA13.

- [x] **T7** — Selos de situação no submenu
  - Requisitos: R3
  - Arquivos:
    - `crates/app/ui/js/configuracoes.js` (`atualizarSelos` ao carregar e depois de salvar);
    - `crates/app/ui/js/config_email.js`, `crates/app/ui/js/config_backup.js` (devolvem o que o selo precisa; a resposta assíncrona da nuvem atualiza o selo);
    - `crates/app/ui/js/atualizacao.js` (marca o selo de Sobre), `crates/app/ui/js/selos.js` (novo, `marcarSelo`);
    - `crates/app/ui/estilo.css` (`.selo-secao`, também em `forced-colors`), `CHANGELOG.md`.
  - Teste: CA2, CA3; caso de borda "servidor da nuvem fora do ar" (selo em atenção, a tela abre sem esperar).
  - Verificar: `just check` e o roteiro CA2–CA3.

- [x] **T8** — Fechamento da spec
  - Requisitos: todos (conferência)
  - Arquivos: `docs/specs/0011-reformulacao-das-configuracoes/spec.md` (status `implementada`), `docs/specs/README.md`, `docs/arquitetura.md` (só se a lista de módulos da UI estiver lá).
  - Teste: o roteiro CA1–CA19 inteiro mais uma vez, com `just run`; `/review`.
  - Verificar: `just check` e `trail check`.

## Notas de desvio
<!-- T#: o que mudou em relação ao plano e por quê -->
- T7: em vez de um `atualizarSelos()` central em `configuracoes.js`, o módulo `js/selos.js` expõe `marcarSelo()` e cada carregador marca a própria seção (todo salvar recarrega a seção). Assim os módulos de config não precisam importar `configuracoes.js`, o que criaria ciclo. Sem `atualizacaoDisponivel()`: `procurarAtualizacao` marca o selo de Sobre.
- T8: o roteiro final achou duas falhas, corrigidas: tamanho do texto e densidade sem confirmação (CA8), e linhas de botões rolando para o lado a 150% em janela estreita (CA19).
- T8 (/review): "Enviar teste" com falha deixava o rastreio do e-mail sem referência (corrigido: relê logo depois de salvar). Faltava o "resumo da situação" do R2 em Backup (acrescentado, `#resumo-backup`). Ficaram como sugestão, sem correção nesta spec: estado sem rastreio se a releitura local falhar depois de salvar; link `data-ir` clicado durante o cancelamento em lote navega só no fim; "Continuar" com a lista da nuvem ainda carregando; erro da restauração depois de fechar o diálogo com Esc durante o "Restaurando...".
