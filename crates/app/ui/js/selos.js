// Selos de situação no submenu de Configurações (spec 0011, R3). Cada seção marca o próprio selo
// quando carrega (o salvar recarrega a seção); o texto do selo é lido junto com o nome da seção.

import { $ } from "./util.js";

const TEXTOS = {
  "nao-configurado": "não configurado",
  atencao: "atenção",
  ok: "ok",
  "nova-versao": "nova versão",
};

/** Mostra (ou tira, com `situacao` nula) o selo da seção. */
export function marcarSelo(secao, situacao) {
  const botao = $(`.config-menu [data-secao="${secao}"]`);
  if (!botao) return;
  let selo = $(".selo-secao", botao);
  if (!situacao) {
    selo?.remove();
    return;
  }
  if (!selo) {
    selo = document.createElement("span");
    botao.append(selo);
  }
  selo.className = `selo-secao ${situacao}`;
  // a vírgula só para o leitor de tela, para o nome do botão não sair grudado ("E-mail, não configurado")
  const separador = document.createElement("span");
  separador.className = "sr";
  separador.textContent = ", ";
  selo.replaceChildren(separador, TEXTOS[situacao]);
}
