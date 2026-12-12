# Arquitetura

Visão dos componentes, do fluxo de emissão e do armazenamento, para quem vai alterar o código. Regras fiscais ficam em [fiscal.md](fiscal.md); setup em [desenvolvimento.md](desenvolvimento.md).

## Crates

Workspace Cargo (`Cargo.toml`, membros `crates/*`). O núcleo fiscal não depende da interface.

| Crate | Papel |
| --- | --- |
| `nfse-core` | Domínio sem I/O: CNPJ (inclusive alfanumérico), CPF, Id da DPS, valores em centavos, modelo da DPS e validações do leiaute; Lista de Serviços Nacional, NBS e municípios do IBGE embutidos (`lista_servicos`, `nbs`, `municipios`); tipos e regras da nota de locação, com a correlação do anexo VIII (`locacao`); regras do arquivo do Receita Saúde: ocupações, linha do CSV e divisão em arquivos (`receita_saude`) |
| `nfse-cert` | Certificado A1: leitura do `.pfx` (inclusive BER, em `ber.rs`), diagnóstico, assinatura RSA |
| `nfse-xml` | DPS e eventos na ordem do XSD, C14N inclusivo e exclusivo, assinatura e verificação XMLDSIG, leitura da NFS-e |
| `nfse-nacional` | Cliente mTLS da Sefin Nacional (trait `Sefin`), GZip + Base64, orientações por código de rejeição (`mensagens.rs`) |
| `nfse-db` | SQLite (sqlx): cofre, cadastros (inclusive imóveis do locador), numeração, DPS/NFS-e, recorrências, importações, e-mail, data do pagamento e marca da exportação do Receita Saúde |
| `nfse-emissor` | Orquestra emissão confiável, reconciliação, cancelamento, arquivamento, planilhas, pedidos por e-mail, envio de e-mail e exportação para o Receita Saúde |
| `nfse-pdf` | DANFSe v2.1 (NT 008 v1.03) com `krilla` e `qrcode`, a partir do XML da NFS-e autorizada (`gerar_danfse`) ou da DPS com um `Complemento` (`gerar_previa`, a prévia sem valor fiscal) |
| `nfse-poc` | CLI de diagnóstico; ver [desenvolvimento.md](desenvolvimento.md#cli-nfse-poc) |
| `app` (`emissor-nfse`) | Aplicativo Tauri 2; interface em `crates/app/ui/` |

Dependências entre crates (conforme os `Cargo.toml`):

```
nfse-core
  ├─ nfse-cert ──┬─ nfse-xml
  │              ├─ nfse-nacional
  │              └─ nfse-db
nfse-pdf (independente)

nfse-emissor  → cert, core, db, nacional, pdf, xml
app           → cert, core, db, emissor, pdf, xml
nfse-poc      → cert, core, emissor, nacional, pdf, xml
```

## Fluxo de emissão

Implementado em `Emissor::emitir` (`crates/nfse-emissor/src/lib.rs`). Os demais fluxos do `Emissor` ficam em submódulos do mesmo crate: `montagem.rs` (DPS a partir dos cadastros), `reconciliacao.rs`, `cancelamento.rs`, `copia.rs` (refazer/copiar/substituir), `substituicao.rs` (grupo `subst` e PDF da nota substituída), `envio_email.rs` e `receita_saude.rs` (spec 0009: prévia e gravação do arquivo de lote do Carnê-Leão a partir das NFS-e autorizadas; as notas só são marcadas como exportadas depois de todos os arquivos gravados, e o CPF e o nome dos pacientes não vão para o log; ver [ADR 0022](decisoes/0022-destinatario-e-receita-saude.md)). A importação de pedidos por e-mail (spec 0001) passa por `leitura_email.rs` (`.eml` com o crate `mail-parser`, `.msg` com o `cfb`: bytes → texto), `pedido_email.rs` (texto → pedidos) e `importacao_email.rs` (pedidos → `ItemImportado`, o mesmo da planilha); a consulta do CEP fica no app (`ler_email`), que passa o resultado ao núcleo, e o tomador novo é cadastrado em `emitir_importado`. O corpo do e-mail não é gravado nem registrado em log. A Sefin fica atrás dos traits `Conector` e `Sefin`, que os testes substituem por um simulado. O certificado de cada conexão (mTLS e assinatura) sai só de `Emissor::conectar`, que abre o escolhido pela empresa, o próprio ou o do escritório (`Banco::abrir_certificado_escolhido`, spec 0005, [ADR 0021](decisoes/0021-certificado-do-escritorio-e-ecpf.md)); validade, mensagens e orientação da E0718 ficam em `certificado.rs`.

1. Recorrência e planilha: se o item já tem nota autorizada ou em andamento, não emite de novo.
2. Monta e **valida a DPS antes de reservar número**: DPS inválida não gasta numeração. A conferência é `Emissor::validar`, a mesma das prévias do app (Emitir, planilha e lote); a nota já emitida no mês ou na linha da planilha é conferida só na emissão.
3. Reserva o número em transação atômica (`numeracao`, por empresa, ambiente e série); a DPS fica `reservada`. Se o ambiente ou a série da empresa mudou depois da validação, a reserva vira `rejeitada` ("não enviada") e nada é enviado.
4. Assina (XMLDSIG, em `spawn_blocking`), grava a DPS como `enviando` (com `enviado_em`) e envia (`POST /nfse`). Se a geração, a assinatura ou a gravação falharem, a DPS passa a `rejeitada` ("não enviada"); as que ficaram `reservada` por queda do programa são liberadas ao abrir o sistema. Só uma DPS `reservada` vai à Sefin: a rejeitada não é reenviada, e a nova tentativa reserva outro número.
5. Resposta:
   - **autorizada**: grava a NFS-e exatamente como a Sefin devolveu (com SHA-256; a DPS, a nota e a auditoria na mesma transação), confere a assinatura da Sefin (apenas aviso, ver [ADR 0007](decisoes/0007-assinatura-da-sefin-como-aviso.md)), gera o PDF e arquiva XML e PDF na pasta. A NFS-e precisa ser da DPS enviada (o `Id` do `infDPS` dentro dela). Se a gravação falhar (XML ilegível, chave divergente), a DPS fica `incerta` com a chave em `dps.chave_recebida`, e a reconciliação busca a nota por ela; se a NFS-e é de outra DPS, a chave não é guardada e a reconciliação consulta pelo Id da DPS. Falhas depois da gravação viram aviso;
   - **rejeitada** (4xx com as mensagens da Sefin): grava o erro; a DPS fica `rejeitada` e a correção usa o **próximo** número;
   - **sem resposta ou resposta ilegível** (timeout, 5xx mesmo com `erros` no JSON): a DPS fica `incerta` e o emissor consulta `GET /dps/{id}` antes de qualquer reenvio;
   - **erro do banco depois do envio**: a emissão devolve `Incerta` (usar "Verificar"), nunca um erro comum, para um novo clique não reservar outro número enquanto a nota pode existir.
6. `reconciliar` / `reconciliar_pendentes` resolvem as incertas (ao abrir o sistema e pelo botão "Verificar"; na abertura, só a parte local, `preparar_pendentes`, fica no caminho da senha, e as consultas à Sefin e o backup automático rodam em segundo plano, com o resultado no evento `pendencias-verificadas`): grava a NFS-e se existir ou libera a DPS para reenvio. Com `chave_recebida`, busca a NFS-e por ela (`GET /nfse/{chave}`) e nunca libera. Só o 404 com o JSON da Sefin e o código E2404 conta como "não existe" (um 404 sem esse corpo, de gateway ou manutenção, é erro e a DPS continua `incerta`; sucesso sem `chaveAcesso` é erro de formato), e só depois de `JANELA_RECONCILIACAO` (5 min) desde `enviado_em`: antes disso a Sefin pode ainda não mostrar a DPS e ela continua `incerta`. "Verificar" numa DPS `enviando` dentro da janela é recusado (o envio está em curso).

Situações da DPS (`SituacaoDps` em `nfse-db/src/dps.rs`): `reservada`, `enviando`, `autorizada`, `rejeitada`, `incerta`, `cancelada`, `substituida`.

Outras operações em `Emissor`: `cancelar` (evento e101101; recusado ou sem resposta, consulta o evento e registra se a Sefin já o tem; senão a nota continua `autorizada` e o operador é orientado a repetir, já que o Id do pedido é fixo), `sincronizar_cancelamento` (cancelamento feito fora do sistema), `emitir_recorrencia`, `emitir_importado`, `ajustar_numeracao_pela_sefin`, `dados_para_refazer` (nota rejeitada), `dados_para_copiar` (autorizada ou cancelada), `enviar_email` e `enviar_email_apos_emissao`.

Prévia em PDF (spec 0006): `Emissor::previa_pdf` (`previa.rs`) passa pela mesma `validar`, gera o XML da DPS sem reservar número e entrega ao `nfse_pdf::gerar_previa` um `Complemento` com o que só a Sefin preencheria: dados do prestador do cadastro, endereço do `emit` da última NFS-e autorizada da empresa no ambiente (`Banco::ultima_nfse_autorizada`), nomes de municípios e do `cTribNac` das tabelas do `nfse-core` e os valores de `valores::estimar`, a mesma conta da revisão da tela Emitir e de `{valor_liquido}`. Nada é gravado nem enviado; o app (`gerar_previa_pdf`) pergunta onde salvar e abre o arquivo.

Nota de locação (spec 0007, NT 009): o `PedidoEmissao` leva uma cópia do imóvel (`imovel`, com o `id_cadastro` de onde saiu) ou os `bens_moveis`; a nota não lê o cadastro depois ([ADR 0019](decisoes/0019-cadastro-de-imoveis-e-copia-na-nota.md)). `montar_dps` põe o grupo em `IBSCBS` e aplica a copropriedade ao valor e aos descontos. `Emissor::validar` confere que o imóvel é da empresa e recusa a locação fora da tela Emitir (recorrência, lote, planilha e e-mail); `Dps::validar` confere as regras da locação e a correlação do anexo VIII. Copiar, refazer e substituir leem o imóvel da DPS gravada (`copia.rs`), e o PDF o mostra nas Informações Complementares.

Descrição e informações complementares da nota: `montar_dps` troca as variáveis (lista em [usuario.md](usuario.md#variáveis-na-descrição); `{pix}` vem do cadastro da empresa, validado por `nfse_core::ChavePix`); variável desconhecida ou sem valor é barrada antes do envio (`variaveis_desconhecidas`).

## Banco de dados

Um SQLite (SQLCipher) por máquina (`emissor.db` em `app_data_dir()`), em modo WAL com `synchronous = FULL` ([ADR 0008](decisoes/0008-synchronous-full.md)). Migrações em `crates/nfse-db/migrations/` (numeradas a partir de `0001`), executadas pelo `sqlx::migrate!`. A recriação de tabela que exige desligar chaves estrangeiras roda como ajuste logo após as migrações (`crates/nfse-db/ajustes/`). Como num banco novo esse ajuste recria `dps` depois de todas as migrações, mudança na tabela `dps` vai em `ajustes.rs` (idempotente, depois da recriação), não numa migração: é o caso de `dps.enviado_em`, `dps.resposta_sefin` e do índice `dps_empresa_id`. As migrações têm de ficar em CRLF (`.gitattributes`); ver [desenvolvimento.md](desenvolvimento.md#migrações-do-banco). As transações que gravam começam com `BEGIN IMMEDIATE` (`Banco::transacao`), para a que lê e depois grava esperar a outra em vez de falhar com `SQLITE_BUSY`. Com o `emissor.cofre` e sem o `emissor.db` (ou com ele vazio), a abertura é recusada em vez de criar um banco vazio; a mensagem de senha mestra errada só aparece quando o SQLCipher diz que a chave não confere (`SQLITE_NOTADB`).

| Tabela | Conteúdo |
| --- | --- |
| `pessoa` | Prestadores e tomadores: tipo, documento único, nome, endereço, IBGE, contato, fonte dos dados |
| `empresa` | Pessoa, inscrição municipal (e se vai na DPS, por ambiente), município emissor, regime, ambiente, série, ativa |
| `numeracao` | Próximo número por empresa, ambiente e série |
| `certificado` | `.pfx` e senha cifrados, thumbprint, titular, documento (CNPJ ou CPF), validade, ativo (histórico) |
| `certificado_escritorio` | Certificado do escritório (spec 0005): os mesmos campos, sem empresa, um ativo só; `empresa.certificado_usado` diz se a empresa o usa |
| `empresa_tomador` | Vínculo empresa × tomador: e-mails de envio, observação, `retem_federais`, `retem_iss`, `tipo` (privado, federal, estadual, distrito_federal ou municipal) |
| `servico` | Catálogo por empresa: descrição, códigos, tributação (JSON), valor sugerido |
| `imovel` | Imóveis do locador por empresa (nota de locação 99.03): descrição, município, copropriedade, inquilino padrão, unidades com ajustes padrão (JSON), ativo. A nota leva uma cópia ([ADR 0019](decisoes/0019-cadastro-de-imoveis-e-copia-na-nota.md)) |
| `dps` | Uma por tentativa: empresa, ambiente, série, número, Id (único por ambiente), situação, modelo, XML assinado, tentativas, erro |
| `nfse` | Documento fiscal: chave, número, XML autorizado e SHA-256, valor, competência |
| `evento` | Eventos da NFS-e (cancelamento) |
| `recorrencia`, `emissao_recorrente` | Modelo da mensalidade e a DPS de cada mês |
| `emissao_importada` | Chave de conteúdo da linha da planilha ou do pedido do e-mail, o nome do arquivo (ou "texto colado"), a linha e a DPS; reimportar não duplica |
| `envio_email` | Registro de cada envio |
| `configuracao`, `auditoria` | Chaves da aplicação ([configuracao.md](configuracao.md)) e log de ações |

O ambiente é gravado como `producao` ou `homologacao` (`homologacao` é a Produção Restrita).

Regras: guardar sempre o XML autorizado original, com hash conferido na leitura; a versão do leiaute vai em cada DPS; o Id da DPS é único por ambiente.

## Cofre de certificados

`nfse-db/src/cofre.rs`: a chave AES-256 é derivada da senha mestra com Argon2id (cofres novos: 64 MiB, 3 passadas, senha de no mínimo 10 caracteres e não previsível, conferida por `senha_previsivel`; cofres anteriores mantêm os parâmetros gravados, 19 MiB e 2 passadas, até existir a troca de senha). Parâmetros lidos de um cabeçalho acima de 1 GiB, 10 passadas ou 8 linhas são recusados, para um `.nfbk` forjado não esgotar a memória. O sal, os parâmetros e um verificador (sem segredo) ficam em `emissor.cofre`, ao lado do banco. Dessa chave sai, por SHA-256 com um rótulo, a chave do SQLCipher que cifra o `emissor.db` inteiro (`nfse-db/src/abertura.rs`; [ADR 0013](decisoes/0013-banco-cifrado-sqlcipher.md)). Por isso o `Banco` só existe depois da senha: `Estado.banco` começa vazio e o botão "Bloquear" fecha o banco. Um banco em claro de versão anterior é convertido na primeira abertura (o original fica como `emissor.db.legado`). Certificados e a senha do SMTP são cifrados com AES-256-GCM, com contexto por registro (`empresa_id:thumbprint:tipo`; no certificado do escritório, `escritorio:thumbprint:tipo`), e decifrados só em memória. A derivação roda em `spawn_blocking`. A senha mestra não tem recuperação. O botão "Bloquear" descarta a chave e volta à tela de senha.

## Backup cifrado

`nfse-db/src/backup.rs`: `VACUUM INTO` num arquivo temporário do sistema, cifrado em blocos de 1 MiB com a chave do cofre (AES-256-GCM; o AAD amarra o índice do bloco e se é o último, o que detecta truncamento e reordenação) e gravado como `emissor-AAAAMMDD-HHMMSS.nfbk`. O cabeçalho leva o sal e os parâmetros do Argon2 (sem segredo), então a senha mestra abre o backup em outra máquina. O banco já guarda os XMLs autorizados e os eventos, por isso o backup é só o banco. `restaurar_backup` decifra para um arquivo novo, grava o `.cofre` ao lado e roda `PRAGMA integrity_check`; recusa destino cujo `.cofre` já exista (um destino `emissor`, sem extensão, na pasta de dados sobrescreveria o cofre em uso). Comandos em `crates/app/src/comandos/backup.rs`; o automático roda ao abrir o cofre (a cada 20 h, no máximo) e falha só na auditoria.

Restaurar de verdade (`restaurar_e_reiniciar`): o backup é decifrado e conferido como `restauracao-pendente.db` (e `.cofre`) na pasta de dados, o banco é fechado e o aplicativo reinicia. Na abertura, antes de qualquer acesso ao banco, `aplicar_restauracao_pendente` move o `emissor.db` (com `-wal`, `-shm` e `.cofre`) para `emissor-antes-da-restauracao-<data>.*` e põe o restaurado no lugar; se uma troca falhar, as anteriores são desfeitas. A troca deixa a marca `restaurado.marca`: ao abrir o cofre, todas as empresas ganham `conferir_numeracao` (as notas emitidas depois do backup não estão no banco), e a emissão fica recusada até a consulta à Sefin.

Backup na nuvem (lado do aplicativo; o servidor está em [nuvem.md](nuvem.md)): `nfse-db/src/nuvem.rs` guarda o endereço (`configuracao.nuvem`, só `https://`, ou `http://` em localhost, lido com `url::Url` e sem usuário, senha, `?` ou `#`), o token cifrado com a chave do cofre (`nuvem_token`, como a senha do SMTP) e a data do último envio (`nuvem_ultimo`). `crates/app/src/nuvem.rs` é o cliente HTTP da API `/api/v1` (`Bearer` com o token; `{ "erro" }` vira a mensagem mostrada). Os comandos ficam em `crates/app/src/comandos/nuvem.rs`: o envio confere a situação (assinatura inativa não gera backup), faz `fazer_backup` numa pasta temporária própria (a função poda a pasta), calcula o SHA-256, envia o `.nfbk` em streaming com `X-Sha256` e apaga o temporário; a restauração baixa para um temporário, confere o SHA-256 da lista e segue o mesmo caminho de `restaurar_e_reiniciar` (`preparar_restauracao` + `reiniciar`). O automático roda logo depois do backup local, ao abrir o cofre, com o mesmo intervalo (20 h); falha vai para a auditoria como `backup_nuvem_falhou`.

## Exportação de empresas

`nfse-db/src/transferencia.rs` ([ADR 0015](decisoes/0015-exportacao-de-empresas.md)): o arquivo `.nfemp` leva a empresa, os serviços ativos, os tomadores vinculados, as recorrências ativas e os imóveis ativos (spec 0007, com o inquilino pelo documento), em JSON. O pacote sem `imoveis`, de uma versão anterior, continua importando. Não leva notas, numeração, certificado nem configurações. O conteúdo vai cifrado com AES-256-GCM, numa chave Argon2id derivada de uma senha própria da exportação (o `Cofre` com sal novo e as mesmas regras de senha), nunca da senha mestra. A importação roda numa transação só: tomadores pelo documento, serviços pelo nome, recorrências por tomador, serviço e descrição, e imóveis pela descrição, de modo que reimportar não duplica nada. Empresa nova fica com `conferir_numeracao = 1`, e `reservar_dps` recusa a reserva até `ajustar_numeracao_pela_sefin` tirar a marca. Empresa existente mantém ambiente, série, numeração, certificados e notas. Comandos em `crates/app/src/comandos/empresas.rs`.

## Aplicativo (Tauri)

- `crates/app/src/main.rs`: abre o banco, registra os plugins (`updater`, `window-state`) e o `generate_handler!`.
- `crates/app/src/comandos/`: comandos IPC, um módulo por assunto (`aparencia`, `atualizacao`, `cofre`, `consultas`, `email`, `emissao`, `empresas`, `notas`, `planilha`, `recorrencias`, `servicos`, `tomadores`); `comum.rs` guarda o que é compartilhado (`exigir_cofre`, macro `emissor!`, `abrir_no_sistema`). Todo comando que lê ou grava dados exige o cofre aberto.
- Arquivos que a interface lê (certificado, planilhas, e-mails): o caminho nunca vem da interface. Vem do diálogo do sistema (`ler_arquivo_escolhido`) ou do evento de soltar da janela (`on_window_event` → `dialogo::ao_soltar`, spec 0002), e fica em `Estado::arquivos_escolhidos`; a interface recebe só o número e lê (ou relê) por `reler_arquivo_escolhido`.
- `crates/app/src/cnpj.rs` (BrasilAPI) e `cep.rs` (ViaCEP): consultas públicas; só o CNPJ ou o CEP saem da máquina (na busca de CEP pelo nome da rua, saem a UF, a cidade e o nome da rua).
- `crates/app/ui/`: `index.html`, `app.js` (entrada), `js/` (módulos ES nativos, um por tela ou assunto: `util.js`, `tabela.js`, `formularios.js`, `componentes.js`, `navegacao.js` e as telas), `estilo.css` e fontes IBM Plex (OFL); sem Node nem bundler ([ADR 0001](decisoes/0001-interface-sem-bundler.md)). CSP `default-src 'self'` em `tauri.conf.json`.
- Erros dos comandos voltam como `String` pronta para o operador.

## Arquivos em disco

- Banco: `app_data_dir()/emissor.db` (identificador `br.emissor-nfse.app`; no macOS a pasta é `br.emissor-nfse`, [ADR 0014](decisoes/0014-pasta-de-dados-no-macos.md)).
- Notas: `<pasta de saída>/<EMPRESA - CNPJ>/<AAAA-MM>/NFSe-<número>-<chave>.xml` (e o PDF), em `crates/nfse-emissor/src/arquivo.rs`. O XML de evento ganha o sufixo do evento.
