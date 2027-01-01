# ADR-0018: Um extrator devolve cada payload que achou, e uma leitura que falhou nunca some

## Status

Aceito (2026-12-27). Emendado (2026-12-28): o framework conhecido e ainda não lido fica numa lista à parte, e o extrator
tira do conteúdo uma lista de nomes do framework que parece dado, como o `deferredProps` do Inertia. Esses nomes vão num
campo do `Payload`, para o programa dizer o que faltou, separados dos que falharam no servidor. Uma página cortada antes
da marca conta como não lida, pelo exame, e não pelo extrator. O limite de 10 MiB passa a valer para os payloads de cada
framework, e não para os da página. Dentro de um SVG ou de um MathML, uma tag de texto só é lida como texto se fecha
antes do fim do desenho. Emendado (2026-12-29): o Livewire tem um payload por componente, os pares dele são desfeitos, e
a lista de nomes do framework cresce. No mesmo dia: entra o payload do Nuxt, com a lista dele desfeita, os limites dela
e a configuração pública, e os caminhos em que os dados começam passam a dizer também o que não é texto de tela.
Emendado (2026-12-30): o JSON que o Inertia e o Nuxt buscam depois, numa navegação gravada, passa pelo leitor de cada
um, e dos cabeçalhos só se lê o `Content-Length`. Emendado (2026-12-31): um JSON guardado num texto é aberto, também os
dois que o extrator do Nuxt abria, e o que não foi aberto deixa a página examinada em parte. Emendado (2027-01-01): a
lista do Nuxt cresce até 100 vezes.

## Contexto

O extrator do Inertia é o primeiro, e os próximos vão ter a mesma interface. Mudá-la depois custa uma mudança em cada
um.

Ela precisa responder a três pontos:

