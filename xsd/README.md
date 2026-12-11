# Esquemas XSD da NFS-e Nacional

Cópias dos pacotes oficiais publicados no [Portal NFS-e](https://www.gov.br/nfse/pt-br/biblioteca/documentacao-tecnica),
sem alteração. Cada pasta é uma versão; a DPS gerada guarda a versão do leiaute para reprocessar notas antigas.

| Pasta | Origem | Observação |
| --- | --- | --- |
| `v1.02-prodrest-20261208` | Produção Restrita, `esquemas-xsd-producao-restrita-20261208.zip` | Leiaute 1.02 (NT 009 v1.02, Release 3): `TVerNFSe` só aceita `1.02`, nova estrutura da chave de acesso (série e código alfanumérico no fim), `emitRepres`, até 10 `gAjusteBCLocImoveis`; valida o leiaute NT 009. Idêntico ao pacote de Produção `esquemas-xsd-v1.02-20261208.zip` |
| `v1.01-prodrest-20261124` | Produção Restrita, `esquemas-xsd-producao-restrita-20261124.zip` | NT 009 v1.01, Release 2: `indDest`/`dest` em `infDPS`, `verCalcIBSCBS`, `comExt` refeito, `condominios`; substituído pelo de 08/12 |
| `v1.01-prodrest-20261020` | Produção Restrita, `esquemas_prod_restrita_20261020.zip` | NT 009, Release 1: `finNFSe` em `infDPS`, `vAjusteBC`; substituído pelo de 24/11 |
| `v1.01-prodrest-20260727` | Produção Restrita, `esquemas-nfse-rtc-v1-01-20260727.zip` | CNPJ alfanumérico; valida o leiaute NT 004 |

O pacote de Produção `nfse-esquemas_xsd-v1-01-20260209.zip` não foi incluído: o padrão de `TSSerieDPS`
usa `^...$`, que em XSD são caracteres literais, e recusa qualquer série (inclusive as de notas autorizadas).
