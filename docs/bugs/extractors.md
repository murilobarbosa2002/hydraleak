# Bugs: extratores

O índice, as severidades e o modelo de entrada estão no [README](README.md).

## O nome de um grupo de dados adiados saía como achado

- **Data:** 2026-12-28
- **Severidade:** média
- **Commit:** `7b0d322b`

### O que aconteceu

Uma página do Inertia sem vazamento saía com um achado `high` e com o código 1:

```text
$ hydraleak --html a.html
high    password             Inertia  a.html  deferredProps.password
1 página: 1 lida, 0 não lidas, 0 sem framework conhecido. 1 achado: 1 high
```

A página só dizia que o dado `orders`, do grupo `password`, seria buscado depois.

### Causa raiz

O extrator devolvia o objeto inteiro da página, e as regras percorriam tudo, para nada ficar de fora. O `deferredProps`
não é dado: é a lista dos nomes que o navegador busca depois, separada em grupos. O nome do grupo, escolhido pela
aplicação, é a chave dessa lista, e a regra o leu como o nome de um campo com valor.

### Como foi encontrado

Na leitura do código do adaptador Laravel, para planejar o aviso de página examinada em parte. Depois foi reproduzido
com uma página inventada.

### Impacto

Nenhum conhecido: nenhuma versão tinha sido publicada. Num CI, a página limpa ficaria vermelha.

### Correção

O extrator tira o `deferredProps` do conteúdo antes de devolvê-lo. Só o do topo: um `props.deferredProps` é dado da
aplicação, e fica.

**O que se perde:** um dado que esteja no nome adiado, como um e-mail que dá nome a um `prop`, não é achado.

### Verificação

`the_names_of_what_the_page_asks_for_later_are_not_content`, em `crates/hydraleak/src/inertia.rs`, e
`the_name_of_a_group_of_deferred_data_is_not_a_finding`, em `crates/hydraleak/tests/saved_pages.rs`, falham sem o
conserto. Os outros nove campos desse tipo do Laravel 3.8.0 foram conferidos à mão, com páginas inventadas, e nenhum dá
achado falso. O que nada confere: um campo novo que o Inertia crie, ou o de outro adaptador.
