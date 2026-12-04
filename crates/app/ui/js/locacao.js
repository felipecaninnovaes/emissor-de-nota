// Nota de locação na tela Emitir (spec 0007): o imóvel (subitem 99.03) e os bens móveis (99.04).
// Qual bloco aparece vem do backend (`locacao` do serviço); as regras ficam em `Emissor::validar`.

import { $, $$, esc, estado, invoke, moeda, percentualTela, soDigitos, toast, valorDigitado, vazio } from "./util.js";
import { exigirDescricao, lerAjustes, novoAjuste } from "./imoveis.js";

/** Imóveis ativos da empresa, como `listar_imoveis` os devolve (com a cópia da nota, se houver). */
let imoveis = [];
/**
 * Imóvel de uma nota copiada, refeita ou substituída: entra no lugar do cadastro, com as unidades e
 * os ajustes que a nota levou (ADR 0019), mesmo que o cadastro tenha mudado ou saído.
 */
let copiaDaNota = null;
/** Cada carga da lista ganha um número; a resposta de uma carga mais antiga é ignorada. */
let geracao = 0;
/** Escolhe o tomador na tela Emitir (passado por `ligarLocacao`, para não importar emitir.js). */
let escolherTomador = () => {};

export function ligarLocacao(aoEscolherTomador) {
  escolherTomador = aoEscolherTomador;
}

/** Mostra o bloco que o serviço pede (`servico.locacao`: "imovel", "bens_moveis" ou nada). */
export function mostrarLocacao(servico) {
  const tipo = servico?.locacao ?? null;
  $("#bloco-imovel").hidden = tipo !== "imovel";
  $("#bloco-bens-moveis").hidden = tipo !== "bens_moveis";
  if (tipo === "bens_moveis" && !$$("[data-bem]", $("#locacao-bens")).length) novoBem();
  // Recarrega a cada vez: o imóvel pode ter sido cadastrado ou mudado na tela Imóveis.
  if (tipo === "imovel") carregarImoveis().catch((e) => toast(String(e), true));
}

/** Volta os blocos ao estado inicial (outra empresa ou nota emitida). */
export function limparLocacao() {
  imoveis = [];
  copiaDaNota = null;
  geracao++;
  $("#locacao-imovel").innerHTML = "";
  for (const id of ["#locacao-desc-incond", "#locacao-desc-cond", "#locacao-vencimento"]) $(id).value = "";
  $("#locacao-imovel-ajuda").textContent = "";
  $("#locacao-unidades").replaceChildren();
  $("#locacao-bens").replaceChildren();
}

/** Carrega os imóveis; `escolher` (id) escolhe um e põe as unidades dele na tela. */
async function carregarImoveis(escolher = null) {
  const empresa = estado.empresa;
  if (!empresa) return;
  const minha = ++geracao;
  const lista = await invoke("listar_imoveis", { empresaId: empresa.id });
  if (minha !== geracao || estado.empresa?.id !== empresa.id) return;
  imoveis = comCopiaDaNota(lista);
  const sel = $("#locacao-imovel");
  const anterior = escolher ?? sel.value;
  const vazioTexto = imoveis.length ? "Escolha o imóvel" : 'Nenhum imóvel: cadastre em "Imóveis"';
  sel.innerHTML =
    `<option value="">${esc(vazioTexto)}</option>` +
    imoveis.map((i) => `<option value="${i.id}">${esc(i.descricao)}</option>`).join("");
  if (imoveis.some((i) => String(i.id) === anterior)) {
    sel.value = anterior;
    if (escolher != null) aplicarImovel(imovelEscolhido());
    else descreverImovel(imovelEscolhido());
  } else {
    aplicarImovel(null);
  }
}

/** A lista do cadastro com a cópia da nota no lugar do imóvel de origem (ou no topo, se ele saiu). */
function comCopiaDaNota(lista) {
  const c = copiaDaNota;
  if (!c) return lista;
  const origem = lista.find((i) => i.id === c.id_cadastro);
  const daNota = {
    ...origem,
    id: c.id_cadastro ?? "nota",
    descricao: origem ? `${origem.descricao} (como na nota de origem)` : "Imóvel da nota de origem (fora do cadastro)",
    municipio: c.municipio,
    copropriedade: c.locacao.copropriedade,
    unidades: c.unidades,
  };
  return [daNota, ...lista.filter((i) => i !== origem)];
}

/**
 * Preenche os blocos com o que a nota de origem levou (copiar, refazer, substituir). Chamar depois
 * de escolher o serviço, que decide qual bloco aparece.
 */
