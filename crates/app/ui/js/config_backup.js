// Configurações → Backup: pasta do backup local, backup na nuvem e restauração.

import { $, chamar, esc, invoke, toast } from "./util.js";
import { confirmar, limparErro, mostrarErros } from "./formularios.js";
import { rastrear } from "./alteracoes.js";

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

// Arquivo do backup e banco a gerar: o seletor só preenche o campo; quem confere é `restaurar_backup`.
$("#escolher-restaurar-arquivo").addEventListener("click", async () => {
  const campo = $("#restaurar-arquivo");
  try {
    const arquivo = await invoke("escolher_arquivo", {
      titulo: "Escolher backup",
      filtro: "Backup do emissor",
      extensoes: ["nfbk"],
      inicial: campo.value || $("#pasta-backup").value,
    });
    if (arquivo) campo.value = arquivo;
  } catch (e) {
    toast(String(e), true);
  }
});

$("#escolher-restaurar-destino").addEventListener("click", async () => {
  const campo = $("#restaurar-destino");
  try {
    const destino = await invoke("salvar_arquivo", {
      titulo: "Banco a gerar",
      filtro: "Banco do emissor",
      extensoes: ["db"],
      inicial: campo.value || $("#restaurar-arquivo").value || $("#pasta-backup").value,
      nome: "emissor-restaurado.db",
    });
    if (destino) campo.value = destino;
  } catch (e) {
    toast(String(e), true);
  }
});

$("#restaurar-backup").addEventListener("click", async () => {
  const botao = $("#restaurar-backup");
  botao.disabled = true;
  try {
    await chamar("restaurar_backup", {
      arquivo: $("#restaurar-arquivo").value,
      senha: $("#restaurar-senha").value,
      destino: $("#restaurar-destino").value,
    });
    $("#restaurar-senha").value = "";
    toast("Backup aberto e íntegro. O banco foi gerado no destino informado.");
  } catch (e) {
    toast(String(e), true);
  } finally {
    botao.disabled = false;
  }
});

// Restauração de verdade: o banco do backup entra no lugar do atual (guardado ao lado) e o sistema reinicia.
$("#restaurar-agora").addEventListener("click", async () => {
  const arquivo = $("#restaurar-arquivo");
  const senha = $("#restaurar-senha");
  limparErro(arquivo);
  limparErro(senha);
  const erros = [];
  if (!arquivo.value.trim()) erros.push({ el: arquivo, msg: "Escolha o arquivo de backup (.nfbk)." });
  if (!senha.value) erros.push({ el: senha, msg: "Informe a senha mestra do backup." });
  if (erros.length) return mostrarErros(erros);
  const pergunta =
    "Restaurar este backup no lugar dos dados atuais?\n\n" +
    "O sistema reinicia e passa a usar o banco do backup: notas e cadastros feitos depois dele não estarão no sistema. " +
    "O banco atual fica guardado na pasta de dados do aplicativo.\n\n" +
    "Ao abrir de novo, use a senha mestra do backup e confira a numeração de cada empresa na Sefin antes de emitir.";
  if (!(await confirmar(pergunta, { ok: "Restaurar e reiniciar" }))) return;
  const botao = $("#restaurar-agora");
  botao.disabled = true;
  botao.textContent = "Restaurando...";
  try {
    await chamar("restaurar_e_reiniciar", { arquivo: arquivo.value, senha: senha.value });
  } catch (e) {
    toast(String(e), true);
    botao.disabled = false;
    botao.textContent = "Restaurar backup…";
  }
});

// Backup na nuvem: endereço e token (cifrado no cofre), situação da assinatura e backups guardados no servidor.
let nuvemUltimo = null;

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
  mostrarSituacaoNuvem(null);
  if (n.endereco && n.tem_token) {
    // Sem esperar: o servidor pode estar lento ou fora do ar, e a tela não fica presa.
    atualizarNuvem().catch((e) => mostrarSituacaoNuvem(null, String(e)));
  } else {
    $("#lista-nuvem").innerHTML = "";
  }
}

function mostrarSituacaoNuvem(situacao, erro) {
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
  await listarNuvem();
  return situacao;
}

function tamanhoLegivel(bytes) {
  return bytes >= 1024 * 1024 ? `${(bytes / 1024 / 1024).toFixed(1)} MB` : `${Math.ceil(bytes / 1024)} KB`;
}

async function listarNuvem() {
  const lista = await invoke("listar_backups_nuvem");
  $("#lista-nuvem").innerHTML = lista.length
    ? lista
        .map(
          (b) => `<tr><td>${esc(new Date(b.criado_em).toLocaleString("pt-BR"))}</td><td><code>${esc(b.nome)}</code></td>
            <td class="num">${tamanhoLegivel(b.tamanho)}</td>
            <td><button class="botao pequeno perigo" data-restaurar-nuvem="${b.id}">Restaurar…</button></td></tr>`,
        )
        .join("")
    : `<tr><td class="vazio">Nenhum backup no servidor.</td></tr>`;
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

$("#listar-nuvem").addEventListener("click", async () => {
  try {
    await atualizarNuvem();
  } catch (e) {
    mostrarSituacaoNuvem(null, String(e));
    toast(String(e), true);
  }
});

// Restaurar da nuvem: baixa, confere e troca o banco como "Restaurar backup…" (o sistema reinicia).
$("#lista-nuvem").addEventListener("click", async (ev) => {
  const botao = ev.target.closest("[data-restaurar-nuvem]");
  if (!botao) return;
  const senha = $("#nuvem-senha");
  limparErro(senha);
  if (!senha.value) return mostrarErros([{ el: senha, msg: "Informe a senha mestra do backup." }]);
  const pergunta =
    "Restaurar este backup da nuvem no lugar dos dados atuais?\n\n" +
    "O sistema baixa o backup, reinicia e passa a usar o banco dele: notas e cadastros feitos depois dele não estarão no sistema. " +
    "O banco atual fica guardado na pasta de dados do aplicativo.\n\n" +
    "Ao abrir de novo, use a senha mestra do backup e confira a numeração de cada empresa na Sefin antes de emitir.";
  if (!(await confirmar(pergunta, { ok: "Restaurar e reiniciar" }))) return;
  botao.disabled = true;
  botao.textContent = "Restaurando...";
  try {
    await chamar("restaurar_da_nuvem", { id: Number(botao.dataset.restaurarNuvem), senha: senha.value });
  } catch (e) {
    toast(String(e), true);
    botao.disabled = false;
    botao.textContent = "Restaurar…";
  }
});
