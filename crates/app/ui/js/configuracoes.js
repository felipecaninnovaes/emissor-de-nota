// Configurações: seções (Geral, E-mail, Backup, Certificados, Avançado e Sobre), pasta das notas,
// leiaute, log, diagnóstico e certificado do escritório. E-mail e backup ficam em módulos próprios.

import { $, $$, chamar, copiarTexto, esc, estado, invoke, mesPadrao, toast } from "./util.js";
import { confirmar } from "./formularios.js";
import { aparencia } from "./preferencias.js";
import { gravarPreferencia, lerPreferencia } from "./navegacao.js";
import { importarCertificado } from "./empresas.js";
import { carregarEmail } from "./config_email.js";
import { liberarSaida, rastrear } from "./alteracoes.js";
import { marcarSelo } from "./selos.js";
import { carregarBackup, carregarNuvem } from "./config_backup.js";

// ---------------------------------------------------------------- seções e submenu

const SECOES = ["geral", "email", "backup", "certificados", "avancado", "sobre"];

/** Última seção aberta nesta máquina (Geral se não houver). */
function secaoLembrada() {
  const s = lerPreferencia("config-secao");
  return SECOES.includes(s) ? s : "geral";
}

/**
 * Mostra só a seção pedida e marca o item do submenu; seção desconhecida (ou nenhuma) abre a
 * lembrada. `focar` leva o foco ao título da seção (troca feita pelo operador).
 */
export function mostrarSecao(secao, focar = false) {
  if (!SECOES.includes(secao)) secao = secaoLembrada();
  for (const b of $$(".config-menu [data-secao]")) {
    if (b.dataset.secao === secao) b.setAttribute("aria-current", "true");
    else b.removeAttribute("aria-current");
  }
  for (const p of $$("[data-secao-painel]")) p.hidden = p.dataset.secaoPainel !== secao;
  gravarPreferencia("config-secao", secao);
  if (focar) $(`[data-secao-painel="${secao}"] .titulo-secao`).focus();
}

/** Seção visível de Configurações. */
export const secaoAtual = () => $(".config-menu [aria-current]")?.dataset.secao;

// Trocar de seção com alteração não salva pergunta antes de descartar.
for (const b of $$(".config-menu [data-secao]")) {
  b.addEventListener("click", async () => {
    if (b.dataset.secao !== secaoAtual() && !(await liberarSaida())) return;
    mostrarSecao(b.dataset.secao, true);
  });
}

// ---------------------------------------------------------------- carga da tela

export async function carregarConfiguracoes() {
  $("#ap-zoom").value = aparencia.zoom;
  $("#ap-densidade").value = aparencia.densidade;
  $("#cfg-mes-padrao").value = estado.mesPadrao;
  await carregarPastaSaida();
  await carregarBackup();
  await carregarNuvem();
  await carregarLeiautes();
  await carregarDiagnostico();
  await carregarEmail();
  await carregarCertificadoEscritorio();
}

/** Cartão do certificado do escritório (spec 0005): titular, documento, validade e quem o usa. */
async function carregarCertificadoEscritorio() {
  const c = await chamar("obter_certificado_escritorio");
  marcarSelo("certificados", c && c.dias_para_vencer <= 30 ? "atencao" : null);
  const quadro = $("#cert-escritorio");
  $("#importar-cert-escritorio").textContent = c ? "Trocar" : "Importar";
  $("#remover-cert-escritorio").hidden = !c;
  if (!c) {
    quadro.textContent = "Nenhum certificado do escritório cadastrado.";
    return;
  }
  const situacao = c.dias_para_vencer < 0 ? " — vencido" : c.dias_para_vencer <= 30 ? ` — vence em ${c.dias_para_vencer} dia(s)` : "";
  const uso = c.empresas.length
    ? `Usado por ${c.empresas.length} empresa(s): ${c.empresas.join(", ")}.`
    : "Nenhuma empresa o usa ainda.";
  quadro.innerHTML = `<strong>${esc(c.titular)}</strong>${c.documento ? ` (${esc(c.documento)})` : ""}${c.e_cpf ? " · e-CPF" : ""},
    válido até <span class="dado">${esc(c.valido_ate)}</span>${esc(situacao)}. ${esc(uso)}`;
}

$("#importar-cert-escritorio").addEventListener("click", () => importarCertificado(null, carregarCertificadoEscritorio));

$("#remover-cert-escritorio").addEventListener("click", async () => {
  if (!(await confirmar("Remover o certificado do escritório? Ele deixa de poder ser usado pelas empresas."))) return;
  try {
    await chamar("remover_certificado_escritorio");
    toast("Certificado do escritório removido.");
    await carregarCertificadoEscritorio();
  } catch (e) {
    toast(String(e), true);
  }
});

$("#cfg-mes-padrao").addEventListener("change", async (ev) => {
  try {
    await chamar("definir_mes_padrao", { mes: ev.target.value });
    estado.mesPadrao = ev.target.value;
    // a nota em revisão continua com o mês dela; as próximas usam o novo padrão
    if ($("#revisao").hidden) $("#mes-ref").value = mesPadrao();
    toast(ev.target.value === "anterior" ? "As notas passam a sugerir o mês anterior." : "As notas passam a sugerir o mês atual.");
  } catch (e) {
    ev.target.value = estado.mesPadrao;
    toast(String(e), true);
  }
});

