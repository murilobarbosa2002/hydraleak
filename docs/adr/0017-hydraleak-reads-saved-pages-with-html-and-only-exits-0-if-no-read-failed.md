# ADR-0017: O hydraleak lê páginas salvas com --html e só sai com 0 se nenhuma leitura falhou

## Status

Aceito (2026-12-27). Emendado (2026-12-27): um framework conhecido que ainda não é lido sai como não lido. Emendado de
novo (2026-12-28): o que aparece na tela, o arquivo vazio ou que não é texto, a ajuda junto de outra opção e o formato
padrão estão decididos. No mesmo dia: a página do Inertia que só traz o nome de um dado também é examinada em parte,
como a de espera do Next.js, e essa contagem entra na linha final. Ainda no mesmo dia: uma página que parece cortada
conta como não lida. Emendado (2026-12-29): uma página com um componente do Livewire que carrega depois também é
examinada em parte, e também uma página reconhecida que parece cortada. No mesmo dia: a página do Nuxt que só traz o
endereço dos dados passa a existir, com o endereço sem a query string, e o nome mostrado pode ter até 500 bytes. Ainda
no mesmo dia: os campos do `jsonl` estão decididos, com uma linha para cada página e um resumo no fim. Emendado
(2026-12-30): o nome e o endereço dos dados que faltam saem sem o que parece um dado. No mesmo dia: entra a segunda
entrada, `--har`, com as respostas de uma [navegação gravada](#a-navegação-gravada). Emendado (2026-12-31): um JSON
guardado num texto que não foi lido também deixa a página ou a resposta examinada em parte. No mesmo dia: o valor de um
achado sai se quem roda pede, com `--show-values`. Por fim, no mesmo dia: o `jsonl` só fica estável na primeira versão
final. Emendado (2027-01-01): o teto dos valores acompanha o tamanho da página ou da resposta. No mesmo dia: uma regra
ou um framework novos também não quebram o `jsonl`. Emendado (2027-01-02): uma página com achados demais para o tamanho
dela também é examinada em parte.

## Contexto

Quem usa o `hydraleak` num script ou no CI depende de como a página entra, do formato do resultado e do código de saída.
Mudar um deles depois quebra esse uso, e o primeiro extrator precisa dos três para mostrar um resultado.

Pelo [ADR-0016](0016-hydraleak-only-requests-the-urls-it-receives.md), o programa lê uma lista de URLs e baixa cada
página. Isso não atende quem já tem o HTML, como o que o `curl` gravou.

O erro mais caro é uma página que ninguém examinou passar por limpa. Três casos levam a ele:

- **A página não foi lida.** O arquivo não abre, o servidor não responde ou o payload está cortado.
- **Nenhum framework foi reconhecido.** Não há achado porque não houve o que examinar.
- **O HTML só traz o endereço dos dados.** Numa rota pré-renderizada, `isr` ou `swr`, o padrão do Nuxt 3.21 e 4.7 grava
  o resultado das buscas em `_payload.json`, e a página só traz o endereço dele, em `data-src`
  ([fontes](../framework-sources.md#nuxt)).

### Os caminhos descartados

**Para a página salva:**

- **Um argumento solto,** como `hydraleak pagina.html`. É mais curto, mas alguém digitaria uma URL ali, e o comando não
  mostraria se vai haver uso da rede.
- **Uma pasta.** Poupa listar os arquivos, e exige decidir o que fazer com subpastas, links e o que não é página.

**Para o código de saída:**

- **`1` para erro, `2` para uso errado e `3` para achado.** Separa mais casos. Quem conhece o
  [Ruff](https://docs.astral.sh/ruff/linter/#exit-codes) ou o
  [ESLint](https://eslint.org/docs/latest/use/command-line-interface#exit-codes) espera o contrário: neles, `1` é o
  problema achado, e `2`, a execução que falhou (consultados em 2026-12-27).
- **A falha na frente do achado.** Nunca esconderia uma página não lida. Mas bastaria uma URL falhar, numa lista grande,
  para quem só trata o `1` perder o vazamento.
- **`0` quando nada foi reconhecido.** O CI ficaria verde sem ter lido nada.

**Para os dados que ficaram fora do HTML:**

- **Buscar o endereço.** Traria os dados, e o conteúdo da página passaria a escolher para onde a ferramenta vai. O
  ADR-0016 proíbe isso.
- **Avisar e sair com `0`.** Não incomoda quem testa sites pré-renderizados, e dá verde a dados que ninguém viu.

**Para o formato:**

- **Um JSONL só com achados.** É mais simples de ler. Mas quem guarda só o arquivo perde as mensagens e o código de
  saída, e um arquivo vazio não diz se a página estava limpa ou não foi lida.
- **Um JSONL com os achados e só as páginas com problema,** como este ADR dizia até 2026-12-29. Entre duas execuções,
  uma página consertada e uma que ninguém examinou ficavam iguais: nenhuma das duas aparecia.
- **Um JSONL com uma linha por página, e os achados dentro dela.** Os scripts ficam um pouco menores. Mas uma página com
  20 mil achados vira uma linha de 2,4 MB, que um corte no arquivo perde inteira, e o `grep` conta páginas no lugar de
  achados.
- **O nome `urls` no lugar de `wlbr`.** É neutro, e prometeria servir a outras ferramentas, o que ninguém testou.

## Decisão

**Em código, hoje, estão o `--html`, o `--har` e os formatos `text` e `jsonl`.** A página examinada em parte existe para
todos os frameworks lidos. A lista de URLs, o formato `wlbr` e a indicação da lista do `wordlists-pt-br` não têm código.

### A página salva

- **`hydraleak --html pagina.html` examina uma página salva.** A opção aceita um ou mais arquivos, e `-` é a entrada
  padrão.
- **Sem `--html` nem `--har`, a entrada padrão é a lista de URLs,** uma por linha.
- **Com `--html`, o programa não usa a rede.** Uma URL no lugar do arquivo é uso errado, e a mensagem não a repete.
- **A página é lida em UTF-8, ou em UTF-16 se o arquivo traz a marca dele (BOM),** como o que o `>` do Windows
  PowerShell 5.1 grava. Um byte inválido vira U+FFFD, e a leitura continua.
- **Uma página com mais de 50 MiB não é lida.** O número é uma escolha.

### A navegação gravada

O `hydraleak --har sessao.har` examina as respostas de um ou mais arquivos HAR, e `-` é a entrada padrão. O que ele lê
de um arquivo e o que mostra estão no
[ADR-0022](0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md). Aqui está o que vale na
entrada e no código de saída:

- **O `--html` e o `--har` não vão no mesmo comando.** Os dois juntos são uso errado, e também uma URL no lugar do
  arquivo. Um HAR passado ao `--html` conta como não lido, e a mensagem manda usar o `--har`.
- **Cada resposta examinada vale como uma página,** nas contas e no código. Uma que se perdeu, uma cortada e uma de um
  formato sem leitor valem como uma página não lida.
- **Um problema do arquivo inteiro vale como mais uma página não lida:** ele não abriu, não é um HAR, está cortado, tem
  um erro, passa de 512 MiB ou não trouxe nada para examinar. Um HAR só com CSV e imagens dá `2`.
- **O que não é examinado não muda o código.** Um CSV, um PDF e um JavaScript são contados por tipo, antes da linha
  final. Uma imagem, nem isso.

### Os formatos

A opção `--format` escolhe um. Sem ela, a saída é o `text`:

| Formato | O que sai |
| --- | --- |
| `text` | Os achados, para uma pessoa ler |
| `jsonl` | Os achados, todas as páginas e um resumo, com um objeto JSON por linha |
| `wlbr` | Rotas e nomes de campo, nunca valores, para o `wlbr target`, do [`wordlists-pt-br`](https://github.com/murilobarbosa2002/wordlists-pt-br). Os dois só se ligam por texto: nenhum programa chama o outro |

- **No `wlbr`, na dúvida, o nome não sai.** Se um trecho do payload parece usar um dado como nome de chave, como um
  e-mail, nenhum nome daquele trecho sai. O caminho da chave já tem [sinais para
  isso](0019-a-key-path-reads-like-code-and-no-two-places-share-one.md#decisão). Se eles bastam para o `wlbr` está em
  aberto.
- **No `text`, cada achado é uma linha na saída padrão:** a severidade, a regra, o framework, o arquivo e o caminho. O
  caminho vem por último, sem alinhar nada depois dele, porque o site escolhe o tamanho. Uma linha final conta as
  páginas lidas, as examinadas em parte, as não lidas, as sem framework conhecido e os achados, também quando a conta é
  zero. O resto vai para a saída de erro. Com o `--har`, saem a posição da resposta, o método e o endereço no lugar do
  arquivo, que só aparece se há mais de um. Ali, [uma linha pode valer por vários
  achados](0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#o-que-sai).
- **O `jsonl` tem três tipos de linha,** no campo `type`: `finding`, um achado; `page`, uma página, depois dos achados
  dela; e `summary`, a última, com as contas, a versão do programa e o número do formato. Os campos estão na [página da
  saída](../reference/output.md#o-formato-jsonl).
- **Com o `--har`, `finding` e `page` ganham `method`, `url` e `entry`,** a posição da resposta no arquivo, e o
  `summary` ganha `not_examined`, com a conta por tipo do que não foi examinado. O `framework` de um JSON comum é
  `json`. Uma resposta e um arquivo têm motivos próprios, como `body-lost` e `har-cut`, e a linha `page` do arquivo
  inteiro não tem os três campos da resposta. Com o `--html`, nenhum desses campos existe.
- **Toda página tem uma linha no `jsonl`,** também a que foi lida sem achado e a sem framework conhecido. O arquivo
  cresce: em mil páginas quase todas limpas, 104 KB no lugar de 38.
- **Sem a linha de resumo, o arquivo está cortado.** Um processo que morre entre duas páginas deixa só linhas inteiras,
  e o código `1` também sai quando a escrita falha.
- **Os motivos, os frameworks e as situações são códigos fixos, em inglês,** e nenhuma frase feita para uma pessoa entra
  no JSON. Um caminho que falta é `null`, como um método ou um endereço que o HAR não traz, e um motivo só traz os
  campos que usa. As mensagens continuam na saída de erro, iguais nos dois formatos.
- **O `jsonl` só tem ASCII.** O resto sai com o escape do próprio JSON: um caractere da página que o terminal obedeceria
  não chega a ele, e o Windows PowerShell 5.1 não troca um acento ao gravar. O que se perde: um `grep` por `usuário` não
  acha nada.
- **O valor achado só sai com `--show-values`,** no `text` e no `jsonl`. Sem ela, nem o tamanho ou um hash dele aparece.
  Um CPF tem 9 dígitos livres: com o hash, um computador comum testa todos e volta ao número. Num relatório, o valor é a
  prova do achado, e no Livewire e no Nuxt o caminho não leva a ele, porque não é o do JSON que está na página.
- **O padrão é não mostrar.** O resultado pode parar no log de um CI ou num repositório, e uma lista com 150 clientes
  poria 150 CPFs ali sem ninguém ter pedido. Mostrar sempre foi descartado por isso, e deixar a busca do valor para
  outro programa, porque ele teria de ler o Livewire e o Nuxt de novo.
- **Com a opção, o `text` mostra um valor por linha,** com até 200 caracteres, o do primeiro lugar que ela junta. O
  `jsonl` traz o de cada achado, com até 8 KiB, onde cabe uma chave RSA de 4096 bits. O que foi cortado diz o tamanho
  inteiro. Os textos de uma página ou de uma resposta somam até 10 vezes o tamanho dela, e no máximo 10 MiB, e o achado
  que passa disso sai com o valor omitido.
- **O valor é o que a regra aceitou:** um texto, um número ou `true`. Numa lista, é o primeiro que ela aceita. Se o dado
  é o nome da chave, é o nome, e a saída diz qual dos dois. Se são os dois, sai o valor.
- **O valor nunca vai para uma mensagem,** e o caminho não muda com a opção: um nome de chave ou os parâmetros de uma
  busca continuam nele como posição
  ([ADR-0019](0019-a-key-path-reads-like-code-and-no-two-places-share-one.md#decisão)). O nome só aparece quando ele é o
  dado achado. Uma mensagem avisa que o resultado traz os valores. O código de saída não muda.
- **O que pode mudar no `jsonl`:** um campo, um tipo de linha, um código, uma regra ou um framework novos não quebram o
  formato. Quem o lê ignora um campo ou um tipo de linha que não conhece, e conta o achado de uma regra nova como os
  outros. Tirar ou renomear um campo, ou mudar o que ele quer dizer, muda o número em `format`. Vale a partir da
  primeira versão final, a `0.1.0`: antes dela, num pré-lançamento, um campo ainda pode sair ou mudar de nome sem o
  número subir.
- **Ao reconhecer um framework,** o programa indica a lista que serve a ele em
  [`lists/frameworks/`](https://github.com/murilobarbosa2002/wordlists-pt-br/tree/main/lists/frameworks), do
  `wordlists-pt-br`. É só uma mensagem, e o texto dela está em aberto.

### Os códigos de saída

| Código | Quando |
| --- | --- |
| `0` | Pelo menos uma página foi lida, nenhuma leitura falhou, nenhuma ficou em parte e não há achado |
| `1` | Há achado, mesmo que outra página tenha falhado |
| `2` | O uso está errado. Ou não há achado, e uma página ou um payload não foi lido, um arquivo está vazio, não é texto ou parece cortado, uma página foi examinada em parte, porque guarda num texto [um JSON que não foi lido](0018-an-extractor-returns-every-payload-and-a-failed-read-is-never-silent.md#um-json-guardado-num-texto), só traz [o endereço](#a-página-que-só-traz-o-endereço-dos-dados) ou [o nome](#a-página-que-só-traz-o-nome-dos-dados) de um dado ou porque parece cortada, ou nenhuma foi reconhecida |

- **Com `--format wlbr`, um achado não muda o código,** que é `0` ou `2`. Essa saída alimenta outro comando. Num script
  com `set -e` e `pipefail`, um `1` pararia tudo com a lista já gravada.
- **Uma página sem framework conhecido não é uma falha** se outra foi lida. Se nenhuma foi reconhecida, o código é `2`.
- **Sem framework conhecido e sem `</html>`, a página conta como não lida.** Ela parece cortada, e o corte pode ter
  levado os dados: tratada como desconhecida, ela sumiria ao lado de uma página lida. Um arquivo em UTF-8 que acaba no
  meio de uma letra com acento também parece cortado: a letra pela metade é o corte, e não uma página comprimida. Em
  UTF-16, ele ainda sai como bytes que não são texto.
- **Com um framework reconhecido e sem `</html>`, a página sai como "examinada em parte".** O que chegou é examinado, e
  o corte pode ter levado outro payload: no Livewire, cada componente tem o seu. Vale para todo framework, porque uma
  página pode ter mais de um. Se ela já conta como não lida, a mensagem não cita o corte.
- **Uma página ou uma resposta que passa do [teto de
  achados](0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#os-achados) também sai como "examinada em
  parte".** O código é `1`, porque os primeiros achados saíram. No `jsonl`, o motivo é `too-many-findings`.
- **Um framework que o programa reconhece e ainda não lê conta como página não lida.** Tratada como desconhecida, ela
  sumiria ao lado de uma página lida, e o código seria `0`. São os das [fontes](../framework-sources.md) sem extrator, e
  o [ADR-0018](0018-an-extractor-returns-every-payload-and-a-failed-read-is-never-silent.md#decisão) diz como cada um é
  reconhecido.
- **Um arquivo vazio conta como não lido,** e também um sem framework conhecido e com bytes que não são texto. Um `curl`
  que falhou deixa o primeiro, e uma página gravada comprimida, o segundo.
- **`--help` e `--version` só saem com `0` sozinhos.** Um arquivo pode se chamar `-V.html`, e o programa mostraria a
  versão sem ler a página.
- **Se o resultado não puder ser escrito,** o código é `1` se já havia achado, e `2` se não.

### A página que só traz o endereço dos dados

- **Ela sai como "examinada em parte",** com o endereço. O que veio no HTML é examinado como em qualquer página.
- **O endereço sai sem o que vem depois do `?`.** O Nuxt copia para ele a query string da página, que pode levar um
  token, e a mensagem vai para o log do CI. O que se perde: quem quer ler o arquivo de uma página com query string pega
  o endereço inteiro no código-fonte. Com o `--har`, dele só sai [o que parece
  rota](0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#o-que-sai).
- **O código é `2` se não houver achado.**
- **O programa nunca busca esse endereço.** Quem escolhe o que é requisitado é quem testa.
- **Se o HTML traz os dados e também o endereço,** nada falta, e a página conta como lida. Nenhuma versão lida do Nuxt
  faz isso: com `payloadExtraction` em `'client'`, na 4, os dados vão no HTML, sem o endereço.

### A página que só traz o nome dos dados

Uma página do Inertia pode deixar um dado para uma segunda requisição, que o navegador faz logo depois, na mesma URL. O
HTML só traz o nome dele, em `deferredProps` ([fontes](../framework-sources.md#inertia)).

- **Ela também sai como "examinada em parte",** com os nomes e com os mesmos códigos. O outro caminho era avisar e sair
  com `0`. Ele não deixaria vermelho o CI de um site limpo, e daria verde a um dado que ninguém viu.
- **O programa não faz a segunda requisição,** mesmo sendo a URL que ele recebeu
  ([ADR-0016](0016-hydraleak-only-requests-the-urls-it-receives.md)).
- **O dado que falhou no servidor também falta.** Um dado adiado com `rescue: true` que falha sai da resposta, e o nome
  dele fica em `rescuedProps`. A página diz isso, e sai como "examinada em parte", com uma frase própria: o servidor já
  tentou, e salvar a página de novo pode não resolver.
- **Basta o nome.** Um dado com esse nome já no HTML não muda nada: o navegador o pede de novo, e a resposta não está na
  página.
- **"Não lida" vence.** Se outra parte da página não foi lida, ela conta como não lida, e a mensagem diz as duas coisas.
- **A mensagem mostra no máximo dez nomes de cada caso,** e quantos faltam. Um nome em branco ou com mais de 500 bytes
  na tela sai como `(nome omitido)`. Os dois números são uma escolha. O segundo era 100, e o endereço de uma rota
  comprida passava dele.
- **Um nome que é, ele mesmo, um dado sai como `(nome omitido)`,** e no `jsonl` como `…`. Num endereço, só o pedaço
  entre barras que é um dado vira `…`. O que conta como dado, e o que ainda aparece, está no
  [ADR-0019](0019-a-key-path-reads-like-code-and-no-two-places-share-one.md).
- **Um componente do Livewire com `lazy` ou `defer` também deixa a página "examinada em parte",** com o nome dele. O que
  o `mount()` calcula e os componentes filhos não estão no HTML. Os parâmetros que ele recebeu estão, e são examinados.
  O CI de um site limpo com um desses fica vermelho, como no Inertia.
- **Uma ilha do Livewire 4 que carrega depois e um `wire:init` não contam.** A página não diz se eles trazem um dado
  novo, e contar deixaria vermelho um site em que só falta HTML. O que se perde: um dado que só chega por eles passa sem
  aviso.
- **A página de espera do Next.js também sai como "examinada em parte".** Com `isFallback: true`, ela não traz nome
  nenhum, e o programa diz `pageProps`, onde os dados estariam. Eles ficam em outro endereço, que o programa não busca
  nem mostra: a página só tem o padrão da rota, e um endereço montado poderia estar errado.

### Em aberto

O formato da linha para o `wlbr` é decidido na issue dele. O redirecionamento [continua em
aberto](0016-hydraleak-only-requests-the-urls-it-receives.md#em-aberto-redirecionamento-para-outro-host) no ADR-0016.

## Consequências

- Uma página que já foi salva é examinada sem outra requisição ao sistema testado.
- Quem salva a página precisa anotar de que URL ela veio: o programa recebe só o arquivo.
- O HTML salvo traz todos os dados da página. Onde guardá-lo está em
  [privacidade](../contributing/privacy.md#a-saída-da-ferramenta-e-o-html-salvo).
- **O `1` não diz se algo também falhou.** Quem precisa saber lê as mensagens ou o resumo do `jsonl`.
- **Uma página do Inertia que busca dados depois nunca sai com `0`.** Quem a salva com um cabeçalho a mais recebe os
  dados no HTML, e o código volta a valer ([como ver o resto](../reference/how-it-works.md#como-ver-o-resto)). A exceção
  é um dado com `rescue` que falhou no servidor: ele não vem, e o código continua `2` se não houver achado. Numa
  navegação gravada, ela conta como lida se a resposta que traz os dados está no arquivo
  ([ADR-0022](0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#o-que-é-examinado)).
- **Uma página de espera do Next.js também nunca sai com `0`.** Uma página estática que busca tudo numa API sai: ela não
  diz que falta algo.
- **Uma página do Nuxt sem os dados nunca sai com `0`,** e o CI de um site pré-renderizado fica vermelho mesmo sem
  vazamento. Uma rota `swr` sem nenhuma busca também traz o endereço, e sai em parte sem que falte nada. Passar ao
  `--html` um `_payload.json` já salvo não está decidido. Numa navegação gravada, ele é examinado, e a página
  que o espera [conta como lida](0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#o-que-é-examinado).
- **O HTML permite omitir o `</html>`.** Uma página completa e sem essa tag sai com `2` se não houver achado, e também
  um pedaço de página salvo à mão ou um arquivo que não é HTML, como um JSON. Em 2026-12-29, de 218 projetos públicos no
  GitHub com Livewire ou Inertia, um tinha páginas sem a tag. O Next.js ficou fora dessa conta. Um `</html>` em qualquer
  ponto antes do corte o esconde, como num script, num comentário ou no `srcdoc` de um `<iframe>`. Uma página salva por
  um navegador também: ele fecha as tags que faltam.
- Uma página antiga em Latin-1, sem framework conhecido, sai com `2`, porque tem bytes que não são UTF-8. Com um
  framework, ela é lida.

**O que ninguém garante:**

- **Que a página está limpa.** O `0` diz que nenhuma regra apontou nada no que foi lido, menos com `--format wlbr`: ali
  pode haver achado, e nem o código nem a saída o mostram. Uma regra só acha o que alguém escreveu nela, e uma página
  não reconhecida pode estar na mesma lista.
- **Que o arquivo é o que o servidor mandou.** O "salvar como" do navegador grava a página depois que o JavaScript
  rodou, e o payload pode ter mudado ou sumido. O programa não percebe a diferença. O `curl` grava a resposta como veio.
- **Que o `--html` e o `--har` continuem sem rede.** O `clippy` só recusa a rede na biblioteca. No programa, quem
  confere é a revisão e um teste de cada opção: um servidor citado na página ou no HAR não recebe conexão.
- **Que todo dado fora do HTML seja notado.** O aviso depende de a página dizer que falta algo. Um dado opcional do
  Inertia, sozinho, não deixa nome nenhum nela.

## Rever quando

Quem usa a ferramenta num script precisar saber, só pelo código, que houve achado e falha na mesma execução, ou a maior
parte dos `2` vier de páginas examinadas em parte, e não de falhas.
