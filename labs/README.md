# Labs

**Estes apps vazam dados de propósito.** Os dados são inventados, e cada app só ouve em `127.0.0.1`. Não os publique nem
abra as portas deles para a rede.

Cada pasta é um app mínimo de um framework, com uma página que vaza e uma segura. O do Inertia tem também uma que deixa dados para depois e, no adaptador 3.8.0, uma que adia um dado dentro de outro e uma em que um dado falha no servidor. O do Livewire tem duas com um componente que carrega depois, uma com um componente dentro de outro e, na 4, uma com um componente no `slot` de outro. O do Next.js tem uma que ainda espera os dados. O do Nuxt tem uma que só traz o endereço dos dados e uma em que a busca falha, com o usuário no corpo do erro. Na 4, ele tem também um objeto em dois lugares, um componente de servidor e uma rota sem renderização no servidor. O HTML deles vai para
[`testdata/`](../testdata), que os testes leem.

| Lab | O que roda | Páginas |
| --- | --- | --- |
| [`inertia`](inertia) | Laravel com o adaptador do Inertia 2.0.28 e com o 3.8.0, e o cliente `@inertiajs/vue3` 2.3.29 e 3.12.0 | [`testdata/inertia`](../testdata/inertia) |
| [`livewire`](livewire) | Laravel com o Livewire 3.8.15 e com o 4.4.13 | [`testdata/livewire`](../testdata/livewire) |
| [`next-pages-router`](next-pages-router) | Next.js 16.5.3 com Pages Router | [`testdata/next-pages-router`](../testdata/next-pages-router) |
| [`nuxt`](nuxt) | Nuxt 3.21.11 e 4.7.1 | [`testdata/nuxt`](../testdata/nuxt) |

A senha do usuário fictício dos quatro labs é `senha-ficticia-do-lab`, e o hash dela está fixo no código.

Para salvar as páginas de novo, com o Docker aberto:

```bash
just lab inertia
just lab livewire
just lab next-pages-router
just lab nuxt
git diff --stat testdata
```

Se você não mudou um lab, o último comando não mostra nada. O que um lab precisa ter está em
[extratores e regras](../docs/contributing/extractors-and-rules.md#como-entra-um-framework).

## Gravar uma navegação

O `--har` só completa uma página se o navegador pediu os dados que ela deixou para depois. O lab do Inertia carrega o cliente JavaScript dele, que roda no navegador e faz esses pedidos. Para conferir o `--har` com respostas de verdade, com o Docker aberto:

1. Suba o app:

   ```bash
   docker compose --file labs/inertia/compose.yaml up --build --detach --wait
   ```

2. Prepare o navegador [como a documentação ensina](../docs/reference/command-line.md#como-gravar-uma-navegação), e só então abra `http://127.0.0.1:8103/conta-adiada`, que roda o adaptador 3.8.0. Os links da página levam às outras.
3. **Salve o arquivo HAR fora do repositório,** e nunca o envie para cá: nem o de um lab entra ([por quê](../docs/contributing/privacy.md#dado-pessoal)).
4. Examine o arquivo, com o caminho dele, e derrube o app:

   ```bash
   hydraleak --har sessao.har
   docker compose --file labs/inertia/compose.yaml down
   ```

Com a `/conta-adiada`, o navegador pede `orders` e `stats` depois. A conta final diz 3 lidas e 0 em parte, com cinco achados na resposta que trouxe `orders`. O `favicon.ico`, que o lab não tem, pode sair como sem framework conhecido. Na `/conta-aninhada`, o navegador pede `auth.notes`.

O adaptador 2.0.28 está na porta 8102, com duas diferenças. Ele não adia um dado dentro de outro, e na `/conta-aninhada` o `auth.notes` já vem no HTML. A `/conta-com-falha` responde com um erro, porque ele não tem o `rescue`.
