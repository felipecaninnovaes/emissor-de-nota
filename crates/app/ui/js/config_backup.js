// Configurações → Backup: pasta do backup local, backup na nuvem e restauração.

import { $, $$, chamar, esc, invoke, mostrarErro, toast } from "./util.js";
import { confirmar, limparErro, limparErros, mostrarErros } from "./formularios.js";
import { rastrear } from "./alteracoes.js";
import { marcarSelo } from "./selos.js";

// Situação do backup (resumo no topo da seção e selo do submenu): atenção sem pasta salva ou com
// problema na nuvem configurada (inativa ou sem conexão).
let pastaBackupSalva = false;
let ultimoBackupLocal = null;
let situacaoNuvem = "não configurado.";
let problemaNaNuvem = false;

function atualizarSituacaoBackup() {
  marcarSelo("backup", pastaBackupSalva && !problemaNaNuvem ? "ok" : "atencao");
  $("[data-resumo-local]").textContent = !pastaBackupSalva
    ? "desligado (defina a pasta)."
    : ultimoBackupLocal
      ? `último em ${new Date(ultimoBackupLocal).toLocaleString("pt-BR")}.`
      : "ligado, nenhum backup feito ainda.";
  $("[data-resumo-nuvem]").textContent = situacaoNuvem;
}

/** Alteração não salva na pasta do backup. */
const rastreioBackup = rastrear({
  bloco: $("#pasta-backup").closest(".cartao"),
  ler: () => $("#pasta-backup").value,
  botao: $("#salvar-pasta-backup"),
  recarregar: () => carregarBackup(),
});

/** Situação do backup local; com a pasta alterada e não salva, o campo fica como está. */
export async function carregarBackup() {
  const b = await invoke("obter_backup");
  pastaBackupSalva = !!b.pasta?.trim();
  ultimoBackupLocal = b.ultimo;
  atualizarSituacaoBackup();
  if (!rastreioBackup.mudou()) {
    $("#pasta-backup").value = b.pasta;
    rastreioBackup.marcarSalvo();
  }
  $("#ultimo-backup").textContent = b.ultimo
    ? `Último backup: ${new Date(b.ultimo).toLocaleString("pt-BR")}.`
    : b.pasta
      ? "Nenhum backup feito ainda."
      : "Defina a pasta para ativar o backup automático.";
}

$("#salvar-pasta-backup").addEventListener("click", async () => {
  try {
    await chamar("definir_pasta_backup", { pasta: $("#pasta-backup").value });
    rastreioBackup.liberar();
    toast("Pasta do backup salva.");
    if ($("#pasta-backup").value.trim()) $("#aviso-backup")?.remove();
    await carregarBackup();
  } catch (e) {
    toast(String(e), true);
  }
});

$("#fazer-backup").addEventListener("click", async () => {
  const botao = $("#fazer-backup");
  botao.disabled = true;
  try {
    const nome = await chamar("fazer_backup");
    toast(`Backup gravado: ${nome}`);
    await carregarBackup();
  } catch (e) {
    toast(String(e), true);
  } finally {
    botao.disabled = false;
  }
});

// Backup na nuvem: endereço e token (cifrado no cofre) e situação da assinatura.
let nuvemUltimo = null;
/** Endereço e token salvos: só assim o diálogo de restauração oferece a nuvem. */
let nuvemConfigurada = false;

/** Alteração não salva no endereço ou no token da nuvem. */
const rastreioNuvem = rastrear({
  bloco: $("#form-nuvem"),
  ler: () => [$("#nuvem-endereco").value, $("#nuvem-token").value],
  botao: $("#salvar-nuvem"),
  recarregar: () => carregarNuvem(),
});

/** Endereço e situação da nuvem; com endereço ou token alterado e não salvo, os campos ficam como estão. */
export async function carregarNuvem() {
  const n = await invoke("obter_nuvem");
  if (!rastreioNuvem.mudou()) {
    $("#nuvem-endereco").value = n.endereco;
    $("#nuvem-token").value = "";
    $("[data-token-guardado]").hidden = !n.tem_token;
    rastreioNuvem.marcarSalvo();
  }
  nuvemUltimo = n.ultimo;
  nuvemConfigurada = !!(n.endereco && n.tem_token);
  mostrarSituacaoNuvem(null);
  if (nuvemConfigurada) {
    // Sem esperar: o servidor pode estar lento ou fora do ar, e a tela não fica presa.
    atualizarNuvem().catch((e) => mostrarSituacaoNuvem(null, String(e)));
  }
}

