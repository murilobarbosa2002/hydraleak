# Saída

O que cada formato entrega, o que não deve sair e como guardar o resultado. O `text` e o `jsonl` existem, e o `wlbr` não
tem código. O que cada situação quer dizer está no [índice](README.md#o-que-cada-situação-quer-dizer).

Os exemplos usam a página `conta.html`, de [como funciona](how-it-works.md#um-exemplo), e navegações gravadas
inventadas. Os do `text` e do `jsonl` são o que o programa deu. O do `wlbr` foi escrito à mão, e pode mudar.

## Qual formato usar

**Situação:** O `text` e o `jsonl` existem. Sem a opção `--format`, sai o `text`. O `wlbr` está decidido, sem código
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-formatos)).

| `--format` | Para quê | Traz os achados? | Registra a página ou a resposta que não foi lida? |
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
  no HTML foi examinado, e a mensagem diz o que ficou fora dele, que a página parece cortada ou que só os primeiros
  achados saíram.
- **`Inertia #2`** é o segundo payload do Inertia na página. O número só aparece quando há mais de um do mesmo
  framework, e conta os que falharam. No Nuxt, um payload lido só em parte conta como dois: o que foi lido e a falha.
- **`props.clientes["…3"].password`** quer dizer que o nome daquela chave parece um dado, como um e-mail ou um CPF, e
  saiu a posição dela no objeto, a partir de 0. A conta segue a ordem dos bytes do nome, e não a da página. Com o JSON
  do payload num arquivo, `jq '.props.clientes | keys[3]' payload.json` mostra o nome. No Livewire e no Nuxt esse
  comando não serve, porque o caminho não é o do JSON cru. Se o caminho acaba na posição e a regra termina em `-value`,
  o dado é o nome da chave, o valor dela ou os dois: o [`--show-values`](#o-valor-de-um-achado) mostra o dado. Se são os
  dois, ele só mostra o valor: confira também o nome.
- **`ROOT_QUERY["clientes…1"].password`** quer dizer que o nome daquela chave tem os parâmetros de uma busca, como
  `clientes({"nome":"maria"})` ou `/api/clientes?nome=maria`. Sai o que vem antes deles, e a posição da chave no lugar
  do resto. Se não há nada antes, como em `["clientes",{"page":1}]`, do Pinia Colada, ou numa lista do SWR, sai só a
  posição, como `["…1"]`. O `keys[1]` do `jq` mostra o nome inteiro, com o mesmo limite no Livewire e no Nuxt.
- **`(caminho omitido)`** quer dizer que o caminho é grande demais, ou que os caminhos da página ou da resposta já
  chegaram ao teto: 10 vezes o tamanho dela, e no máximo 10 MiB
  ([ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#os-achados)). O achado vale do mesmo
  jeito.
- **O nome do arquivo sai como você o passou,** menos um caractere de controle ou invisível, que sai como `\u{1b}`. A
  entrada padrão, `-`, sai como `(entrada padrão)`.

Este formato é para pessoas, e pode mudar entre versões. Um programa deve ler o `jsonl`.

### O `text` de uma navegação

**Situação:** Existe
([ADR-0022](../adr/0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#o-que-sai)).

O `sessao.har` do exemplo tem a resposta do login, duas de uma lista de clientes, uma que se perdeu, um CSV e uma
imagem:

```text
$ hydraleak --har sessao.har
não lida: resposta 4, GET https://api.loja.exemplo/v1/pedidos: o corpo se perdeu, e o arquivo mostra que havia um
medium  token                JSON  resposta 1  POST https://loja.exemplo/api/entrar  token
medium  cpf-value            JSON  resposta 2  GET https://api.loja.exemplo/v1/lojas/…/clientes  data[0].document (4 lugares, em 2 respostas)
high    password             JSON  resposta 2  GET https://api.loja.exemplo/v1/lojas/…/clientes  data[0].password (4 lugares, em 2 respostas)
não examinadas: 1 de CSV
4 respostas: 3 lidas, 0 em parte, 1 não lida, 0 sem framework conhecido. 9 achados: 4 high, 5 medium
```

- **No lugar do arquivo saem a posição da resposta nele,** a contar de 1, o método e o endereço, só com [a
  rota](#o-que-sai-de-um-endereço). O nome do arquivo só aparece, antes da posição, se há mais de um no comando. `JSON`
  é uma resposta em JSON que não é de nenhum framework, ou um texto que é inteiro um dado, como um JWT.
- **Uma linha pode valer por vários lugares.** Ela junta os achados da mesma regra, no mesmo framework e no payload de
  mesmo número, com o mesmo método e o mesmo endereço mostrado, em que o caminho só muda no número do item de uma lista
  ou na posição de um nome trocado por `…`. Saem o primeiro caminho, a posição da primeira resposta e a conta: `(4
  lugares, em 2 respostas)`, ou `(50 lugares)` se eles estão numa resposta só. Sem a conta, é um lugar só.
- **Juntar pode esconder uma diferença.** Se um dos clientes não tem senha, a conta diz um lugar a menos, e não
  qual. Dois endereços que ficam iguais sem o dado, como o de duas lojas, contam como um. O `jsonl` mostra cada lugar.
- **Uma lista só de textos conta como um lugar,** com quantos itens tiver: 500 e-mails em `{"inscritos": [...]}` dão um
  achado da regra `email-value`, em `inscritos`. O `jsonl` faz o mesmo
  ([regras](rules.md#as-regras-de-hoje)).
- **`(raiz)`** no lugar do caminho quer dizer que o dado não tem chave: a resposta é só um texto, como um token, ou uma
  lista com textos.
- **`não examinadas`** conta as respostas de um tipo que o programa não examina: CSV, XML, PDF, formulário, texto,
  JavaScript, pedaço de HTML sem framework, WebSocket, EventSource ou outro tipo. Sem nenhuma, a linha não sai. Uma
  imagem, uma fonte, um áudio, um vídeo, um CSS, uma 204, um redirecionamento, mesmo que ele tivesse um corpo, e um
  pedido que ficou sem resposta não entram na conta ([o que falta sem
  aviso](how-it-works.md#o-que-falta-no-arquivo-sem-aviso)).
- **A última linha conta as respostas examinadas.** Um problema do arquivo inteiro, como um corte, conta como mais uma
  não lida.
- **Os achados de um arquivo saem quando ele acaba,** ou antes, se as linhas guardadas passam de 32 MiB. Aí, um achado
  que se repete pode sair em mais de uma linha.

### Como achar a resposta

**Situação:** Existe. O comando foi testado em 2026-12-30, com o `jq` 1.8.1.

O endereço pode sair incompleto, e a posição leva à resposta. O [`jq`](https://jqlang.org/) conta a partir de 0: a
`resposta 2` é a `entries[1]`, e a `resposta 37`, a `entries[36]`.

```text
$ jq '.log.entries[1].request.url' sessao.har
"https://api.loja.exemplo/v1/lojas/1001/clientes?pagina=1"
```

O corpo é um texto dentro do arquivo. Se o caminho de um achado tem a posição de um nome trocado, como em
`clientes["…0"].password`, o comando abaixo mostra o nome, se o corpo é um JSON. Aqui, o `mapa.har` tem uma resposta só.
Se a resposta tem `"encoding": "base64"`, ponha `@base64d |` antes do `fromjson`:

```text
$ jq '.log.entries[0].response.content.text | fromjson | .clientes | keys[0]' mapa.har
"ana@loja.exemplo"
```

Se o caminho passa por [um texto que é um JSON](how-it-works.md#um-json-guardado-num-texto), o `jq` para nele, com um
erro. Ponha um `fromjson` ali, ou dois, se o JSON foi codificado duas vezes. Para `data[0].meta.password`, em que `meta`
é um texto:

```bash
jq '.log.entries[0].response.content.text | fromjson | .data[0].meta | fromjson | .password' texto.har
```

Se a resposta é uma página HTML, salve o corpo num arquivo, com
`jq -r '.log.entries[0].response.content.text' sessao.har`, e siga [o que vale para uma página salva](#o-formato-text).

Sem o `.request.url`, saem a requisição e a resposta inteiras, com os cookies e todos os valores. Nos dois casos, o que
sai é dado de terceiro. Numa linha que junta várias respostas, a posição é a da primeira: as outras estão no `entry` do
`jsonl`.

## O formato `jsonl`

**Situação:** Existe
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-formatos)).

```text
$ hydraleak --html conta.html catalogo.html --format jsonl 2> mensagens.txt
{"type":"finding","source":"conta.html","framework":"inertia","payload":1,"rule":"cpf-value","severity":"medium","key_path":"props.orders[0].document"}
{"type":"finding","source":"conta.html","framework":"inertia","payload":1,"rule":"email-value","severity":"medium","key_path":"props.user.email"}
{"type":"finding","source":"conta.html","framework":"inertia","payload":1,"rule":"password","severity":"high","key_path":"props.user.password"}
{"type":"page","source":"conta.html","status":"read","reasons":[]}
{"type":"page","source":"catalogo.html","status":"partial","reasons":[{"code":"loaded-later","framework":"nuxt","names":["/catalogo/_payload.json"]}]}
{"type":"summary","format":1,"version":"0.1.0","pages":2,"read":1,"partial":1,"unread":0,"unknown":0,"findings":3}
```

A `catalogo.html` é uma página inventada do Nuxt que só traz o endereço dos dados, e sai [examinada em
parte](how-it-works.md#uma-página-examinada-em-parte).

Cada linha é um objeto JSON, e o `type` diz qual:

| `type` | O que é | Campos |
| --- | --- | --- |
| `finding` | Um achado | `source`, o arquivo; `framework`; `payload`, a ordem do payload entre os daquele framework, a partir de 1; `rule`; `severity`; e `key_path`, o [caminho da chave](../adr/0019-a-key-path-reads-like-code-and-no-two-places-share-one.md). Com o `--har`, também [`method`, `url` e `entry`](#o-jsonl-de-uma-navegação). Com `--show-values`, também [`value`, `value_length` e `found_in`](#o-valor-de-um-achado) |
| `page` | Uma página ou, com o `--har`, uma resposta, depois dos achados dela | `source`; `status`; e `reasons`, os motivos de ela não ter sido lida por inteiro. Com o `--har`, também `method`, `url` e `entry` |
| `summary` | A última linha | `format`, o número do formato; `version`, a do programa; e as contas: `pages`, `read`, `partial`, `unread`, `unknown` e `findings`. Com o `--har`, também `not_examined` |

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
- **O `key_path` é `null`** quando o caminho é grande demais, ou quando os caminhos da página ou da resposta já chegaram
  ao teto: 10 vezes o tamanho dela, e no máximo 10 MiB
  ([ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#os-achados)). O achado vale do mesmo
  jeito.
- **Num `key_path` com `[\"\u20263\"]`,** o nome da chave parece um dado ou começa pelos parâmetros de uma busca, e saiu
  a posição dela: `\u2026` é o `…`. Em `[\"clientes\u20261\"]`, saiu a posição no lugar dos parâmetros de uma busca. O
  mesmo sinal aparece em `names`, no lugar do nome ou do pedaço de endereço.
- **O `framework` é um nome fixo:** `inertia`, `livewire`, `next-pages-router` ou `nuxt`. Com o `--har`, também `json`,
  numa resposta em JSON que não é de nenhum deles e num texto que é inteiro um dado, como um JWT.
- **O arquivo só tem ASCII.** Um acento sai como `\u00e1`, e qualquer leitor de JSON o desfaz. O `jq` desfaz também o de
  um caractere que o terminal obedece: para mostrar um nome que veio da página, use `jq --ascii-output`.

O `status` é um destes:

| `status` | Quer dizer |
| --- | --- |
| `read` | A página ou a resposta foi lida por inteiro |
| `partial` | O que veio foi lido, e [falta uma parte](how-it-works.md#uma-página-examinada-em-parte) dos dados ou dos achados |
| `unread` | A página, a resposta ou um payload dela não foi lido. Um achado do que foi lido sai do mesmo jeito |
| `unknown` | Nenhum framework conhecido, e a página não parece cortada |

Cada item de `reasons` tem um `code`. Os outros campos só aparecem onde a tabela os cita. Numa resposta em JSON comum, o
payload é o corpo dela: o `framework` é `json`, e o `payload`, 1.

| `code` | Quando | Leva também |
| --- | --- | --- |
| `loaded-later` | O navegador busca depois uma parte dos dados | `framework`, e em `names` os nomes ou o endereço, sem limite de quantidade |
| `failed-on-the-server` | O servidor não conseguiu calcular uma parte | `framework` e `names` |
| `page-looks-cut` | Falta o `</html>`. Não sai se a página já é `unread` por outro motivo | |
| `json-in-text-not-read` | Um texto guarda [um JSON que não foi lido](how-it-works.md#um-json-guardado-num-texto) | `framework`; em `key_path`, o caminho do primeiro; em `texts`, quantos são; e em `failures`, os motivos: `cut`, `invalid-json`, `too-large` ou `too-deep` |
| `too-many-findings` | A página ou a resposta tem [mais de um achado para cada 2 bytes dela](how-it-works.md#uma-página-examinada-em-parte), e só os primeiros saíram | `framework` |
| `payload-cut` | O payload acaba no meio | `framework` e `payload` |
| `invalid-json` | O payload não é um JSON válido, ou tem 128 níveis ou mais | `framework` e `payload` |
| `unexpected-shape` | O payload não tem a forma que o framework escreve | `framework` e `payload` |
| `payload-too-large` | Os payloads daquele framework passam de 10 MiB. No Nuxt, também quando o dado montado passa disso ou de 100 vezes o tamanho da lista que está na página | `framework` e `payload` |
| `too-deep` | O payload passa de 127 níveis depois de montado. No Nuxt, também com mais de 100 tipos em volta de um valor | `framework` e `payload` |
| `framework-not-supported` | A página ou a resposta é de um framework que o programa conhece e ainda não lê | `framework`, com um item para cada um |
| `format-not-supported` | A resposta está em outro formato que o programa conhece e ainda não lê | `format`, que é `livewire-update` ou `json-lines` |
| `body-lost` | A resposta está sem o corpo, e o arquivo mostra que havia um | |
| `body-too-large` | O corpo da resposta passa de 50 MiB | |
| `invalid-base64` | O corpo da resposta está num base64 inválido | |
| `empty` | O arquivo está vazio | |
| `not-text` | Nenhum framework foi reconhecido, e há bytes que não são texto | |
| `is-a-folder` | É uma pasta | |
| `not-found` | O arquivo não existe | |
| `without-permission` | Falta permissão para ler o arquivo | |
| `file-too-large` | O arquivo de `--html` passa de 50 MiB, ou o de `--har`, de 512 MiB. No segundo caso, o começo foi examinado | |
| `read-failed` | Outro erro ao ler o arquivo. A mensagem do sistema sai só na saída de erro | |
| `is-a-har` | Um arquivo HAR foi passado ao `--html` | |
| `not-a-har` | O arquivo de `--har` não é um HAR, como uma página ou outro JSON | |
| `har-cut` | O HAR acaba no meio, e só o que veio antes foi examinado | |
| `invalid-har` | O HAR tem um erro no JSON, e só o que veio antes foi examinado | |
| `unexpected-har` | Um campo do arquivo não tem a forma de um HAR, e só o que veio antes foi examinado | |
| `har-in-utf16` | O HAR está em UTF-16 | |
| `without-responses` | O HAR não tem nenhuma resposta, ou só pedidos que ficaram sem ela | |
| `nothing-examined` | Nenhuma resposta do HAR é de um tipo que o programa examina | |
| `without-bodies` | Nenhuma resposta do HAR tem corpo | |

Em `framework-not-supported`, o `framework` é `next-app-router`, `nuxt-in-javascript`, `old-livewire`, `sveltekit`,
`angular`, `solidstart`, `leptos`, `remix-and-react-router`, `astro` ou `react-on-rails`.

### O `jsonl` de uma navegação

**Situação:** Existe
([ADR-0022](../adr/0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#o-que-sai)).

O `clientes.har` do exemplo tem uma lista com um cliente, uma resposta que se perdeu e um CSV:

```text
$ hydraleak --har clientes.har --format jsonl 2> mensagens.txt
{"type":"finding","source":"clientes.har","method":"GET","url":"https://api.loja.exemplo/v1/lojas/\u2026/clientes","entry":1,"framework":"json","payload":1,"rule":"cpf-value","severity":"medium","key_path":"data[0].document"}
{"type":"finding","source":"clientes.har","method":"GET","url":"https://api.loja.exemplo/v1/lojas/\u2026/clientes","entry":1,"framework":"json","payload":1,"rule":"password","severity":"high","key_path":"data[0].password"}
{"type":"page","source":"clientes.har","method":"GET","url":"https://api.loja.exemplo/v1/lojas/\u2026/clientes","entry":1,"status":"read","reasons":[]}
{"type":"page","source":"clientes.har","method":"GET","url":"https://api.loja.exemplo/v1/pedidos","entry":2,"status":"unread","reasons":[{"code":"body-lost"}]}
{"type":"summary","format":1,"version":"0.1.0","pages":2,"read":1,"partial":0,"unread":1,"unknown":0,"findings":2,"not_examined":{"csv":1}}
```

- **O achado e a linha `page` de uma resposta ganham três campos:** `method`; `url`, só com o host e [a
  rota](#o-que-sai-de-um-endereço); e `entry`, a posição da resposta no arquivo, a contar de 1. O `source` é o arquivo.
  Com o `--html`, esses campos não existem.
- **O `method` ou o `url` é `null`** se o arquivo não o traz, e `…` se não tem a forma de um método ou de um endereço.
- **Nada é juntado:** cada lugar tem a sua linha. Uma lista só de textos é um lugar.
- **O `not_examined` conta por tipo o que não foi examinado.** As chaves são `csv`, `xml`, `pdf`, `form`, `text`,
  `javascript`, `piece-of-html`, `websocket`, `event-source` e `other`, e só vem a que tem alguma resposta. Essas
  respostas não têm linha `page`. Não aparecem em lugar nenhum uma imagem, uma fonte, um áudio, um vídeo, um CSS, uma
  resposta sem corpo e sem sinal de que havia um, como a 204, um redirecionamento e um pedido que ficou sem resposta ([o
  que falta sem aviso](how-it-works.md#o-que-falta-no-arquivo-sem-aviso)).
- **Uma linha `page` sem `method`, `url` e `entry` fala do arquivo inteiro,** como de um que está cortado. Ela conta em
  `pages` e em `unread`.
- **A linha de uma resposta perdida, e a de uma página do Inertia ou do Nuxt que deixou dados para depois, só saem no
  fim do arquivo.** As outras saem na hora. Com um service worker, o navegador pode gravar a mesma resposta duas vezes,
  e só uma com o corpo: nesse caso, a outra não ganha linha. Se um payload do mesmo framework da página não foi lido, a
  dela sai na hora ([quando](how-it-works.md#como-ver-o-resto)).
- **Um `key_path` vazio, `""`,** é um dado sem chave, o `(raiz)` do `text`.
- **Para comparar duas gravações,** use `method`, `url`, `rule` e `key_path`, e não o `entry`: a posição muda de uma
  gravação para a outra.

### O que pode mudar

Um campo, um `type`, um `code`, uma `rule` ou um `framework` novos podem aparecer sem aviso. Ignore um campo ou um
`type` que você não conhece. Um achado de uma `rule` nova conta como os outros, pela `severity`, e uma página com um
`code` novo, pelo `status`. Tirar ou renomear um campo, ou mudar o que ele quer dizer, muda o número em `format`. Isso
vale desde a `0.1.0`, a primeira versão final.

Um exemplo que lê este formato num CI está em [linha de comando](command-line.md#parar-só-com-um-achado-high).

## O valor de um achado

**Situação:** Existe
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-formatos)).

Sem pedir, nenhum valor sai. Para conferir um achado ou prová-lo num relatório, use `--show-values`:

```text
$ hydraleak --html conta.html --show-values
aviso: o resultado traz os valores achados, que podem ser dado de terceiro; guarde-o como a própria página
medium  cpf-value            Inertia  conta.html  props.orders[0].document
        valor: "529.982.247-25"
medium  email-value          Inertia  conta.html  props.user.email
        valor: "ana@loja.exemplo"
high    password             Inertia  conta.html  props.user.password
        valor: "$2b$10$exemplo"
1 página: 1 lida, 0 em parte, 0 não lidas, 0 sem framework conhecido. 3 achados: 1 high, 2 medium
```

- **No `text`, o valor vai na linha de baixo,** com até 200 caracteres. Um maior sai cortado, como em `(200 de 5000
  caracteres)`. Numa linha que junta 150 lugares, sai o valor do primeiro: é uma amostra, e o `jsonl` traz todos.
- **No `jsonl`, o achado ganha dois ou três campos:** `value`, com até 8 KiB; `value_length`, o número de caracteres do
  valor inteiro, só se ele foi cortado; e `found_in`, que diz se o dado é o `value` ou o `name` da chave.

  ```json
  {"type":"finding","source":"conta.html","framework":"inertia","payload":1,"rule":"password","severity":"high","key_path":"props.user.password","value":"$2b$10$exemplo","found_in":"value"}
  ```

- **O valor é o que a regra aceitou:** um texto, um número ou `true`. Numa lista, é o primeiro que ela aceita. Um CPF ou
  um e-mail que é o nome da chave sai como `nome da chave: "ana@loja.exemplo"`. Se o nome e o valor são dados, sai o
  valor. Um número com mais de 15 algarismos pode sair arredondado, como o navegador também o lê: confira-o na página.
- **O que sai vem da página,** e um caractere que o terminal obedeceria sai escapado, como `\u{1b}`.
- **Os textos de uma página ou de uma resposta somam até 10 vezes o tamanho dela, e no máximo 10 MiB.** O achado que
  passa disso sai sem o valor: `(omitido, porque os valores já chegaram ao limite)`, no `text`, e `null`, no `jsonl`.
- **O caminho não muda.** Um nome de chave ou os parâmetros de uma busca que saem como posição continuam assim, também com
  a opção.
- **O resultado passa a valer o mesmo que a página.** Não o deixe no log de um CI, e [guarde-o](#como-guardar-o-resultado)
  com os dados do teste.

## O formato `wlbr`

**Situação:** Decidido, sem código
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-formatos)).
O desenho da linha está em aberto.

O [`wlbr target`](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/docs/guide/target-list.md), do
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
| O valor que está na página | No formato `text`, sem `--show-values` | Existe |
| O valor que está na página, o tamanho ou um hash dele | No formato `jsonl`, sem `--show-values` | Existe |
| O valor que está na página | Em nenhuma mensagem, também com `--show-values` | Existe |
| O e-mail, o CPF, o UUID ou o token que é, ele mesmo, um nome de chave | No caminho da chave e no nome ou no endereço dos dados que faltam | Existe, com os limites abaixo |
| Uma chave da Stripe, do GitHub ou da AWS, ou outra forma que uma [regra de valor](rules.md#as-regras-de-hoje) conhece, no meio de um nome de chave | No caminho da chave e no nome ou no endereço dos dados que faltam | Existe, com os limites abaixo |
| Os parâmetros de uma busca, num nome de chave como `clientes({"nome":"maria"})` ou `/api/clientes?nome=maria` | No caminho da chave | Existe, com os limites abaixo |
| O valor do cabeçalho que você passa, como um `Cookie` | Em nenhuma saída nem mensagem | Planejado |
| O trecho de um payload que não pôde ser lido | Em nenhuma mensagem | Existe |
| Um cookie, o valor de um cabeçalho e o corpo de uma requisição, como a senha digitada no login, que estão num arquivo HAR | Em nenhuma saída nem mensagem | Existe |
| O `usuario:senha@` e o que vem depois do `?`, do `#` e do `;`, no endereço de uma resposta | Em nenhuma saída nem mensagem | Existe |
| A senha de uma URL que está dentro do caminho de outra, com o usuário e o servidor | No endereço de uma resposta e no dos dados que faltam | Existe, com [os limites da regra](#o-que-sai-de-um-endereço) |
| Um pedaço que não parece rota, no endereço de uma resposta | Em nenhuma saída nem mensagem | Existe, com [os limites da regra](#o-que-sai-de-um-endereço) |
| Um argumento inválido, como uma URL digitada direto no comando | Na mensagem de erro | Existe |

**O que pode sair mesmo assim,** no resultado ou nas mensagens:

- **A URL de uma lista,** que ainda não tem código, com o token, o documento ou o `usuario:senha@` que ela levar.
- **O host e a rota de uma resposta,** com o `--har`, e o dado que [parece rota](#o-que-sai-de-um-endereço).
- **O caminho do arquivo,** como você o passou: um caminho absoluto leva o nome do usuário e o da pasta.
- **O caminho da chave,** quando a aplicação usa como nome de chave um dado que o programa não reconhece: um nome de
  pessoa, um nome de usuário, uma placa, um código curto, um token que nenhuma regra conhece e que não parece sorteado,
  como uma chave de teste da Stripe só com letras, um dado codificado duas vezes ou um parâmetro numa forma
  desconhecida, como `Cliente:maria-silva` ou `clientes/maria silva?placa=ABC1D23`. Os casos conhecidos estão no
  [ADR-0019](../adr/0019-a-key-path-reads-like-code-and-no-two-places-share-one.md#consequências).
- **A rota,** no formato `wlbr`, quando um trecho dela é um dado, como em `/clientes/52998224725`. O que fazer com esse
  trecho está em aberto.
- **O nome ou o endereço dos dados** de uma página examinada em parte, com o mesmo limite e mais um: os parâmetros de
  uma busca num desses nomes ainda aparecem, como em `clientes({"nome":"maria"})`. O endereço sai sem o que vem depois
  do `?`, e o pedaço que parece um dado sai como `…`: `/clientes/…/_payload.json`. Um dado que tem uma barra, como um
  CNPJ ou um hash de senha, vira dois pedaços, conferidos um a um, e o que não tem o sinal aparece:
  `/clientes/…/0000-00/_payload.json`. Se nenhum tem, o dado sai inteiro. A senha de uma URL some antes disso, como em
  `/p/postgres://…/loja/_payload.json`, com os limites da próxima seção. Com o `--har`, vale nesse endereço a regra da
  próxima seção.

Por isso o resultado é dado de terceiro, mesmo sem nenhum valor ([privacidade][private-output]).

### O que sai de um endereço

**Situação:** Existe
([ADR-0022](../adr/0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#o-que-sai)).

Com o `--har`, só saem o host e os pedaços do caminho que parecem rota. Os outros pedaços viram `…`, e o que vem depois
do `?`, do `#` ou do `;` some. Vale no `text`, no `jsonl` e nas mensagens:

| No arquivo | Na saída |
| --- | --- |
| `https://api.loja.exemplo/v1/clientes/52998224725` | `https://api.loja.exemplo/v1/clientes/…` |
| `https://loja.exemplo/reset-password/9f86d081884c7d65?email=ana%40loja.exemplo` | `https://loja.exemplo/reset-password/…` |
| `https://loja.exemplo/clientes;cpf=52998224725/pedidos#ana` | `https://loja.exemplo/clientes/pedidos` |
| `https://ana:segredo@api.loja.exemplo/v1/conta` | `https://api.loja.exemplo/v1/conta` |
| `https://proxy.exemplo/x/postgres://loja:segredo/1@banco.exemplo/loja` | `https://proxy.exemplo/x/postgres://…/loja` |
| `https://proxy.exemplo/x/postgres%3A//loja%3Asegredo/1%40banco.exemplo/loja` | `https://proxy.exemplo/x/…//…/loja` |
| `https://proxy.exemplo/x/jdbc:oracle:thin:loja/segredo@banco.exemplo:1521:XE` | `https://proxy.exemplo/x/jdbc:oracle:…` |
| `https://52998224725.clientes.loja.exemplo/api/me` | `https://….clientes.loja.exemplo/api/me` |
| `https://loja.exemplo/usuarios/ana.exemplo/ana90` | O mesmo endereço, com o nome da pessoa |
| `data:application/json;base64,eyJ9` | `data:…` |

- **Parece rota** uma palavra de até 40 letras, sem acento, uma versão, como `v1` ou `v2.10.3`, e uma palavra de até 12
  letras com até 3 algarismos no fim, como `oauth2`. Também contam as que `-`, `_`, `.` ou `:` ligam, como
  `meus-pedidos.json`.
- **Some uma rota que não tem essa forma,** como `2fa` e `events.k8s.io`, e um pedaço com uma palavra de 12 letras ou
  mais que parece sorteada, como a de um token. Um nome feito de palavras muito curtas, como `getAllByOrgId`, some junto.
  Duas rotas assim saem iguais, e o `text` as junta. Ache o endereço inteiro [pela posição](#como-achar-a-resposta).
- **Some uma chave da Stripe, do GitHub ou da AWS,** mesmo só com letras ou colada a outra palavra. Vale para a forma de
  toda [regra que só olha o valor](rules.md#as-regras-de-hoje), se ela cabe inteira num pedaço do caminho ou do host. O
  navegador grava o host em minúsculas, e por isso ali o identificador da AWS ainda aparece.
- **Some a senha de uma URL que está dentro do caminho,** com o usuário e o servidor, também se ela tem `/`, `;`, `?` ou
  `#`. Vale também numa URL codificada, como `postgres%3A//`, e, com o `--html`, no endereço dos dados que faltam. Ela é
  reconhecida por um `esquema:/`, com uma barra ou mais, seguido de um texto com `:`. Some tudo até o servidor que vem
  depois do último `@`, ou até o fim, se não há um `@` adiante. Uma porta sem um `@` adiante, como em
  `https://loja.exemplo:8443/v1`, não conta como senha. Some junto uma rota com essa forma: o resto de
  `at://did:plc:exemplo/posts`, e o servidor e o `v1` de `https://loja.exemplo:8443/v1/@escopo/pacote`.
- **Um pedaço dessa senha ainda pode aparecer** se ela tem um `?` ou um `#` e, antes dele, um `@`, uma barra logo no
  começo ou um começo que parece uma porta, como em `12345/forte?1`. Aparece também se a URL está codificada duas vezes
  ou só em parte, ou se a senha está num parâmetro fora de um `jdbc:`, como em `sqlserver://banco;password=` ([os
  casos](../adr/0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#consequências)).
- **De um endereço `jdbc:`, só sai o começo,** como em `jdbc:oracle:…`, porque cada banco põe a senha num lugar. Some
  tudo o que vem depois, mesmo sem senha.
- **Ainda sai um dado que parece palavra:** um nome de pessoa ou de usuário, como `ana.exemplo` e `ana90`, um assunto,
  como em `/exames/hiv`, e um token que só tem letras e que nenhuma regra conhece, como uma chave de teste da Stripe. Em
  20 mil tokens sorteados de 20 letras e algarismos, saíram 88.
- **O host diz de que sistema é a resposta.** Nele, viram `…` os pedaços de um número com 7 algarismos ou mais, também
  com ponto ou hífen no meio, como o de um CPF ou o de `ec2-203-0-113-25`, um UUID e um pedaço com mais de 40 letras. Um
  IP sai inteiro. Um nome ou um token mais curto no subdomínio ainda sai.
- **O caminho da chave segue outra regra,** a [das
  chaves](../adr/0019-a-key-path-reads-like-code-and-no-two-places-share-one.md#decisão). Se o corpo usa um endereço
  como nome de chave, ele sai no caminho sem o que vem depois do `?`, mas com um pedaço que não parece rota, como a
  placa em `/clientes/ABC1D23`.
- **Um endereço longo para perto de 300 bytes,** com `…` no fim.

## Como guardar o resultado

**Situação:** Existe. O `jsonl` é o melhor para guardar: ele diz também o que não foi lido, e por quê.

```bash
hydraleak --html conta.html --format jsonl > achados.jsonl 2> mensagens.txt
echo "$?" > codigo.txt
```

- **Guarde os três.** O código diz se há achado ou, sem achado, se algo falhou. O que não foi lido está no `jsonl`, e as
  mensagens dizem o mesmo em português. Com o `text`, só elas dizem.
- **Guarde-os com os dados do teste,** fora de qualquer repositório, inclusive um privado. O `alvo.txt` do `wlbr`, a
  página salva, que traz todos os valores, e o arquivo HAR vão junto. Por quanto tempo guardar está em
  [aspectos legais](../legal.md#as-páginas-baixadas-e-os-achados).
- **Um resultado com `--show-values` é tão sensível quanto a página.** Para um relatório, copie só a amostra que prova o
  achado.
- **O arquivo HAR é o mais perigoso deles.** Quem o recebe pode entrar na conta de quem gravou, com [a senha do login ou
  um token](command-line.md#como-gravar-uma-navegação). Não o envie a ninguém, nem o anexe numa issue, num pull request
  ou no resultado de um CI. Apague-o no prazo combinado com o dono do sistema.
- **No PowerShell,** grave o código com `$LASTEXITCODE > codigo.txt`: o `$?` só diz `True` ou `False`. No Windows
  PowerShell 5.1, o `>` grava em UTF-16 ([documentação][powershell-encoding]), e o PowerShell 7, em UTF-8. No 5.1, rode
  antes `[Console]::OutputEncoding = [Text.Encoding]::UTF8`: sem isso, um acento no caminho da chave pode sair trocado
  no arquivo. O `jsonl` não tem acento, e no 5.1 grave-o com `hydraleak --html conta.html --format jsonl | Set-Content
  -Encoding ascii achados.jsonl`: um leitor de JSON pode recusar o UTF-16. Ainda no 5.1, o `2>` põe em volta da primeira
  mensagem um texto de erro do PowerShell, `NativeCommandError`, que pode trazer o caminho da sua pasta. Não é uma falha
  do programa.

[private-output]: ../contributing/privacy.md#a-saída-da-ferramenta-e-o-html-salvo
[powershell-encoding]:
https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_character_encoding?view=powershell-5.1
