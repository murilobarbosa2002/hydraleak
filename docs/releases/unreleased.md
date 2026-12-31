# Não lançado

- **Situação:** Em desenvolvimento
- **Resumo:** O primeiro pré-lançamento do `hydraleak`, que acha dado sensível no que o servidor manda ao navegador,
  pelo nome da chave e pela forma do valor. Ele examina páginas salvas do Inertia, do Livewire 3 e 4, do Next.js com
  Pages Router e do Nuxt 3 e 4, e as respostas de uma navegação gravada num arquivo HAR. Ele ainda não baixa páginas, e
  o formato `jsonl` ainda pode mudar até a `0.1.0`.

## Adicionado

### O esqueleto do `hydraleak`

O programa responde a `--help` e `--version`. Com um argumento inválido, ele diz isso em português e sai com o 2.

**Por quê.** Com um programa que compila, os hooks, o CI e o empacotamento têm o que conferir desde o primeiro commit, e
o primeiro extrator entra numa estrutura já definida.

**Como funciona.** O pacote tem duas partes. A biblioteca só tem regras, e o `clippy` recusa nela disco, tela, ambiente,
relógio e rede. O programa fica em `src/bin/hydraleak`. A mensagem de argumento inválido não repete o que foi digitado,
porque pode ser uma URL com um token.

**Onde está.** `crates/hydraleak` e `clippy.toml`.

**Limites.** A mensagem de argumento inválido não diz qual argumento foi recusado.

**Testes.** `crates/hydraleak/tests/cli.rs` confere a ajuda, a versão, as formas curtas das duas e o argumento inválido,
com um token fictício que não pode aparecer.

**Referências.** [ADR-0008](../adr/0008-the-cli-is-in-rust-and-repository-tools-are-in-python.md),
[ADR-0014](../adr/0014-the-library-only-has-rules-and-the-program-lives-in-src-bin-hydraleak.md) e
[ADR-0016](../adr/0016-hydraleak-only-requests-the-urls-it-receives.md).

**Para quem usa:** `hydraleak --help` mostra o que ele faz e as opções.

### `--html` examina páginas salvas

`hydraleak --html conta.html` lê uma ou mais páginas salvas, sem usar a rede, e mostra onde está cada dado sensível.

**Por quê.** Quem testa salva a página com o `curl` e precisa ver o que há no payload dela, também sem rede.

