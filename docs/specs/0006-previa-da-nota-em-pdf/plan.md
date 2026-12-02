# 0006 — Plano técnico

- **Spec:** [spec.md](spec.md)
- **Status:** aprovado

## Abordagem
**O `nfse-pdf` passa a montar o DANFSe a partir da DPS mais um complemento.** Hoje `dados::ler` exige `infNFSe` (`crates/nfse-pdf/src/dados.rs:522`) e lê dali o que só a Sefin preenche. A leitura se divide em duas camadas: um struct interno `Sefin` com o que vem da Sefin, e `montar(dps, &Sefin)`, que monta o `Danfse` a partir do `infDPS`. Para a nota autorizada, `ler` preenche o `Sefin` a partir do `infNFSe` e o resultado não muda. Para a prévia, `ler_previa` o preenche a partir de um `Complemento` montado pelo emissor. Nenhum XML de NFS-e é montado (R11), e o `nfse-pdf` continua sem depender do `nfse-core`.

### `nfse-pdf`
- **`dados.rs`:**
  - O struct interno `Sefin` guarda: chave, `nNFSe`, `dhProc`, `cStat`, `ambGer`, nomes dos municípios, `xTribMun`/`xTribNac`, `vBC`, `pAliqAplic`, `vISSQN`, `vTotalRet`, `vLiq`, `tpBM`/`vCalcBM`/`vCalcDR`, o grupo `IBSCBS` da nota, `xOutInf` e o endereço do `emit`.
  - `ler` (~300 linhas) fica dividida por etapa, conforme a convenção de funções longas.
  - `pub fn ler_previa(xml_dps, &Complemento) -> Result<Danfse, ErroDados>`: localiza o `infDPS`; número, chave, `dhProc`, situação, ambiente gerador e os valores de IBS/CBS ficam "-" (R5, R10). CST, `cClassTrib` e `cIndOp` vêm da DPS.
- **`pub struct Complemento`:**
  - `prestador` (nome, IM, fone, e-mail);
  - `endereco_emit: Option<EnderecoEmit>`;
  - `municipios: Vec<(String, String)>` (código, nome);
  - `descricao_trib_nac: Option<String>`;
  - `valores: ValoresPrevia` (base, alíquota, ISS apurado, total retido e líquido, em texto decimal);
  - `gerada_em: NaiveDateTime`.
- **`pub fn endereco_do_emit(xml_nfse) -> Option<EnderecoEmit>`:** reaproveita a leitura do `emit/enderNac` de `prestador()` (`dados.rs:386`). Sem `enderNac`, devolve `None`.
- **`lib.rs`:** um `Modo::{Nfse, Previa { gerada_em }}` interno passa por `desenhar`. No modo prévia:
  - `cabecalho` escreve "Prévia da NFS-e — sem valor fiscal" no lugar de "DANFSe v2.0 / Documento Auxiliar da NFS-e";
  - `identificacao` não chama `desenhar_qr` nem escreve o aviso de autenticidade;
  - a marca d'água é "PRÉVIA";
  - entra um rodapé com o texto aprovado. A altura dele sai do espaço `disponivel`, dentro da borda da página.

  Entrada nova: `pub fn gerar_previa(xml_dps, &Complemento, &Opcoes, &Fontes) -> Result<Vec<u8>, ErroPdf>`. `gerar_danfse` não muda.
- **Testes:** o `Pintor` guarda os textos que escreve e se desenhou o QR. Uma função `pub(crate)` devolve os bytes junto com esse registro, e os testes de CA4 a CA6 conferem o que foi escrito sem interpretar o PDF (fontes subconjuntadas, conteúdo comprimido).

### `nfse-emissor` e `nfse-db`
- **`valores.rs`:** `pub fn estimar(dps: &Dps) -> ValoresEstimados { base_calculo, aliquota, iss_apurado, iss_retido, retencoes_federais, total_retido, liquido }` (R9). As regras são as de hoje (`crates/app/src/comandos/emissao.rs:184-252`):
  - o ISS só existe com tributação `Tributavel` e alíquota informada;
  - a base é o serviço menos o desconto incondicionado (a montagem atual sempre deixa os descontos em `None`, em `montagem.rs:413`, então a revisão não muda);
  - o líquido é o serviço menos os descontos, as retenções federais e o ISS retido.

  `montagem::valor_liquido` (`montagem.rs:111`) passa a usar a mesma conta e mantém o `None` quando há ISS retido sem alíquota.
