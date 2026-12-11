// Receita Saúde (spec 0009): data do pagamento de uma nota e exportação do arquivo de lote do
// Carnê-Leão. As regras (o que entra, o formato e o nome dos arquivos) são do backend; aqui só
// a escolha do período e da pasta e a exibição da prévia.

import { $, $$, chamar, esc, estado, invoke, moeda, toast } from "./util.js";
import { ErroCampo, abrirDialogo, confirmar, lerForm } from "./formularios.js";

/** `AAAA-MM-DD` → `DD/MM/AAAA`. */
export const dataBr = (iso) => (iso ? iso.split("-").reverse().join("/") : "");

/** Empresas com a seção Receita Saúde no cadastro. */
export const empresasDeSaude = () => estado.empresas.filter((e) => e.receita_saude);

/** Erro `campo: motivo` do backend junto do campo do diálogo, se ele existe; senão, como veio. */
function noCampo(form, campos) {
  return (e) => {
    const msg = String(e);
    for (const [re, nome] of campos) {
      const m = re.exec(msg);
      if (m && form.elements[nome]) throw new ErroCampo(nome, m[1].charAt(0).toUpperCase() + m[1].slice(1));
    }
    throw e;
  };
}

// ---- data do pagamento de uma nota autorizada (R7)

/** Abre o diálogo da data do pagamento da nota `n`; `depois` recarrega a lista. */
export function editarDataPagamento(n, depois) {
  const dlg = $("#dlg-data-pagamento");
  const form = $("form", dlg);
  form.reset();
  $("#data-pagamento-nota-rotulo").textContent = `NFS-e ${n.numero_nfse ?? ""} — ${n.tomador ?? "sem tomador"}`;
  form.elements.data.value = n.data_pagamento ?? "";
  abrirDialogo(dlg, $("#erro-data-pagamento"), async (d) => {
    await chamar("definir_data_pagamento", { nfseId: n.nfse_id, data: d.data });
    toast(
      n.receita_saude_exportada_em
        ? "Data do pagamento alterada. A nota já foi exportada: corrija também o recibo no Carnê-Leão."
        : "Data do pagamento alterada.",
    );
    return depois;
  });
}

// ---- exportação (R8, R12 a R15)

const dlg = $("#dlg-receita-saude");
const form = $("form", dlg);
const caixaPrevia = $("#receita-saude-previa");
const botaoExportar = $("button[value='salvar']", form);

/**
 * A exportação só sai depois da prévia (R13): ela mostra as notas de fora e as exportadas e depois
 * canceladas, cujo recibo precisa ser excluído no Carnê-Leão. Mudar o formulário a invalida.
 */
let previaVista = false;

function invalidarPrevia() {
  previaVista = false;
  botaoExportar.disabled = true;
  caixaPrevia.replaceChildren();
}

const CAMPOS = [
  [/^pasta:\s*(.+)$/s, "pasta"],
  [/^(a pasta .+)$/s, "pasta"],
  [/^(a data inicial .+)$/s, "de"],
];

/** Os argumentos do comando a partir do formulário; sem empresa marcada, o erro fica no bloco. */
function argumentos(d) {
  const empresas = $$("#receita-saude-empresas input:checked").map((c) => Number(c.value));
  if (!empresas.length) throw "Marque ao menos uma empresa.";
  return { empresas, de: d.de, ate: d.ate, incluirExportadas: d.incluir_exportadas };
}

/** Uma lista de notas da prévia (NFS-e, data do pagamento, tomador, valor e, se houver, o motivo). */
function listaNotas(notas) {
  return `<ul>${notas
    .map(
      (n) =>
        `<li>NFS-e ${esc(n.numero ?? "—")} · ${esc(dataBr(n.data_pagamento))} · ${esc(n.tomador ?? "sem tomador")} · R$ ${esc(
          moeda(n.valor),
        )}${n.motivo ? `: ${esc(n.motivo)}` : ""}</li>`,
    )
    .join("")}</ul>`;
}

const bloco = (classe, titulo, corpo) => `<div class="aviso ${classe}"><div><b>${titulo}</b>${corpo}</div></div>`;

