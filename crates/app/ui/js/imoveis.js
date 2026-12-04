// Imóveis: cadastro dos imóveis do locador para a nota de locação (subitem 99.03).

import { $, $$, chamar, esc, estado, formatarDocumento, invoke, moeda, percentualTela, soDigitos, toast, valorDigitado, vazio } from "./util.js";
import { acoesLinha, linhaVazia } from "./tabela.js";
import { ErroCampo, FORMATOS, abrirDialogo, confirmar, preencherForm } from "./formularios.js";
import { descreverMunicipio, ligarBuscaTomador, ligarCampoMunicipio, mostrarTomadorEscolhido } from "./componentes.js";

/** Limite de unidades imobiliárias por imóvel (`gUnidImob`, R2). */
const MAX_UNIDADES = 99;

let imoveisCarregados = [];

export async function carregarImoveis() {
  const corpo = $("#lista-imoveis");
  if (!estado.empresa) {
    corpo.innerHTML = linhaVazia(6, "Nenhuma empresa selecionada.", { ir: "empresas", texto: "Cadastrar empresa" });
    return;
  }
  imoveisCarregados = await invoke("listar_imoveis", { empresaId: estado.empresa.id });
  corpo.innerHTML = imoveisCarregados.length
    ? imoveisCarregados
        .map(
          (im, i) => `<tr>
          <td title="${esc(im.descricao)}">${esc(im.descricao)}</td>
          <td class="dado sec-1">${esc(im.municipio)}</td>
          <td class="dado num">${esc(percentualTela(im.copropriedade))}%</td>
          <td class="dado num sec-2">${im.unidades.length}</td>
          <td class="sec-1" title="${esc(im.inquilino_nome ?? "")}">${esc(im.inquilino_nome ?? "")}</td>
          <td>${acoesLinha(
            [
              { acao: "editar", texto: "Editar" },
              { acao: "excluir", texto: "Excluir", perigo: true },
            ],
            i,
            im.descricao,
          )}</td>
        </tr>`,
        )
        .join("")
    : linhaVazia(6, "Nenhum imóvel cadastrado.", { clicar: "#novo-imovel", texto: "Novo imóvel" });
}

$("#lista-imoveis").addEventListener("click", async (ev) => {
  const b = ev.target.closest("button[data-acao]");
  if (!b) return;
  const im = imoveisCarregados[Number(b.dataset.i)];
  if (b.dataset.acao === "editar") return editarImovel(im);
  if (!(await confirmar(`Excluir o imóvel ${im.descricao}? As notas já emitidas não mudam.`, { ok: "Excluir" }))) return;
  try {
    await chamar("desativar_imovel", { empresaId: estado.empresa.id, id: im.id });
    toast("Imóvel excluído.");
    await carregarImoveis();
  } catch (e) {
    toast(String(e), true);
  }
});

$("#novo-imovel").addEventListener("click", () => editarImovel(null));

// ---------------------------------------------------------------- diálogo

const dlg = $("#dlg-imovel");
const form = $("form", dlg);
const caixaUnidades = $("#imovel-unidades");

ligarCampoMunicipio($("#imovel-municipio"), $("#imovel-municipio-nome"));

let inquilino = null; // { pessoa_id, nome } escolhido no diálogo

function escolherInquilino(t) {
  inquilino = t;
  mostrarTomadorEscolhido(
    {
      escolhido: $("[data-imovel-escolhido]", dlg),
      busca: $("[data-imovel-busca]", dlg),
      resultados: $("[data-imovel-resultados]", dlg),
      termo: $("[data-imovel-termo]", dlg),
      rotulo: $("[data-imovel-inquilino]", dlg),
    },
    t?.nome,
  );
}

ligarBuscaTomador($("[data-imovel-termo]", dlg), $("[data-imovel-resultados]", dlg), (t) =>
  escolherInquilino({ pessoa_id: t.pessoa_id, nome: `${t.tomador.nome} — ${formatarDocumento(t.tomador.documento)}` }),
);
$("[data-imovel-trocar]", dlg).addEventListener("click", () => escolherInquilino(null));

const campoDe = (raiz, c) => $(`[data-campo="${c}"]`, raiz);

