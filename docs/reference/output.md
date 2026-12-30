# Saída

O que cada formato entrega, o que não deve sair e como guardar o resultado. O `text` e o `jsonl` existem, e o `wlbr` não
tem código. O que cada situação quer dizer está no [índice](README.md#o-que-cada-situação-quer-dizer).

Os exemplos usam a página `conta.html`, de [como funciona](how-it-works.md#um-exemplo). Os do `text` e do `jsonl` são o
que o programa deu. O do `wlbr` foi escrito à mão, e pode mudar.

## Qual formato usar

**Situação:** O `text` e o `jsonl` existem. Sem a opção `--format`, sai o `text`. O `wlbr` está decidido, sem código
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-formatos)).

| `--format` | Para quê | Traz os achados? | Registra a página que não foi lida? |
| --- | --- | --- | --- |
| `text` | Ler no terminal | Sim | Não. Ela sai nas [mensagens](command-line.md#mensagens) |
| `jsonl` | Guardar, ou ler com outro programa | Sim | Sim, e também a que foi |
| `wlbr` | Montar uma lista de palavras do alvo com o `wlbr target` | Não, só rotas e nomes de campo | Não. Ela sai nas mensagens |

## O formato `text`

**Situação:** Existe
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-formatos)).

```text
$ hydraleak --html conta.html
medium  cpf-value            Inertia  conta.html  props.orders[0].document
medium  email-value          Inertia  conta.html  props.user.email
high    password             Inertia  conta.html  props.user.password
1 página: 1 lida, 0 em parte, 0 não lidas, 0 sem framework conhecido. 3 achados: 1 high, 2 medium
```