/** Situação da nuvem; `situacao` nula e sem erro: ainda sem resposta (ou nuvem não configurada). */
function mostrarSituacaoNuvem(situacao, erro) {
  problemaNaNuvem = !!erro || (!!situacao && !situacao.ativo);
  situacaoNuvem = !nuvemConfigurada
    ? "não configurado."
    : erro
      ? "sem conexão com o servidor."
      : situacao
        ? `assinatura ${situacao.ativo ? "ativa" : "inativa"}.`
        : "consultando o servidor...";
  atualizarSituacaoBackup();
  $("#nuvem-inativa").hidden = !situacao || situacao.ativo;
  const partes = [];
  if (situacao) partes.push(`Cliente: ${situacao.cliente}. Assinatura ${situacao.ativo ? "ativa" : "inativa"}.`);
  partes.push(nuvemUltimo ? `Último envio: ${new Date(nuvemUltimo).toLocaleString("pt-BR")}.` : "Nenhum backup enviado ainda.");
  if (erro) partes.push(erro);
  $("#nuvem-situacao").textContent = partes.join(" ");
}

async function atualizarNuvem() {
  const situacao = await invoke("testar_nuvem");
  mostrarSituacaoNuvem(situacao);
  return situacao;
}

/** Grava endereço e token (token vazio mantém o guardado); erro de validação fica junto do campo. */
async function salvarNuvem() {
  const endereco = $("#nuvem-endereco");
  const token = $("#nuvem-token");
  limparErro(endereco);
  limparErro(token);
  const erros = [];
  if (!endereco.value.trim()) erros.push({ el: endereco, msg: "Informe o endereço do servidor." });
  if (!token.value.trim() && $("[data-token-guardado]").hidden) erros.push({ el: token, msg: "Informe o token." });
  if (erros.length) {
    mostrarErros(erros);
    return false;
  }
  try {
    await chamar("salvar_nuvem", { endereco: endereco.value, token: token.value });
    rastreioNuvem.liberar();
  } catch (e) {
    mostrarErros([{ el: endereco, msg: String(e) }]);
    return false;
  }
  return true;
}

$("#salvar-nuvem").addEventListener("click", async () => {
  if (!(await salvarNuvem())) return;
  toast("Backup na nuvem salvo.");
  await carregarNuvem();
});

$("#testar-nuvem").addEventListener("click", async () => {
  if (!(await salvarNuvem())) return;
  const botao = $("#testar-nuvem");
  botao.disabled = true;
  try {
    await carregarNuvem();
    const situacao = await atualizarNuvem();
    toast(situacao.ativo ? "Conexão com o servidor de backup funcionando." : "Conectado, mas a assinatura está inativa.");
  } catch (e) {
    mostrarSituacaoNuvem(null, String(e));
    toast(String(e), true);
  } finally {
    botao.disabled = false;
  }
});

$("#enviar-nuvem").addEventListener("click", async () => {
  const botao = $("#enviar-nuvem");
  botao.disabled = true;
  botao.textContent = "Enviando...";
  try {
    const nome = await chamar("enviar_backup_nuvem");
    toast(`Backup enviado à nuvem: ${nome}`);
    await carregarNuvem();
  } catch (e) {
    toast(String(e), true);
  } finally {
    botao.disabled = false;
    botao.textContent = "Enviar agora";
  }
});

// ---------------------------------------------------------------- restaurar ou testar (diálogo em etapas)
// (1) origem, (2) arquivo ou backup da nuvem, (3) senha mestra, (4) ação. Os comandos e as
// confirmações são os de antes; a senha é apagada ao fechar o diálogo.

const dlgRestaurar = $("#dlg-restaurar");
const formRestaurar = $("#form-restaurar");
const ETAPAS = 4;
let etapa = 1;

const origem = () => $('[name="origem"]:checked', formRestaurar).value;
const backupNuvemEscolhido = () => $('[name="backup-nuvem"]:checked', formRestaurar);

