// Configurações → E-mail: conta SMTP que envia as notas, envio automático, teste e modelos.

import { $, $$, chamar, invoke, toast, vazio } from "./util.js";
import { lerForm, limparErro, limparErros, mostrarErros, preencherForm, validarCampos } from "./formularios.js";
import { rastrear } from "./alteracoes.js";
import { marcarSelo } from "./selos.js";

/** Alteração não salva no formulário de e-mail (o campo do teste não conta: não é gravado). */
export const rastreioEmail = rastrear({
  bloco: $("#form-email"),
  ler: () => lerForm($("#form-email")),
  botao: $("#salvar-email"),
  recarregar: () => carregarEmail(),
});

/** Preenche o formulário com o que está salvo; com alteração não salva, deixa como está. */
export async function carregarEmail() {
  const { config, tem_senha } = await invoke("obter_email");
  marcarSelo("email", config.servidor?.trim() ? null : "nao-configurado");
  if (rastreioEmail.mudou()) return;
  const form = $("#form-email");
  preencherForm(form, { ...config, senha: "", usuario: config.usuario ?? "", nome_remetente: config.nome_remetente ?? "" });
  $("[data-senha-guardada]", form).hidden = !tem_senha;
  rastreioEmail.marcarSalvo();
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

// ---------------------------------------------------------------- abas dos modelos

const abas = () => $$('#form-email [role="tab"]');

/** Mostra a aba do modelo (`aba` é o botão); `focar` leva o foco a ela (troca pelo teclado). */
function mostrarAba(aba, focar = false) {
  for (const a of abas()) {
    const ativa = a === aba;
    a.setAttribute("aria-selected", String(ativa));
    a.tabIndex = ativa ? 0 : -1;
    $(`#${a.getAttribute("aria-controls")}`).hidden = !ativa;
  }
  if (focar) aba.focus();
}

for (const a of abas()) {
  a.addEventListener("click", () => mostrarAba(a));
  // setas, Home e End trocam de aba, como nas abas do sistema
  a.addEventListener("keydown", (ev) => {
    const lista = abas();
    const i = lista.indexOf(a);
    const destino = { ArrowRight: i + 1, ArrowLeft: i - 1, Home: 0, End: lista.length - 1 }[ev.key];
    if (destino === undefined) return;
    ev.preventDefault();
    mostrarAba(lista[(destino + lista.length) % lista.length], true);
  });
}

/**
 * Confere os campos do e-mail (e, no teste, o destinatário); devolve false e marca o erro se algo
 * está errado. `validarCampos` ignora campo escondido, então cada aba é mostrada para ser conferida;
 * com erro numa aba, ela fica visível, senão volta a que estava.
 */
function emailConfigOk(...extras) {
  const form = $("#form-email");
  const teste = $("#email-teste");
  limparErros(form);
  for (const el of extras) limparErro(el);
  const fora = validarCampos(form).filter((e) => !e.el.closest('[role="tabpanel"]') && e.el !== teste);
  const visivel = abas().find((a) => a.getAttribute("aria-selected") === "true");
  const nasAbas = [];
  for (const a of abas()) {
    mostrarAba(a);
    nasAbas.push(...validarCampos($(`#${a.getAttribute("aria-controls")}`)).map((e) => ({ ...e, aba: a })));
  }
  const abaComErro = nasAbas[0]?.aba;
  mostrarAba(abaComErro ?? visivel);
  const erros = [
    ...fora,
    ...nasAbas.filter((e) => e.aba === abaComErro),
    ...extras.flatMap((el) => validarCampos(el.parentElement).filter((e) => e.el === el)),
  ];
  if (erros.length) mostrarErros(erros);
  return !erros.length;
}

$("#salvar-email").addEventListener("click", async () => {
  if (!emailConfigOk()) return;
  try {
    await chamar("salvar_email", lerConfigEmail());
    rastreioEmail.liberar();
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
    // Relê já: o que foi salvo passa a ser a referência do rastreio e do selo, mesmo se o envio falhar.
    rastreioEmail.liberar();
    await carregarEmail();
    await chamar("testar_email", { para });
    toast(`Teste enviado para ${para}. Confira a caixa de entrada (e o spam).`);
  } catch (e) {
    toast(String(e), true);
  } finally {
    botao.disabled = false;
    botao.textContent = "Enviar teste";
  }
});
