# Labs

**Estes apps vazam dados de propósito.** Os dados são inventados, e cada app só ouve em `127.0.0.1`. Não os publique nem
abra as portas deles para a rede.

Cada pasta é um app mínimo de um framework, com uma página que vaza e uma segura. O do Inertia tem também uma que deixa dados para depois e, no adaptador 3.8.0, uma em que um dado falha no servidor. O do Next.js tem uma que ainda espera os dados. O HTML deles vai para
[`testdata/`](../testdata), que os testes leem.

| Lab | O que roda | Páginas |
| --- | --- | --- |
| [`inertia`](inertia) | Laravel com o adaptador do Inertia 2.0.28 e com o 3.8.0 | [`testdata/inertia`](../testdata/inertia) |
| [`next-pages-router`](next-pages-router) | Next.js 16.5.3 com Pages Router | [`testdata/next-pages-router`](../testdata/next-pages-router) |

A senha do usuário fictício dos dois labs é `senha-ficticia-do-lab`, e o hash dela está fixo no código.

Para salvar as páginas de novo, com o Docker aberto:

```bash
just lab inertia
just lab next-pages-router
git diff --stat testdata
```

Se você não mudou um lab, o último comando não mostra nada. O que um lab precisa ter está em
[extratores e regras](../docs/contributing/extractors-and-rules.md#como-entra-um-framework).
