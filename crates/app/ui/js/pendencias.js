// Envios sem resposta da Sefin (DPS incerta ou em envio, de todas as empresas): aviso no topo de
// todas as telas e diálogo com a lista, onde cada envio é verificado ou encerrado (spec 0011).

import { $, chamar, esc, estado, invoke, toast } from "./util.js";
import { encerrarSemVerificar } from "./formularios.js";

let pendentes = [];

/**
 * Relê as pendências e redesenha o aviso (e o diálogo, se aberto). Roda ao abrir o sistema e
 * depois de cada emissão, verificação ou encerramento.
 */
export async function atualizarAvisoPendencias() {
  try {
    pendentes = await invoke("pendentes");
  } catch {
    // Falha na consulta não atrapalha quem chamou (a abertura, uma emissão): o aviso fica como
    // estava (na abertura, sem aviso).
    return;
  }
  desenharAviso();
  if ($("#dlg-pendencias").open) desenharLista();
}

function desenharAviso() {
  const atual = $("#aviso-pendencias");
  if (!pendentes.length) {
    atual?.remove();
    return;
  }
  const texto = `${pendentes.length} envio(s) sem resposta da Sefin.`;
  if (atual) {
    $("[data-contagem]", atual).textContent = texto;
    return;
  }
  $("#alertas").insertAdjacentHTML(
    "afterbegin",
    `<div class="aviso atencao" id="aviso-pendencias" role="status"><span><strong data-contagem>${esc(texto)}</strong>
      Nada é reenviado antes de consultar a Sefin.</span>
      <button type="button" class="botao pequeno" data-ver-pendencias>Ver</button></div>`,
  );
}

function desenharLista() {
  const nomeEmpresa = (id) => estado.empresas.find((e) => e.id === id)?.nome ?? `empresa ${id}`;
  $("#lista-pendentes").innerHTML = pendentes.length
    ? pendentes
        .map(
          (p) => `<tr><td>${esc(nomeEmpresa(p.empresa_id))}</td><td><code>${esc(p.id_dps)}</code>
            <div class="ajuda">${esc(p.erro ?? "")}</div></td>
            <td><div class="acoes-linha"><button type="button" class="botao pequeno" data-dps="${p.dps_id}">Verificar</button>
              <button type="button" class="botao pequeno perigo" data-dps="${p.dps_id}" data-encerrar>Encerrar sem verificar</button></div></td></tr>`,
        )
        .join("")
    : `<tr><td colspan="3" class="vazio">Nenhum envio pendente.</td></tr>`;
}

document.addEventListener("click", (ev) => {
  if (!ev.target.closest("[data-ver-pendencias]")) return;
  desenharLista();
  $("#dlg-pendencias").showModal();
  $("#dlg-pendencias h2").focus();
});

$("#lista-pendentes").addEventListener("click", async (ev) => {
  const b = ev.target.closest("button[data-dps]");
  if (!b) return;
  b.disabled = true;
  try {
    if (b.hasAttribute("data-encerrar")) {
      if (!(await encerrarSemVerificar(Number(b.dataset.dps)))) {
        b.disabled = false;
        return;
      }
    } else {
      toast(await chamar("reconciliar", { dpsId: Number(b.dataset.dps) }));
    }
    await atualizarAvisoPendencias();
    // Notas emitidas, se estiver na tela, recarrega a situação da nota.
    document.dispatchEvent(new CustomEvent("pendencias-alteradas"));
  } catch (e) {
    toast(String(e), true);
    b.disabled = false;
  }
});