- **Uma página pode ter vários payloads.** No Livewire, cada componente tem o seu
  ([fontes](../framework-sources.md#livewire)).
- **Uma falha não pode passar por página limpa.** O
  [ADR-0017](0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md) dá códigos diferentes às
  duas.
- **Nem tudo no payload é dado da aplicação.** Ao lado de `props`, o Inertia grava `component` e `version`. Sem saber
  onde os dados começam, o formato `wlbr` levaria esses nomes para a lista do alvo.

### Os caminhos descartados

- **Um payload por página.** É mais simples para o Inertia, e no Livewire obriga a escolher entre perder os componentes
  que foram lidos e esconder o que falhou.
- **Uma `trait` para os extratores.** Permitiria acrescentar um framework de fora do projeto, o que não é um objetivo.
  Com um extrator só, ela também não cumpre o [critério para criar uma
  `trait`](../contributing/design-patterns.md#antes-de-criar-uma-trait).
- **O `html5ever` para ler o HTML.** Ele monta a árvore da página. Aqui basta achar uma tag e um atributo, e com ele são
  19 pacotes, ou 26 com os de compilação (versão 0.40.1, no Windows, em 2026-12-27).
- **Uma regex no HTML.** Não traz pacote de HTML nenhum, e confunde um texto dentro de um comentário ou de um `<script>`
  com uma tag.

## Decisão

- **`extract` recebe o texto da página e devolve uma `Extraction`,** de `extraction.rs`: `AnotherFramework`, ou
  `Recognized` com uma lista. Cada item da lista é um `Payload` ou o motivo da falha, em `Unreadable`.
- **Um `Payload` leva** o conteúdo como dado, a rota, se a página a diz, e os caminhos em que os dados da aplicação
  começam. No Inertia são dois, `props` e `flash`. No Next.js com Pages Router são três: `props`, `query` e
  `runtimeConfig`. No Livewire é um, `data`, ou `data.forMount` nos parâmetros de um componente que carrega depois. No
  Nuxt são seis: `data`, `state`, `pinia`, `error`, `_errors` e `config.public`. O formato `wlbr` vai usar esses
  caminhos. As regras percorrem o conteúdo inteiro, para nada ficar de fora, e usam os caminhos só para saber que um
  nome é do framework: `_errors`, no topo do Nuxt, não faz do que está nele um texto de tela.
- **O `Payload` leva também `left_out`,** os nomes que a página cita e não traz, em dois conjuntos: `asked_for_later`, o
  que o navegador busca depois, e `failed_on_the_server`, o que o servidor não conseguiu calcular. Eles ficam separados
  porque a mensagem de cada um é outra. Em cada conjunto, os nomes são textos, sem repetição e em ordem.
- **No Nuxt, o `Payload` leva também `address_of_the_data`,** o endereço dos dados como a página o escreveu. Ele nunca é
  mostrado: serve para achar a resposta que os traz numa navegação gravada.
- **O `rescuedProps` do Inertia continua no conteúdo.** Ele é uma lista simples, em que nenhum nome parece uma chave.
- **O extrator tira do conteúdo uma lista de nomes que o framework usa para si,** quando a forma dela faz um nome
  parecer uma chave com dado. No Inertia é o `deferredProps`, em que um grupo chamado `password` daria um achado. No
  Livewire são `bindings`, `bindingsDirectives`, `children`, `generatedAttributes` e `islands`, no `memo`, os ouvintes
  de evento, as diretivas `wire:` e as funções em `js`: um componente filho com a chave `update-password-form` daria
  outro. O que se perde: um dado que esteja num desses nomes, como um e-mail que dá nome a um `prop`, não é achado.
- **O conteúdo é o dado, e não a forma em que o framework o escreve.** O Livewire escreve um array, uma data ou uma
  coleção como um par, `[valor, {"s": tipo}]`, em cada nível, e o extrator devolve só o valor. Num model, o valor é
  nulo, e no lugar dele fica o que o identifica: a classe e a chave, que pode ser um CPF. O que se perde: o tipo, e o
  caminho deixa de ser o do JSON cru. Com a opção `legacy_model_binding`, desligada por padrão, o valor de um model não
  é nulo, e a chave se perde com o tipo ([ADR-0019](0019-a-key-path-reads-like-code-and-no-two-places-share-one.md)).
- **Uma tag pode ter a marca duas vezes.** Um componente do Livewire cuja raiz é outro componente deixa dois
  `wire:snapshot` na mesma tag, visto no lab. O navegador e a `html5gum` ficam só com o primeiro, e os dados do segundo
  continuam no HTML. `values_of`, em `html_pieces.rs`, lê todos.
- **Um payload pode levar outra página dentro.** No Livewire 4, o que se põe num `slot` de um componente que carrega
  depois vai como texto HTML, em `memo.slots`, com os componentes que ele tem. O extrator lê esse texto como lê a
  página, depois dela, e tudo conta no mesmo limite de 10 MiB.
- **O `enum` `Framework`, em `framework.rs`, lista os frameworks,** e um `match` chama o extrator de cada um. Sem a
  chamada, o código não compila. A lista `Framework::ALL` é escrita à mão: `tests/extractors.rs` falha se ela e as
  pastas de `testdata/` não batem.
- **Uma página cortada entre a marca e o fim do payload é uma falha,** e não uma página de outro framework. Cortada
  antes da marca, ela não é reconhecida pelo extrator, e o exame a conta como não lida se não acha o `</html>`
  ([ADR-0017](0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-códigos-de-saída)). Um
  teste corta cada página salva em todas as posições.
- **O framework conhecido e ainda não lido está em `UnreadFramework`,** em `unread_framework.rs`, com o nome e as marcas
  de cada um. `Framework` continua só com os que têm extrator. A marca é procurada também numa página já lida, e só
  conta numa tag, num atributo ou no código de um `<script>`: num texto, num comentário ou num JSON, não.
- **O JSON que o Inertia e o Nuxt buscam depois da página dá os mesmos itens que ela,** um `Payload` ou um `Unreadable`.
  Ele chega numa resposta de um arquivo HAR
  ([ADR-0022](0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#o-que-é-examinado)), e
  quem o lê são `read_payload`, em `inertia.rs`, e `read_file`, em `nuxt.rs`. O do Inertia é reconhecido pela forma, com
  `component`, `props` e `url`, e o do Nuxt, pelo fim do endereço, como `/_payload.json`
  ([fontes](../framework-sources.md#o-que-o-navegador-busca-depois)). O que se perde: um JSON de outra origem com os
  três campos passa por Inertia, e os nomes de um `deferredProps` nele não são examinados.
- **O resto do JSON de um HAR vai direto às regras,** sem `Payload`, com o mesmo limite de 10 MiB para cada resposta. Um
  formato que o programa conhece e não lê, como o `text/x-component` do Next.js, é reconhecido pelo tipo declarado, pelo
  endereço ou pela forma, em `media_type.rs` e `unread_answers.rs`, e não pela marca.
- **`Unreadable` não guarda nenhum trecho da página,** e uma mensagem feita com ele não tem como citá-lo.
- **O HTML é lido com a `html5gum`,** que só separa as tags: não traz outro pacote nem usa `unsafe`. **O JSON é lido com
  a `serde_json`,** que recusa 128 níveis ou mais. **O base64 do Livewire é lido com a `base64`,** sem as opções padrão:
  assim ela não traz outro pacote e proíbe código `unsafe`.
- **Os payloads de cada framework de uma página somam no máximo 10 MiB.** O que passa disso sai como `TooLarge`, e os
  outros são lidos. A conta é por framework, e não por página, porque os payloads de um são soltos da memória antes de o
  próximo ser lido.
- **O `Debug` de um `Payload` não mostra o conteúdo nem a rota.** Uma mensagem de depuração levaria a senha da página
  para a tela.

Os cabeçalhos da resposta não entram num extrator: nenhum framework lido até agora precisa deles, e uma página salva não
os tem. O primeiro que precisar muda a interface. Um HAR os traz, e `har.rs` só lê o valor do `Content-Length`, que
mostra um corpo que se perdeu ou veio cortado. O `X-Inertia`, com que o cliente do Inertia confere a resposta, fica de
fora.

### Um JSON guardado num texto

- **Um texto que é, inteiro, um objeto ou uma lista em JSON é aberto,** e o que está nele é percorrido como o resto.
  Vale para um JSON dentro de outro e para um que foi codificado duas vezes, com aspas em volta. Muitos programas
  guardam dados assim, como o urql no HTML do Next.js ([quem
  escreve](../framework-sources.md#um-json-dentro-de-um-texto)), e sem isso a senha que está ali passa por um texto só.
- **O JSON que não foi lido é dito.** A página ou a resposta sai como examinada em parte, com o caminho do primeiro
  texto, quantos são e o motivo: cortado, JSON inválido, grande demais ou aninhado demais. Os achados do resto saem. O
  outro caminho era só documentar, e uma senha num texto cortado passaria sem aviso.
- **Um texto cortado conta se acaba no meio de um JSON e já tem um texto ou o nome de um campo,** e um JSON com um erro,
  se já tem um campo inteiro antes dele. A do erro é quase a mesma do corpo de uma resposta que o servidor não chama de
  JSON: ali, um JSON inteiro com outro texto depois também conta. A do corte é mais estreita: num corpo, todo corte
  conta. Sem isso, `{nome}`, `[FedEx] entrega` e um pedaço de código, como `[{`, deixariam a página em parte à toa. Em
  8.687 exemplos públicos de contratos de API, 5 passaram a sair em parte: um cortado e quatro com um erro no JSON.
- **O que passa sem aviso:** um JSON com outro texto em volta, uma linha de JSON embaixo da outra, um JSON com um erro
  antes de acabar o primeiro campo, como `{"nota": NaN, "password": "a1"}`, e uma lista sem nenhum campo que tem um
  erro, como `["ana@loja.exemplo",]`.
- **O limite é de 10 MiB de textos abertos por página ou por resposta,** somando as camadas. Sem ele, um corpo de 2 MiB
  com 120 textos, um dentro do outro, usou 285 MiB de memória num protótipo. Com ele, usa 22 MiB.
- **O que se perde:** uma página com uma coluna cortada pelo banco nunca sai com o código 0, e um exemplo de código numa
  página de documentação, com `"password": "123"` num JSON, vira um achado `high`.

### O payload do Nuxt

- **Só a forma em JSON é lida,** do Nuxt 3 e 4. A em JavaScript continua entre os não lidos, com o nome `Nuxt (payload em
  JavaScript)`. Ela pede um leitor da linguagem, que o SvelteKit também vai pedir. Na semana de 22 a 28 de dezembro de
  2026, 95% dos downloads do Nuxt no npm eram de versões que escrevem o JSON.
- **A lista é desfeita em `devalue.rs`.** O Nuxt grava uma lista plana, em que cada valor cita a posição de outro. O
  extrator devolve o dado montado, sem os tipos em volta de cada valor, como `Ref` e `Reactive`.
- **Um objeto citado em vários lugares sai uma vez, no caminho mais curto,** e nulo nos outros. Montar todas as citações
  faria uma lista de 307 bytes virar um trilhão de valores, e um pedido que cita o cliente que cita os pedidos daria o
  mesmo achado muitas vezes. O que se perde: quem conserta um lugar só vê o outro na execução seguinte.
- **Um valor simples sai em todo lugar que o cita,** porque o `devalue` guarda dois textos iguais uma vez só, e o nome da
  chave decide o achado. Pelo mesmo motivo, uma lista citada de novo volta com os valores simples dela.
- **Um tipo desconhecido não esconde o que tem dentro.** A aplicação pode criar os seus. O extrator segue a posição que o
  item cita, com qualquer nome.
- **Três limites valem na montagem:** o tamanho do que é copiado, 127 passos no caminho e 100 tipos em volta de um
  valor. **O que um limite corta não esconde o resto:** o que foi montado sai como payload, e a falha sai ao lado, para
  a página contar como não lida. Vale também para uma posição que não existe.
- **O que é copiado soma até 100 vezes o tamanho da lista, e no máximo 10 MiB por página,** contando todas as tags. Uma
  lista sem repetição nunca passa do próprio tamanho: o que cresce é o que vários lugares citam, um texto ou outra
  lista. Só com os 10 MiB, uma página de 3 KB, em que uma lista citava 760 vezes outra de 760 itens, levava 2 segundos.
  Um arquivo HAR de 6 KB que citava muitas vezes um JSON guardado em texto fazia o `jsonl` escrever 3,1 GiB. Um teto
  para o arquivo HAR inteiro foi descartado: um site hostil o gastaria no lugar dos outros sites da gravação, como no
  [teto dos caminhos](0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#os-achados).
- **O 100 é uma escolha.** Cada resposta de uma amostra foi repetida 100 vezes numa lista gravada pelo `devalue`. As
  6.245 de contratos públicos de API e de navegações de teste cresceram até 51 vezes. Os 1.620 documentos públicos
  postos inteiros num texto, como o JSON-LD de uma página, cresceram até 90, e com mais cópias passariam de 100.
- **O que se perde com ele:** uma página em que muitos itens pequenos repetem um texto muito longo sai como não lida,
  com o que coube examinado. Numa inventada, de 10 KB, bastaram 200 itens e um texto de 5 mil letras.
- **O extrator não abre os dois textos com JSON dentro que o Nuxt grava:** as propriedades de um componente de servidor,
  em `params.props`, com ou sem o tipo `Island` em volta, e o `error.data` da página de erro do Nuxt 3. Quem os abre é a
  [regra geral](#um-json-guardado-num-texto), como em qualquer framework. Com dois jeitos de abrir, um texto cortado
  seria dito duas vezes.
- **O que se perde sem um leitor próprio:** o que a regra geral deixa passar sem aviso passa também ali, sem deixar a
  página como não lida: um JSON com outro texto em volta, uma linha de JSON embaixo da outra e um com um erro antes de
  acabar o primeiro campo. O Nuxt grava os dois textos com `JSON.stringify`, que não escreve nenhum desses. Só um texto
  que a aplicação pôs em `error.data` pode ser assim. Os dois também contam no limite da montagem e no dos textos
  abertos, como qualquer texto, e o que passa deles é dito.
- **O `$s` que o `useState` põe na frente do nome sai.** Com ele, `$saccessToken` não casa com nenhuma regra, e um token
  passaria calado. Se já existe uma chave com o nome sem o prefixo, a original fica.
- **A configuração pública é examinada,** em `config.public`. Ela vai em toda página, e uma chave secreta posta ali por
  engano passaria por página limpa. Ela é JavaScript: `javascript_literal.rs` a reescreve como JSON, sem executar nada, e
  o que não for um literal simples é uma falha. O que se perde: uma chave que é pública de propósito pode dar achado.
- **Uma página com a configuração e sem a tag dos dados é uma falha.** O Nuxt sempre grava as duas.

## Consequências

- Um payload que não deu para ler não esconde os outros, e a falha dele aparece ao lado do que foi lido.
- No Inertia, a lista costuma ter um item só.
- Ninguém acrescenta um framework sem mudar o projeto.
- **A `html5gum` não monta a árvore da página.** Uma marca dentro de uma `<template>`, por exemplo, conta como as
  outras. O extrator cuida de um caso, os desenhos em `<svg>` e `<math>`. Neles, `<title>`, `<style>`, `<script>` e as
  outras tags de texto só são lidas como texto se o fechamento delas vem antes do `</svg>` ou do `</math>`. Senão, ou se
  fecham em si mesmas, como `<title/>`, são tags comuns. O `<![CDATA[ ... ]]>` é pulado. Sem isso, um logo antes do
  payload escondia a página.
- **A regra dos desenhos foi comparada com a `parse5` 8.1.1,** que segue a especificação, em 2026-12-28, com páginas
  inventadas. O programa não viu o dado que ela vê em nenhuma de 36.265 com o desenho inteiro, em 2 de 37.936 sem uma
  das tags e em 332 de 65.979 com as tags embaralhadas. Antes, eram 222, 3.473 e 9.260. Das embaralhadas, 94 eram lidas
  e deixaram de ser. Das outras, nenhuma.
- **Dois caminhos foram descartados.** Ler toda tag de um desenho como comum escondia os dados depois de um
  `<foreignObject>` correto, em que voltam as regras do HTML. Imitar o navegador por inteiro pede dezenas de linhas de
  regras para manter, ou a `html5ever`, que traz outros pacotes.
- **O que se perde com a regra dos desenhos:** numa página quebrada, sai achado de um texto que o navegador não lê como
  tag. E dois casos, que as páginas inventadas não têm, escondem dados que antes eram lidos. Um é o `</svg>` escrito no
  texto de um `<script>`, `<style>` ou `<textarea>`, depois de um `<svg>` sem fechar ou dentro de um `<foreignObject>`,
  se o resto do texto abre um comentário ou uma tag. O outro é o `<![CDATA[` sem `]]>` num trecho que o navegador lê
  como HTML. Se o `</svg>` está no JSON dos dados, a página sai como não lida.
- **Um JSON com 128 níveis ou mais sai como `InvalidJson`,** embora possa ser válido: a categoria do erro da
  `serde_json` é a mesma nos dois casos.
- **No atributo, um payload estragado pode passar por página de outro framework.** `data-page` é um nome comum, e um
  valor que não começa por `{` ou não tem `"component"` não conta como do Inertia.
- **O endereço dos dados que ficam fora do HTML,** no Nuxt, vai em `asked_for_later`, com a mesma frase dos nomes.
- **Uma lista do Nuxt feita para gastar,** de até 12 MiB, levou no máximo 0,9 segundo e 676 MiB para ser montada, dos
  quais 436 eram do próprio JSON, em 2026-12-29. Em 160 mil estruturas sorteadas e gravadas por quatro versões do
  `devalue`, da 4.3.1 à 6.0.4, nenhum campo se perdeu nem mudou de lugar.
- **No Nuxt, um texto cortado no meio de um emoji deixa a página inteira como não lida,** desde a 4.6. O `devalue` grava
  a metade que sobrou como `\ud83d`, que a `serde_json` recusa.
- **Uma forma inesperada de `deferredProps` não é uma falha.** Todo texto ou número dentro dele conta como nome, e os
  dados de `props` continuam examinados. Sem nenhum nome, a página conta como lida.
- **Reconhecer um framework ainda não lido é um palpite pela marca.** Nenhuma delas foi vista num lab. Se uma falhar, ou
  se a aplicação trocou a marca padrão, como o `APP_ID` do Angular, a página sai como sem framework conhecido.
- **Uma página com Inertia e um componente do Livewire tem os dois lidos,** e cada achado diz de qual é.
- **Um parâmetro que também é propriedade pública dá dois achados,** num componente do Livewire que carrega depois: um
  em `data` e outro em `data.forMount`.
- **Um token que só aparece no endereço da página, como o de trocar a senha, não é achado no Livewire.** Ele fica no
  meio de `memo.path`, e só repete a URL pedida. Se o componente o guarda numa propriedade pública, ele sai em `data`.
- **O limite de 10 MiB é uma escolha,** e nenhuma página real foi medida para chegar a ele. Um JSON feito para isso
  ocupa na memória cerca de 100 vezes o texto: perto de 1 GiB no limite, medido em 2026-12-27.
- Um texto com metade de um emoji, como `\ud83d` sozinho, sai como `InvalidJson`, e o navegador o aceita.
- Na tag `<script>`, um JSON de outro uso com `data-page` sai como falha, e não como página de outro framework.

## Rever quando

Um framework precisar dos cabeçalhos ou da árvore da página para ser reconhecido, ou uma página legítima passar do
limite.
