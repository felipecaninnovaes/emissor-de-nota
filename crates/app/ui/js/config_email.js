// Configurações → E-mail: conta SMTP que envia as notas, envio automático, teste e modelos.

import { $, chamar, invoke, toast, vazio } from "./util.js";
import { lerForm, limparErro, limparErros, mostrarErros, preencherForm, validarCampos } from "./formularios.js";

export async function carregarEmail() {
  const { config, tem_senha } = await invoke("obter_email");
  const form = $("#form-email");
  preencherForm(form, { ...config, senha: "", usuario: config.usuario ?? "", nome_remetente: config.nome_remetente ?? "" });
  $("[data-senha-guardada]", form).hidden = !tem_senha;
}

$("#form-email").addEventListener("submit", (ev) => ev.preventDefault());

$("#form-email").elements.seguranca.addEventListener("change", (ev) => {
  const porta = $("#form-email").elements.porta;
  porta.value = { start_tls: 587, ssl: 465, nenhuma: 25 }[ev.target.value] ?? porta.value;
});

function lerConfigEmail() {
  const d = lerForm($("#form-email"));
  return {
    config: {
      servidor: d.servidor.trim(),
      porta: Number(d.porta),
      seguranca: d.seguranca,
      usuario: vazio(d.usuario),
      remetente: d.remetente.trim(),
      nome_remetente: vazio(d.nome_remetente),
      assunto: d.assunto,
      corpo: d.corpo,
      enviar_ao_emitir: d.enviar_ao_emitir,
      assunto_cancelamento: d.assunto_cancelamento,
      corpo_cancelamento: d.corpo_cancelamento,
    },
    senha: d.senha || null,
  };
}

/** Confere os campos do e-mail (e, no teste, o destinatário); devolve false e marca o erro se algo está errado. */
function emailConfigOk(...extras) {
  const form = $("#form-email");
  limparErros(form);
  for (const el of extras) limparErro(el);
  const erros = [...validarCampos(form), ...extras.flatMap((el) => validarCampos(el.parentElement).filter((e) => e.el === el))];
  if (erros.length) mostrarErros(erros);
  return !erros.length;
}

$("#salvar-email").addEventListener("click", async () => {
  if (!emailConfigOk()) return;
  try {
    await chamar("salvar_email", lerConfigEmail());
    toast("Configuração de e-mail salva.");
    await carregarEmail();
  } catch (e) {
    toast(String(e), true);
  }
});

$("#testar-email").addEventListener("click", async () => {
  if (!emailConfigOk($("#email-teste"))) return;
  const para = $("#email-teste").value.trim();
  const botao = $("#testar-email");
  botao.disabled = true;
  botao.textContent = "Enviando...";
  try {
    // Salva antes, para testar exatamente o que está na tela.
    await chamar("salvar_email", lerConfigEmail());
    await chamar("testar_email", { para });
    toast(`Teste enviado para ${para}. Confira a caixa de entrada (e o spam).`);
    await carregarEmail();
  } catch (e) {
    toast(String(e), true);
  } finally {
    botao.disabled = false;
    botao.textContent = "Enviar teste";
  }
});
