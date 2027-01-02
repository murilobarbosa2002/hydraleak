# Como funciona

O caminho de uma página ou de uma resposta até o achado, o que a ferramenta não vê e o que um resultado vazio quer
dizer. O que cada situação quer dizer está no [índice](README.md#o-que-cada-situação-quer-dizer).

## O caminho de uma página

**Situação:** Existe para uma página salva do Inertia, do Livewire 3 e 4, do Next.js com Pages Router ou do Nuxt 3 e 4,
com as regras de hoje. Falta código para baixar, para extrair os outros frameworks e para o formato `wlbr`
([ADR-0016](../adr/0016-hydraleak-only-requests-the-urls-it-receives.md),
[ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#decisão)).

| Passo | Recebe | Devolve |
| --- | --- | --- |
| 1. Ler a entrada | Os arquivos de `--html`, ou a lista de URLs | As páginas a examinar |
| 2. Baixar, só quando a entrada é uma lista de URLs | Uma URL da lista | O HTML e os cabeçalhos da resposta |
| 3. Reconhecer | O HTML | O framework, ou nenhum conhecido |
| 4. Extrair | O HTML de um framework reconhecido | Cada payload de hidratação como dado, com a rota, se a página a diz, e o nome ou o endereço dos dados que faltam no HTML, ou a falha de leitura dele |
| 5. Percorrer | O payload | Cada chave e cada item de lista, com o valor e o caminho dele |
| 6. Aplicar as [regras](rules.md) | As chaves e os valores | Os achados: o caminho da chave, a regra, a severidade e, com `--show-values`, o valor |
| 7. Relatar | Os achados, os nomes ou os endereços dos dados que faltam, as páginas que não foram lidas e, para o `wlbr`, as rotas e os nomes de campo | A [saída](output.md) e o [código](command-line.md#códigos-de-saída) |

- **Nada volta ao passo 2.** Um endereço achado na página é dado, e nunca vira requisição.
- **O JavaScript da página não é executado.** O payload é lido como texto.
- **Os passos 3 a 6 ficam na biblioteca,** em que o `clippy` recusa rede e disco. Quem audita acha as travas e os
  limites delas no [ADR-0014](../adr/0014-the-library-only-has-rules-and-the-program-lives-in-src-bin-hydraleak.md).

## Um exemplo

**Situação:** Existe. A página é inventada.

O arquivo `conta.html` é a resposta de uma aplicação com Inertia. A tela mostra só o nome:

```html
<!doctype html>
<html>
  <body>
    <div id="app"></div>
    <script data-page="app" type="application/json">
      {
        "component": "Conta",
        "props": {
          "user": {"name": "Ana Exemplo", "email": "ana@loja.exemplo", "password": "$2b$10$exemplo"},
          "orders": [{"id": 7, "document": "529.982.247-25"}]
        },
        "url": "/conta",
        "version": "1"
      }
    </script>
  </body>
</html>
```

1. **Ler a entrada.** O comando é `hydraleak --html conta.html`: uma página.
2. **Baixar.** Não acontece, porque a página já está salva.
3. **Reconhecer.** A tag `<script data-page="app" type="application/json">` é a do Inertia
   ([fontes](../framework-sources.md#inertia)).
4. **Extrair.** O payload é o JSON dentro dela. Os dados da aplicação estão em `props`.
5. **Percorrer.** Cada chave e cada item de lista do payload ganha um caminho, inclusive `props.user` e
   `props.orders[0]`. Um texto que é um JSON é aberto, e o caminho segue por dentro dele. Em `props`, os que têm um
   valor simples são estes:

   | Caminho da chave | Valor na página |
   | --- | --- |
   | `props.user.name` | `Ana Exemplo` |
   | `props.user.email` | `ana@loja.exemplo` |
   | `props.user.password` | `$2b$10$exemplo` |
   | `props.orders[0].id` | `7` |
   | `props.orders[0].document` | `529.982.247-25` |

6. **Aplicar as regras.** São três achados:

   | Caminho da chave | O que a regra viu |
   | --- | --- |
   | `props.user.email` | O valor tem a forma de um e-mail |
   | `props.user.password` | A chave tem nome de senha. O hash do exemplo é curto demais para uma regra de valor |
   | `props.orders[0].document` | O valor é um CPF válido, e o nome da chave não diz isso |

7. **Relatar.** Os três saem sem o valor, que só aparece com [`--show-values`](output.md#o-valor-de-um-achado), e o
   código de saída é 1. A mesma página aparece em cada formato na página da [saída](output.md).

O conserto é no servidor: mandar em `props` só o nome. O que fazer em cada framework está no
[`README.md`](../../README.md#frameworks).

## O caminho de uma resposta

**Situação:** Existe
([ADR-0022](../adr/0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#decisão)). Testado
até 2027-01-01 com arquivos do Chrome 159 e do Firefox 162, com e sem janela ([o que foi
testado](command-line.md#como-gravar-uma-navegação)).

Um arquivo HAR é a navegação que a aba de rede do navegador gravou. O `--har` examina as respostas dele, uma por vez, e
nenhum endereço do arquivo vira requisição:

1. **Ler.** O programa guarda de cada resposta o corpo e o que ajuda a entendê-lo, como o método, o endereço, o status,
   o tipo e o tamanho. Os cookies, o corpo das requisições e o valor dos cabeçalhos são pulados. A exceção é o
   `Content-Length`, que mostra um corpo que se perdeu.
2. **Reconhecer.** O começo do corpo decide antes do tipo que o servidor declarou: um JSON chamado de `text/html` é lido
   como JSON. Há duas exceções. O que o servidor chama de imagem, fonte, áudio, vídeo, CSS ou JavaScript nunca é
   examinado. E um formato sem leitor é reconhecido antes, pelo tipo, pelo endereço ou pela forma do corpo, também num
   JavaScript, e sai como não lido.
3. **Examinar,** conforme a tabela abaixo.
4. **Relatar.** Cada achado sai com o método, o endereço e a posição da resposta no arquivo, a contar de 1. Do endereço,
   só sai o que parece rota ([o que sai de um endereço](output.md#o-que-sai-de-um-endereço)).

| A resposta | O que o programa faz | Na conta final |
| --- | --- | --- |
| Uma página, ou um pedaço de HTML com um framework que o programa conhece | O mesmo que com uma [página salva](#o-caminho-de-uma-página) | Lida, em parte, não lida ou sem framework conhecido |
| O JSON que o Inertia busca ao navegar, ou o `_payload.json` do Nuxt | Passa pelo leitor da página ([como cada um é reconhecido](../framework-sources.md#o-que-o-navegador-busca-depois)) | Lida, em parte ou não lida |
| Outro JSON | Aplica as [regras](rules.md) a cada chave e a cada valor | Lida, em parte, se guarda num texto [um JSON que não foi lido](#um-json-guardado-num-texto), ou não lida, se está cortado, tem um erro ou passa de 10 MiB |
| Um texto de até 64 KiB que é inteiro um dado, como um JWT, um CPF ou um e-mail | Aplica as regras que olham o valor. Um JSON entre aspas é [aberto](#um-json-guardado-num-texto) e passa por todas | Lida, ou em parte, se esse JSON não foi lido |
| Um formato conhecido e sem leitor: o do App Router do Next.js, do Remix e React Router, do SvelteKit, também na resposta de um formulário ou de uma função remota, do Astro e do Nuxt em JavaScript, o `update` do Livewire, também o da 1 e o da 2, uma server function do SolidStart e o JSON por linha ([como cada um é reconhecido](../framework-sources.md#o-que-o-navegador-busca-depois)) | Só diz o nome. Lido como um JSON comum, ele passaria por limpo ou daria o achado errado | Não lida |
| Uma página, um JSON, um `text/plain`, um `application/octet-stream` ou uma resposta sem tipo, com um corpo que o arquivo mostra que existia e não traz, que passa de 50 MiB ou que está num base64 inválido | Diz o motivo | Não lida |
| CSV, XML, PDF, formulário, outro texto, JavaScript, pedaço de HTML sem framework, WebSocket, EventSource ou outro tipo | Não examina | Não entra. A linha `não examinadas`, antes dela, diz quantas são de cada tipo |
| Imagem, fonte, áudio, vídeo e CSS. Também a resposta que não tem corpo, como a 204 | Não examina | Não entra, nem na linha `não examinadas` |

**Um pedaço de HTML com um framework não tem `</html>`,** mesmo inteiro. Ele sai como examinado em parte, com o aviso de
que parece cortado, e sem achado o código é 2. O que veio foi todo examinado.

Um arquivo cortado, com um erro no meio ou com mais de 512 MiB é examinado até ali, e conta como mais uma resposta não
lida.

### Uma navegação inteira

O arquivo `loja.har` é inventado. Nele, alguém entra na loja e abre a tela de clientes, que só mostra o nome de cada
um:

| Posição | A resposta | O que acontece com ela |
| --- | --- | --- |
| 1 | A página `/clientes`, quase vazia, que monta a tela com o JavaScript | Sai como sem framework conhecido |
| 2 e 3 | `/app.js` e `/logo.png` | Não são examinados. O JavaScript entra na conta por tipo, e a imagem, não |
| 4 | `/locales/pt.json`, com `{"login":{"password":"Senha"}}` | É lida, e o rótulo é [calado](rules.md#as-regras-de-hoje) |
| 5 | O login, que devolve `{"token":"t1-inventado"}` | O token é achado, e ali ele é [esperado](rules.md#como-conferir-um-achado). A senha digitada vai no corpo da requisição, que é pulado |
| 6 e 7 | Duas páginas da lista de clientes, com 50 em cada uma, o CPF e o hash da senha | São 200 achados, que o `text` junta em duas linhas. O hash do exemplo, `$2b$10$exemplo`, é curto demais para uma regra de valor: um bcrypt inteiro daria mais uma linha, da `password-hash-value` |
| 8 | A mesma lista em CSV | Não é examinada, mesmo com um CPF dentro |

```text
$ hydraleak --har loja.har
sem framework conhecido: resposta 1, GET https://loja.exemplo/clientes
medium  token                JSON  resposta 5  POST https://api.loja.exemplo/v1/login  token
medium  cpf-value            JSON  resposta 6  GET https://api.loja.exemplo/v1/lojas/…/clientes  data[0].document (100 lugares, em 2 respostas)
high    password             JSON  resposta 6  GET https://api.loja.exemplo/v1/lojas/…/clientes  data[0].password (100 lugares, em 2 respostas)
não examinadas: 1 de CSV, 1 de JavaScript
5 respostas: 4 lidas, 0 em parte, 0 não lidas, 1 sem framework conhecido. 201 achados: 100 high, 101 medium
```

O conserto é na API: devolver de cada cliente só o que a tela usa.

### O que falta no arquivo sem aviso

O navegador não grava todos os corpos. O programa dá um deles como perdido quando o arquivo traz um sinal de que ele
existia: um tamanho diferente de zero, um erro do navegador ou um `Content-Length` de mais de 32 bytes. O
`net::ERR_ABORTED` não conta como sinal, porque o Chrome o grava também numa resposta inteira.

**Sem sinal, o programa não avisa,** e a resposta não entra em nenhuma conta. É o que pode acontecer com estas, vistas
em 2026-12-29 no Chrome 159 e no Firefox 162:

- **Nos dois,** o corpo de um redirecionamento, que nunca é dado como perdido, mesmo com um sinal.
- **No Chrome,** a resposta que a página pediu e nunca leu, a de outro site pedida com `no-cors`, a de um `prefetch`, um
  CSV baixado e o que um SharedWorker pede.
- **No Firefox,** o que o service worker busca sozinho.

**Um pedido que ficou sem resposta também passa sem aviso.** O navegador o grava com o `status` 0, quando a rede falha
ou o próprio navegador o barra, e o programa não o conta, mesmo que o erro esteja gravado. Se a chamada principal da API
falhou, o código pode ser 0. Este comando mostra quais foram:

```bash
jq -r '.log.entries[] | select(.response.status == 0) | .request.url' sessao.har
```

O endereço sai inteiro, com o que vem depois do `?`: é [dado de terceiro](output.md#como-achar-a-resposta).

Também não há aviso das páginas anteriores, se o navegador não estava configurado para mantê-las ([como
gravar](command-line.md#como-gravar-uma-navegação)).

## Uma página examinada em parte

**Situação:** Existe para os frameworks que o programa lê (ADR-0017, para [o
nome](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#a-página-que-só-traz-o-nome-dos-dados)
e para [o
endereço](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#a-página-que-só-traz-o-endereço-dos-dados)).
Para um texto, a decisão está no
[ADR-0018](../adr/0018-an-extractor-returns-every-payload-and-a-failed-read-is-never-silent.md#um-json-guardado-num-texto),
e para os achados que passam do teto, no
[ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#os-achados). O `--format wlbr` ainda não
tem código.

O HTML pode não trazer todos os dados. Uma página de um framework que o programa lê, sem `</html>`, parece cortada, e o
corte pode ter levado uma parte deles. No Inertia, a página deixa um dado para uma segunda requisição e só traz o nome
dele, ou diz o nome de um dado que falhou no servidor. No Next.js com `fallback: true`, a página de espera chega com
`pageProps` vazio. No Livewire, um componente com `lazy` ou `defer` não traz o que o `mount()` calcula nem os
componentes filhos. No padrão do Nuxt 3.21 e 4.7, uma rota pré-renderizada, `isr` ou `swr` só traz o endereço dos dados,
em `_payload.json` ([fontes](../framework-sources.md#nuxt)). Uma página de qualquer um deles também pode guardar, num
texto, [um JSON que não foi lido](#um-json-guardado-num-texto). E uma lista do Nuxt, que escreve um dado uma vez e o
cita em vários lugares, pode repetir os mesmos dados até passar de um achado para cada 2 bytes da página: os primeiros
saem, e os outros, não. Nesses casos, o programa:

- diz que a página foi "examinada em parte" e mostra o nome, o endereço, o caminho do texto, que ela parece cortada ou
  que repete dados demais. No Next.js, o nome é sempre `pageProps`, e no Livewire, o do componente. No Nuxt, o endereço
  sai sem o que vem depois do `?`, que pode levar um token. Se a página está num arquivo HAR, do endereço só sai [o que
  parece rota](output.md#o-que-sai-de-um-endereço);
- aplica as regras ao que veio no HTML;
- sai com o código 1 se houver achado, e com 2 se não houver. Com `--format wlbr`, sai sempre com 2;
- nunca busca o que faltou.

Por exemplo, com uma página que deixa `orders` e `stats` para depois:

```text
$ hydraleak --html painel.html
examinada em parte: painel.html: o Inertia busca depois: orders, stats
1 página: 0 lidas, 1 em parte, 0 não lidas, 0 sem framework conhecido. 0 achados
```

Quando o dado falhou no servidor, a frase é `o Inertia não conseguiu calcular: orders`. Se a página tem mais de um caso,
saem as frases de todos, separadas por ponto e vírgula. As que citam nomes mostram no máximo dez, e dizem quantos mais
existem. Um nome em branco, com mais de 500 bytes ou que parece um dado, como um e-mail, sai como `(nome omitido)`.
Todos os que parecem um dado contam como um só. Num endereço, o pedaço que parece um dado sai como `…` ([o que não deve
sair](output.md#o-que-não-deve-sair)).

No Nuxt 4 com `payloadExtraction` em `'client'`, os dados vão no HTML, e a página conta como lida. Uma rota `swr` sem
nenhuma busca traz o endereço do mesmo jeito, e sai em parte sem que falte nada.

### Um JSON guardado num texto

Um JSON pode chegar como texto dentro de outro JSON: uma coluna que o servidor devolve sem abrir, o cache do urql, um
metafield da Shopify ([quem escreve](../framework-sources.md#um-json-dentro-de-um-texto)). O programa abre o texto que
é, inteiro, um objeto ou uma lista em JSON, também um dentro do outro ou codificado duas vezes, na página e na resposta:

```text
$ hydraleak --har sessao.har
high    password             JSON  resposta 1  GET https://api.loja.exemplo/v1/pedidos  data[0].meta.password
1 resposta: 1 lida, 0 em parte, 0 não lidas, 0 sem framework conhecido. 1 achado: 1 high
```

Aqui, o `meta` é um texto, `"{\"password\":\"a1\"}"`, e o caminho não avisa disso. Se um JSON num texto não pôde ser
lido, a página ou a resposta sai como examinada em parte, com o caminho do primeiro e a conta dos outros:

```text
examinada em parte: resposta 2, GET https://api.loja.exemplo/v1/clientes: a resposta guarda em data[0].meta e em mais 4 textos um JSON que não foi lido (cortado)
```

- **Cortado:** o texto acaba no meio de um JSON, como numa coluna curta do banco. Leia o começo dele à mão.
- **JSON inválido:** tem um erro depois de um campo inteiro, como um `NaN`, uma vírgula a mais ou uma quebra de linha
  dentro de um valor. Também tem 128 níveis ou mais, metade de um emoji ou um número grande demais, como `1e999`.
- **Aninhado demais:** com os passos do caminho até ele, passa de 127.
- **Grande demais:** os textos abertos da página ou da resposta, somados com os que estão dentro deles, passam de 10
  MiB.

Um texto que só parece um JSON, como `{nome}` ou `[FedEx] entrega`, não é aberto nem avisado. O que começa por `["` ou
`{"` e não fecha a aspa é tomado por um cortado, também quando é outra coisa, como a expressão regular `["'][a-z]+`.
Passam sem aviso, e a página pode sair com o código 0:

- um JSON com outro texto em volta, uma linha de JSON embaixo da outra e um JSON no nome de uma chave;
- um JSON com um erro antes de acabar o primeiro campo, como `{"nota": NaN, "password": "a1"}`, ou numa lista sem nenhum
  campo, como `["ana@loja.exemplo",]`;
- um cortado que ainda não tem um texto nem o nome de um campo, como `[52998224725,`;
- uma lista do `devalue` fora do SvelteKit, em que um número é a posição de outro valor. Uma senha na posição 1 some, e
  uma vazia pode dar um achado falso ([fontes](../framework-sources.md#um-json-dentro-de-um-texto)).

### Como ver o resto

**Numa navegação gravada,** se a página terminou de carregar antes da exportação, o navegador já buscou o que faltava, e
a resposta está no mesmo arquivo. O `--har` lê a do Inertia e a do Nuxt e completa a página com elas. Se vieram todos os
dados que faltavam, a página conta como lida. Se faltou algum, a mensagem diz só o que faltou, como o `stats` deste
exemplo:

```text
$ hydraleak --har conta.har
examinada em parte: resposta 1, GET https://loja.exemplo/conta: o Inertia busca depois: stats
medium  cpf-value            Inertia  resposta 2  GET https://loja.exemplo/conta  props.orders[0].document
2 respostas: 1 lida, 1 em parte, 0 não lidas, 0 sem framework conhecido. 1 achado: 1 medium
```

- **No Inertia, a resposta tem de ser da mesma página:** o mesmo site, o mesmo `component` e o mesmo `url`, com o nome
  que faltava em `props`.
- **No Nuxt, ela tem de vir do endereço que a página cita,** com o que vem depois do `?`, e ser a lista do Nuxt, com
  `data`. Um erro do servidor nesse endereço não completa a página.
- **Só vale o que vem depois da página no arquivo e pôde ser lido.** Um corpo perdido, um JSON cortado e uma resposta
  com um payload daquele framework que não foi lido não completam nada. Uma que sai em parte por outro motivo, como a
  falta do `</html>`, completa.
- **Se a mesma página foi aberta duas vezes e o dado só veio na segunda, as duas contam como lidas.** O que a primeira
  deixou de receber ninguém examinou. O mesmo vale para uma resposta que só traz um pedaço do dado, sem a página dizer
  isso.
- **A página continua em parte** se falta outra coisa, como o `</html>`, se ela espera um dado e também um pedaço dele,
  como `auth` e `auth.notes`, se, somada às visitas anteriores que ainda esperam, ela passa de 100 nomes, ou se os nomes
  e os endereços que as páginas à espera guardam somam mais de [16 MiB no arquivo
  todo](../contributing/security.md#um-arquivo-har).
- **Uma página em que um payload do mesmo framework não foi lido não espera.** Ela sai na hora, e a mensagem cita todos
  os dados que ela deixou para depois, tenham vindo ou não. Se o que não foi lido é de outro framework, ela espera como
  as outras, e continua não lida.
- **A do Next.js com Pages Router é lida à parte,** e a do Livewire sai como não lida. Nos dois, a página continua
  examinada em parte.

O exemplo é inventado. As respostas de um Inertia e de um Nuxt de verdade foram conferidas fora do repositório, nos dois
navegadores ([fontes](../framework-sources.md#o-que-o-navegador-busca-depois)). Os jeitos abaixo são para uma página
salva.

**Numa página que parece cortada,** salve-a de novo, com o `curl --fail`, e confira o código dele. Se ela está inteira,
e o site só não escreve o `</html>`, o que veio foi todo examinado, e o código continua 2 se não houver achado.

**Numa página do Nuxt que repete dados demais,** o que falta pode ser o mesmo dado em outro lugar, ou um dado que só
estava no fim. Conserte o que saiu e examine a página de novo. Se não é você quem conserta, leia o resto da lista à mão.

**No Nuxt,** leia o `_payload.json` à mão, se a sua autorização inclui esse endereço. Salvo sozinho, ele não serve de
entrada. Se a página tem uma query string, o arquivo pode depender dela: o endereço inteiro está no `data-src` da tag,
no código-fonte.

**No Inertia,** salve a mesma URL, [do mesmo jeito](command-line.md#entrada), com um cabeçalho a mais, que traz o nome
do componente da página:

```bash
curl --fail --silent --show-error --header 'X-Inertia-Partial-Component: Conta' \
  --output conta-inteira.html https://loja.exemplo/conta
hydraleak --html conta-inteira.html
```

O nome está em `component`, no payload. Se ele tiver `\/`, como em `Users\/Index`, escreva `Users/Index`. O servidor
manda no HTML todos os dados de uma vez, também os opcionais, que a página não anuncia. Testado em 2026-12-28 contra o
[lab](../../labs/README.md), com o adaptador Laravel 2.0.28 e o 3.8.0. **O Inertia não documenta esse uso,** e uma
versão nova pode mudar isso. Nos adaptadores Rails 3.24.0 e Django 2.0.0, a comparação é a mesma, lida no código e não
testada. No Phoenix 3.4.0, não funciona.

- **Confira o `component` do arquivo novo: ele tem de ser igual ao nome que você mandou.** Se for outro, os dados não
  vieram: a sessão venceu e essa é a tela de login, ou o nome estava errado. As duas podem sair com 0, sem aviso, se a
  página não tiver um dado adiado.
- **O arquivo novo ainda pode sair em parte.** Um dado de `Inertia::defer(..., rescue: true)` que falha no servidor não
  vem, e o programa diz o nome dele. Salvar de novo só ajuda se a falha passar.
- **É mais uma requisição ao sistema testado,** e o servidor calcula todos os dados dela de uma vez.
- **Cuidado com um cache na frente do site.** A resposta tem a mesma URL e é HTML: um cache que guarde a página de todos
  poderia guardar essa, com os dados a mais. No lab, o Laravel mandou `Cache-Control: no-cache, private`.

**No Next.js,** salvar a mesma página de novo não basta: no lab, ela veio vazia três vezes seguidas. Há dois jeitos, e
os dois foram testados em 2026-12-28 contra o [lab](../../labs/README.md), com o `next start` da 16.5.3:

```bash
# Um robô de busca recebe a página inteira
curl --fail --silent --show-error --user-agent Googlebot \
  --output pedido-inteiro.html https://loja.exemplo/orders/104

# Ou peça os dados, que fazem o servidor gerar a página, e salve-a de novo
curl --fail --silent --show-error --output pedido.json https://loja.exemplo/_next/data/lab/orders/104.json
curl --fail --silent --show-error --output pedido-inteiro.html https://loja.exemplo/orders/104
```

- **No endereço dos dados,** `lab` é o `buildId`, que está no payload. Se o site tem idiomas ou um prefixo, eles entram
  no caminho, e isso não foi testado.
- **O segundo jeito pede outro endereço:** só o use se a sua autorização o inclui. O primeiro pede a mesma URL, mas
  aparece nos registros do site como um buscador.
- **O JSON salvo sozinho não serve de entrada:** o `hydraleak` lê uma página ou um arquivo HAR, e não o `.json`.
- **Os dois fazem o servidor calcular os dados,** e ele pode guardar a página pronta no cache, para todos.
- **Confira que `isFallback` é `false`** no arquivo novo. Um site na frente pode recusar o nome de um robô ou responder
  de outro jeito.

**No Livewire,** deixe um navegador sem janela carregar o componente e salve a página que resultou:

```bash
msedge --headless=new --window-size=1280,20000 --virtual-time-budget=10000 --dump-dom \
  https://loja.exemplo/painel > painel-inteiro.html
hydraleak --html painel-inteiro.html
```

Testado em 2026-12-29 contra o [lab](../../labs/README.md), com o Edge 159, o Livewire 3.8.15 e o 4.4.13. O Chrome tem
as mesmas opções, e não foi testado.

- **A janela alta é o que faz o componente carregar.** Com `lazy`, ele só carrega quando aparece na tela. Se algum ficou
  de fora, o arquivo novo ainda sai em parte, com o nome dele.
- **O navegador roda o JavaScript da página** e faz as requisições dela, também as de outros sites. Só use se a sua
  autorização inclui isso.
- **O navegador fecha as tags que faltam.** Uma página que chega cortada sai dele com `</html>`, e o programa não nota o
  corte. Antes, salve-a também com o `curl --fail`, e confira o código dele.
- **Uma página com login** pede um perfil do navegador já conectado, e isso não foi testado.

## O que a ferramenta não vê

**Situação:** Existe ([ADR-0016](../adr/0016-hydraleak-only-requests-the-urls-it-receives.md),
[ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-códigos-de-saída),
[ADR-0018](../adr/0018-an-extractor-returns-every-payload-and-a-failed-read-is-never-silent.md#decisão),
[ADR-0019](../adr/0019-a-key-path-reads-like-code-and-no-two-places-share-one.md),
[ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md) e
[ADR-0022](../adr/0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#o-que-é-examinado)). O
`--format wlbr` ainda não tem código.

| Fica de fora | Por quê | O que fazer |
| --- | --- | --- |
| Uma página que você não passou, ou um arquivo que ela só aponta | O programa não segue links, não adivinha caminhos e não busca o que está na página | Passe também a outra página, ou [grave a navegação](command-line.md#como-gravar-uma-navegação) e use o `--har`, que lê o que o navegador buscou |
| Numa página salva, o dado que ela busca depois, numa API | Ele não está no HTML | [Grave a navegação](command-line.md#como-gravar-uma-navegação) e use o `--har` |
| Um dado opcional do Inertia, de `Inertia::optional()` | A página não diz que ele existe, e o programa não tem como avisar | [Salve a página com o cabeçalho a mais](#como-ver-o-resto), que o traz |
| O que uma ilha do Livewire 4 com `lazy` ou `defer`, ou um `wire:init`, busca depois | A página não diz se chega um dado novo, e sai como lida | Leia na aba de rede do navegador a resposta da requisição `update` do Livewire. O `--har` só diz que ela existe |
| No Nuxt, o que o navegador busca depois: tudo numa rota com `ssr: false`, e um `useFetch` com `server: false` | A página sai como lida. Com `ssr: false`, a tag só diz `data-ssr="false"`. Com `server: false`, o nome da busca fica em `_errors`, também quando nada falta | [Grave a navegação](command-line.md#como-gravar-uma-navegação) e use o `--har` |
| No Nuxt, o segundo lugar em que um mesmo objeto aparece | Ele sai uma vez, no caminho mais curto ([ADR-0018](../adr/0018-an-extractor-returns-every-payload-and-a-failed-read-is-never-silent.md#o-payload-do-nuxt)) | Depois do conserto, rode de novo |
| No Nuxt 3.5.0 à 3.9.1, as propriedades de um `slot` num componente de servidor | Elas ficam num atributo do HTML, `nuxt-ssr-slot-data`, fora do payload | Leia o atributo no código-fonte |
| Os dados de uma página estática do Next.js, que busca tudo numa API | A página não diz que faltam dados, e sai como lida | [Grave a navegação](command-line.md#como-gravar-uma-navegação) e use o `--har` |
| Que a página é a que você queria | Uma página de erro do Next.js, como a 404, tem payload e sai como lida | Salve com `curl --fail`, que recusa uma resposta com erro |
| Os dados depois de alguns desenhos em SVG: com uma tag sem fechar ou fora de ordem, ou com um `</svg>` escrito dentro de um texto | O programa não monta a página como o navegador, e ela pode sair como sem framework conhecido | Leia as mensagens de cada página, mesmo com o código 0 |
| Um JSON que é só uma parte de um texto, que está no nome de uma chave ou que tem um erro logo no começo | Só [o texto inteiro](#um-json-guardado-num-texto) é aberto, e nem todo erro é avisado | Leia o payload ou a resposta à mão |
| O resto do HTML: o texto da tela, os comentários e os outros scripts | Só o payload de hidratação é examinado | Leia o código-fonte da página |
| Na v0.1, uma página do Next.js com App Router | O leitor do payload RSC está planejado para a v0.2 | Leia o payload à mão. A página sai como não lida, e o [código](command-line.md#códigos-de-saída) é 2 se nenhuma outra tiver achado. Com `--format wlbr`, é sempre 2 |
| A página de um framework que a ferramenta conhece e ainda não lê | Falta o extrator dele | Leia o payload à mão. A página sai como não lida, com o mesmo código da linha anterior ([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-códigos-de-saída)) |
| A página de um framework que a ferramenta não conhece, ou que trocou a marca padrão, como o Angular com outro `APP_ID` ou o Nuxt 2 com `globalName` | Ela só procura as marcas dos que conhece | Veja a situação de cada um no [`README.md`](../../README.md#frameworks) |
| O que viria depois do corte, numa página cortada que tem um `</html>` antes do corte, como num script, num comentário ou no `srcdoc` de um `<iframe>`, ou que foi salva por um navegador | O programa procura a tag no texto da página, e a toma pelo fim. O navegador escreve a que falta | Salve a página de novo, com o `curl --fail`, e confira o código dele |
| Um nome de chave ou um formato que nenhuma regra conhece | Uma regra só acha o que alguém escreveu nela | Leia você o payload das páginas mais importantes |
| Um dado que é só uma parte do nome de uma chave, como em `pedidos de ana@loja.exemplo` | Uma regra que olha o valor só acha um nome que tenha a forma inteira ([regras](rules.md#as-regras-de-hoje)) | Leia você o payload das páginas mais importantes |
| Um valor ou um nome que as regras calam, como uma senha só de letras debaixo de `errors`, num arquivo de tradução ou na resposta a um formulário recusado | Elas o tomam por texto de tela, ou por dado que não entrega nada ([o que elas deixam passar](rules.md#as-regras-de-hoje)) | Leia você o payload das páginas mais importantes |
| Um dado que esteja num nome de `deferredProps`, no topo do payload do Inertia | As regras não olham esses nomes: um grupo chamado `password` daria um achado falso ([ADR-0018](../adr/0018-an-extractor-returns-every-payload-and-a-failed-read-is-never-silent.md#decisão)) | Leia esses nomes no código-fonte da página. A mensagem de página [examinada em parte](#uma-página-examinada-em-parte) mostra só dez, sem o nome dos grupos |
| No Livewire, um dado usado como nome em alguns campos do `memo`, como o `bindings`, e a chave de um model com a opção `legacy_model_binding` | Esses nomes dariam achados falsos, e a chave se perde com o tipo do valor ([ADR-0018](../adr/0018-an-extractor-returns-every-payload-and-a-failed-read-is-never-silent.md#decisão)) | Leia o `wire:snapshot` à mão |
| O primeiro valor de uma chave repetida no mesmo objeto | A leitura do JSON guarda só o último, como o navegador | Leia o código-fonte da página |
| De quem é o dado | O e-mail da própria conta e o de outra pessoa têm a mesma forma | [Confira o achado](rules.md#como-conferir-um-achado) |

**Num arquivo HAR,** além do que está na tabela, fica de fora:

| Fica de fora | Por quê | O que fazer |
| --- | --- | --- |
| Uma tela que você não abriu, ou o que só outra conta recebe | O arquivo só tem as respostas daquela navegação | Abra cada tela do teste antes de exportar, e grave de novo com cada conta |
| Um corpo que se perdeu sem deixar sinal | [O navegador não o gravou](#o-que-falta-no-arquivo-sem-aviso) | Salve a resposta com o `curl`, se a sua autorização inclui o endereço, e leia-a à mão |
| O dado que vai num CSV, num PDF, numa mensagem de WebSocket ou em outro tipo que o programa não examina | Falta um leitor para cada um | Veja na linha `não examinadas` que tipos há, e procure-os no arquivo |
| A resposta num formato conhecido e sem leitor, como o `update` do Livewire | Falta o leitor dele | Leia à mão a resposta da posição que a mensagem diz |
| O que o navegador mandou, como um token no endereço ou a senha digitada, e os cookies e os cabeçalhos | As regras só olham o corpo da resposta | Leia-os na aba de rede |

## O que um resultado vazio quer dizer

**Situação:** Existe para as páginas salvas
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-códigos-de-saída))
e para um arquivo HAR
([ADR-0022](../adr/0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#o-que-sai)).

**Olhe o [código de saída](command-line.md#códigos-de-saída) antes.** Sem nenhum achado, ele é 0 ou 2:

- **O 0 não prova que a página é segura.** Vale para o que foi lido, com as regras daquela versão, e tudo o que está nas
  tabelas anteriores continua de fora.
- **O 0 numa lista não diz que todas as páginas foram lidas.** Uma página sem framework conhecido não muda o código, se
  ela tem `</html>`, mesmo num comentário, num script ou num `srcdoc`, e outra foi lida. Como ter certeza de cada uma
  está em [saída](output.md#o-formato-jsonl).
- **O 0 num arquivo HAR não diz que todas as respostas foram examinadas.** Um CSV, uma página sem framework conhecido e
  um corpo [perdido sem aviso](#o-que-falta-no-arquivo-sem-aviso) não mudam o código. O comando abaixo sai com 0, e o
  CSV do arquivo tem um CPF:

  ```text
  $ hydraleak --har relatorio.har
  sem framework conhecido: resposta 1, GET https://loja.exemplo/
  não examinadas: 1 de CSV
  2 respostas: 1 lida, 0 em parte, 0 não lidas, 1 sem framework conhecido. 0 achados
  ```

- **O 0 num arquivo HAR não diz que cada visita a uma página foi examinada inteira.** O dado que veio numa visita
  completa também a outra, à mesma página ([quando](#como-ver-o-resto)).

- **O 0 não diz que a página era a que você queria.** Se a sessão venceu e o servidor mandou a tela de login, o 0 é
  dela. Num arquivo HAR, um JSON de erro, como o de uma 401, também conta como resposta lida.
- **Com `--format wlbr`, o 0 não diz que não há achado.** Esse formato não mostra os achados, e um achado não muda o
  código. Para saber se há achado, use `text` ou `jsonl`.
- **O 2 nunca é uma página limpa.** Trate-o como um teste que não terminou. Num arquivo HAR, basta uma resposta não lida
  ou examinada em parte.