- **Cada achado é uma linha:** a [severidade](rules.md#severidade), a [regra](rules.md#as-regras-de-hoje), o framework,
  o arquivo e o [caminho da chave](../adr/0019-a-key-path-reads-like-code-and-no-two-places-share-one.md). O caminho vem
  por último, porque o site escolhe o tamanho dele.
- **A última linha conta as páginas e os achados.** Ela também vai para a saída padrão, para um arquivo guardado dizer
  se a página estava limpa. Uma página com um payload que falhou conta como não lida, mesmo que outro payload dela tenha
  dado achado. Uma [examinada em parte](how-it-works.md#uma-página-examinada-em-parte) não conta como lida: o que veio
  no HTML foi examinado, e a mensagem diz o que ficou fora dele, ou que a página parece cortada.
- **`Inertia #2`** é o segundo payload da página. O número só aparece quando há mais de um, e conta os que falharam.
- **`props.clientes["…3"].password`** quer dizer que o nome daquela chave parece um dado, como um e-mail ou um CPF, e
  saiu a posição dela no objeto, a partir de 0. A conta segue a ordem dos bytes do nome, e não a da página. Com o JSON
  do payload num arquivo, `jq '.props.clientes | keys[3]' payload.json` mostra o nome. No Livewire e no Nuxt esse
  comando não serve, porque o caminho não é o do JSON cru. Se o caminho acaba na posição e a regra termina em `-value`, o
  dado é o nome da chave, o valor dela ou os dois.
- **`(caminho omitido)`** quer dizer que o caminho é grande demais, ou que os caminhos da página já somaram 10 MiB
  ([ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#os-achados)). O achado vale do mesmo
  jeito.
- **O nome do arquivo sai como você o passou,** menos um caractere de controle ou invisível, que sai como `\u{1b}`.

Este formato é para pessoas, e pode mudar entre versões. Um programa deve ler o `jsonl`.

## O formato `jsonl`

**Situação:** Existe
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-formatos)).

```text
$ hydraleak --html conta.html catalogo.html --format jsonl
{"type":"finding","source":"conta.html","framework":"inertia","payload":1,"rule":"cpf-value","severity":"medium","key_path":"props.orders[0].document"}
{"type":"finding","source":"conta.html","framework":"inertia","payload":1,"rule":"email-value","severity":"medium","key_path":"props.user.email"}
{"type":"finding","source":"conta.html","framework":"inertia","payload":1,"rule":"password","severity":"high","key_path":"props.user.password"}
{"type":"page","source":"conta.html","status":"read","reasons":[]}
{"type":"page","source":"catalogo.html","status":"partial","reasons":[{"code":"loaded-later","framework":"nuxt","names":["/catalogo/_payload.json"]}]}
{"type":"summary","format":1,"version":"0.0.0","pages":2,"read":1,"partial":1,"unread":0,"unknown":0,"findings":3}
```

A `catalogo.html` é uma página inventada do Nuxt que só traz o endereço dos dados, e sai [examinada em
parte](how-it-works.md#uma-página-examinada-em-parte).

Cada linha é um objeto JSON, e o `type` diz qual:

| `type` | O que é | Campos |
| --- | --- | --- |
| `finding` | Um achado | `source`, o arquivo; `framework`; `payload`, a ordem do payload entre os daquele framework, a partir de 1; `rule`; `severity`; e `key_path`, o [caminho da chave](../adr/0019-a-key-path-reads-like-code-and-no-two-places-share-one.md) |
| `page` | Uma página, depois dos achados dela | `source`; `status`; e `reasons`, os motivos de ela não ter sido lida por inteiro |
| `summary` | A última linha | `format`, o número do formato; `version`, a do programa; e as contas: `pages`, `read`, `partial`, `unread`, `unknown` e `findings` |

- **Toda página tem uma linha,** também a que foi lida sem achado. Entre duas execuções, um achado que sumiu de uma
  página `read` não está mais naquele caminho. Se o caminho tem uma posição, como `[0]` ou `[\"\u20263\"]`, o dado pode
  só ter mudado de lugar, porque ela muda quando um item ou uma chave entra ou sai: compare também quantos achados há de
  cada regra. Confira que a página é a mesma: a tela de login também sai como `read`. Se a página não está na segunda,
  ninguém a examinou.
- **Sem a linha `summary`, o arquivo está cortado.** Um processo que para entre duas páginas deixa só linhas inteiras.
  Um arquivo vazio também pode ser um comando errado. Guarde cada execução no seu arquivo: num que junte várias, o corte
  de uma não aparece.
- **O `source` é o nome como você o passou,** e `-` é a entrada padrão. Um nome que não é um texto válido sai com
  `\ufffd` no lugar do que não deu para ler.
- **O `key_path` é `null`** quando o caminho é grande demais, ou quando os caminhos da página já somaram 10 MiB
  ([ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#os-achados)). O achado vale do mesmo
  jeito.
- **Num `key_path` com `[\"\u20263\"]`,** o nome da chave parece um dado, e saiu a posição dela: `\u2026` é o `…`. O
  mesmo sinal aparece em `names`, no lugar do nome ou do pedaço de endereço.
- **O `framework` é um nome fixo:** `inertia`, `livewire`, `next-pages-router` ou `nuxt`.
- **O arquivo só tem ASCII.** Um acento sai como `\u00e1`, e qualquer leitor de JSON o desfaz. O `jq` desfaz também o de
  um caractere que o terminal obedece: para mostrar um nome que veio da página, use `jq --ascii-output`.

O `status` é um destes:

| `status` | Quer dizer |
| --- | --- |
| `read` | A página foi lida por inteiro |
| `partial` | O que veio foi lido, e [falta uma parte](how-it-works.md#uma-página-examinada-em-parte) |
| `unread` | A página, ou um payload dela, não foi lida. Um achado do que foi lido sai do mesmo jeito |
| `unknown` | Nenhum framework conhecido, e a página não parece cortada |

Cada item de `reasons` tem um `code`. O `framework`, o `payload` e o `names` só aparecem onde a tabela os cita:

| `code` | Quando | Leva também |
| --- | --- | --- |
| `loaded-later` | O navegador busca depois uma parte dos dados | `framework`, e em `names` os nomes ou o endereço, sem limite de quantidade |
| `failed-on-the-server` | O servidor não conseguiu calcular uma parte | `framework` e `names` |
| `page-looks-cut` | Falta o `</html>`. Não sai se a página já é `unread` por outro motivo | |
| `payload-cut` | O payload acaba no meio | `framework` e `payload` |
| `invalid-json` | O payload não é um JSON válido, ou tem 128 níveis ou mais | `framework` e `payload` |
| `unexpected-shape` | O payload não tem a forma que o framework escreve | `framework` e `payload` |
| `payload-too-large` | Os payloads daquele framework passam de 10 MiB. No Nuxt, também quando a lista montada passa disso | `framework` e `payload` |
| `too-deep` | O payload passa de 127 níveis depois de montado. No Nuxt, também com mais de 100 tipos em volta de um valor | `framework` e `payload` |
| `framework-not-supported` | A página tem um framework que o programa conhece e ainda não lê | `framework`, com um item para cada um |
| `empty` | O arquivo está vazio | |
| `not-text` | Nenhum framework foi reconhecido, e há bytes que não são texto | |
| `is-a-folder` | É uma pasta | |
| `not-found` | O arquivo não existe | |
| `without-permission` | Falta permissão para ler o arquivo | |
| `file-too-large` | O arquivo passa de 50 MiB | |
| `read-failed` | Outro erro ao ler o arquivo. A mensagem do sistema sai só na saída de erro | |

Em `framework-not-supported`, o `framework` é `next-app-router`, `nuxt-in-javascript`, `old-livewire`, `sveltekit`,
`angular`, `solidstart`, `leptos`, `remix-and-react-router`, `astro` ou `react-on-rails`.

**O que pode mudar.** A partir da primeira versão publicada, um campo, um `type` ou um `code` novos podem aparecer sem
aviso: ignore o que você não conhece. Tirar ou renomear um campo, ou mudar o que ele quer dizer, muda o número em
`format`.

Um exemplo que lê este formato num CI está em [linha de comando](command-line.md#parar-só-com-um-achado-high).

## O formato `wlbr`

**Situação:** Decidido, sem código
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-formatos)).
O desenho da linha está em aberto.

O [`wlbr target`](https://github.com/murilobarbosa2002/wordlists-pt-br#uma-lista-sob-medida-para-o-alvo), do
`wordlists-pt-br`, monta uma lista de palavras com o vocabulário de um alvo. Este formato entrega a ele as rotas e os
nomes de campo que estão no payload:

- **Rotas e nomes de campo, sem o valor de cada campo.** Uma rota ou um nome pode ser, ele mesmo, um dado. Se um trecho
  do payload parece usar dado como nome de chave, como um e-mail, nenhum nome daquele trecho sai. Se os sinais usados no
  [caminho da chave](../adr/0019-a-key-path-reads-like-code-and-no-two-places-share-one.md#decisão) bastam para isso
  está em aberto.
- **A ligação é só por texto.** O `hydraleak` escreve, o `wlbr` lê, e nenhum dos dois chama o outro.
- **Um achado não muda o [código de saída](command-line.md#códigos-de-saída).**

Proposta, com uma linha por página:

```text
/conta?user=&name=&email=&password=&orders=&id=&document=
```

Com `wlbr target --output alvo.txt`, o `wlbr` grava duas listas: as palavras das rotas em `alvo.txt` e os nomes de campo
em `alvo-parameters.txt`.

**Leia a lista antes de entregá-la a alguém.** Um nome de pessoa usado como chave, como em `{"maria": 3}`, tem a forma
de um nome de campo e pode sair. As rotas e os nomes são do sistema testado, mesmo sem nenhum valor.

## O que não deve sair

| O quê | Onde | Situação |
| --- | --- | --- |
| O valor que está na página | No formato `wlbr` | Decidido, sem código |
| O valor que está na página | No formato `text` | Existe |
| O valor que está na página, o tamanho ou um hash dele | No formato `jsonl` | Existe |
| O e-mail, o CPF, o UUID ou o token que é, ele mesmo, um nome de chave | No caminho da chave e no nome ou no endereço dos dados que faltam | Existe, com os limites abaixo |
| O valor do cabeçalho que você passa, como um `Cookie` | Em nenhuma saída nem mensagem | Planejado |
| O trecho de um payload que não pôde ser lido | Em nenhuma mensagem | Existe |
| Um argumento inválido, como uma URL digitada direto no comando | Na mensagem de erro | Existe |

**O que pode sair mesmo assim,** no resultado ou nas mensagens:

- **A URL,** com o token, o documento ou o `usuario:senha@` que ela levar.
- **O caminho do arquivo,** como você o passou: um caminho absoluto leva o nome do usuário e o da pasta.
- **O caminho da chave,** quando a aplicação usa como nome de chave um dado que o programa não reconhece: um nome de
  pessoa, um nome de usuário, uma placa, um código curto ou um token só de minúsculas. Os casos conhecidos estão no
  [ADR-0019](../adr/0019-a-key-path-reads-like-code-and-no-two-places-share-one.md#consequências).
- **A rota,** no formato `wlbr`, quando um trecho dela é um dado, como em `/clientes/52998224725`. O que fazer com esse
  trecho está em aberto.
- **O nome ou o endereço dos dados** de uma página examinada em parte, com o mesmo limite. O endereço sai sem o que vem
  depois do `?`, e o pedaço que parece um dado sai como `…`: `/clientes/…/_payload.json`. Um dado que tem uma barra,
  como um CNPJ, vira dois pedaços, conferidos um a um, e o que não tem o sinal aparece:
  `/clientes/…/0000-00/_payload.json`. Se nenhum tem, o dado sai inteiro.

Por isso o resultado é dado de terceiro, mesmo sem nenhum valor ([privacidade][private-output]).

## Como guardar o resultado

**Situação:** Existe. O `jsonl` é o melhor para guardar: ele diz também o que não foi lido, e por quê.

```bash
hydraleak --html conta.html --format jsonl > achados.jsonl 2> mensagens.txt
echo "$?" > codigo.txt
```

- **Guarde os três.** O código diz se há achado ou, sem achado, se algo falhou. O que não foi lido está no `jsonl`, e as
  mensagens dizem o mesmo em português. Com o `text`, só elas dizem.
- **Guarde-os com os dados do teste,** fora de qualquer repositório, inclusive um privado. O `alvo.txt` do `wlbr` e a
  página salva, que traz todos os valores, vão junto. Por quanto tempo guardar está em
  [aspectos legais](../legal.md#as-páginas-baixadas-e-os-achados).
- **No PowerShell,** grave o código com `$LASTEXITCODE > codigo.txt`: o `$?` só diz `True` ou `False`. No Windows
  PowerShell 5.1, o `>` grava em UTF-16 ([documentação][powershell-encoding]), e o PowerShell 7, em UTF-8. No 5.1, rode
  antes `[Console]::OutputEncoding = [Text.Encoding]::UTF8`: sem isso, um acento no caminho da chave pode sair trocado
  no arquivo. O `jsonl` não tem acento, e no 5.1 grave-o com `hydraleak --html conta.html --format jsonl | Set-Content
  -Encoding ascii achados.jsonl`: um leitor de JSON pode recusar o UTF-16.

[private-output]: ../contributing/privacy.md#a-saída-da-ferramenta-e-o-html-salvo
[powershell-encoding]:
https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_character_encoding?view=powershell-5.1