/** Acrescenta uma unidade (vazia, por CIB, ou a `u` do cadastro). */
function novaUnidade(u = null) {
  const bloco = $("#modelo-unidade-imovel").content.firstElementChild.cloneNode(true);
  caixaUnidades.append(bloco);
  if (u) {
    campoDe(bloco, "inscricao").value = u.inscricao_imobiliaria ?? "";
    const e = u.identificacao.endereco;
    if (e) {
      campoDe(bloco, "identificacao").value = "endereco";
      campoDe(bloco, "cep").value = FORMATOS.cep.mascara(e.cep);
      campoDe(bloco, "logradouro").value = e.logradouro;
      campoDe(bloco, "numero").value = e.numero;
      campoDe(bloco, "complemento").value = e.complemento ?? "";
      campoDe(bloco, "bairro").value = e.bairro ?? "";
    } else {
      campoDe(bloco, "cib").value = u.identificacao.cib;
    }
    for (const a of u.ajustes ?? []) novoAjuste(bloco, a);
  }
  mostrarIdentificacao(bloco);
  return bloco;
}

/** Acrescenta um ajuste da base à unidade (`[data-ajustes]` de `bloco`); a tela Emitir também usa. */
export function novoAjuste(bloco, a = null) {
  const linha = $("#modelo-ajuste-imovel").content.firstElementChild.cloneNode(true);
  $("[data-ajustes]", bloco).append(linha);
  if (a) {
    campoDe(linha, "tipo").value = a.tipo;
    campoDe(linha, "descricao").value = a.descricao ?? "";
    campoDe(linha, "valor").value = moeda(a.valor);
  }
  exigirDescricao(linha);
  return linha;
}

/** CIB ou endereço: só os campos da escolha ficam à mostra (e são conferidos). */
function mostrarIdentificacao(bloco) {
  const escolha = campoDe(bloco, "identificacao").value;
  for (const el of $$("[data-so]", bloco)) el.hidden = el.dataset.so !== escolha;
}

/** O ajuste do tipo 99 (outros) exige a descrição. */
export function exigirDescricao(linha) {
  const outros = campoDe(linha, "tipo").value === "outros";
  const descricao = campoDe(linha, "descricao");
  descricao.required = outros;
  $('[data-para="descricao"]', linha).classList.toggle("obrigatorio", outros);
}

/**
 * Nomeia os campos pela posição (`u2_cib`, `u2_a1_valor`) depois de acrescentar ou remover, para o
 * erro do backend (`unidades[2].ajustes[1].valor: ...`) achar o campo.
 */
function numerar() {
  const blocos = $$("[data-unidade]", caixaUnidades);
  blocos.forEach((bloco, i) => {
    const k = i + 1;
    $("[data-titulo-unidade]", bloco).textContent = `Unidade ${k}`;
    const nomear = (raiz, prefixo) => {
      for (const el of $$("[data-campo]", raiz)) {
        if (raiz === bloco && el.closest("[data-ajuste]")) continue;
        el.name = `${prefixo}_${el.dataset.campo}`;
        el.id = `imovel-${prefixo}-${el.dataset.campo}`;
      }
      for (const l of $$("[data-para]", raiz)) {
        if (raiz === bloco && l.closest("[data-ajuste]")) continue;
        l.htmlFor = `imovel-${prefixo}-${l.dataset.para}`;
      }
    };
    nomear(bloco, `u${k}`);
    $$("[data-ajuste]", bloco).forEach((linha, j) => {
      nomear(linha, `u${k}_a${j + 1}`);
      $("[data-remover-ajuste]", linha).setAttribute("aria-label", `Remover ajuste ${j + 1} da unidade ${k}`);
    });
    const remover = $("[data-remover-unidade]", bloco);
    remover.setAttribute("aria-label", `Remover unidade ${k}`);
    remover.disabled = blocos.length === 1;
  });
  $("#imovel-adicionar-unidade").disabled = blocos.length >= MAX_UNIDADES;
}

$("#imovel-adicionar-unidade").addEventListener("click", () => {
  const bloco = novaUnidade();
  numerar();
  bloco.scrollIntoView({ block: "nearest" });
  campoDe(bloco, "inscricao").focus();
});

caixaUnidades.addEventListener("click", (ev) => {
  const b = ev.target.closest("button");
  if (!b) return;
  const bloco = b.closest("[data-unidade]");
  if (b.matches("[data-adicionar-ajuste]")) {
    const linha = novoAjuste(bloco);
    numerar();
    campoDe(linha, "tipo").focus();
  } else if (b.matches("[data-remover-ajuste]")) {
    b.closest("[data-ajuste]").remove();
    numerar();
    $("[data-adicionar-ajuste]", bloco).focus();
  } else if (b.matches("[data-remover-unidade]")) {
    bloco.remove();
    numerar();
    $("#imovel-adicionar-unidade").focus();
  }
});

