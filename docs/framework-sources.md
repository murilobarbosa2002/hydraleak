# Fontes dos frameworks

Onde cada framework grava, no HTML da primeira resposta, os dados que o JavaScript usa para assumir a página. É a fonte da verdade para quem escreve um extrator. Hoje só o do Inertia existe. Os outros da tabela são reconhecidos pela marca padrão, e a página sai como não lida. As fontes foram consultadas em 2026-12-27, menos onde outra data aparece.

- **Lido no código** quer dizer que a tag, o atributo ou o nome foi visto no código-fonte oficial, na versão citada. Uma versão que não aparece aqui não foi lida.
- **Documentado** quer dizer que a página oficial do framework diz o mesmo. A maior parte destes nomes não é documentada, e o framework pode mudá-los numa versão nova sem aviso.
- **A confirmar** marca o que nenhuma fonte oficial lida respondeu, com o que falta conferir.
- **Visto no lab** quer dizer que um app de `labs/` gerou a página, e o HTML está em `testdata/`. Hoje só o Inertia com o adaptador Laravel foi visto. Nos outros, o HTML ainda não foi gerado, e uma diferença entre ele e esta página se corrige aqui.

Das fontes saem só fatos, como o nome de uma tag ou de um campo. Nenhum texto ou código delas foi copiado. Como um framework entra nesta página está em [extratores e regras](contributing/extractors-and-rules.md#como-entra-um-framework).

## Resumo

| Framework | Onde procurar no HTML | Formato | Versões lidas no código |
| --- | --- | --- | --- |
| [Inertia](#inertia) | `<script data-page="app" type="application/json">`, ou o atributo `data-page` da `div` raiz | JSON | 1.3, 2.3 e 3.12 (cliente) |
| [Livewire](#livewire) | Atributo `wire:snapshot` de cada componente. Na 2, `wire:initial-data` | JSON | 2.12, 3.8 e 4.4 |
| [Next.js, Pages Router](#nextjs-pages-router) | `<script id="__NEXT_DATA__" type="application/json">` | JSON | 12.3, 13.5, 14.2, 15.5 e 16.5 |
| [Next.js, App Router](#nextjs-app-router) | Vários `<script>` com `self.__next_f.push(...)`, ou `<template data-next-flight>` | Fluxo RSC do React, em pedaços | 13.5, 14.2, 15.5 e 16.5 |
| [Nuxt](#nuxt) | `<script id="__NUXT_DATA__" type="application/json">`, ou `window.__NUXT__=` | JSON do `devalue`, ou JavaScript | 2.18, 3.21 e 4.7 |
| [SvelteKit](#sveltekit) | `<script>` com `__sveltekit_<hash>`, e `<script data-sveltekit-fetched>` | JavaScript do `devalue`, e JSON | 1.30, 2.70 e 3.7 |
| [Angular](#angular) | `<script id="ng-state" type="application/json">` | JSON | 15.2, 16.2, 17.3, 19.2 e 22.3 |
| [SolidStart](#solidstart) | `<script>` com `_$HY.r["..."]=` | JavaScript do `seroval` | 1.5 e 2.2 |
| [Leptos](#leptos) | `<script>` com `__RESOLVED_RESOURCES`, e o atributo `data-props` de `<leptos-island>` | Texto JSON dentro de JavaScript, e JSON | 0.6, 0.7, 0.8 e 0.9 RC |
| [Remix e React Router](#remix-e-react-router) | `<script>` com `window.__remixContext` ou `window.__reactRouterContext` | JSON, ou `turbo-stream` | Remix 1.19, 2.17 e 3.5; React Router 6.30, 7.18 e 8.5 |
| [Astro](#astro) | Atributo `props` de `<astro-island>` | JSON com o tipo de cada valor | 2.10, 3.6, 4.16, 5.18, 6.4 e 7.5 |
| [React on Rails](#react-on-rails) | `<script class="js-react-on-rails-component" type="application/json">` | JSON | 6.9 e 17.3 |

## Inertia

- **Onde fica, na 3:** numa tag `<script data-page="app" type="application/json">`, ao lado da `div` raiz. O valor de `data-page` é o `id` dessa `div`, e a aplicação pode trocá-lo. A página com renderização no servidor tem a mesma tag. Documentado.
- **Onde fica, na 1 e na 2:** no atributo `data-page` da `div` raiz, com o JSON escapado como atributo HTML. Na 2, a tag `<script>` é uma opção, desligada por padrão, desde o adaptador Laravel 2.0.12: `use_script_element_for_initial_page`.
- **Visto no lab:** o adaptador Laravel 2.0.28 escreveu o atributo, com `"`, `'`, `&`, `<` e `>` como entidades HTML, e o 3.8.0, a tag, com `<` e `>` como `\u003C` e `\u003E` e o resto sem mudança. Nos dois, a barra saiu como `\/`. As páginas estão em [`testdata/inertia`](../testdata/inertia).
- **Os dados podem não estar no HTML.** Um `prop` adiado (`Inertia::defer`) só deixa o nome, em `deferredProps`. Um opcional (`Inertia::optional`), sozinho, não deixa nada: o protocolo diz que ele nunca é anunciado. Visto no lab, com os dois adaptadores: a mesma URL com o cabeçalho `X-Inertia-Partial-Component` e o nome do componente devolve HTML com todos os `props`, também os opcionais, e sem `deferredProps`. O protocolo só descreve esse cabeçalho junto do `X-Inertia`, que devolve JSON. Um dado adiado com `rescue: true` que falha nessa hora não vem, e o nome dele fica em `rescuedProps`, uma lista simples no topo do objeto. O protocolo diz que esse campo só aparece numa resposta parcial. Visto no lab com o 3.8.0: o 2.0.28 não tem `rescue`. O Rails 3.24.0 e o Django 2.0.0 também escrevem esse campo: lido no código, não testado.
- **Quem decide é o adaptador do servidor.** O do Rails, na 3.24, ainda usa o atributo por padrão, e o instalador dele liga a tag. O extrator procura os dois lugares, sem deduzir a versão.
- **Formato:** um objeto JSON com `component`, `props`, `url` e `version`, e campos opcionais. Os dados da página e os compartilhados (*shared data*) ficam juntos em `props`. Os dados de `flash`, que o servidor manda uma vez só, ficam no topo do objeto, ao lado de `props`, no Laravel 2.0.28 e 3.8.0 e no Rails 3.24. O `deferredProps`, também no topo, traz só o nome dos `props` que a página busca depois, em listas, uma para cada grupo. O nome do grupo é o que a aplicação escolher, e o padrão é `default`. No Laravel, uma página sem dados grava `props` como `[]`, e não como `{}`: o adaptador usa o `json_encode` sem opção para isso, na 2.0.28 e na 3.8.0. Lido no código.
- **Como evitar expor:** a documentação avisa que tudo o que o controller devolve fica visível no navegador. No Laravel, ela escolhe os campos com `only()`, inclusive nos dados compartilhados, que vão em toda resposta. No Rails, o aviso é o mesmo.
- **A confirmar:** qual dos dois lugares usam os adaptadores de outros servidores (Django, Phoenix, ASP.NET e os demais). No Phoenix 3.4.0, só foi lido como ele trata o `X-Inertia-Partial-Component`. No Django 2.0.0, isso e o `rescuedProps`.
- **Fontes (2026-12-27):** [protocolo](https://laravel.com/inertia/docs/the-protocol), [guia de atualização para a 3](https://laravel.com/inertia/docs/upgrade-guide), [respostas](https://laravel.com/inertia/docs/responses), [dados compartilhados](https://laravel.com/inertia/docs/shared-data), [protocolo no Rails](https://inertia-rails.dev/guide/the-protocol), e no código o adaptador Laravel [1.3.4](https://github.com/inertiajs/inertia-laravel/blob/v1.3.4/src/Directive.php), [2.0.28](https://github.com/inertiajs/inertia-laravel/blob/v2.0.28/src/Directive.php) e [3.8.0](https://github.com/inertiajs/inertia-laravel/blob/v3.8.0/src/Directive.php), os grupos do `deferredProps` no Laravel [2.0.28](https://github.com/inertiajs/inertia-laravel/blob/v2.0.28/src/Response.php) e [3.8.0](https://github.com/inertiajs/inertia-laravel/blob/v3.8.0/src/PropsResolver.php) (2026-12-28), quem compara só o componente, no [Rails 3.24.0](https://github.com/inertiajs/inertia-rails/blob/v3.24.0/lib/inertia_rails/renderer.rb) e no [Django 2.0.0](https://github.com/inertiajs/inertia-django/blob/v2.0.0/inertia/http.py), o `rescuedProps` do [Rails 3.24.0](https://github.com/inertiajs/inertia-rails/blob/v3.24.0/lib/inertia_rails/props_resolver.rb), e o [Phoenix 3.4.0](https://github.com/inertiajs/inertia-phoenix/blob/v3.4.0/lib/inertia/plug.ex), que exige também o `X-Inertia` (2026-12-28), o [cliente 3.12.0](https://github.com/inertiajs/inertia/blob/v3.12.0/packages/core/src/domUtils.ts) e o [adaptador Rails 3.24.0](https://github.com/inertiajs/inertia-rails/blob/v3.24.0/lib/inertia_rails/helper.rb).

## Livewire

- **Onde fica, na 3 e na 4:** no atributo `wire:snapshot` da tag raiz de cada componente, com o JSON escapado como atributo HTML. Uma página tem um para cada componente. Documentado. O atributo `wire:effects` fica na mesma tag.
- **Onde fica, na 2:** no atributo `wire:initial-data`, com `fingerprint`, `effects` e `serverMemo`. Os valores estão em `serverMemo.data`.
- **Componente carregado depois (*lazy*):** a tag provisória traz um `x-intersect` ou um `x-init` que chama `$wire.__lazyLoad('...')`. O argumento é um snapshot em JSON, codificado em base64, com os parâmetros que o componente recebeu, em `forMount`. Lido no código da 3 e da 4. A documentação diz só que esses valores ficam guardados no navegador até o componente carregar.
- **Formato:** `data`, com as propriedades públicas, `memo` e `checksum`. Um valor que não é primitivo vira um par: o valor e um objeto com o tipo dele, em `s`. O extrator precisa desfazer esse par para o caminho da chave ficar certo.
- **O `checksum` não esconde nada.** Ele é um HMAC que faz o servidor recusar um snapshot alterado, e o conteúdo continua legível.
- **Como evitar expor:** pôr numa propriedade pública só o que o navegador pode ver. O `#[Locked]` impede que o navegador mude o valor, mas não o tira do HTML.
- **Um model do Eloquent numa propriedade pública** leva para o snapshot, na 3 e na 4, a classe e a chave dele, e não os atributos. Os atributos vão quando a propriedade recebe um array, como o de `toArray()`. Na 2, e na 3 e na 4 com a opção `legacy_model_binding`, vão também os atributos citados nas regras de validação do componente.
- **`$hidden` do model** é um recurso do Laravel, e a documentação do Livewire, na 3.8 e na 4.4, não o cita. Ele tira o campo do resultado de `toArray()`, então só ajuda no caso do array.
- **A confirmar:** o que o `wire:effects` leva em cada caso, e se algum deles traz dado da aplicação. Falta conferir num app com eventos, parâmetros de URL e scripts.
- **Fontes (2026-12-27):** [hidratação](https://livewire.laravel.com/docs/4.x/hydration), [segurança](https://livewire.laravel.com/docs/4.x/security), [propriedades](https://livewire.laravel.com/docs/4.x/properties), [`Locked`](https://livewire.laravel.com/docs/4.x/attribute-locked), [carregamento tardio](https://livewire.laravel.com/docs/4.x/lazy), [serialização no Laravel 12](https://laravel.com/docs/12.x/eloquent-serialization), e no código [o snapshot da 4.4.13](https://github.com/livewire/livewire/blob/v4.4.13/src/Mechanisms/HandleComponents/HandleComponents.php), [o da 3.8.15](https://github.com/livewire/livewire/blob/v3.8.15/src/Mechanisms/HandleComponents/HandleComponents.php), [o model](https://github.com/livewire/livewire/blob/v4.4.13/src/Features/SupportModels/ModelSynth.php), [o carregamento tardio](https://github.com/livewire/livewire/blob/v4.4.13/src/Features/SupportLazyLoading/SupportLazyLoading.php) e [a resposta da 2.12.8](https://github.com/livewire/livewire/blob/v2.12.8/src/Response.php).

## Next.js, Pages Router

- **Onde fica:** numa tag `<script id="__NEXT_DATA__" type="application/json">`, igual em todas as versões lidas. O nome `__NEXT_DATA__` é documentado.
- **Formato:** JSON, com `&`, `<` e `>` escritos como escapes Unicode. Os dados da página ficam em `props.pageProps`. Ao lado de `props` há campos do próprio Next.js, como `page`, `query` e `buildId`. O `query` traz os parâmetros da URL pedida.
- **De onde vêm:** do retorno de `getServerSideProps`, `getStaticProps` e `getInitialProps`.
- **Quando não há a tag:** a página desliga o JavaScript com a opção `unstable_runtimeJS`. Lido no código.
- **Como evitar expor:** a documentação avisa que os `props` podem ser vistos no HTML inicial e pede para não pôr neles dado sensível. Devolva só os campos usados.
- **Fontes (2026-12-27):** [`getServerSideProps`](https://nextjs.org/docs/pages/building-your-application/data-fetching/get-server-side-props), [página com dados demais](https://nextjs.org/docs/messages/large-page-data), e no código o `_document.tsx` da [16.5.3](https://github.com/vercel/next.js/blob/v16.5.3/packages/next/src/pages/_document.tsx) e da [12.3.7](https://github.com/vercel/next.js/blob/v12.3.7/packages/next/pages/_document.tsx).

## Next.js, App Router

- **Onde fica:** em várias tags `<script>` sem `id`, cada uma com uma chamada a `self.__next_f.push([tipo, conteúdo])`. A documentação diz que o payload RSC vai embutido no HTML, mas não cita o nome `__next_f`, que foi lido no código.
- **O tipo** é um número: 0 abre o fluxo, 1 é um pedaço de texto, 2 é o estado de um formulário e 3 é um pedaço binário em base64. O tipo 3 está na 15.5 e na 16.5, e não na 13.5 nem na 14.2.
- **Outro lugar, desde a 16.5.0:** com a opção `experimental.externalBrowserRuntime`, cada pedaço vai no atributo `data-next-flight` de uma tag `<template>`, com o mesmo par em JSON. A opção não tem página na documentação.
- **Formato:** os pedaços de texto, juntados na ordem, formam o fluxo RSC do React. Cada linha tem um número em hexadecimal, dois-pontos, uma letra opcional e o conteúdo, que muitas vezes é JSON. Algumas letras, como `T`, de texto longo, trazem o tamanho em bytes, e o conteúdo delas pode ter quebra de linha. A divisão dos pedaços não segue a das linhas: junte tudo antes de ler.
- **O que há nele:** o resultado dos Server Components e todos os `props` que um deles passa a um Client Component. Documentado. O texto que já aparece na tela também está ali.
- **Como evitar expor:** passar ao Client Component só os campos usados, de preferência a partir de uma camada de acesso a dados que devolve objetos mínimos. As APIs de *taint* do React, ligadas por `experimental.taint`, são uma defesa a mais, e a própria documentação pede para filtrar os dados antes. O pacote `server-only` protege o código do servidor, e não os dados passados como `props`.
- **A confirmar:** o React não documenta o formato do fluxo e avisa que as APIs para quem constrói um framework podem mudar entre as versões 19.x. A lista das letras foi lida só no React 19.2.0. Falta conferir qual versão do React cada versão do Next.js leva e comparar com o HTML de um lab.
- **Fontes (2026-12-27):** [Server e Client Components](https://nextjs.org/docs/app/getting-started/server-and-client-components), [segurança dos dados](https://nextjs.org/docs/app/guides/data-security), [`taint`](https://nextjs.org/docs/app/api-reference/config/next-config-js/taint), [Server Components no React](https://react.dev/reference/rsc/server-components), e no código a escrita do payload na [16.5.3](https://github.com/vercel/next.js/blob/v16.5.3/packages/next/src/server/app-render/use-flight-response.tsx) e na [14.2.35](https://github.com/vercel/next.js/blob/v14.2.35/packages/next/src/server/app-render/use-flight-response.tsx), e a leitura dele no [React 19.2.0](https://github.com/facebook/react/blob/v19.2.0/packages/react-client/src/ReactFlightClient.js).

## Nuxt

- **Onde fica, desde a 3.5:** numa tag `<script id="__NUXT_DATA__" type="application/json">`, com os atributos `data-ssr` e, nas versões mais novas, `data-nuxt-data`. Com mais de um app na página, a tag não tem `id`, e só o `data-nuxt-data` a identifica.
- **Onde fica antes disso:** na 2 e nas 3.x anteriores à 3.5, um `<script>` atribui os dados a `window.__NUXT__`, em JavaScript. A opção `experimental.renderJsonPayloads: false` ainda faz isso na 3 e na 4. Na 2, a opção `globalName` pode mudar o nome.
- **No site estático da 2** (`nuxt generate` com `target: 'static'`), o resultado de `asyncData` e `fetch` vai para um `payload.js` à parte. O estado também sai do HTML, para um `state.js`, quando passa de cerca de 250 caracteres. A página fica só com o atributo `data-server-rendered` na `div` `__nuxt`. Lido no código da 2.18.1 em 2026-12-28.
- **A configuração pública** (`runtimeConfig.public`) vai à parte, em `window.__NUXT__.config`, num segundo `<script>`.
- **Os dados podem não estar no HTML.** Numa rota pré-renderizada, ou com `isr` ou `swr`, o padrão da 3.21 e da 4.7 é gravar o resultado das buscas em `_payload.json`. A tag traz só o endereço dele, em `data-src`, e o resto do estado. Com `payloadExtraction` em `'client'`, na 4, eles ficam nos dois lugares. O `hydraleak` só requisita as URLs que recebe ([ADR-0016](adr/0016-hydraleak-only-requests-the-urls-it-receives.md)): quando o HTML só traz o endereço, ele não prova que nada vazou, e a página vai sair como examinada em parte ([ADR-0017](adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#a-página-que-só-traz-o-endereço-dos-dados)).
- **Formato:** o JSON do pacote `devalue`, que é um array plano. O primeiro item é a raiz, e os números dentro de um objeto ou de um array são posições de outros itens. Um item que começa por um nome, como `Reactive` ou `Date`, tem um tipo. O extrator monta o objeto antes de percorrer as chaves.
- **O que há nele:** em `data`, o resultado de `useFetch` e `useAsyncData`; em `state`, o de `useState`. Documentado.
- **Como evitar expor:** `pick` ou `transform`, que tiram o campo do payload. A opção `serialize: false` tira o resultado inteiro, e o navegador busca de novo. Ela existe desde a 4.6 e não está na 3.21.
- **Fontes (2026-12-27):** [busca de dados](https://nuxt.com/docs/4.x/getting-started/data-fetching), [`useAsyncData`](https://nuxt.com/docs/4.x/api/composables/use-async-data), [pré-renderização](https://nuxt.com/docs/4.x/getting-started/prerendering), [opções experimentais](https://nuxt.com/docs/4.x/guide/going-further/experimental-features), [`devalue`](https://github.com/sveltejs/devalue), e no código a escrita do payload na [4.7.1](https://github.com/nuxt/nuxt/blob/v4.7.1/packages/nuxt/src/runtime/server/renderer/payload.ts), na [3.21.11](https://github.com/nuxt/nuxt/blob/v3.21.11/packages/nitro-server/src/runtime/utils/renderer/payload.ts) e na [2.18.1](https://github.com/nuxt/nuxt/blob/v2.18.1/packages/vue-renderer/src/renderers/ssr.js), e o padrão ligado na [3.5.0](https://github.com/nuxt/nuxt/blob/v3.5.0/packages/schema/src/config/experimental.ts).

## SvelteKit

São dois lugares na mesma página, com formatos diferentes.

- **O retorno do `load` do servidor** fica num `<script>` sem `id`, que cria um objeto `__sveltekit_<hash>` e inicia a página com um campo `data`: uma lista com um item por layout e página. O hash muda com a versão do app. Ao lado ficam `form`, com o retorno de uma ação de formulário, e `error`.
- **A resposta de um `fetch` feito num `load` universal** (`+page.js` ou `+layout.js`) fica num `<script type="application/json" data-sveltekit-fetched data-url="...">`. A documentação diz que a resposta é embutida no HTML, e o código grava o corpo inteiro, inclusive os campos que o `load` descarta.
- **Formato do primeiro:** código JavaScript gerado pelo `devalue`, e não JSON. Uma data vira `new Date(...)`, e um valor repetido pode vir dentro de uma função. O extrator precisa de um leitor desse subconjunto de JavaScript, sem executar nada. Um dado que chega depois, por uma promise, vem em outro `<script>`, com uma chamada a `resolve`.
- **Formato do segundo:** JSON com `status`, `statusText`, `headers` e `body`. O `body` é um texto, que pode ser outro JSON, ou base64 se a tag tem `data-b64`.
- **Sem JavaScript na página,** com `csr = false`, nenhum dos dois é escrito.
- **Como evitar expor:** devolver do `load` do servidor só os campos usados, e buscar ali, e não num `load` universal, a resposta que tem campos a mais. A página do `load` não traz um aviso sobre dado sensível: isto é consequência do que está acima.
- **A confirmar:** as funções remotas gravam o resultado em outro campo do mesmo objeto, também chamado `data`, na 2.70 e na 3.7. Falta ver a forma dele no HTML de um lab.
- **Fontes (2026-12-27):** [`load`](https://svelte.dev/docs/kit/load), [hooks](https://svelte.dev/docs/kit/hooks), [opções de página](https://svelte.dev/docs/kit/page-options), [`devalue`](https://github.com/sveltejs/devalue), e no código da 3.7.0 [o script inicial](https://github.com/sveltejs/kit/blob/@sveltejs/kit@3.7.0/packages/kit/src/runtime/server/page/render.js), [os dados do `load`](https://github.com/sveltejs/kit/blob/@sveltejs/kit@3.7.0/packages/kit/src/runtime/server/page/data_serializer.js) e [a resposta do `fetch`](https://github.com/sveltejs/kit/blob/@sveltejs/kit@3.7.0/packages/kit/src/runtime/server/page/serialize_data.js).

## Angular

- **Onde fica:** numa tag `<script type="application/json">` no fim do `body`, com o `id` formado pelo `APP_ID` e `-state`. Desde a 16 o padrão é `ng-state`, e a aplicação pode trocá-lo. Na 15 o `APP_ID` padrão é aleatório. Sem nada para transferir, a tag não existe.
- **Formato:** um objeto JSON com uma entrada por chave do `TransferState`. Na 15, algumas letras vêm trocadas por códigos próprios, como `&q;` para as aspas, e o extrator precisa desfazê-los antes de ler o JSON.
- **O que há nele:** o que a aplicação guarda no `TransferState`, o cache do `HttpClient` e, desde a 22, o resultado de um `resource` que tem `id`. A resposta HTTP guardada tem o corpo em `b` e a URL em `u`, desde a 17. Na 16 os nomes são `body` e `url`. As chaves `__nghData__` e `__nghDeferData__` descrevem a estrutura da página.
- **O cache do `HttpClient` vem ligado** com `provideClientHydration()`, para requisições `GET` e `HEAD`. Desde a 18 ele deixa de fora a requisição com o cabeçalho `Authorization` ou `Proxy-Authorization`. A documentação da 22 acrescenta o `Cookie`, as requisições com credenciais e as respostas com `Set-Cookie` ou que proíbem cache. Um dado sensível que vem sem nenhum desses sinais continua indo para o HTML.
- **Como evitar expor:** `transferCache: false` numa requisição, a opção `filter` para um grupo delas, ou `withNoHttpTransferCache()` para todas. A documentação pede para não dar `id` a um `resource` com dado do usuário.
- **A confirmar:** as versões 18, 20 e 21 não foram lidas por inteiro, só o arquivo do cache.
- **Fontes (2026-12-27):** [renderização no servidor](https://angular.dev/guide/ssr), [`resource`](https://angular.dev/guide/signals/resource), [`TransferState`](https://angular.dev/api/core/TransferState), e no código a escrita da tag na [22.3.4](https://github.com/angular/angular/blob/v22.3.4/packages/platform-server/src/transfer_state.ts), o cache na [22.3.4](https://github.com/angular/angular/blob/v22.3.4/packages/common/http/src/transfer_cache.ts) e na [18.0.0](https://github.com/angular/angular/blob/18.0.0/packages/common/http/src/transfer_cache.ts) e os códigos da [15.2.10](https://github.com/angular/angular/blob/15.2.10/packages/platform-browser/src/browser/transfer_state.ts).

## SolidStart

- **Onde fica:** em tags `<script>` sem `id`, que atribuem cada valor a `_$HY.r["chave"]`. Um script anterior, o da hidratação, cria o objeto `_$HY`. O nome `_$HY` aparece na documentação, e o campo `r` foi lido no código.
- **Formato:** código JavaScript gerado pelo `seroval`, e não JSON. Como no SvelteKit, o extrator precisa de um leitor próprio, sem executar nada. A opção `serialization.mode`, com `json` ou `js`, é descrita para os dados das server functions, e o código lido da hidratação não a usa.
- **Versões:** o SolidStart 1.5.1 e o 2.2.5 usam o Solid 1.9. O guia de migração do Solid diz que o SolidStart 2 não aceita o Solid 2. O Solid 2.0.6, sem o SolidStart, grava no mesmo `_$HY.r`.
- **Como evitar expor:** nenhuma página lida fala disso. Pelo mecanismo, o valor que uma consulta devolve durante a renderização vai inteiro para o HTML: a server function devolve só os campos usados.
- **A confirmar:** o texto exato do script quando o valor chega depois, por uma promise, e com mais de um valor na página. Falta um lab. As páginas do SolidStart em `docs.solidjs.com` responderam 404 nesta data, e a leitura foi feita no repositório da documentação.
- **Fontes (2026-12-27):** [migração a partir do SolidStart](https://docs.solidjs.com/migration/from-solid-start), [renderização no servidor](https://docs.solidjs.com/concepts/rendering-and-ssr/), [repositório da documentação](https://github.com/solidjs/solid-docs), [`seroval`](https://github.com/lxsmnsyc/seroval), e no código [o SolidStart 2.2.5](https://github.com/solidjs/solid-start/blob/@solidjs/start@2.2.5/packages/start/src/client/spa/initial-data.ts), [o Solid 2.0.6](https://github.com/solidjs/solid/blob/@solidjs/web@2.0.6/packages/web/serialization/src/serializer.ts) e o pacote [`solid-js` 1.9.16](https://registry.npmjs.org/solid-js/-/solid-js-1.9.16.tgz), no arquivo `web/dist/server.js`.

## Leptos

- **Onde fica, na 0.7 e na 0.8:** em tags `<script>` sem `id`. A primeira cria a lista `__RESOLVED_RESOURCES`, e as seguintes gravam um valor por posição, como em `__RESOLVED_RESOURCES[0] = "..."`.
- **Outras versões:** na 0.6 o nome é `__LEPTOS_RESOLVED_RESOURCES`, um `Map`, com chamadas a `set`. Na 0.9.0-rc2 a lista virou um objeto, com a posição entre aspas.
- **No modo de ilhas,** os `props` de cada uma ficam em JSON no atributo `data-props` da tag `<leptos-island>`. Documentado no livro do Leptos.
- **Mensagens de erro** do servidor vão em `__SERIALIZED_ERRORS`, na 0.7 e nas seguintes.
- **Formato:** um texto JavaScript que contém o valor já serializado. `Resource::new` usa JSON, então são duas leituras: a do texto e a do JSON dentro dele. Outros construtores mudam o formato: `new_str` grava o texto do valor, e `new_rkyv`, bytes em base64, sem o nome dos campos. Uma regra de nome de chave não funciona nesse último.
- **Como evitar expor:** a documentação diz que `Resource` serializa o valor do servidor para o cliente e que `LocalResource` só carrega no navegador, e não fala de dado sensível. Pelo mecanismo, a função do servidor devolve um tipo que só tem os campos usados.
- **Fontes (2026-12-27):** [resources](https://book.leptos.dev/async/10_resources.html) e [ilhas](https://book.leptos.dev/islands.html) no livro, [`Resource`](https://docs.rs/leptos/latest/leptos/server/struct.Resource.html) e [`LocalResource`](https://docs.rs/leptos/latest/leptos/prelude/struct.LocalResource.html) na referência, e no código a escrita na [0.8.23](https://github.com/leptos-rs/leptos/blob/v0.8.23/hydration_context/src/ssr.rs), na [0.9.0-rc2](https://github.com/leptos-rs/leptos/blob/v0.9.0-rc2/hydration_context/src/ssr.rs) e na [0.6.15](https://github.com/leptos-rs/leptos/blob/v0.6.15/leptos_dom/src/ssr.rs), e [a tag da ilha](https://github.com/leptos-rs/leptos/blob/v0.8.23/tachys/src/html/islands.rs).

## Remix e React Router

O lugar depende do produto, da versão e do modo de uso. Todos os nomes foram lidos no código, sempre em `<script>` sem `id`, menos no Remix 3.

| Produto | Onde os dados ficam | Formato |
| --- | --- | --- |
| Remix 1 e 2 | `window.__remixContext = {...}`, em `state.loaderData` e `state.actionData` | JSON |
| Remix 2 com `v3_singleFetch` | `window.__remixContext.streamController.enqueue("...")` | `turbo-stream` |
| React Router 7 e 8, *framework mode* | `window.__reactRouterContext.streamController.enqueue("...")` | `turbo-stream` |
| React Router 6, 7 e 8, *data mode* com renderização no servidor | `window.__staticRouterHydrationData = JSON.parse("...")` | JSON dentro de um texto |
| React Router 7 e 8 com RSC, experimental | `(self.__FLIGHT_DATA\|\|=[]).push(...)` | Fluxo RSC, como no [Next.js](#nextjs-app-router) |
| Remix 3 | `<script type="application/json" id="rmx-data">`, nos `props` de cada entrada de `h` | JSON |

- **O `turbo-stream`** é um texto com uma linha por mensagem. A primeira é um array JSON plano, em que os números são posições de outros itens, e o nome de cada chave também é uma posição, como em `"_1"`. As linhas que começam por `P` ou `E` trazem um valor ou um erro que chegou depois. O texto pode vir dividido em várias chamadas: junte tudo antes de ler.
- **Remix 3** é outro produto: não usa o React Router, e só os `props` dos componentes marcados com `clientEntry` vão para o navegador. Documentado.
- **Como evitar expor:** a documentação do Remix 2 avisa que tudo o que o `loader` devolve fica exposto, mesmo que o componente não o mostre, e pede o mesmo cuidado de uma API pública. A busca na documentação do React Router 8.5.5 não achou um aviso equivalente. O mecanismo é o mesmo: devolva só os campos usados.
- **A confirmar:** a versão em que cada nome apareceu. Foram lidas só as citadas no resumo e, para o *framework mode*, também a 7.0.0 e a 7.9.0.
- **Fontes (2026-12-27):** [`loader` no Remix 2](https://v2.remix.run/docs/route/loader), [Single Fetch](https://v2.remix.run/docs/guides/single-fetch), [busca de dados no React Router](https://reactrouter.com/start/framework/data-loading), [RSC no React Router](https://reactrouter.com/how-to/react-server-components), [interatividade no Remix 3](https://github.com/remix-run/remix/blob/remix@3.5.0/packages/remix/guides/05-interactivity.md), e no código o React Router 8.5.5 ([envio](https://github.com/remix-run/react-router/blob/react-router@8.5.5/packages/react-router/lib/dom/ssr/single-fetch.tsx), [*data mode*](https://github.com/remix-run/react-router/blob/react-router@8.5.5/packages/react-router/lib/dom/server.tsx), [RSC](https://github.com/remix-run/react-router/blob/react-router@8.5.5/packages/react-router/lib/rsc/html-stream/server.ts) e [`turbo-stream`](https://github.com/remix-run/react-router/blob/react-router@8.5.5/packages/react-router/vendor/turbo-stream-v2/flatten.ts)), o [Remix 2.17.5](https://github.com/remix-run/remix/blob/remix@2.17.5/packages/remix-server-runtime/serverHandoff.ts) e o [Remix 3.5.0](https://github.com/remix-run/remix/blob/remix@3.5.0/packages/component/src/server/stream.ts).

## Astro

- **Onde fica:** no atributo `props` de cada tag `<astro-island>`, com o JSON escapado como atributo HTML. Igual em todas as versões lidas. A documentação diz que os `props` são serializados, mas não diz que ficam à vista no HTML.
- **Só o componente com uma diretiva `client:*`** vira uma ilha. Sem ela, só o HTML dele chega ao navegador.
- **Formato:** um objeto em que cada valor é um par: o número do tipo e o valor. O tipo 0 é um valor simples ou um objeto, o 1 é um array, e os outros são datas, mapas, URLs e números especiais. O extrator tira o número para o caminho da chave ficar certo.
- **Ilha de servidor (`server:defer`):** os `props` vão cifrados, na URL ou no script que busca a ilha, e não dá para lê-los. A cifra é documentada e foi lida na 4.16 e na 7.5.
- **`define:vars`** grava variáveis do servidor num `<script>` da página, cada uma como uma constante em JSON. É outro caminho para um dado chegar ao HTML, e não tem uma marca que o identifique. Documentado.
- **Como evitar expor:** nenhuma página lida traz um aviso. Pelo mecanismo, passe à ilha só os campos usados, e não o objeto inteiro.
- **Fontes (2026-12-27):** [componentes de frameworks](https://docs.astro.build/en/guides/framework-components/), [ilhas de servidor](https://docs.astro.build/en/guides/server-islands/), [diretivas](https://docs.astro.build/en/reference/directives-reference/), e no código da 7.5.3 [a tag](https://github.com/withastro/astro/blob/astro@7.5.3/packages/runtime/src/internal/server/hydration.ts), [o formato](https://github.com/withastro/astro/blob/astro@7.5.3/packages/runtime/src/internal/server/serialize.ts) e [a ilha de servidor](https://github.com/withastro/astro/blob/astro@7.5.3/packages/runtime/src/internal/server/render/server-islands.ts).

## React on Rails

- **Onde fica:** numa tag `<script type="application/json" class="js-react-on-rails-component">` por componente, com o nome dele em `data-component-name`. A tag `<script type="application/json">` é documentada, e os atributos foram lidos no código.
- **Outras duas tags do mesmo tipo:** a de uma store Redux, com o atributo `data-js-react-on-rails-store`, e a do contexto do Rails, com o `id` `js-react-on-rails-context`. O contexto pode levar campos que a aplicação acrescenta.
- **Versões:** a tag `<script>` existe desde a 6.9.0, de 2017. Antes, os `props` ficavam numa `div` com a mesma classe, lida na [6.8.2](https://github.com/shakacode/react_on_rails/blob/6.8.2/app/helpers/react_on_rails_helper.rb) em 2026-12-28.
- **Formato:** JSON, com `<`, `>` e `&` escritos como escapes Unicode.
- **Na versão paga (Pro), com RSC,** o fluxo vai em `<script>` que acrescentam pedaços a `REACT_ON_RAILS_RSC_PAYLOADS`. O formato é o do [Next.js](#nextjs-app-router).
- **Como evitar expor:** a página de segurança trata do escape contra injeção de script, e não do dado que vai nos `props`. Os exemplos da documentação usam `as_json(only: [...])` para escolher os campos, mas alguns passam o registro inteiro.
- **A confirmar:** as versões entre a 6.9.0 e a 17.3.0 não foram lidas.
- **Fontes (2026-12-27):** [modelo de segurança](https://reactonrails.com/docs/deployment/security-model-and-hardening/), [helpers](https://reactonrails.com/docs/api-reference/view-helpers-api/), e no código da 17.3.0 [as tags](https://github.com/shakacode/react_on_rails/blob/v17.3.0/react_on_rails/lib/react_on_rails/pro_helper.rb), [o RSC da Pro](https://github.com/shakacode/react_on_rails/blob/v17.3.0/packages/react-on-rails-pro/src/injectRSCPayload.ts) e [o changelog](https://github.com/shakacode/react_on_rails/blob/v17.3.0/CHANGELOG.md).

## O que vale para todos

- **Cada framework tem um nome próprio no HTML:** o atributo, o `id` ou a variável acima. No Inertia, ele não basta: o extrator exige também o tipo `application/json` na tag, ou `{` e `"component"` no atributo. Nos outros, nenhum lab conferiu ainda. O nome do RSC é diferente em cada framework, e o formato é o mesmo.
- **Só a primeira resposta foi estudada.** A navegação dentro do app busca os mesmos dados em outros endereços, e um HTML limpo não diz nada sobre eles.
- **Um payload em JavaScript nunca é executado.** SvelteKit, SolidStart, Nuxt antigo e Leptos escrevem código, e não JSON. O extrator lê o texto, e o que ele não souber ler é uma das [três respostas](contributing/extractors-and-rules.md#os-testes-de-um-extrator) dele.
