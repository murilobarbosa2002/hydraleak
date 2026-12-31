# hydraleak

CLI que acha dado sensível no que o servidor de uma aplicação web manda ao navegador: hash de senha, token, CPF, e-mail de outras pessoas e flags de administrador. Ele examina os dados que vão no HTML da página e as respostas de uma navegação gravada.

> **Status: em desenvolvimento.** Hoje o programa examina páginas salvas do Inertia, do Livewire 3 e 4, do Next.js com Pages Router e do Nuxt 3 e 4, com `--html`, e as respostas de uma navegação gravada num arquivo HAR, com `--har`. Ele aponta dados sensíveis pelo nome da chave e pela forma do valor, e ainda não baixa páginas nem lê os outros frameworks. A versão atual é a [`0.1.0-rc.1`](https://github.com/murilobarbosa2002/hydraleak/releases), um pré-lançamento. O que está marcado como planejado nesta página ainda não existe.

## Por que existe

Um framework que renderiza a página no servidor manda junto, dentro do HTML, os dados que o JavaScript usa para assumir a página no navegador. Esse bloco é o payload de hidratação. Quem abre o código-fonte da página lê tudo o que está nele, inclusive o que a tela não mostra.

O vazamento acontece quando o código passa um objeto inteiro para a página, e a página usa só uma parte. Aqui a tela mostra o nome, e o HTML leva o resto (dados inventados):

```html
<script id="__NEXT_DATA__" type="application/json">
{"props":{"pageProps":{"user":{"name":"Ana Exemplo","email":"ana@loja.exemplo","password":"$2b$10$exemplo","is_admin":false}}}}
</script>
```

As documentações do [Next.js](https://nextjs.org/docs/pages/building-your-application/data-fetching/get-server-side-props) e do [Inertia](https://laravel.com/inertia/docs/responses) avisam que esses dados ficam visíveis no navegador.

**O mesmo acontece numa resposta de API.** Um `GET /v1/clientes` devolve o cliente inteiro, com o CPF e o hash da senha, e a tela só mostra o nome. Quem abre a aba de rede do navegador lê o resto.

O `hydraleak` confere o que foi junto, nas páginas e nas navegações gravadas que você indicar.

## O que já funciona

Salve a página com o `curl` e passe o arquivo. O programa não usa a rede:

```text
$ curl --fail --silent --show-error --output conta.html https://loja.exemplo/conta
$ hydraleak --html conta.html
medium  cpf-value            Inertia  conta.html  props.orders[0].document
medium  email-value          Inertia  conta.html  props.user.email
high    password             Inertia  conta.html  props.user.password
1 página: 1 lida, 0 em parte, 0 não lidas, 0 sem framework conhecido. 3 achados: 1 high, 2 medium
```

Cada linha diz a severidade, a regra, o framework, o arquivo e onde o dado está. O valor só aparece com `--show-values`, para você conferir o achado e prová-lo num relatório ([como sai](docs/reference/output.md#o-valor-de-um-achado)). O que as regras procuram está em [as regras de hoje](docs/reference/rules.md#as-regras-de-hoje).

**Um achado é um ponto para conferir,** e não uma falha confirmada: a ferramenta não sabe se o e-mail na página é o da própria conta ou o de outra pessoa. Por isso uma página com login costuma ter achado: um app feito com o kit do Laravel, por exemplo, manda o e-mail da conta em toda página.

O código de saída é `0` se pelo menos uma página foi lida, nada falhou nem ficou em parte, e não há achado; `1` se há achado; e `2` se o comando está errado, ou se não há achado, mas algo não foi lido, faltam dados no HTML ou nenhuma página foi reconhecida. Os casos estão em [códigos de saída](docs/reference/command-line.md#códigos-de-saída).

**Uma página de um framework da tabela abaixo que ainda não é lido** sai como não lida, se a marca dele for a padrão. Uma de um framework que o programa não conhece, ou que trocou a marca, como um Angular com `APP_ID` próprio, sai como "sem framework conhecido" e, ao lado de uma página lida, não muda o código: leia as mensagens. Se ela não tem `</html>`, parece cortada e conta como não lida. Uma página de um framework que o programa lê, com os dados lidos e sem `</html>`, sai como examinada em parte.

Para outro programa ler, use `--format jsonl`: um objeto JSON por linha, com cada achado, cada página e um resumo no fim ([o formato](docs/reference/output.md#o-formato-jsonl)).

### Uma navegação gravada

Numa aplicação que busca os dados por uma API, a página chega quase vazia, e o `--html` não acha nada nela. Grave a navegação: na aba de rede do navegador, ligue a opção que mantém as requisições de uma página para a outra ("Keep log" no Chrome, "Persist Logs" no Firefox), abra o site, use-o e exporte um arquivo HAR pelo botão de exportar. No Chrome, copiar tudo como HAR não leva as respostas. O passo a passo de cada navegador está em [como gravar uma navegação](docs/reference/command-line.md#como-gravar-uma-navegação). Depois, passe o arquivo (dados inventados):

```text
$ hydraleak --har sessao.har
sem framework conhecido: resposta 1, GET https://loja.exemplo/
high    access-token         JSON  resposta 3  POST https://api.loja.exemplo/v1/login  access_token
medium  jwt-value            JSON  resposta 3  POST https://api.loja.exemplo/v1/login  access_token
medium  cpf-value            JSON  resposta 4  GET https://api.loja.exemplo/v1/lojas/…/clientes  data[0].document (150 lugares, em 3 respostas)
high    password             JSON  resposta 4  GET https://api.loja.exemplo/v1/lojas/…/clientes  data[0].password (150 lugares, em 3 respostas)
não examinadas: 1 de JavaScript
5 respostas: 4 lidas, 0 em parte, 0 não lidas, 1 sem framework conhecido. 302 achados: 151 high, 151 medium
```

As 150 senhas da lista de clientes saem numa linha só. A `resposta 4` é a primeira das três que as trazem: o número é a posição no arquivo, a contar de 1. O token na resposta do login também é apontado, e ali ele é esperado.

**Do endereço, só saem o host e o que parece rota.** Um pedaço do caminho que não parece rota vira `…`, e o que vem depois do `?` ou do `#` some sem deixar sinal. Um nome que parece palavra, como `ana.exemplo`, ainda aparece. O programa não usa a rede: nenhum endereço do arquivo vira requisição.

**São examinados o JSON, as páginas dos frameworks que o programa lê e um texto que é, inteiro, um dado, como um JWT.** CSV, PDF, JavaScript e outros tipos são só contados, e imagem, fonte, áudio, vídeo e CSS, nem isso. Uma resposta num formato próprio que ele ainda não lê, como a do `update` do Livewire, sai como não lida. No código de saída, cada resposta examinada vale como uma página.

**O arquivo HAR leva a senha digitada no login** e os tokens das respostas, e pode levar os cookies. Quem o recebe pode entrar na conta. Grave com um perfil novo do navegador e uma conta de teste, guarde o arquivo fora de qualquer repositório, não o envie a ninguém e apague-o no prazo combinado com o dono do sistema.

Os testes com arquivos de navegador usaram o Chrome 159 e o Firefox 162, com e sem janela, no Windows e com dados inventados. Quem clicou foi um script. Uma navegação feita por uma pessoa, o Edge, o Safari, HTTPS e HTTP/2 não foram testados.

## O que vem depois (planejado)

- **Uma lista de URLs,** uma por linha, pela entrada padrão. O programa só vai requisitar essas: não segue links, não adivinha caminhos e não varre endereços ([ADR-0016](docs/adr/0016-hydraleak-only-requests-the-urls-it-receives.md)). Ele vai examinar uma página por vez, com um limite de requisições configurável. O timeout e um cabeçalho para páginas com login também estão no plano.
- **Os outros frameworks** da tabela abaixo.
- **Mais regras:** o CPF só com dígitos, o hash do Django e as chaves da Stripe e do GitHub. As suas próprias regras, num arquivo YAML, também estão no plano.
- **O formato `wlbr`,** na opção `--format`, que escreve só as rotas e os nomes de campo, nunca os valores, para o `wlbr target`, do [wordlists-pt-br](https://github.com/murilobarbosa2002/wordlists-pt-br). Com `wlbr`, um achado não vai mudar o código de saída.

A [documentação técnica](docs/reference/README.md) detalha a entrada, as saídas, os códigos de saída e o que a ferramenta não vê, e diz o que já existe de cada um.

## Frameworks

O programa já lê o Inertia, o Livewire 3 e 4, o Next.js com Pages Router e o Nuxt 3 e 4, e reconhece os outros pela marca padrão. Eles saem como não lidos. Numa navegação gravada, ele lê também o JSON que o Inertia busca ao navegar e o `_payload.json` do Nuxt ([os formatos](docs/framework-sources.md#o-que-o-navegador-busca-depois)). A tabela diz onde cada um põe os dados no HTML, como evitar o vazamento e em que versão do `hydraleak` ele está planejado. Os links da documentação oficial e a data de cada consulta estão em [`docs/framework-sources.md`](docs/framework-sources.md).

| Framework | Onde os dados ficam | Como evitar o vazamento | Situação |
| --- | --- | --- | --- |
| Inertia (Laravel, Rails e outros) | JSON numa tag `<script data-page>` ou no atributo `data-page` da `div` raiz, conforme a versão e o servidor | Mandar só os campos usados, como em `$user->only('id', 'name')`. Vale também para os dados compartilhados (*shared data*), que vão em toda resposta | Existe, com `--html` e `--har` |
| Livewire | JSON no atributo `wire:snapshot` de cada componente (`wire:initial-data` na versão 2), com as propriedades públicas | Pôr numa propriedade pública só o que a página pode mostrar: escolher os campos com `only()`, em vez de guardar um `toArray()`. O `#[Locked]` impede que o navegador altere o valor, mas não o esconde | A 3 e a 4: existe, com `--html` e `--har`. A 2 é reconhecida e sai como não lida |
| Next.js (Pages Router) | JSON na tag `<script id="__NEXT_DATA__">`, com os `props` da página, os parâmetros da URL e, até a versão 15, a configuração pública | Devolver só os campos usados em `getServerSideProps`, `getStaticProps` e `getInitialProps` | Existe, com `--html` e `--har` |
| Next.js (App Router) | Payload RSC, embutido no HTML, com os `props` que um Server Component passa a um Client Component | Passar só os campos usados. As APIs de *taint* do React, experimentais, são uma defesa a mais | Planejado, v0.2. Na v0.1, a página é reconhecida e sai como não lida |
| Nuxt | JSON na tag `<script id="__NUXT_DATA__">`, com o que `useFetch` e `useAsyncData` buscaram no servidor e o que o `useState` guardou. A configuração pública vai num `<script>` ao lado | Escolher os campos com `pick` ou `transform`, e deixar um segredo no `runtimeConfig` fora de `public` | A 3 e a 4: existe, com `--html` e `--har`. A 2, a 3 anterior à 3.5 e a opção `renderJsonPayloads: false` gravam JavaScript: a página é reconhecida e sai como não lida |
| SvelteKit | No HTML: o retorno do `load` do servidor e a resposta de cada `fetch` feito num `load` universal | Devolver do `load` só os campos usados. A resposta do `fetch` de um `load` universal (`+page.js`) vai inteira: busque no `load` do servidor o que tem campos a mais | Planejado, v0.2 |
| Angular (com SSR) | JSON numa tag `<script>`, com o `TransferState` e o cache do `HttpClient` | Tirar do cache a requisição com dado sensível, com `transferCache: false`, ou desligá-lo com `withNoHttpTransferCache()` | Planejado, v0.2 |
| SolidStart | Código JavaScript em tags `<script>`, em `_$HY.r` | Devolver da *server function* só os campos usados | Planejado, v0.3 |
| Remix e React Router | Tag `<script>` com `window.__remixContext` ou `window.__reactRouterContext`, conforme a versão | Devolver do `loader` só os campos usados | Em estudo para a v0.3 |
| Astro | JSON no atributo `props` de cada `<astro-island>` | Passar a cada ilha só os campos usados | Em estudo para a v0.3 |
| Leptos | Tag `<script>` com `__RESOLVED_RESOURCES`. No modo de ilhas, no atributo `data-props` | Devolver da função do servidor um tipo só com os campos usados | Em estudo para a v0.3 |
| React on Rails | JSON na tag `<script class="js-react-on-rails-component">` de cada componente | Escolher os campos dos `props`, como em `as_json(only: [...])` | Em estudo para a v0.3 |

O que fica de fora:

- **A página de uma aplicação sem renderização no servidor.** Ela não tem payload de hidratação, porque os dados vêm depois, de chamadas de API. Para examiná-los, [grave a navegação](#uma-navegação-gravada) e use o `--har`. Uma página do Nuxt com `ssr: false` traz a tag sem os dados, e sai como lida.
- **Os dados que o Inertia deixa para depois** (`Inertia::defer`). O programa diz que a página foi examinada em parte e mostra o nome deles. Há [um jeito de salvar a página com tudo](docs/reference/how-it-works.md#como-ver-o-resto). O mesmo vale para uma página de espera do Next.js (`fallback: true`) e para um componente do Livewire que carrega depois (`lazy`). Numa navegação gravada, a página do Inertia conta como lida se a resposta que traz os dados está no mesmo arquivo. A do Next.js e a do Livewire continuam em parte.
- **Os dados que vão num segundo arquivo.** Numa rota pré-renderizada, `isr` ou `swr`, o Nuxt pode gravá-los em `_payload.json`. O programa diz que a página foi examinada em parte e mostra o endereço, sem a parte depois do `?` e sem buscá-lo. Se esse arquivo está na navegação gravada, ele é lido, e a página conta como lida.
- **O que o navegador não põe no HAR.** O corpo de um redirecionamento, por exemplo, não vai no arquivo, e o programa não avisa ([os outros casos](docs/reference/how-it-works.md#o-que-falta-no-arquivo-sem-aviso)).

**O conserto é no servidor,** em todos eles: mande para a página só os campos que ela usa. Esconder o campo na tela não o tira do HTML nem da resposta da API. Se uma senha, uma chave, um token ou o segredo do segundo fator já foi numa página, troque-o também: tirar o campo não desfaz o que já foi lido.

## Instalar

O programa pronto, para Windows e Linux, está na [página de versões](https://github.com/murilobarbosa2002/hydraleak/releases): [Instalar](docs/reference/install.md) diz como baixar, conferir e pôr no `PATH`. Para compilar o código de agora, use o [Rust](https://rustup.rs) 1.85 ou mais novo:

```bash
git clone https://github.com/murilobarbosa2002/hydraleak.git
cd hydraleak
cargo install --locked --path crates/hydraleak
hydraleak --version
```

A mesma página diz o que a compilação pede e em que sistemas o programa foi testado.

## Aviso legal

Use apenas em sistemas seus ou com autorização por escrito de quem os administra. Testar sistemas de terceiros sem permissão pode ser crime. Um arquivo HAR traz as respostas de todos os sites que a aba abriu, como o de um pagamento: a autorização precisa cobrir cada um. Quem roda o programa responde pelas requisições que ele faz, e os autores não se responsabilizam pelo uso indevido.

O resultado de um teste diz onde há dado sensível num sistema, e às vezes de quem é. Guarde-o com os dados do teste e não o cole numa issue daqui. Um arquivo HAR de um site real também não se anexa: ele leva a senha de quem gravou. Os detalhes estão em [`docs/legal.md`](docs/legal.md).

## Contribuir

Leia o [CONTRIBUTING.md](CONTRIBUTING.md) e o [Código de Conduta](CODE_OF_CONDUCT.md). Falhas de segurança no próprio projeto: [SECURITY.md](SECURITY.md).

Do mesmo mantenedor: [wordlists-pt-br](https://github.com/murilobarbosa2002/wordlists-pt-br), listas de palavras em português do Brasil para fuzzing de aplicações web.

## Licença

[MIT](LICENSE), para tudo o que está neste repositório: o código, as regras e a documentação. O `REUSE.toml` a declara num formato que ferramentas leem.