function mostrarEtapa(n) {
  etapa = n;
  $("#erro-restaurar").hidden = true;
  for (const f of $$("[data-etapa]", formRestaurar)) f.hidden = Number(f.dataset.etapa) !== n;
  for (const el of $$("[data-origem]", formRestaurar)) el.hidden = el.dataset.origem !== origem();
  $("#restaurar-passo").textContent = `Etapa ${n} de ${ETAPAS}`;
  $("#restaurar-voltar").hidden = n === 1;
  $("#restaurar-continuar").hidden = n === ETAPAS;
  $("#restaurar-testar").hidden = n !== ETAPAS || origem() !== "arquivo";
  $("#restaurar-agora").hidden = n !== ETAPAS;
  const foco = {
    1: () => $('[name="origem"]:checked', formRestaurar),
    2: () => (origem() === "arquivo" ? $("#restaurar-arquivo") : (backupNuvemEscolhido() ?? $('[name="backup-nuvem"]', formRestaurar))),
    3: () => $("#restaurar-senha"),
    4: () => (origem() === "arquivo" ? $("#restaurar-testar") : $("#restaurar-agora")),
  }[n]();
  foco?.focus();
}

function tamanhoLegivel(bytes) {
  return bytes >= 1024 * 1024 ? `${(bytes / 1024 / 1024).toFixed(1)} MB` : `${Math.ceil(bytes / 1024)} KB`;
}

/** Lista do servidor para escolher um backup; falha fica na própria etapa. */
async function listarNuvem() {
  const corpo = $("#lista-nuvem");
  const situacao = $("#restaurar-nuvem-situacao");
  corpo.innerHTML = "";
  situacao.textContent = "Consultando o servidor...";
  try {
    const lista = await invoke("listar_backups_nuvem");
    situacao.textContent = lista.length ? "" : "Nenhum backup no servidor.";
    corpo.innerHTML = lista
      .map(
        (b) => `<tr><td><input type="radio" name="backup-nuvem" value="${b.id}" id="backup-nuvem-${b.id}"
            aria-label="${esc(b.nome)}"></td>
          <td><label for="backup-nuvem-${b.id}">${esc(new Date(b.criado_em).toLocaleString("pt-BR"))}</label></td>
          <td><code>${esc(b.nome)}</code></td><td class="num">${tamanhoLegivel(b.tamanho)}</td></tr>`,
      )
      .join("");
  } catch (e) {
    situacao.textContent = `Não foi possível listar os backups do servidor: ${e}`;
  }
}

// clicar na linha escolhe o backup
$("#lista-nuvem").addEventListener("click", (ev) => {
  const radio = ev.target.closest("tr")?.querySelector('[name="backup-nuvem"]');
  if (radio && ev.target !== radio) radio.checked = true;
});

$("#abrir-restaurar").addEventListener("click", () => {
  const nuvem = $('[name="origem"][value="nuvem"]', formRestaurar);
  nuvem.disabled = !nuvemConfigurada;
  $("#restaurar-sem-nuvem").hidden = nuvemConfigurada;
  if (!nuvemConfigurada) $('[name="origem"][value="arquivo"]', formRestaurar).checked = true;
  limparErros(formRestaurar);
  dlgRestaurar.showModal();
  mostrarEtapa(1);
});

// Ao fechar (Fechar, Esc ou depois de restaurar), a senha não fica na tela.
dlgRestaurar.addEventListener("close", () => {
  $("#restaurar-senha").value = "";
  limparErros(formRestaurar);
});

$("#restaurar-voltar").addEventListener("click", () => mostrarEtapa(etapa - 1));

/** Confere a etapa atual; devolve false e marca o erro junto do campo se falta algo. */
function etapaOk() {
  limparErros(formRestaurar);
  let erro = null;
  if (etapa === 2 && origem() === "arquivo" && !$("#restaurar-arquivo").value.trim()) {
    erro = { el: $("#restaurar-arquivo"), msg: "Escolha o arquivo de backup (.nfbk)." };
  } else if (etapa === 2 && origem() === "nuvem" && !backupNuvemEscolhido()) {
    const primeiro = $('[name="backup-nuvem"]', formRestaurar);
    if (!primeiro) {
      mostrarErro($("#erro-restaurar"), "Não há backup da nuvem para escolher.");
      return false;
    }
    erro = { el: primeiro, msg: "Escolha um backup da lista." };
  } else if (etapa === 3 && !$("#restaurar-senha").value) {
    erro = { el: $("#restaurar-senha"), msg: "Informe a senha mestra do backup." };
  }
  if (erro) mostrarErros([erro]);
  return !erro;
}