export async function preencherLocacao(imovel, bens) {
  copiaDaNota = imovel ?? null;
  if (imovel && !$("#bloco-imovel").hidden) {
    const l = imovel.locacao;
    $("#locacao-desc-incond").value = moeda(l.desconto_incondicionado_total);
    $("#locacao-desc-cond").value = moeda(l.desconto_condicionado_total);
    $("#locacao-vencimento").value = l.vencimento_original ?? "";
    await carregarImoveis(String(imovel.id_cadastro ?? "nota"));
  }
  if (bens?.length && !$("#bloco-bens-moveis").hidden) {
    $("#locacao-bens").replaceChildren();
    for (const b of bens) novoBem(b);
  }
}

const imovelEscolhido = () => imoveis.find((i) => String(i.id) === $("#locacao-imovel").value) ?? null;

$("#locacao-imovel").addEventListener("change", () => {
  const im = imovelEscolhido();
  aplicarImovel(im);
  sugerirInquilino(im).catch((e) => toast(String(e), true));
});

function descreverImovel(im) {
  $("#locacao-imovel-ajuda").textContent = im
    ? `Parte do locador: ${percentualTela(im.copropriedade)}% · município ${im.municipio} · ${im.unidades.length} unidade(s)`
    : "";
}

/** Põe na tela as unidades do imóvel com os ajustes do cadastro (que valem só para esta nota se mudados). */
function aplicarImovel(im) {
  descreverImovel(im);
  const caixa = $("#locacao-unidades");
  caixa.replaceChildren();
  for (const [i, u] of (im?.unidades ?? []).entries()) {
    const bloco = $("#modelo-unidade-nota").content.firstElementChild.cloneNode(true);
    caixa.append(bloco);
    $("[data-titulo-unidade]", bloco).textContent = `Unidade ${i + 1} — ${identificacao(u)}`;
    for (const a of u.ajustes ?? []) novoAjuste(bloco, a);
  }
  numerarAjustes();
}

/** Sem tomador escolhido, o inquilino padrão do imóvel vira o tomador. */
async function sugerirInquilino(im) {
  if (!im?.inquilino || !im.inquilino_nome || estado.tomador) return;
  const achados = await invoke("buscar_tomadores", { empresaId: estado.empresa.id, termo: im.inquilino_nome });
  const t = achados.find((x) => x.pessoa_id === im.inquilino);
  if (t && !estado.tomador) escolherTomador(t);
}

function identificacao(u) {
  const e = u.identificacao.endereco;
  const id = e ? `${e.logradouro}, ${e.numero}${e.complemento ? " " + e.complemento : ""}` : `CIB ${u.identificacao.cib}`;
  return u.inscricao_imobiliaria ? `${id} (inscr. imob. ${u.inscricao_imobiliaria})` : id;
}

/** Ids e rótulos pela posição (`emitir-u1-a2-valor`), para os rótulos e o erro junto do campo. */
function nomear(raiz, prefixo) {
  for (const el of $$("[data-campo]", raiz)) el.id = `${prefixo}-${el.dataset.campo}`;
  for (const l of $$("[data-para]", raiz)) l.htmlFor = `${prefixo}-${l.dataset.para}`;
}

function numerarAjustes() {
  $$("[data-unidade]", $("#locacao-unidades")).forEach((bloco, i) => {
    $$("[data-ajuste]", bloco).forEach((linha, j) => {
      nomear(linha, `emitir-u${i + 1}-a${j + 1}`);
      $("[data-remover-ajuste]", linha).setAttribute("aria-label", `Remover ajuste ${j + 1} da unidade ${i + 1}`);
    });
  });
}

$("#locacao-unidades").addEventListener("click", (ev) => {
  const b = ev.target.closest("button");
  if (!b) return;
  const bloco = b.closest("[data-unidade]");
  if (b.matches("[data-adicionar-ajuste]")) {
    const linha = novoAjuste(bloco);
    numerarAjustes();
    $('[data-campo="tipo"]', linha).focus();
  } else if (b.matches("[data-remover-ajuste]")) {
    b.closest("[data-ajuste]").remove();
    numerarAjustes();
    $("[data-adicionar-ajuste]", bloco).focus();
  }
  // a revisão aberta deixa de valer (o formulário escuta input e change, não cliques)
  $("#locacao-unidades").dispatchEvent(new Event("change", { bubbles: true }));
});

$("#locacao-unidades").addEventListener("change", (ev) => {
  if (ev.target.dataset?.campo === "tipo") exigirDescricao(ev.target.closest("[data-ajuste]"));
});

// ---------------------------------------------------------------- bens móveis

function novoBem(b = null) {
  const linha = $("#modelo-bem-movel").content.firstElementChild.cloneNode(true);
  $("#locacao-bens").append(linha);
  if (b) {
    $('[data-campo="ncm"]', linha).value = b.ncm;
    $('[data-campo="descricao"]', linha).value = b.descricao;
    $('[data-campo="quantidade"]', linha).value = String(b.quantidade);
  }
  numerarBens();
  return linha;
}