/** Alteração não salva na pasta das notas. */
const rastreioPasta = rastrear({
  bloco: $("#pasta-saida").closest(".cartao"),
  ler: () => $("#pasta-saida").value,
  botao: $("#salvar-pasta"),
  recarregar: () => carregarPastaSaida(),
});

async function carregarPastaSaida() {
  const pasta = await invoke("obter_pasta");
  if (rastreioPasta.mudou()) return;
  $("#pasta-saida").value = pasta;
  rastreioPasta.marcarSalvo();
}

// "Escolher pasta…": o seletor só preenche o campo (cancelar não muda nada); salvar valida como antes.
document.querySelectorAll("[data-escolher]").forEach((botao) => {
  botao.addEventListener("click", async () => {
    const campo = $(botao.dataset.escolher);
    try {
      const pasta = await invoke("escolher_pasta", { inicial: campo.value });
      if (pasta) {
        campo.value = pasta;
        // valor posto por código não gera `input`: avisa o rastreio de alteração
        campo.dispatchEvent(new Event("input", { bubbles: true }));
      }
    } catch (e) {
      toast(String(e), true);
    }
  });
});

// Trocar a pasta sem levar os arquivos faz as notas já emitidas deixarem de abrir pelo
// aplicativo (o caminho de cada nota é montado a partir da pasta): por isso a pergunta.
$("#salvar-pasta").addEventListener("click", async () => {
  const botao = $("#salvar-pasta");
  const pasta = $("#pasta-saida").value.trim();
  try {
    const { atual, arquivos } = await chamar("conferir_pasta", { pasta });
    let migrar = false;
    if (arquivos > 0) {
      migrar = await confirmar(
        `A pasta atual (${atual}) tem ${arquivos} arquivo(s). Mover para a pasta nova? ` +
          "Sem mover, as notas já emitidas deixam de abrir pelo aplicativo.",
        { ok: "Mover os arquivos", cancelar: "Não mover" },
      );
      if (
        !migrar &&
        !(await confirmar("Trocar a pasta sem mover os arquivos? Eles continuam na pasta atual.", {
          ok: "Trocar sem mover",
          cancelar: "Cancelar",
        }))
      ) {
        return;
      }
    }
    botao.disabled = true;
    botao.textContent = migrar ? "Movendo..." : "Salvando...";
    const r = await chamar("definir_pasta", { pasta, migrar });
    if (r.conflitos.length) {
      toast(
        `Pasta salva; ${r.movidos} arquivo(s) movido(s). ${r.conflitos.length} ficaram na pasta antiga porque a nova ` +
          `já tem arquivo diferente com o mesmo nome: ${r.conflitos.join(", ")}`,
        true,
      );
    } else {
      toast(migrar ? `Pasta salva; ${r.movidos} arquivo(s) movido(s).` : "Pasta salva.");
    }
    rastreioPasta.liberar();
    await carregarPastaSaida();
  } catch (e) {
    toast(String(e), true);
  } finally {
    botao.textContent = "Salvar";
    rastreioPasta.atualizar();
  }
});

// Leiaute da DPS por ambiente: grava ao trocar o seletor.
async function carregarLeiautes() {
  const l = await invoke("obter_leiautes");
  $("#leiaute-restrita").value = l.restrita;
  $("#leiaute-producao").value = l.producao;
}

for (const campo of document.querySelectorAll("[data-leiaute]")) {
  campo.addEventListener("change", async () => {
    try {
      await chamar("definir_leiaute", { ambiente: campo.dataset.leiaute, leiaute: campo.value });
      toast("Leiaute salvo.");
    } catch (e) {
      toast(String(e), true);
      carregarLeiautes();
    }
  });
}

// Diagnóstico e log.
let textoDiagnostico = "";

async function carregarDiagnostico() {
  const d = await invoke("obter_diagnostico");
  textoDiagnostico = d.texto;
  $("#texto-diagnostico").value = d.texto;
  $("#log-detalhado").checked = d.detalhado;
}

// O texto fica recolhido: "Copiar diagnóstico" copia sem mostrar; "Ver diagnóstico" mostra.
$("#ver-diagnostico").addEventListener("click", (ev) => {
  const bloco = $("#bloco-diagnostico");
  bloco.hidden = !bloco.hidden;
  ev.currentTarget.setAttribute("aria-expanded", String(!bloco.hidden));
  ev.currentTarget.textContent = bloco.hidden ? "Ver diagnóstico" : "Ocultar diagnóstico";
});

$("#atualizar-diagnostico").addEventListener("click", () => carregarDiagnostico().catch((e) => toast(String(e), true)));

$("#copiar-diagnostico").addEventListener("click", async () => {
  try {
    await carregarDiagnostico();
    await copiarTexto(textoDiagnostico);
    toast("Diagnóstico copiado.");
  } catch (e) {
    toast(String(e), true);
  }
});

$("#abrir-logs").addEventListener("click", async () => {
  try {
    await chamar("abrir_pasta_logs");
  } catch (e) {
    toast(String(e), true);
  }
});

$("#log-detalhado").addEventListener("change", async (ev) => {
  try {
    await chamar("definir_log_detalhado", { ligado: ev.target.checked });
    toast(ev.target.checked ? "Log detalhado ligado." : "Log detalhado desligado.");
  } catch (e) {
    toast(String(e), true);
    ev.target.checked = !ev.target.checked;
  }
});

$("#abrir-pasta").addEventListener("click", async () => {
  try {
    await invoke("abrir_arquivo", { caminho: $("#pasta-saida").value });
  } catch (e) {
    toast(String(e), true);
  }
});