// Continuar (também o Enter, pelo envio do formulário); "Fechar" fecha.
formRestaurar.addEventListener("submit", async (ev) => {
  if (ev.submitter?.value !== "salvar") return;
  ev.preventDefault();
  if (etapa >= ETAPAS || !etapaOk()) return;
  if (etapa === 1 && origem() === "nuvem") {
    mostrarEtapa(2);
    await listarNuvem();
    if (etapa === 2) mostrarEtapa(2); // foco no primeiro backup da lista, se houver
    return;
  }
  mostrarEtapa(etapa + 1);
});

// O seletor só preenche o campo; quem confere é o comando.
$("#escolher-restaurar-arquivo").addEventListener("click", async () => {
  const campo = $("#restaurar-arquivo");
  try {
    const arquivo = await invoke("escolher_arquivo", {
      titulo: "Escolher backup",
      filtro: "Backup do emissor",
      extensoes: ["nfbk"],
      inicial: campo.value || $("#pasta-backup").value,
    });
    if (arquivo) {
      campo.value = arquivo;
      limparErro(campo);
    }
  } catch (e) {
    toast(String(e), true);
  }
});

/** Erro do comando: senha errada volta à etapa da senha, com o erro junto do campo; o resto fica no diálogo. */
function mostrarErroRestauracao(e) {
  const msg = String(e);
  if (/senha/i.test(msg)) {
    mostrarEtapa(3);
    mostrarErros([{ el: $("#restaurar-senha"), msg }]);
  } else {
    mostrarErro($("#erro-restaurar"), msg);
  }
}

// Testar: gera o banco num arquivo novo e confere a integridade, sem mexer no banco em uso.
$("#restaurar-testar").addEventListener("click", async () => {
  const botao = $("#restaurar-testar");
  const arquivo = $("#restaurar-arquivo").value;
  let destino;
  try {
    destino = await invoke("salvar_arquivo", {
      titulo: "Banco a gerar",
      filtro: "Banco do emissor",
      extensoes: ["db"],
      inicial: arquivo || $("#pasta-backup").value,
      nome: "emissor-restaurado.db",
    });
  } catch (e) {
    return mostrarErroRestauracao(e);
  }
  if (!destino) return; // seletor cancelado: nada muda
  botao.disabled = true;
  botao.textContent = "Testando...";
  $("#erro-restaurar").hidden = true;
  try {
    await chamar("restaurar_backup", { arquivo, senha: $("#restaurar-senha").value, destino });
    toast("Backup aberto e íntegro. O banco foi gerado no destino informado.");
  } catch (e) {
    mostrarErroRestauracao(e);
  } finally {
    botao.disabled = false;
    botao.textContent = "Testar";
  }
});

// Restauração de verdade: o banco do backup entra no lugar do atual (guardado ao lado) e o sistema reinicia.
$("#restaurar-agora").addEventListener("click", async () => {
  const daNuvem = origem() === "nuvem";
  const pergunta = daNuvem
    ? "Restaurar este backup da nuvem no lugar dos dados atuais?\n\n" +
      "O sistema baixa o backup, reinicia e passa a usar o banco dele: notas e cadastros feitos depois dele não estarão no sistema. " +
      "O banco atual fica guardado na pasta de dados do aplicativo.\n\n" +
      "Ao abrir de novo, use a senha mestra do backup e confira a numeração de cada empresa na Sefin antes de emitir."
    : "Restaurar este backup no lugar dos dados atuais?\n\n" +
      "O sistema reinicia e passa a usar o banco do backup: notas e cadastros feitos depois dele não estarão no sistema. " +
      "O banco atual fica guardado na pasta de dados do aplicativo.\n\n" +
      "Ao abrir de novo, use a senha mestra do backup e confira a numeração de cada empresa na Sefin antes de emitir.";
  if (!(await confirmar(pergunta, { ok: "Restaurar e reiniciar" }))) return;
  const botao = $("#restaurar-agora");
  botao.disabled = true;
  botao.textContent = "Restaurando...";
  $("#erro-restaurar").hidden = true;
  try {
    const senha = $("#restaurar-senha").value;
    if (daNuvem) await chamar("restaurar_da_nuvem", { id: Number(backupNuvemEscolhido().value), senha });
    else await chamar("restaurar_e_reiniciar", { arquivo: $("#restaurar-arquivo").value, senha });
  } catch (e) {
    mostrarErroRestauracao(e);
  } finally {
    // depois de restaurar o sistema reinicia; só chega aqui com erro ou antes de reiniciar
    botao.disabled = false;
    botao.textContent = "Restaurar e reiniciar";
  }
});
