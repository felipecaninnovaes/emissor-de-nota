// Alterações não salvas nos formulários de Configurações (spec 0011): o "Salvar" só fica habilitado
// quando algo mudou em relação ao que foi carregado, sair da seção ou da tela pergunta antes de
// descartar, e a recarga da tela não sobrescreve o que foi digitado.

import { confirmar } from "./formularios.js";

const rastreados = [];

/**
 * Passa a acompanhar um formulário. `bloco` recebe os eventos `input`/`change` dos campos, `ler()`
 * devolve os valores, `botao` é o "Salvar" e `recarregar()` relê o valor salvo (o carregador da
 * seção). Devolve o rastreio:
 * - `mudou()`: há alteração em relação ao último valor carregado ou salvo;
 * - `marcarSalvo()`: o que está nos campos passa a ser o valor salvo (chamado pelo carregador);
 * - `liberar()`: o próximo carregamento pode preencher os campos (depois de salvar ou descartar);
 * - `atualizar()`: confere de novo e habilita ou desabilita o "Salvar".
 */
export function rastrear({ bloco, ler, botao, recarregar }) {
  let salvo = null;
  const r = {
    mudou: () => salvo !== null && JSON.stringify(ler()) !== salvo,
    marcarSalvo() {
      salvo = JSON.stringify(ler());
      r.atualizar();
    },
    liberar() {
      salvo = null;
    },
    atualizar() {
      botao.disabled = !r.mudou();
    },
    recarregar,
  };
  bloco.addEventListener("input", r.atualizar);
  bloco.addEventListener("change", r.atualizar);
  r.atualizar();
  rastreados.push(r);
  return r;
}

/**
 * Antes de sair da seção, da tela ou da empresa: sem alteração, segue; com alteração, pergunta. Ao
 * descartar, os campos voltam ao valor salvo. Devolve se pode seguir.
 */
export async function liberarSaida() {
  const alterados = rastreados.filter((r) => r.mudou());
  if (!alterados.length) return true;
  if (!(await confirmar("Descartar as alterações?", { ok: "Descartar", cancelar: "Continuar editando" }))) return false;
  for (const r of alterados) {
    r.liberar();
    // Falha ao reler deixa o campo como está, sem alteração pendente: não impede de sair.
    await r.recarregar().catch(() => {});
  }
  return true;
}