function desenharPrevia(previa) {
  caixaPrevia.innerHTML = previa
    .map((e) => {
      const partes = [`<h3>${esc(e.empresa)}</h3>`];
      partes.push(
        e.arquivos.length
          ? bloco(
              "ok",
              `${e.arquivos.length} arquivo(s)`,
              `<ul>${e.arquivos
                .map((a) => `<li><span class="dado">${esc(a.nome)}</span>: ${a.notas} nota(s), R$ ${esc(moeda(a.total))}</li>`)
                .join("")}</ul>`,
            )
          : `<p class="ajuda">Nenhuma nota para exportar no período.</p>`,
      );
      if (e.reexportadas.length) {
        partes.push(
          bloco(
            "atencao",
            `${e.reexportadas.length} nota(s) já exportada(s) entram de novo`,
            `<p>Se o arquivo anterior já foi importado, exclua esses recibos no Carnê-Leão antes, ou o rendimento fica em dobro.</p>${listaNotas(e.reexportadas)}`,
          ),
        );
      }
      if (e.cancelar_no_carne_leao.length) {
        partes.push(
          bloco(
            "erro",
            `${e.cancelar_no_carne_leao.length} nota(s) exportada(s) e depois cancelada(s) ou substituída(s)`,
            `<p>Exclua esses recibos no Carnê-Leão.</p>${listaNotas(e.cancelar_no_carne_leao)}`,
          ),
        );
      }
      if (e.de_fora.length) {
        partes.push(bloco("atencao", `${e.de_fora.length} nota(s) fora do arquivo`, listaNotas(e.de_fora)));
      }
      return partes.join("");
    })
    .join("");
}

$("#receita-saude-ver-previa").addEventListener("click", async () => {
  const erroEl = $("#erro-receita-saude");
  erroEl.hidden = true;
  const botao = $("#receita-saude-ver-previa");
  botao.disabled = true;
  try {
    const d = lerForm(form);
    if (!d.de || !d.ate) throw "Informe o período.";
    desenharPrevia(await chamar("previa_receita_saude", argumentos(d)));
    previaVista = true;
    botaoExportar.disabled = false;
  } catch (e) {
    invalidarPrevia();
    erroEl.textContent = String(e?.message ?? e);
    erroEl.hidden = false;
  } finally {
    botao.disabled = false;
  }
});

// A prévia mostrada deixa de valer quando o formulário muda.
for (const evento of ["input", "change"]) form.addEventListener(evento, invalidarPrevia);
$("#receita-saude-incluir").addEventListener("change", (ev) => {
  $("#receita-saude-aviso-incluir").hidden = !ev.target.checked;
});

/** Primeiro e último dia do mês `AAAA-MM`. */
function periodoDoMes(mes) {
  const [a, m] = mes.split("-").map(Number);
  const ultimo = new Date(a, m, 0).getDate();
  return [`${mes}-01`, `${mes}-${String(ultimo).padStart(2, "0")}`];
}

/** Abre o diálogo da exportação; `mes` (`AAAA-MM`) sugere o período; `depois` recarrega a lista. */
export async function abrirExportacao(mes, depois) {
  const saude = empresasDeSaude();
  if (!saude.length) return toast("Nenhuma empresa tem a seção Receita Saúde no cadastro.", true);
  form.reset();
  $("#receita-saude-aviso-incluir").hidden = true;
  const marcarSo = saude.some((e) => e.id === estado.empresa?.id) ? estado.empresa.id : null;
  $("#receita-saude-empresas").innerHTML = saude
    .map(
      (e) => `<label class="linha-check c6"><input type="checkbox" value="${e.id}" ${
        marcarSo === null || marcarSo === e.id ? "checked" : ""
      }> ${esc(e.nome)} — ${esc(e.cnpj_formatado)}</label>`,
    )
    .join("");
  const hoje = new Date();
  const atual = `${hoje.getFullYear()}-${String(hoje.getMonth() + 1).padStart(2, "0")}`;
  [form.elements.de.value, form.elements.ate.value] = periodoDoMes(mes || atual);
  try {
    form.elements.pasta.value = await invoke("obter_pasta");
  } catch {
    // Sem a pasta das notas, o campo fica vazio e o operador escolhe.
    form.elements.pasta.value = "";
  }
  invalidarPrevia();
  abrirDialogo(dlg, $("#erro-receita-saude"), async (d) => {
    // O Enter num campo também chega aqui, mesmo com o botão desabilitado; o abrirDialogo o
    // reabilita ao terminar, e ele volta a ficar desabilitado logo depois.
    if (!previaVista) {
      setTimeout(() => (botaoExportar.disabled = !previaVista));
      throw "Clique em Ver prévia e confira as notas antes de exportar.";
    }
    const args = { ...argumentos(d), pasta: d.pasta };
    const exportar = (sobrescrever) =>
      chamar("exportar_receita_saude", { ...args, sobrescrever }).catch(noCampo(form, CAMPOS));
    let r = await exportar(false);
    if (r.existentes.length) {
      const nomes = r.existentes.join(", ");
      if (!(await confirmar(`Já existe na pasta: ${nomes}. Substituir?`, { ok: "Substituir", cancelar: "Voltar" }))) {
        throw "Nada foi gravado.";
      }
      r = await exportar(true);
    }
    if (!r.arquivos.length) throw "Nenhuma nota para exportar no período. Veja a prévia.";
    toast(`${r.arquivos.length} arquivo(s) com ${r.notas} nota(s) gravado(s) em ${r.pasta}.`);
    return depois;
  });
}