- **`nfse-db` (`dps.rs`):** `Banco::ultima_nfse_autorizada(empresa_id, Ambiente) -> Resultado<Option<NfseGravada>>`. Faz o JOIN `nfse`/`dps` filtrado por empresa, ambiente e `situacao = 'autorizada'`, pega o maior `nfse.id` e então chama `Banco::nfse(id)`, que confere o hash. Sem migração.
- **`previa.rs`:** `Emissor::previa_pdf(&self, pedido, gerada_em) -> Result<Vec<u8>, ErroEmissao>`.
  1. `validar`; com erros, `ErroEmissao::Regra` (a prévia não tem conferência própria).
  2. `nfse_xml::gerar_dps(&dps)`, com o nDPS provisório de `montar_dps` e sem reserva.
  3. `estimar`.
  4. `ultima_nfse_autorizada` e `endereco_do_emit` (R7).
  5. Nomes de `cLocEmi`, `cLocPrestacao`, `cLocIncid` e do `cMun` do `emit` por `nfse_core::municipios::por_codigo`; descrição do `cTribNac` por `nfse_core::lista_servicos::por_codigo` (R8).
  6. `spawn_blocking(gerar_previa)` com a logomarca do emissor. Sem pasta de saída o emissor não tem fontes (`lib.rs:230,276`); nesse caso a prévia carrega `Fontes::do_sistema()`. O erro de fonte é o mesmo do DANFSe.

### App
- **`previa_dps`:** passa a usar `estimar` no lugar da conta local. O `PreviaDto` e os valores mostrados não mudam.
- **Comando `gerar_previa_pdf(pedido) -> R<Option<PreviaPdfDto { caminho, aviso }>>`** em `comandos/emissao.rs`, com `emissor!` e registrado no `generate_handler!` pelo caminho completo.
  1. Gera os bytes primeiro: se houver erro, nada de diálogo nem de arquivo.
  2. Abre o "Salvar como" pela função de `dialogo::salvar_arquivo` (`dialogo.rs:317`), extraída para ser reaproveitada, com o nome de `nome_sugerido(doc_tomador, data)`.
  3. Diálogo cancelado → `Ok(None)`.
  4. Grava com `nfse_emissor::arquivo::gravar` em `spawn_blocking`. Se falhar, o erro traz o caminho.
  5. Abre o arquivo com `comum::abrir_no_sistema` (`comum.rs:80`). Se falhar, `aviso` com o caminho, e o arquivo continua gravado.

  Nada do tomador vai para o log.
- **Interface (`index.html`, `js/emitir.js`):**
  - botão "Prévia em PDF" ao lado de "Confirmar emissão", desabilitado pela mesma condição (`emitir.js:440`);
  - a mesma guarda de pedido alterado depois da revisão (`emitir.js:496-505`);
  - chamada por `chamar`; toast com o caminho e o aviso, se houver;
  - erros mostrados sem fechar a revisão.

## Alternativas descartadas
| Alternativa | Por que não |
|---|---|
| Montar um XML de NFS-e falso e passá-lo a `gerar_danfse` | Contraria a R11 e cria um arquivo que pode ser confundido com nota |
| `nfse-pdf` depender do `nfse-core` para municípios e lista de serviços | Acopla o PDF às tabelas; o emissor já resolve os nomes e os passa no `Complemento` |
| A interface chamar `salvar_arquivo` e depois um comando com o caminho | Duas chamadas, e o nome sugerido depende do tomador da DPS, que o backend já tem |
| Extrair o texto do PDF nos testes (crate `pdf-extract` ou parecido) | Dependência nova só para teste, e o texto com fontes subconjuntadas não é confiável; o registro do `Pintor` basta |
| Endereço do prestador no cadastro da empresa | Fora de escopo (exigiria migração) |