**Como funciona.** Cada achado é uma linha na saída padrão, sem o valor, a não ser com
[`--show-values`](#--show-values-mostra-o-valor-de-um-achado), e uma linha final conta as páginas e os achados. A página
que não foi lida sai na saída de erro, com o motivo. O código é 0 sem achado, 1 com achado e 2 se algo não foi lido ou
nenhuma página foi reconhecida. Um arquivo vazio, comprimido ou que parece cortado conta como não lido, para um `curl`
que falhou não passar por página limpa. Parece cortada uma página sem framework conhecido e sem `</html>`, também a que
está em UTF-8 e acaba no meio de uma letra com acento. Uma página de um framework que o programa lê, com os dados lidos
e sem `</html>`, sai como examinada em parte: o corte pode ter levado outro payload.

**Onde está.** `cli.rs`, `reading.rs` e `report.rs`, em `crates/hydraleak/src/bin/hydraleak`, e `examination.rs`,
`outcome.rs` e `visible_text.rs`, na biblioteca.

**Limites.** Só o Inertia, o Livewire 3 e 4, o Next.js com Pages Router e o Nuxt 3 e 4 são lidos. A lista de URLs não
existe. Um `</html>` em qualquer ponto antes do corte o esconde, como num script, num comentário ou no `srcdoc` de um
`<iframe>`, e também uma página salva por um navegador, que fecha as tags que faltam. Uma página completa sem essa tag
sai com 2 se não houver achado.

**Testes.** `tests/saved_pages.rs` roda o programa contra as páginas do lab e contra cada forma de uma página não ser
lida, com a saída fechada, com o disco cheio no Linux e com um servidor que não pode receber conexão. O limite de 50 MiB
é testado com páginas só de espaços: nenhum teste passa uma página desse tamanho pelos extratores.

**Referências.** As emendas nos ADRs
[0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md) e
[0019](../adr/0019-a-key-path-reads-like-code-and-no-two-places-share-one.md).

**Para quem usa:** salve a página com o `curl` e rode `hydraleak --html conta.html`. Por enquanto, só páginas do
Inertia, do Livewire 3 e 4, do Next.js com Pages Router e do Nuxt 3 e 4. O código de saída é 0 sem achado, 1 com achado
e 2 se não há achado e algo não foi lido por inteiro. O 0 não prova que a página é segura.

### O formato `jsonl`

`hydraleak --html conta.html --format jsonl` escreve o resultado com um objeto JSON por linha: cada achado, cada página e
um resumo no fim.

**Por quê.** O `text` é para pessoas, e pode mudar. Um CI que só quer parar com um achado `high`, ou um programa que
monta um relatório, precisava separar as colunas dele, e as páginas que não foram lidas só saíam nas mensagens.

**Como funciona.** Toda página tem uma linha, também a que foi lida sem achado, com a situação e os motivos em códigos
fixos. Sem o resumo, o arquivo está cortado. O arquivo só tem ASCII, e o valor achado só sai com `--show-values`. As
mensagens e os códigos de saída são os do `text`.

**Onde está.** `json_lines.rs`, `cli.rs` e `report.rs`, em `crates/hydraleak/src/bin/hydraleak`, e o `id` de cada
framework, em `framework.rs` e `unread_framework.rs`.

**Limites.** Até a `0.1.0`, um campo ainda pode sair ou mudar de nome sem o número em `format` subir. Um `grep` por uma
palavra com acento não acha nada no arquivo. O número do payload diz a ordem dele, e não a tag da página. Um nome de
arquivo que não é um texto válido perde o que não deu para ler.

**Testes.** As linhas exatas de duas páginas do lab, cada situação e cada código, os nomes hostis, a saída fechada, o
disco cheio no Linux e o `text` e o `jsonl` lado a lado em todas as páginas salvas. O exemplo de CI foi rodado à mão com o
`jq` 1.8.1.

**Referências.** A emenda no
[ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-formatos).

**Para quem usa:** o resultado sai em texto, para ler, ou com `--format jsonl`, com um objeto JSON por linha, para outro
programa.

### `--har` examina uma navegação gravada

`hydraleak --har sessao.har` examina as respostas que o navegador recebeu, no arquivo HAR que a aba de rede dele
exporta, sem usar a rede.

**Por quê.** Num sistema que busca os dados por uma API, o HTML chega quase vazio. O cliente inteiro, com o CPF e o hash
da senha, vem numa resposta em JSON, que nenhuma página salva traz.

**Como funciona.** O arquivo é lido uma resposta por vez, até 512 MiB. O começo do corpo decide antes do tipo declarado:
um JSON que o servidor chama de `text/html` é examinado. O HTML e o JSON que o Inertia e o Nuxt buscam depois passam
pelos extratores, e o resto do JSON, só pelas regras. A resposta que se perdeu, a que veio cortada e a de um formato sem
leitor, como o `update` do Livewire, também com um componente que não mudou, e a resposta de um formulário ou de uma
função remota do SvelteKit, saem como não lidas, com o motivo. Um formato desses é reconhecido também pela forma do
corpo, porque um site pré-gerado pode declarar outro tipo. Um arquivo cortado ou com um erro é examinado até ali, e
conta como não lido. Um arquivo de tradução e um formulário recusado contam como texto de tela.

De cada endereço só sai o que parece rota: um pedaço do caminho que não parece vira `…`, e o que vem depois do `?` ou do
`#` some sem deixar sinal. A posição da resposta sai junto. O `text` junta numa linha os lugares em que só muda a
posição numa lista ou a de um nome trocado, com a conta deles. O `jsonl` traz um lugar por linha, com `method`, `url` e
`entry`. Cada resposta examinada vale como uma página nas contas e no código de saída. Uma página do Inertia ou do Nuxt
que deixou dados para depois conta como lida, se a resposta que os traz está no arquivo. O que não é examinado, como CSV
e PDF, é contado por tipo, menos imagem, fonte, áudio, vídeo e CSS, e não muda o código. Um HAR passado ao `--html` sai
como não lido, e a mensagem manda usar o `--har`.

**Onde está.** `navigation.rs`, `source.rs`, `joined_lines.rs`, `report.rs` e `json_lines.rs`, no programa, e `har.rs`,
`response.rs`, `media_type.rs`, `lost_bodies.rs`, `later_data.rs`, `text_of_the_screen.rs`, `whole_field.rs`,
`sveltekit.rs`, `unread_answers.rs`, `outcome.rs` e `address.rs`, na biblioteca.

**Limites.** O host e um dado que parece palavra, como o `ana90` de `/usuarios/ana90`, ainda aparecem no endereço. O
corpo de um redirecionamento e o de algumas respostas que a página não leu faltam no arquivo sem deixar sinal, e o
programa não avisa. Um pedido que ficou sem resposta também não é contado nem avisado. Uma página de espera do Next.js e
um componente do Livewire que carrega depois continuam em parte, mesmo que a resposta com os dados esteja no mesmo
arquivo. Se uma página foi aberta duas vezes e o dado só veio na segunda, as duas contam como lidas. Numa tradução e num
formulário recusado, uma senha só de letras pode passar calada. O token na resposta do login é apontado, e ali ele é
esperado. Um `_payload.json` de 3 KB feito para gastar tempo leva cerca de 2 segundos, e um arquivo pode trazer muitos.
Um HAR de 1,3 MiB feito para isso faz o `jsonl` escrever 308 MiB.

Medido em 2026-12-30, no Windows, com outros programas rodando: uma navegação inventada de 506 MiB levou 21 segundos,
com 9 MiB de memória, e 506 MiB só de listas de clientes, 106 segundos, com 7 MiB. Um arquivo de 512 MiB com um texto só
pediu 517 MiB. A leitura foi conferida, fora do repositório, com 96 arquivos do Chrome 159 e do Firefox 162, com dados
inventados: 44 exportados sem janela e 52 com janela. Os com janela vieram do lab do Nuxt e de uma cópia do lab do
Inertia com o cliente oficial, e as páginas que deixaram dados para depois foram completadas. Quem clicou foi um script.
Uma navegação feita por uma pessoa, o Edge, o Safari, o HTTPS e o HTTP/2 não foram testados.

**Testes.** `tests/navigations.rs` monta as navegações no próprio teste e confere a saída nos dois formatos, os códigos
de saída, os motivos de um arquivo não ser lido e a saída fechada no meio. Trocar os valores dos corpos, os cookies, os
outros cabeçalhos e o corpo das requisições não muda um byte da saída, e um servidor citado no arquivo não recebe
conexão. Os estados de uma resposta estão em `response.rs`, os cortes do arquivo, em `har.rs`, a página completada por
outra resposta, em `later_data.rs`, e a tabela dos endereços, em `address.rs`.

**Referências.** [ADR-0022](../adr/0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md) e as
emendas nos ADRs [0014](../adr/0014-the-library-only-has-rules-and-the-program-lives-in-src-bin-hydraleak.md),
[0016](../adr/0016-hydraleak-only-requests-the-urls-it-receives.md),
[0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#a-navegação-gravada),
[0018](../adr/0018-an-extractor-returns-every-payload-and-a-failed-read-is-never-silent.md),
[0019](../adr/0019-a-key-path-reads-like-code-and-no-two-places-share-one.md) e
[0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md).

**Para quem usa:** o programa examina também as respostas de uma API. Exporte a navegação pela aba de rede do navegador,
num arquivo HAR, e rode `hydraleak --har sessao.har`. O arquivo leva a senha digitada no login: não o envie a ninguém.

### `--show-values` mostra o valor de um achado

`hydraleak --html conta.html --show-values` mostra, debaixo de cada achado, o valor que a regra aceitou. Vale também com
`--har` e no `jsonl`, em que o achado ganha `value` e `found_in`. Sem a opção, nenhum valor sai.

**Por quê.** Num relatório, o valor é a prova. Sem ele, era preciso procurar à mão no código-fonte ou no HAR, e no
Livewire e no Nuxt o caminho do achado não é o do JSON que está na página.

**Como funciona.** O `text` mostra um valor por linha, com até 200 caracteres, também numa linha que junta vários
lugares. O `jsonl` traz o de cada achado, com até 8 KiB. O que foi cortado diz o tamanho inteiro. Os textos de uma página
ou de uma resposta somam até 10 MiB, e o achado que passa disso sai com o valor omitido. Um caractere que o terminal
obedeceria sai escapado. Uma mensagem avisa que o resultado traz os valores, e o código de saída não muda.

**Onde está.** `found_value.rs` e `findings.rs`, na biblioteca, e `shown_value.rs`, `joined_lines.rs`, `json_lines.rs`,
`report.rs` e `cli.rs`, no programa.

**Limites.** O caminho não muda: um nome de chave ou os parâmetros de uma busca continuam nele como posição. O nome só
aparece se ele é o dado achado. Um número com mais de 15 algarismos pode sair arredondado. Se o nome e o valor de uma
chave são dados, só o valor sai. A opção não mostra o trecho da requisição, a hora nem o status da resposta.

**Testes.** `tests/values.rs` confere o valor em cada framework e num JSON comum, os cortes, um valor hostil e que nada
sai sem a opção. Os limites são testados em `found_value.rs` e `findings.rs`. Fora do repositório, um programa à parte
seguiu o caminho de mais de 40 mil achados até o JSON de origem, e nenhum valor saiu errado.

**Referências.** A emenda no
[ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-formatos).

**Para quem usa:** a opção `--show-values` mostra o valor de cada achado, para conferir e para provar num relatório.

### O extrator do Inertia

A biblioteca reconhece uma página do Inertia e devolve o payload como dado, com a rota da página e os pontos em que os
dados da aplicação começam, `props` e `flash`. O `--html` o usa.

**Por quê.** É o primeiro extrator, e a forma dele vira a dos outros. O payload do Inertia é JSON, sem formato próprio,
e a interface pôde ser decidida sem essa dificuldade.

**Como funciona.** O extrator procura a tag `<script data-page>` e o atributo `data-page`, sem deduzir a versão do
adaptador. Cada payload é lido, ou sai com o motivo da falha: cortado, JSON inválido, forma inesperada ou grande demais.
Um `<title>` ou um `<style>` sem fechar dentro de um SVG, como em `<svg><title>Loja</svg>`, não esconde os dados que vêm
depois. Uma página cortada depois da marca e antes do fim do payload sai como falha. Cortada antes da marca, ela não é
reconhecida pelo extrator, e conta como não lida. O `deferredProps`, a lista dos nomes que a página busca depois, sai do
conteúdo: um grupo chamado `password` daria um achado falso. Entram duas dependências: a `html5gum`, que separa as tags
do HTML, e a `serde_json`.

**Onde está.** `inertia.rs`, `extraction.rs` e `framework.rs`, em `crates/hydraleak/src`.

**Limites.** Só páginas do adaptador Laravel foram testadas. Alguns SVGs malformados ainda escondem os dados: os casos
estão no ADR-0018. Um dado que esteja num nome do `deferredProps` não é achado. Os payloads do Inertia numa página somam
no máximo 10 MiB, e um JSON com 128 níveis ou mais não é lido. O fuzzing ainda não está nos testes.

**Testes.** As sete páginas de `testdata/inertia` dão o payload e a rota certos, e cada uma é cortada em todas as
posições. Os outros casos, como o texto que só parece uma tag e o logo em SVG antes do payload, estão em `inertia.rs`.
`tests/extractors.rs` confere que cada página só é reconhecida pelo extrator dela. Cada extrator tem a sua pasta.

**Referências.** [ADR-0018](../adr/0018-an-extractor-returns-every-payload-and-a-failed-read-is-never-silent.md) e as
emendas no [ADR-0014](../adr/0014-the-library-only-has-rules-and-the-program-lives-in-src-bin-hydraleak.md) e no
[ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md).

**Para quem usa:** as páginas do Inertia são lidas, com o JSON na tag ou no atributo.

### O extrator do Livewire 3 e 4

A biblioteca lê cada componente do Livewire de uma página: as propriedades públicas, os eventos disparados no `mount()`
e os parâmetros de um componente que carrega depois.

**Por quê.** Um `$this->user = $user->toArray()` põe o hash da senha no HTML, e qualquer pessoa o lê no código-fonte.

**Como funciona.** Cada `wire:snapshot` é um payload, com o `wire:effects` da mesma tag. O Livewire escreve um array
como um par, o valor e o tipo, e o extrator desfaz o par: o caminho sai como `data.user.password`. Uma tag com dois
componentes tem os dois lidos, e também os que vêm no `slot` de um que carrega depois. Os nomes que o Livewire usa para
si, como a chave de um componente filho, saem do conteúdo. Um componente com `lazy` ou `defer` deixa a página examinada
em parte, com o nome dele, e os parâmetros que ele recebeu, em base64, são examinados. Entra a dependência `base64`, sem
as opções padrão.

**Onde está.** `livewire.rs` e `html_pieces.rs`, em `crates/hydraleak/src`.

**Limites.** Só a 3.8.15 e a 4.4.13 foram vistas no lab. A 2 é reconhecida e não é lida. Uma ilha que carrega depois e
um `wire:init` não deixam a página em parte. Com `legacy_model_binding`, a chave de um model não é examinada. O `defer`,
o `legacy_model_binding` e o `js()` só foram lidos no código. O fuzzing ainda não está nos testes.

**Testes.** As onze páginas do lab, com os achados exatos das que vazam e nenhum nas seguras, e o corte em todas as
posições. Em `livewire.rs`, os tipos mais comuns do par e um da aplicação, uma lista da aplicação que parece um par, os
nomes do framework, as falhas de cada parte e a tag com dois componentes.

**Referências.** As emendas nos ADRs
[0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md),
[0018](../adr/0018-an-extractor-returns-every-payload-and-a-failed-read-is-never-silent.md) e
[0019](../adr/0019-a-key-path-reads-like-code-and-no-two-places-share-one.md).

**Para quem usa:** as páginas do Livewire 3 e 4 são lidas.

### O extrator do Next.js com Pages Router

A biblioteca lê a tag `__NEXT_DATA__` e entrega o JSON inteiro às regras: os dados da página, o que o `_app` põe ao
lado, os parâmetros da URL e, até a versão 15, a configuração pública.

**Por quê.** Tudo o que `getServerSideProps` devolve vai para o HTML, também o campo que a tela não mostra.

**Como funciona.** O extrator procura a tag pelo `id`. Com `isFallback: true`, a página ainda espera os dados, e sai
como examinada em parte. A leitura do JSON e o limite de 10 MiB ficam em `json_reader.rs`, que todos os extratores usam.
O limite vale para cada framework de uma página.

**Onde está.** `next_pages_router.rs`, `json_reader.rs` e `framework.rs`, em `crates/hydraleak/src`.

**Limites.** Só a 16.5.3 foi vista no lab: da 12.3.7 à 15.5.31, a tag foi lida no código. Uma página estática que busca
tudo numa API sai como lida, e também uma página de erro. Quem abre um endereço com `?password=` recebe um achado que só
repete a URL. O App Router continua sem ser lido.

**Testes.** As três páginas do lab, cortadas em todas as posições, os achados exatos da que vaza, a de espera ao lado de
uma limpa, as formas da tag, cada motivo de um JSON não ser lido e os textos que só falam da marca.

**Referências.** As emendas nos ADRs
[0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md) e
[0018](../adr/0018-an-extractor-returns-every-payload-and-a-failed-read-is-never-silent.md).

**Para quem usa:** as páginas do Next.js com Pages Router são lidas.

### O extrator do Nuxt 3 e 4

A biblioteca lê a tag `__NUXT_DATA__` e entrega às regras o que o `useFetch`, o `useAsyncData`, o `useState` e o Pinia
puseram na página, os erros das buscas e a configuração pública.

**Por quê.** Um `useFetch` que devolve o usuário inteiro põe o hash da senha no HTML, também se a tela só mostra o nome.

**Como funciona.** O Nuxt grava uma lista em que cada valor cita a posição de outro. O extrator a desfaz, e o achado sai
como `data.conta.user.password`. Um objeto citado em vários lugares sai uma vez, no caminho mais curto. O `$s` que o
`useState` cola no nome sai, porque com ele `$saccessToken` não casava com nenhuma regra. As propriedades de um
componente de servidor e o erro da página de erro do Nuxt 3 vão como JSON dentro de um texto, e quem os abre é a [regra
geral](#um-json-guardado-num-texto-é-aberto). O que está em `error` e `_errors` é dado, e não texto de tela. Uma página
que só traz o endereço dos dados sai como examinada em parte, com o endereço sem a parte depois do `?`. O nome mostrado
nessa mensagem pode ter até 500 bytes. Um limite que corta uma parte não esconde os achados do resto, e a página conta
como não lida.

**Onde está.** `nuxt.rs`, `devalue.rs`, `javascript_literal.rs`, `framework.rs`, `unread_framework.rs`, `places.rs` e
`findings.rs`, em `crates/hydraleak/src`, e `report.rs`, no programa.

**Limites.** Só a 3.21.11 e a 4.7.1 foram vistas no lab. O payload em JavaScript, da 2, da 3 anterior à 3.5 e da opção
`renderJsonPayloads: false`, continua sem ser lido. Uma rota com `ssr: false` sai como lida, porque os dados dela vêm
depois, de uma API. Uma chave pública de propósito, como a `anon` do Supabase, pode dar achado em `config.public`. Um
campo do Pinia marcado com `skipHydrate` sai com o valor 1, que é o que o módulo grava no lugar dele. Uma configuração
em que o mesmo objeto aparece duas vezes, ou de uma página com vários apps, sai como não lida. Um texto cortado no meio
de um emoji, desde a 4.6, deixa a página inteira como não lida. A página de erro do Nuxt 3 só foi lida no código. O
fuzzing ainda não está nos testes.

**Testes.** As onze páginas do lab, com os achados exatos das que vazam, nenhum nas seguras e o corte em todas as
posições. Em `devalue.rs`, cada forma que a biblioteca escreve, os tipos da aplicação e os payloads feitos para prender
o programa. Fora do repositório, 160 mil estruturas sorteadas e gravadas por quatro versões do `devalue`, e 95 mil
configurações, saíram sem diferença. Nada repete essa conferência.

**Referências.** As emendas nos ADRs
[0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md),
[0018](../adr/0018-an-extractor-returns-every-payload-and-a-failed-read-is-never-silent.md#o-payload-do-nuxt),
[0019](../adr/0019-a-key-path-reads-like-code-and-no-two-places-share-one.md) e
[0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md).

**Para quem usa:** as páginas do Nuxt 3 e 4 são lidas.

### O caminho de cada chave

A biblioteca percorre um payload inteiro e entrega cada chave e cada item de lista, com o valor e o caminho. O `--html`
a usa.

**Por quê.** As regras precisam de cada chave e de cada valor, e quem lê um achado precisa saber onde o dado está. O
caminho aparece em todo achado, e mudar a forma dele depois quebraria o script de quem lê a saída.

**Como funciona.** O caminho é escrito como `props.users[0].email`. Um nome vazio, que começa por número ou que tem
ponto, espaço ou outro símbolo vai entre colchetes e aspas. Um caractere de controle, um invisível e um acento escrito à
parte saem escapados. Um nome que é, ele mesmo, um dado, como um e-mail ou um CPF, sai como a posição da chave:
`props.clientes["…3"].password`. De um nome com os parâmetros de uma busca, como `clientes({"nome":"maria"})` ou
`/api/clientes?nome=maria`, sai o que vem antes deles: `ROOT_QUERY["clientes…1"].password`. O nome ou o endereço dos
dados que faltam numa página também sai sem o que parece um dado, mas sem a posição. Dois lugares do mesmo payload nunca
têm o mesmo caminho. Ele só é escrito quando alguém o pede: uma chave de 1 MB com milhões de itens dentro esgotaria a
memória.

**Onde está.** `places.rs`, `data_in_names.rs`, `parameters_in_names.rs`, `Rules::part_to_show`, em `rules.rs`, e
`LeftOut::hiding`, em `extraction.rs`, todos em `crates/hydraleak/src`.

**Limites.** Um caminho com mais de 127 passos é uma falha, sem resultado parcial. O tamanho de um caminho não tem
limite, e muitos achados dentro de uma chave enorme ainda podem esgotar a memória. Uma chave repetida no mesmo objeto
conta só com o último valor. Um nome de pessoa, um nome de usuário, uma placa, um código curto e um token só de
minúsculas usados como nome de chave ainda aparecem, como em `Cliente:maria-silva`, e também um pedaço de um dado que
tem uma barra, num endereço. Some também um nome útil, como uma data, e, no Nuxt, quase sempre a chave automática do
`useFetch`. A posição muda se uma chave entra ou sai do objeto.

**Testes.** Os casos de `places.rs`, com nomes hostis e todas as combinações de até três passos, e a lista exata dos
caminhos de `props` nas quatro páginas do Inertia, em `tests/extractors.rs`. Quatro dos cinco sinais têm um teste para
cada limite, em `data_in_names.rs`. O das regras de valor é testado em `rules.rs`, com cada exemplo `found` delas.
`tests/saved_pages.rs` confere, nos dois formatos, que um e-mail e um CPF não saem no caminho, e que um e-mail, um CPF e
o segredo de um segundo fator não saem nos dados que faltam. Em `findings.rs`, o caminho exato de um nome de cada
biblioteca e o de um e-mail ou de uma senha cortados pelo meio. `tests/navigations.rs` confere que só se juntam as
linhas da mesma consulta.

**Referências.** [ADR-0019](../adr/0019-a-key-path-reads-like-code-and-no-two-places-share-one.md).

**Para quem usa:** cada achado diz onde o dado está, como `props.users[0].email`. Se o nome da chave parece um dado ou
traz os parâmetros de uma busca, sai a posição dela no lugar deles.

### As regras de nome de chave

A biblioteca aponta o dado sensível pelo nome da chave, com seis regras: `password`, `access-token`, `token`, `secret`,
`two-factor` e `cpf`. O `--html` as usa.

**Por quê.** Sem uma regra, o payload é só uma lista de chaves. O formato do arquivo vai servir também a uma extensão de
Burp e a templates Nuclei, e mudá-lo depois quebraria os três.

**Como funciona.** O nome da chave é partido em palavras e comparado com as da regra, então `desenha` não é `senha`. Uma
palavra que explica o nome cala essas regras: `password_reset_url` é um endereço, `api_token_id`, o número de um token,
`private_key_id`, o identificador de uma chave privada, `tokenSecretArn`, o endereço de um segredo na AWS,
`refreshTokenPointer`, o lugar de um token numa resposta, e `id_token_signing_alg_values_supported`, os algoritmos que
um provedor de login suporta. Um valor que não entrega nada, como nulo, mascarado, o texto `undefined`, que o superjson
usa para um campo escondido, ou uma marca como `[REDACTED]`, posta no lugar de um segredo retirado, e um rótulo de
tradução não são achados. Uma chave com espaço ou com cara de e-mail, como `Ana Lang`, não conta como de tradução, mesmo
com a palavra `lang`. Os parâmetros que o Apollo, o Relay, o SWR e outras bibliotecas escrevem no nome também não contam
para calar um achado: a senha é achada debaixo de `clientes({"lang":"pt"})` e em `password({"type":"hash"})`. Cada regra
traz exemplos do que acha e do que ignora, e o arquivo inteiro é recusado se um deles não bate. Um achado nunca é
cortado: numa página feita para esgotar a memória, o que falta é o caminho dele.

Mudar `rules/` ou `testdata/` também roda os testes no hook de commit.

**Onde está.** `rules/rules.yaml`, e `rules.rs`, `key_words.rs`, `parameters_in_names.rs` e `findings.rs`, em
`crates/hydraleak/src`.

**Limites.** `api_key` não tem regra. Nada foi medido em páginas reais. A tela de nova senha do Laravel Breeze e a de
pagamento da Stripe são acusadas à toa, e também um `access_token_id` que só tem o número e um `secret_key_id` que só
diz qual é a chave: algumas aplicações guardam o próprio segredo neles. O mesmo vale para a tela que mostra o token
recém-criado a quem o criou e para um `tokenSecret` que só traz o nome de um segredo guardado em outro lugar. Um token
guardado em `api_token_id`, `personal_access_token_id`, `refresh_token_id`, `reset_token_id` ou num nome com
`token_pointer` passa calado, a não ser que seja um JWT. Num nome com `values_supported` ou `types_supported`, também
passa uma senha ou outro segredo, a não ser que uma regra que olha o valor conheça a forma dele. Passa também uma senha
que seja `REDACTED`, `[REDACTED]` ou `UkVEQUNURUQ=`, em maiúsculas ou minúsculas. Outra marca, como `[FILTERED]` ou
`<redacted>`, ainda é acusada à toa. Uma chave guardada em `private_key_id` ou `encryption_key_id` passa calada, a não
ser que seja uma chave privada em PEM. O segredo do segundo fator só é achado num nome conhecido, como `manualSetupKey`:
em `setupKey` ou no desenho do QR code, ele passa. Num endereço `otpauth://`, é achado pela [forma do
valor](#as-regras-que-olham-o-valor). Uma senha só de letras debaixo de um nome com uma palavra de tradução e sem
espaço, como `ana_lang` ou `clientes('lang')`, passa, e um rótulo debaixo de `Error messages` ou de
`conteudo({"tipo":"labels"})` é acusado à toa. Uma mensagem de erro em japonês, em chinês ou em tailandês, com algarismo
e sem espaço, também.

**Testes.** Um exemplo para cada palavra das regras, os achados exatos das páginas que vazam e nenhum nas seguras, os
valores que contam e os que não contam, os rótulos, os dois tetos e cada forma de recusar o arquivo.

**Referências.** [ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md) e a emenda no
[ADR-0019](../adr/0019-a-key-path-reads-like-code-and-no-two-places-share-one.md).

**Para quem usa:** senha, token, segredo, segundo fator e CPF são apontados pelo nome da chave.

### Um framework conhecido e ainda não lido

O programa reconhece dez formatos que ainda não lê, do Livewire 2 e do Nuxt em JavaScript ao Astro e ao React on Rails.
A página sai como não lida, com o nome do framework.

**Por quê.** Tratada como desconhecida, uma página do Angular ao lado de uma lida sairia com o código 0, sem ninguém a
ter examinado.

**Como funciona.** Cada framework tem as marcas que a documentação ou o código dele mostram, como o `id` `ng-state`. A
marca só conta numa tag, num atributo ou no código de um `<script>`, e é procurada também numa página já lida. Os
extratores e esta busca separam as tags do mesmo jeito, em `html_pieces.rs`.

**Onde está.** `unread_framework.rs` e `html_pieces.rs`, em `crates/hydraleak/src`.

**Limites.** Nenhuma destas marcas foi vista num lab. Uma marca trocada pela aplicação, como o `APP_ID` do Angular ou o
`globalName` do Nuxt 2, não é reconhecida. Um site que põe um componente do Livewire 2 no layout nunca sai com 0 até o
extrator dele existir.

**Testes.** Uma página para cada marca, os textos que só falam dela, os nomes parecidos, a página cortada e a que
mistura dois frameworks. Um teste confere que a página de fontes e o código têm os mesmos frameworks.

**Referências.** As emendas nos ADRs
[0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md) e
[0018](../adr/0018-an-extractor-returns-every-payload-and-a-failed-read-is-never-silent.md).

**Para quem usa:** uma página do Angular ou do Livewire 2 diz que ainda não é lida, e o código é 2 se não houver achado.

### As regras que olham o valor

Seis regras apontam um valor pela forma dele, com qualquer nome de chave: `password-hash-value`, `private-key-value`,
`two-factor-value`, `jwt-value`, `cpf-value` e `email-value`. Elas apontam também um nome de chave que é, ele mesmo, o
dado.

**Por quê.** Só pelo nome da chave, passaria calado um CPF numa chave `document`, uma chave privada em `signingKey` ou o
segredo do segundo fator em `qrCodeUrl`. E a página de uma aplicação que guarda os pedidos debaixo do e-mail do cliente
sairia como limpa, com o código 0.

**Como funciona.** O arquivo de regras tem `value_patterns`, com expressões regulares, e `value_check`, que confere os
dígitos do CPF. O valor inteiro tem de casar. A chave privada é achada pelo começo do formato PEM e por 40 letras de
base64, com a quebra de linha escrita de vários jeitos ou cortada. Inteira em base64, ela precisa de perto de 70 letras.
O segredo do segundo fator é achado no endereço `otpauth://`, também dentro do link de um QR code. Um nome de chave
passa pelas mesmas regras, como veio e depois de desfeita uma vez a codificação de URL, e o achado mostra a posição da
chave, e não o nome. Um JSON que é só um texto, ou uma lista com um texto, também passa por elas, com o caminho vazio no
`jsonl` e `(raiz)` no `text`: nenhuma página lida hoje traz um, e uma resposta de uma navegação gravada pode ser um. As
expressões usam só o que Rust, Go e Java leem igual, e o resto é recusado na leitura do arquivo. Entra uma dependência,
a `regex-lite`.

**Onde está.** `rules/rules.yaml`, e `value_pattern.rs`, `cpf.rs`, `rules.rs` e `findings.rs`, em
`crates/hydraleak/src`, e `report.rs`, no programa.

**Limites.** O CPF só com dígitos, o valor no meio de um texto, um hash com prefixo, como o do Django, as chaves da
Stripe e do GitHub e uma chave privada com texto em volta, no formato do PuTTY ou do PGP com cabeçalho passam. Passa
também um endereço `otpauth://` com acento sem codificar, com um texto antes, seguido de acento, quebra de linha,
tabulação ou um sinal como `<`, `[` ou `{`, ou codificado duas vezes. Debaixo de uma chave de texto de tela, como
`errors`, `messages` ou `label`, um e-mail sem algarismo passa calado. Um nome de chave que só tem o dado no meio também
passa. Se o nome e o valor casam com a mesma regra, sai um achado só, que só com `--show-values` diz em qual dos dois o
dado está. São acusados à toa uma anotação do OData no nome da chave, como `pedidos@odata.count`, tomada por um e-mail,
um molde de chave privada com 40 letras seguidas e um endereço de exemplo com 16 no lugar do segredo. O e-mail da
própria conta é achado, e toda página com login de um app feito com o kit do Laravel sai com 1.

**Testes.** Um exemplo para cada expressão, a conta do CPF contra outra escrita de outro jeito, cada construção de
expressão regular aceita e recusada, os achados das páginas do lab que vazam e cada exemplo `found` usado como nome de
chave. Também um dado na raiz, sozinho e numa lista, e como ele sai nos dois formatos. Fora do repositório, 8.000
expressões sorteadas deram o mesmo resultado em Rust, Java, Python e JavaScript, e 504, em Go.

**Referências.** As emendas nos ADRs [0019](../adr/0019-a-key-path-reads-like-code-and-no-two-places-share-one.md) e
[0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md).

**Para quem usa:** hash bcrypt ou argon2, chave privada em PEM, endereço do segundo fator, JWT, CPF pontuado e e-mail
são achados pela forma, com quase qualquer nome de chave, e também quando são o nome dela.

### A regra da flag de administrador

A regra `admin-flag`, em `low`, acha `is_admin`, `isSuperuser` e outros nove nomes, só quando a flag está ligada, com
`true` ou 1.

**Por quê.** Numa lista de usuários, a flag mostra quem atacar primeiro.

**Como funciona.** Uma regra pode ter o nome da chave e a forma do valor, e só acha quando os dois batem. Os exemplos
dela são pedaços de payload, como `is_admin: true`, conferidos pela própria busca do programa. As outras regras
continuam sem contar `true` e 1.

**Onde está.** `rules/rules.yaml`, e `rules.rs` e `findings.rs`, em `crates/hydraleak/src`. No lab, o cliente do pedido
é administrador.

**Limites.** A flag da própria conta é achada. `admin` sozinho, `site_admin` e `role: "admin"` passam.

**Testes.** Cada valor que conta e que não conta, os nomes parecidos que não são flag, a flag numa lista, fora dela e
debaixo de um rótulo, `true` e 1 nas outras regras, e as páginas do lab, em que só o cliente do pedido é achado.

**Referências.** A emenda no [ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md).

**Para quem usa:** uma flag de administrador ligada, como `is_admin: true`, é um achado `low`. Uma página vista com
conta de administrador pode sair com 1 só por causa dela.

### Um JSON guardado num texto é aberto

As regras passam também por um JSON guardado como texto dentro de outro, na página e na resposta:
`data[0].meta.password`, em que `meta` é um texto.

**Por quê.** Lido como um texto só, ele deixaria a página sair como limpa com a senha dentro. O cache do urql, um método
do ASP.NET que devolve um texto já em JSON e os metafields da Shopify chegam ao navegador assim. Uma coluna JSON do
Laravel sem `cast` também deve chegar, e isso não foi conferido num app.

**Como funciona.** O texto tem de ser, inteiro, um objeto ou uma lista em JSON. Um dentro do outro e um codificado duas
vezes também são abertos, até 10 MiB por página ou por resposta. Um texto cortado, com um erro depois de um campo
inteiro ou acima do limite deixa a página ou a resposta examinada em parte, com o caminho dele e o motivo. No `jsonl`, o
motivo é `json-in-text-not-read`.

As propriedades de um componente de servidor do Nuxt e o `error.data` da página de erro do Nuxt 3 são abertos por esta
mesma regra.

**Onde está.** `json_in_text.rs`, `places.rs`, `findings.rs` e `outcome.rs`, na biblioteca, e `report.rs` e
`json_lines.rs`, no programa.

**Limites.** O caminho não diz que passou por um texto. Um exemplo de código numa documentação e o e-mail de contato num
JSON-LD são achados. Um JSON com outro texto em volta, uma linha de JSON embaixo da outra e um JSON no nome de uma chave
continuam fechados. Um JSON com um erro logo no começo passa sem aviso, e uma lista do `devalue` fora do SvelteKit é
lida errado.

**Testes.** Uma página de cada framework, as formas de uma resposta, cada motivo de um texto não ser lido, os textos que
só parecem um JSON e o limite. Em 8.687 exemplos públicos de contratos de API, fora do repositório, saíram 5 achados
novos sobre 1.294, e nenhum sumiu.

**Referências.** As emendas nos ADRs
[0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md),
[0018](../adr/0018-an-extractor-returns-every-payload-and-a-failed-read-is-never-silent.md#um-json-guardado-num-texto),
[0019](../adr/0019-a-key-path-reads-like-code-and-no-two-places-share-one.md),
[0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md) e
[0022](../adr/0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md).

**Para quem usa:** um JSON guardado como texto dentro de outro também é examinado.

### A página examinada em parte

Uma página do Inertia que deixa dados para depois, ou que diz que um dado falhou no servidor, sai como "examinada em
parte", com o nome deles, e com o código 2 se não houver achado.

**Por quê.** O HTML dessa página só traz o nome dos dados. Sem o aviso, ela passaria por limpa, com o código 0, mesmo
que o vazamento esteja no que o navegador busca em seguida.

**Como funciona.** O extrator lê os nomes em `deferredProps`, dos dados que o navegador busca depois, e em
`rescuedProps`, dos que falharam no servidor, e os entrega com o payload. Cada caso tem a sua frase. O programa os
mostra na saída de erro, e a linha final as conta em `em parte`. Ele não faz a segunda requisição.

**Onde está.** `inertia.rs`, `extraction.rs` e `examination.rs`, na biblioteca, `report.rs`, no programa, e as rotas
`/conta-adiada` e `/conta-com-falha` do lab.

**Limites.** Um dado opcional do Inertia não deixa nome na página, e ela sai como lida.

**Testes.** As três páginas novas do lab: uma que deixa dados para depois, em cada adaptador, e uma com um dado que
falhou, no 3.8.0. Os testes cobrem ainda cada forma da lista de nomes, a página em parte ao lado de uma limpa, de um
achado e de um payload cortado, e os limites do que aparece na tela. A receita que traz todos os dados foi rodada à mão
contra o lab, em 2026-12-28.

**Referências.** As emendas nos ADRs [0016](../adr/0016-hydraleak-only-requests-the-urls-it-receives.md),
[0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md) e
[0018](../adr/0018-an-extractor-returns-every-payload-and-a-failed-read-is-never-silent.md).

**Para quem usa:** uma página que diz que dados ficaram para depois, como a de um site que usa `Inertia::defer`, sai
como examinada em parte, com o código 2 se não houver achado. A documentação diz como ver o resto. Uma página que busca
os dados numa API sem avisar sai como lida: para ela, use o `--har`.

## Build e publicação

### Os hooks, o CI e a publicação de versões

Os hooks locais conferem formatação, `clippy`, testes, segredos, nomes de clientes, a escrita dos textos, o modelo e o
índice do registro de bugs, a mensagem do commit e o nome da branch, e recusam o que é só da máquina de quem testa:
`data/`, `findings/` e os arquivos HAR. O CI repete essas conferências, menos a dos nomes de clientes, e acrescenta a
auditoria das dependências, o CodeQL, as regras do pull request e os testes no Rust mais antigo que o `Cargo.toml`
promete. Uma tag assinada publica a versão, com hashes e atestado.

**Por quê.** Um dado de cliente ou um segredo que chega a um repositório público não se desfaz, e o `hydraleak` lida com
os dois. As conferências precisam existir antes do primeiro envio.

**Como funciona.** O `just check` roda na sua máquina o mesmo que o job `quality`, e o `just hooks`, os hooks da etapa
de commit, em todos os arquivos. Os dois rodam antes de uma mudança ser dada como pronta. O gitleaks é o mesmo no commit
e no CI, e um teste compara as duas versões. Cada mudança começa numa issue e entra na `main` por um pull request que a
fecha. A `main` é protegida no GitHub: o merge pede os oito checks verdes e as conversas resolvidas, e só o merge commit
é aceito.

**Onde está.** `justfile`, `.pre-commit-config.yaml`, `.github/workflows/` e `scripts/`.

**Limites.** Os jobs que conferem a tag e publicam rodam pela primeira vez neste repositório com esta versão. A release
imutável foi ligada antes dela. O job do Rust mais antigo não é obrigatório para o merge. O bloqueio de nomes de
clientes só protege na máquina em que a lista existe, em `.git/blocked-clients.txt`: no CI, o hook passa com um aviso.
Um HAR é reconhecido só pelo nome, e um salvo como `.json` passa por esse hook.

**Referências.** [ADR-0004](../adr/0004-every-change-starts-as-an-issue-and-reaches-main-through-a-pull-request.md),
[ADR-0011](../adr/0011-main-is-protected-and-only-accepts-merge-commits.md),
[ADR-0012](../adr/0012-client-and-real-test-data-never-enter-the-repository.md),
[ADR-0013](../adr/0013-gitleaks-stays-out-of-the-hooks-job.md) e
[ADR-0015](../adr/0015-a-signed-tag-publishes-the-version-with-hashes-and-an-attestation.md).

## Testes

### O lab do Inertia e as páginas que o extrator lê

`labs/inertia` é um app Laravel que vaza de propósito, com dados inventados. O `just lab inertia` sobe o app, salva sete
páginas em `testdata/inertia` e o derruba.

**Por quê.** Onde o payload fica veio da documentação e do código, e nenhuma página tinha sido gerada para conferir. Um
extrator escrito sem o HTML de verdade seria testado contra o que alguém imaginou.

**Como funciona.** O lab roda com os adaptadores 2.0.28 e 3.8.0, porque eles escrevem o JSON em lugares diferentes. Cada
um tem uma página que vaza o objeto de usuário inteiro, também dentro de um pedido, uma segura, só com o nome, e uma que
deixa dados para depois. O 3.8.0 tem ainda uma em que um dado falha no servidor. As versões estão travadas, e o app não
usa banco de dados nem Node.

**Onde está.** `labs/inertia`, `testdata/inertia` e `scripts/labs/save_pages.py`.

**Limites.** Só o adaptador do Laravel foi visto. O CI não roda o lab. O Dependabot não está configurado para as versões
travadas dele, e ninguém avisa quando elas envelhecem.

**Testes.** `scripts/labs/test_save_pages.py` confere que cada lab só publica portas em `127.0.0.1`, com recusa do que
ele não entende, que só uma página do próprio lab é salva e que o app é derrubado mesmo se algo falhar. As páginas
saíram iguais com as imagens refeitas do zero.

### O lab do Livewire

`labs/livewire` é um app do Laravel que vaza de propósito, com o Livewire 3.8.15 e com o 4.4.13. O `just lab livewire`
salva em `testdata/livewire` cinco páginas de cada um: a que vaza, a segura, a que tem um componente dentro de outro e
as duas com um componente que carrega depois. A 4 tem mais uma, com um componente no `slot` de outro.

**Por quê.** O formato e o componente que carrega depois só tinham sido lidos no código. A tag com dois `wire:snapshot`
apareceu ali.

**Como funciona.** O id de cada componente, que o Livewire sorteia, sai de um contador, com a função do Laravel para
isso, e a chave do app é fixa e fictícia. Montado duas vezes, a segunda sem cache, o app deu as mesmas páginas, byte a
byte.

**Onde está.** `labs/livewire` e `testdata/livewire`.

**Limites.** O CI não roda o lab. A página salva não tem o CSS que o Livewire põe por padrão, nem um token CSRF.

### O lab do Next.js com Pages Router

`labs/next-pages-router` é um app do Next.js 16.5.3 que vaza de propósito. O `just lab next-pages-router` salva três
páginas em `testdata/next-pages-router`: a que vaza, a segura e a de espera.

**Por quê.** A tag dos dados e a página de espera só tinham sido lidas no código.

**Como funciona.** O `buildId` é fixo, e as versões estão travadas. Compilado duas vezes, a segunda sem cache, o app deu
as mesmas páginas, byte a byte.

**Onde está.** `labs/next-pages-router` e `testdata/next-pages-router`.

**Limites.** Uma versão só. O CI não roda o lab, e o Dependabot não está configurado para os pacotes dele.

### O lab do Nuxt 3 e 4

`labs/nuxt` é um app que vaza de propósito, montado com o Nuxt 3.21.11 e com o 4.7.1. O `just lab nuxt` salva onze
páginas em `testdata/nuxt`: a que vaza, a segura, a que só traz o endereço dos dados e a de uma busca que falha, nas duas
versões, e, na 4, um objeto em dois lugares, um componente de servidor e uma rota sem renderização no servidor.

**Por quê.** O formato só tinha sido lido no código. O lab mostrou que a configuração vem antes dos dados.

**Como funciona.** O `buildId` e o id do componente de servidor são fixos, e as versões estão travadas. Montado duas
vezes, a segunda sem cache, o app deu as mesmas páginas, byte a byte.

**Onde está.** `labs/nuxt` e `testdata/nuxt`.

**Limites.** O lab não salva uma página que responde com erro, como a de erro do Nuxt. O CI não roda o lab, e o
Dependabot não está configurado para os pacotes dele.

## Documentação

### As convenções, as decisões e as instruções de trabalho

`docs/` traz as convenções por área, 22 decisões registradas, a base legal, onde cada framework põe os dados no HTML e
os guias do registro de bugs e deste changelog. `CLAUDE.md` e `.claude/` trazem as regras, as skills e os agentes de
revisão para quem usa o Claude Code. Quem não tem permissão de escrita acha o caminho em "A partir de um fork", em
`docs/contributing/setup.md`, e quem usa o Ubuntu, em "O Python no Ubuntu".

**Por quê.** O fluxo, os commits e as conferências já são usados no
[`wordlists-pt-br`](https://github.com/murilobarbosa2002/wordlists-pt-br), do mesmo mantenedor. Quem trabalha num
projeto conhece o outro.

**Onde está.** O mapa está em [`docs/README.md`](../README.md).

**Limites.** Fora os extratores do Inertia, do Livewire 3 e 4, do Next.js com Pages Router e do Nuxt 3 e 4, o passo que
percorre as chaves e as regras, as páginas sobre extratores e regras descrevem o que foi planejado. O caminho por um
fork não foi testado neste repositório, de hashes SHA-256.

### A documentação técnica, e a regra de mantê-la em dia

`docs/reference` descreve a ferramenta para quem a usa, lê a saída dela com outro programa ou audita o que ela faz: a
instalação, a linha de comando, a saída, o caminho da página até o achado e as regras. Uma convenção diz que texto
acompanha cada mudança e quando cada um é relido.

**Por quê.** Os textos descrevem também o que ainda não existe. Sem uma marca em cada seção, quem lê toma o plano por
pronto. Sem uma regra, o texto fica para trás quando o código entra.

**Como funciona.** Cada seção de `docs/reference` diz se está em Existe, Decidido ou Planejado. A documentação muda no
mesmo pull request que muda o comportamento, e um item do modelo de pull request lembra disso. A leitura periódica, com
o prazo de cada texto, está na convenção: antes de um pré-lançamento, as páginas que falam do programa, e antes de uma
versão final, todas.

**Onde está.** [`docs/reference`](../reference/README.md) e
[`docs/contributing/documentation.md`](../contributing/documentation.md).

**Limites.** Os comandos de instalar foram rodados antes desta versão, com pacotes do CI, e não todos: a página diz
[quais](../reference/install.md#onde-foi-testado). Os exemplos do que está decidido ou planejado foram escritos à mão.
Nenhuma ferramenta confere se um texto ficou para trás, se um link existe nem se uma leitura foi feita.

**Referências.** [ADR-0016](../adr/0016-hydraleak-only-requests-the-urls-it-receives.md) e
[ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md).

### A página salva, os formatos e os códigos de saída estão decididos

O ADR-0017 define a opção `--html`, que examina uma página salva sem usar a rede; a opção `--format`, com `text`,
`jsonl` e `wlbr`; e os códigos `0`, `1` e `2`. Ele também responde o que o ADR-0016 deixava em aberto: uma página que só
traz o endereço dos dados, como a do Nuxt com `_payload.json`, sai como "examinada em parte", e esse endereço nunca é
buscado.

**Por quê.** Quem usa o programa num script depende dos três, e mudar depois quebra esse uso. Sem a regra dos códigos,
uma página que ninguém examinou passaria por limpa.

**Onde está.** O ADR novo, a emenda no ADR-0016, o `README.md` e as páginas de arquitetura, segurança, estilo, design
patterns, extratores e regras, privacidade, aspectos legais e fontes dos frameworks. O `CLAUDE.md`, a skill
`add-extractor` e o agente `privacy-reviewer` acompanham a decisão.

**Limites.** O formato `wlbr` ainda não tem código. Continuam em aberto o formato da linha dele e o que fazer com um
redirecionamento.

**Referências.** [ADR-0016](../adr/0016-hydraleak-only-requests-the-urls-it-receives.md) e
[ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md).

### O que fica fora da v0.1

O leitor do payload RSC, do Next.js com App Router, passa para a v0.2. O proxy e as páginas simultâneas saem da v0.1,
sem versão marcada. A lista de URLs, o formato `wlbr` e o arquivo de regras próprias também ficam para depois da
`0.1.0`.

**Por quê.** O React não documenta o formato do RSC, e o leitor dele atrasaria os quatro extratores da v0.1. Quem usa um
proxy já pode salvar a página. Pedir uma página por vez põe menos carga no alvo.

**Como funciona.** Uma página do App Router é reconhecida e sai como não lida, para não passar por limpa. O código segue
a regra de [toda página não lida](../reference/command-line.md#códigos-de-saída).

**Onde está.** As emendas nos ADRs 0014 e 0016, o `README.md`, `docs/reference` e as páginas de arquitetura, segurança e
extratores e regras.

**Limites.** Nenhum lab confirmou ainda que as marcas `self.__next_f` e `data-next-flight` bastam para reconhecer a
página, e uma que não for reconhecida, ao lado de uma lida, não muda o código. Quando a lista de URLs existir, uma
grande vai demorar.

### O card do perfil

O card do perfil, `.github/profile-card.md`, é o texto, em inglês, que o README do perfil do mantenedor no GitHub mostra
sobre o projeto. Um workflow do perfil o lê na `main` todo dia e troca os marcadores, como o da versão publicada.

**Por quê.** O texto ficava guardado no repositório do perfil e atrasava a cada mudança daqui.

**Como funciona.** O ADR-0021 abre a exceção ao ADR-0002 e pede que o card mude no mesmo pull request da mudança que ele
descreve. A tabela de documentação em dia diz quando conferi-lo, e o card entrou na leitura do mês. As tags do card
citam só o que o programa já faz, e uma versão publicada não tira o aviso de que o projeto está em desenvolvimento.

**Onde está.** `.github/profile-card.md`, o ADR-0021, a emenda no ADR-0002,
[`docs/contributing/documentation.md`](../contributing/documentation.md#o-card-do-perfil) e o que fazer se um dado
[vazar pelo card](../contributing/privacy.md#se-um-dado-vazar).

**Limites.** Nenhuma ferramenta daqui confere se o card diz o mesmo que o `README.md`. O perfil só muda depois que o
workflow de lá abre um pull request e ele é aceito. Um marcador desconhecido, ou um padrão que não acha nenhum arquivo,
faz o workflow falhar, e o perfil fica como estava. Se o arquivo some ou muda de nome, o perfil volta ao texto guardado
lá, se ainda houver um, ou mantém o que já mostra, sem aviso.

**Referências.** [ADR-0021](../adr/0021-the-profile-card-is-in-english-and-changes-with-the-project.md).

### Os tópicos no GitHub

Os tópicos do repositório no GitHub passam a seguir a regra das tags do card do perfil: um framework ganha o seu quando
o programa passa a lê-lo. A descrição de lá diz que frameworks o programa já lê e quais vêm depois.

**Por quê.** A descrição citava o Livewire, o Next.js e o Nuxt como se fossem lidos, e os três estavam nos tópicos. O
programa só lia o Inertia.

**Como funciona.** A seção da descrição no GitHub, na convenção de documentação em dia, ganhou os comandos para ler e
trocar os tópicos, e as leituras periódicas passam a conferi-los. Os tópicos e a descrição mudam depois do merge do pull
request que os revisa. A skill `add-extractor` lembra de acrescentar o tópico de um framework novo.

**Onde está.** [`docs/contributing/documentation.md`](../contributing/documentation.md#a-descrição-no-github) e
`.claude/skills/add-extractor/SKILL.md`.

**Limites.** Nada aqui guarda os tópicos nem a descrição, e nenhuma ferramenta confere se eles dizem o mesmo que o
`README.md`.
