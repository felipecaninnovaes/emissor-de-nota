# 0020 — DPS incerta pode ser encerrada sem prova da Sefin, sem liberar o número

Estado: aceita (04/12/2026).

**Contexto.** Uma DPS fica `incerta` quando o envio não teve resposta clara. Desde a fase 2 da auditoria, nenhum caminho libera essa DPS para reenvio sem prova da Sefin: só o 404 com E2404, fora da janela de reconciliação, devolve a DPS como `rejeitada`. Até lá, a abertura e o botão "Verificar" consultam a Sefin com o certificado ativo da empresa. Com o certificado vencido, a conexão mTLS falha, a DPS fica presa e o aviso volta em toda abertura. Muitas vezes o usuário já emitiu a nota pelo portal nacional, mas o app não oferece forma de parar ([spec 0008](../specs/0008-dps-incerta-com-certificado-vencido/spec.md)).

**Decisão.**
- **Situação nova.** A DPS `incerta`, ou `enviando` fora da janela, pode passar à situação `encerrada` ("Encerrada sem verificar"), por ação do usuário depois de uma confirmação que explica o risco.
- **O que a encerrada deixa de fazer.** Sai da verificação automática e da lista de pendentes.
- **O que a encerrada não muda.** O número dela não volta, porque a numeração só avança. O mês da recorrência e a linha da planilha ou do e-mail continuam ocupados. "Verificar" continua disponível: se a Sefin tiver a nota, ela é gravada como autorizada; se não tiver (E2404), a DPS continua encerrada.
- **Recusas.** O encerramento é recusado para DPS com `chave_recebida`, para `enviando` dentro da janela e para qualquer outra situação.
- **Auditoria.** O encerramento é registrado na auditoria (`dps_encerrada_sem_verificar`).
- **No banco.** A situação entra no `CHECK` da tabela `dps` por um ajuste que recria a tabela (`crates/nfse-db/ajustes/`), não por migração.

**Por quê.**
- **Por que não liberar.** Liberar sem prova reabriria o risco que a auditoria fechou: reenvio rejeitado com E0014, ou duas notas para o mesmo serviço. Encerrar só para de perguntar à Sefin; não autoriza emitir de novo nada que dependa da DPS.
- **Por que não usar uma coluna.** Uma situação própria, em vez de uma coluna ao lado de `incerta`, deixa corretas, sem alteração, as consultas que já filtram por `incerta` (pendentes, exclusão de empresa, substituição).

**Consequências.**
- **Nota fora do sistema.** Se a Sefin tiver autorizado a DPS encerrada, a nota existe e não aparece no app até alguém clicar em "Verificar" com um certificado válido. A confirmação diz isso.
- **Sem volta de versão.** Uma versão anterior do app que ler uma DPS `encerrada` falha ao abrir a lista. Por isso a versão sobe em minor, e não há volta de versão depois de encerrar alguma DPS.
- **Recriação da tabela.** O ajuste recria `dps` num banco existente, com as chaves estrangeiras desligadas e conferidas antes do commit, como o ajuste `dps_unica_por_ambiente`.
- **Com e sem certificado.** A ação vale com qualquer certificado, não só o vencido. Com o certificado válido, o caminho recomendado continua sendo "Verificar".