## Mudanças
| Módulo / arquivo | Mudança | Requisitos |
|---|---|---|
| `crates/nfse-pdf/src/dados.rs` | `Sefin` interno, `montar`, `ler_previa`, `Complemento`, `endereco_do_emit` | R4, R5, R7, R8, R10, R11 |
| `crates/nfse-pdf/src/lib.rs` | modo prévia (título, marca d'água, sem QR, rodapé), `gerar_previa`, registro do `Pintor` | R4, R5, R6 |
| `crates/nfse-emissor/src/valores.rs`, `montagem.rs` | `estimar`; `valor_liquido` usando a mesma conta | R9 |
| `crates/nfse-db/src/dps.rs` | `ultima_nfse_autorizada` | R7 |
| `crates/nfse-emissor/src/previa.rs`, `lib.rs` | `Emissor::previa_pdf`; fontes do sistema sem pasta | R2, R7, R8, R11 |
| `crates/app/src/comandos/emissao.rs`, `dialogo.rs`, `main.rs` | `previa_dps` com `estimar`; comando `gerar_previa_pdf`; `nome_sugerido` | R2, R3, R9 |
| `crates/app/ui/index.html`, `js/emitir.js` | botão "Prévia em PDF" | R1, R3 |
| `CHANGELOG.md`, `docs/usuario.md`, `docs/fiscal.md`, `docs/arquitetura.md` | linha em `## Não publicado`; uso; o que é estimado; fluxo da prévia | — |

## Contratos alterados
- `nfse-pdf`: entram `gerar_previa`, `dados::ler_previa`, `Complemento`, `EnderecoEmit`, `ValoresPrevia` e `endereco_do_emit`. `gerar_danfse` e `ler` mantêm assinatura e resultado.
- `nfse-db`: entra `Banco::ultima_nfse_autorizada`. Sem migração.
- `nfse-emissor`: entram `valores::estimar`, `ValoresEstimados` e `Emissor::previa_pdf`.
- App: comando novo `gerar_previa_pdf(pedido)`. `previa_dps` e o `PreviaDto` não mudam.
- O XML da DPS de emissão não muda.

## Estratégia de teste
| Requisito / CA | Tipo de teste | Onde |
|---|---|---|
| CA12 | unitário (fixação) | `nfse_pdf::dados::testes::danfse_da_nfse_exemplo_nao_muda`: o `Debug` do `Danfse` do fixture contra `tests/fixtures/nfse-exemplo.danfse.txt`, gravado antes da refatoração; os testes atuais do `nfse-pdf` continuam valendo |
| R4, R5, R10, R11 / CA9, CA11 | unitário | `nfse_pdf::dados::testes::ler_previa_*`: `infDPS` do fixture com um `Complemento`; nome do município e descrição do `cTribNac`; CST e `cClassTrib` presentes e valores de IBS/CBS "-"; número, chave e situação "-"; `endereco_do_emit` com e sem `enderNac` |
| R4, R5, R6 / CA4, CA5, CA6 | unitário | `nfse_pdf::testes`: `%PDF-`; textos escritos com tomador, descrição e valor; "PRÉVIA" e "sem valor fiscal" presentes, sem "DANFSe v2.0" nem o aviso de autenticidade; QR não desenhado; rodapé com a data e hora dadas; sem tomador; descrição de 2.000 caracteres; o DANFSe continua com QR |
| R9 / CA10 | unitário | `nfse_emissor::valores::testes`: ISS retido, retenções federais, desconto incondicionado, Simples com ISS no DAS (sem alíquota, sem ISS); `montagem::valor_liquido` igual ao de antes |
| R2 / CA2 | integração | `nfse_emissor::testes`: depois da prévia, próximo número, DPS, notas e auditoria iguais; a Sefin simulada não recebe chamada |
| R7 / CA7, CA8 | integração | `nfse_emissor::testes`: endereço do `emit` da nota autorizada; sem nota, "-"; nota só no outro ambiente, "-" |
| R11 / CA4 | integração | `nfse_emissor::testes`: prévia com DPS nos leiautes NT 004 e NT 009 gera PDF; os testes XSD existentes continuam validando a mesma DPS |
| Borda: sem pasta | integração | `nfse_emissor::testes`: emissor sem pasta de saída gera a prévia |
| R3 | unitário | `comandos::emissao::testes::nome_sugerido` (CNPJ, CPF, `sem-tomador`, data) |
| R1, R3 / CA1, CA3 | manual (`just run`) | roteiro da T7 em [tasks.md](tasks.md) |

## Riscos e mitigação
- **A refatoração do `ler` pode alterar o DANFSe sem que ninguém perceba.** O teste de fixação da T1 entra antes da refatoração.
- **Os testes de PDF dependem das fontes do sistema**, como os atuais. O `Debug` do `Danfse` não depende delas.
- **Um erro de fonte não pode deixar diálogo aberto nem arquivo pela metade.** Por isso o PDF é gerado antes do diálogo.
- **Valores estimados podem divergir da Sefin (p.ex., Simples com ISS no DAS).** O rodapé e o título dizem que o documento não tem valor fiscal e que os valores são estimados.

## Rollback
Reverter os commits. Não há migração nem dado gravado.

## Decisões que viram ADR
- Nenhuma: segue os padrões existentes.