function numerarBens() {
  const linhas = $$("[data-bem]", $("#locacao-bens"));
  linhas.forEach((linha, i) => {
    nomear(linha, `emitir-bem${i + 1}`);
    const remover = $("[data-remover-bem]", linha);
    remover.setAttribute("aria-label", `Remover bem ${i + 1}`);
    remover.disabled = linhas.length === 1;
  });
}

$("#locacao-adicionar-bem").addEventListener("click", () => {
  $('[data-campo="ncm"]', novoBem()).focus();
  $("#locacao-bens").dispatchEvent(new Event("change", { bubbles: true }));
});

$("#locacao-bens").addEventListener("click", (ev) => {
  const b = ev.target.closest("[data-remover-bem]");
  if (!b) return;
  b.closest("[data-bem]").remove();
  numerarBens();
  $("#locacao-adicionar-bem").focus();
  $("#locacao-bens").dispatchEvent(new Event("change", { bubbles: true }));
});

// ---------------------------------------------------------------- pedido e revisão

/**
 * `imovel` do pedido: a cópia do cadastro com os ajustes desta nota (ADR 0019), ou null se o
 * serviço não é 99.03. `valor` é o digitado, o total da operação; o backend calcula a parte do locador.
 */
export function imovelDigitado(valor) {
  if ($("#bloco-imovel").hidden) return null;
  const im = imovelEscolhido();
  if (!im) return null;
  const locacao = { copropriedade: im.copropriedade, total_operacao: valor };
  const incond = valorDigitado($("#locacao-desc-incond").value);
  const cond = valorDigitado($("#locacao-desc-cond").value);
  const vencimento = vazio($("#locacao-vencimento").value);
  if (incond) locacao.desconto_incondicionado_total = incond;
  if (cond) locacao.desconto_condicionado_total = cond;
  if (vencimento) locacao.vencimento_original = vencimento;
  const blocos = $$("[data-unidade]", $("#locacao-unidades"));
  return {
    id_cadastro: typeof im.id === "number" ? im.id : null,
    municipio: im.municipio,
    locacao,
    unidades: im.unidades.map((u, i) => ({ ...u, ajustes: lerAjustes(blocos[i]) })),
  };
}

/** `bens_moveis` do pedido (vazio se o serviço não é 99.04). */
export function bensDigitados() {
  if ($("#bloco-bens-moveis").hidden) return [];
  return $$("[data-bem]", $("#locacao-bens")).map((linha) => ({
    ncm: soDigitos($('[data-campo="ncm"]', linha).value),
    descricao: $('[data-campo="descricao"]', linha).value.trim(),
    quantidade: Number($('[data-campo="quantidade"]', linha).value.trim()),
  }));
}

/** Nome do tipo de ajuste, lido do próprio seletor (a lista não é repetida aqui). */
const nomeDoAjuste = (tipo) =>
  $("#modelo-ajuste-imovel").content.querySelector(`option[value="${tipo}"]`)?.textContent ?? tipo;

const reais = (v) => "R$ " + moeda(v);

/** Linhas da revisão com o imóvel (total, parte do locador, unidades e ajustes) ou os bens móveis. */
export function linhasDaLocacao(pedido, previa) {
  const linhas = [];
  const im = pedido.imovel;
  if (im) {
    const descricao = imoveis.find((i) => i.id === im.id_cadastro)?.descricao ?? "";
    linhas.push(["Imóvel", `${descricao} · município ${im.municipio}`]);
    const l = previa.locacao;
    if (l) {
      linhas.push(["Total da operação", reais(l.total_operacao)]);
      linhas.push(["Copropriedade do locador", `${percentualTela(l.copropriedade)}% (o valor da nota é esta parte)`]);
      if (l.desconto_incondicionado_total) linhas.push(["Desconto incond. total", reais(l.desconto_incondicionado_total)]);
      if (l.desconto_condicionado_total) linhas.push(["Desconto cond. total", reais(l.desconto_condicionado_total)]);
    }
    if (im.locacao.vencimento_original) {
      linhas.push(["Vencimento original", im.locacao.vencimento_original.split("-").reverse().join("/")]);
    }
    im.unidades.forEach((u, i) => {
      const ajustes = u.ajustes.map((a) => `${a.descricao ?? nomeDoAjuste(a.tipo)}: ${reais(String(a.valor).replace(",", "."))}`);
      linhas.push([`Unidade ${i + 1}`, `${identificacao(u)}${ajustes.length ? " · " + ajustes.join("; ") : ""}`]);
    });
  }
  const bens = pedido.bens_moveis ?? [];
  const mostrar = 10;
  bens.slice(0, mostrar).forEach((b, i) => linhas.push([`Bem ${i + 1}`, `NCM ${b.ncm} · ${b.quantidade} × ${b.descricao}`]));
  if (bens.length > mostrar) linhas.push(["Bens", `e mais ${bens.length - mostrar} (${bens.length} no total)`]);
  return linhas;
}
