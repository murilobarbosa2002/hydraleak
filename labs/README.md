# Labs

**Estes apps vazam dados de propósito.** Os dados são inventados, e cada app só ouve em `127.0.0.1`. Não os publique nem
abra as portas deles para a rede.

Cada pasta é um app mínimo de um framework, com uma página que vaza e uma segura. O do Inertia tem também uma que deixa dados para depois e, no adaptador 3.8.0, uma em que um dado falha no servidor. O do Livewire tem duas com um componente que carrega depois, uma com um componente dentro de outro e, na 4, uma com um componente no `slot` de outro. O do Next.js tem uma que ainda espera os dados. O do Nuxt tem uma que só traz o endereço dos dados e uma em que a busca falha, com o usuário no corpo do erro. Na 4, ele tem também um objeto em dois lugares, um componente de servidor e uma rota sem renderização no servidor. O HTML deles vai para
[`testdata/`](../testdata), que os testes leem.

| Lab | O que roda | Páginas |
| --- | --- | --- |
| [`inertia`](inertia) | Laravel com o adaptador do Inertia 2.0.28 e com o 3.8.0 | [`testdata/inertia`](../testdata/inertia) |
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