caixaUnidades.addEventListener("change", (ev) => {
  const el = ev.target;
  if (el.dataset.campo === "identificacao") mostrarIdentificacao(el.closest("[data-unidade]"));
  if (el.dataset.campo === "tipo") exigirDescricao(el.closest("[data-ajuste]"));
});

/** Unidades do diálogo no formato de `UnidadeImobiliaria` (nfse-core). */
function lerUnidades() {
  return $$("[data-unidade]", caixaUnidades).map((bloco) => {
    const v = (c) => vazio(campoDe(bloco, c).value);
    const u = {};
    if (v("inscricao")) u.inscricao_imobiliaria = v("inscricao");
    if (v("identificacao") === "endereco") {
      const e = { cep: soDigitos(v("cep")), logradouro: v("logradouro") ?? "", numero: v("numero") ?? "" };
      if (v("complemento")) e.complemento = v("complemento");
      if (v("bairro")) e.bairro = v("bairro");
      u.identificacao = { endereco: e };
    } else {
      u.identificacao = { cib: v("cib") ?? "" };
    }
    u.ajustes = lerAjustes(bloco);
    return u;
  });
}

/** Ajustes da unidade `bloco` no formato de `AjusteBc` (nfse-core). */
export function lerAjustes(bloco) {
  return $$("[data-ajuste]", bloco).map((linha) => {
    const a = { tipo: campoDe(linha, "tipo").value, valor: valorDigitado(campoDe(linha, "valor").value) };
    const d = vazio(campoDe(linha, "descricao").value);
    if (d) a.descricao = d;
    return a;
  });
}

/** Caminho do erro do backend (`unidades[2].endereco.cep`) → nome do campo no diálogo. */
function nomeDoCampo(caminho) {
  if (["descricao", "municipio", "copropriedade"].includes(caminho)) return caminho;
  if (caminho === "inquilino") return "imovel-inquilino-termo";
  const u = /^unidades\[(\d+)\]\.(.+)$/.exec(caminho);
  if (!u) return null;
  const [, k, resto] = u;
  const a = /^ajustes\[(\d+)\](?:\.(descricao|valor))?$/.exec(resto);
  // `ajustes[N]` sem campo é o tipo 99 sem descrição
  if (a) return `u${k}_a${a[1]}_${a[2] ?? "descricao"}`;
  const campo = { inscricao_imobiliaria: "inscricao" }[resto] ?? resto.replace(/^endereco\./, "");
  return `u${k}_${campo}`;
}

/** Erro `campo: motivo` do backend → ErroCampo junto do campo, se ele está à mostra; senão, o erro como veio. */
function erroNoCampo(e) {
  const m = /^([\w.[\]]+): (.+)$/s.exec(String(e));
  const nome = m && nomeDoCampo(m[1]);
  const el = nome && form.elements[nome];
  if (!el || !el.getClientRects().length) return e;
  return new ErroCampo(nome, `${m[2].charAt(0).toUpperCase()}${m[2].slice(1)}.`);
}

/** Abre o diálogo do imóvel `im` (ou de um novo, com uma unidade). */
export function editarImovel(im) {
  if (!estado.empresa) return toast("Escolha a empresa.", true);
  const empresaId = estado.empresa.id;
  form.reset();
  caixaUnidades.replaceChildren();
  $("#titulo-dlg-imovel").textContent = im ? "Editar imóvel" : "Novo imóvel";
  preencherForm(form, {
    descricao: im?.descricao ?? "",
    copropriedade: percentualTela(im?.copropriedade ?? "100.00"),
    municipio: im?.municipio ?? "",
  });
  descreverMunicipio(form.elements.municipio);
  // Sem o nome, o inquilino deixou de ser tomador desta empresa: o imóvel volta sem ele.
  escolherInquilino(im?.inquilino && im.inquilino_nome ? { pessoa_id: im.inquilino, nome: im.inquilino_nome } : null);
  for (const u of im?.unidades?.length ? im.unidades : [null]) novaUnidade(u);
  numerar();
  abrirDialogo(dlg, $("#erro-imovel"), async (d) => {
    const imovel = {
      id: im?.id ?? null,
      descricao: d.descricao.trim(),
      municipio: soDigitos(d.municipio),
      copropriedade: d.copropriedade.trim().replace(",", "."),
      inquilino: inquilino?.pessoa_id ?? null,
      unidades: lerUnidades(),
    };
    try {
      await chamar("salvar_imovel", { empresaId, imovel });
    } catch (e) {
      throw erroNoCampo(e);
    }
    toast("Imóvel salvo.");
    return carregarImoveis;
  });
}
