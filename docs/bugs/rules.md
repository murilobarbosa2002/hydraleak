# Bugs: regras

O índice, as severidades e o modelo de entrada estão no [README](README.md).

## Uma senha que a aplicação escondeu saía como achado

- **Data:** 2026-12-28
- **Severidade:** média
- **Commit:** `95939b17`
- **Versão:** ainda não lançada

### O que aconteceu

Uma página que usa o superjson e trocou a senha por `undefined`, para não mandá-la, saía com um achado `high` e o
código 1:

```text
$ hydraleak --html a.html
high    password             Inertia  a.html  props.meta.values["user.password"]
1 página: 1 lida, 0 em parte, 0 não lidas, 0 sem framework conhecido. 1 achado: 1 high
```

### Causa raiz

O JSON não escreve `undefined`. O superjson põe `null` no campo e guarda o tipo numa lista à parte, em que a chave é o
caminho do campo: `"user.password": ["undefined"]`. A regra de nome acha `password` nessa chave, e `undefined` contava
como um valor. A lista do que não conta tinha `null`, `true` e `false` escritos como texto, e ninguém tinha pensado numa
biblioteca que escreve o nome de um tipo.

### Como foi encontrado

Na revisão do extrator do Next.js, com páginas que imitam as bibliotecas usadas com ele. O achado falso já acontecia no
Inertia.

### Impacto

Nenhum conhecido: nenhuma versão tinha sido publicada. Num CI, a página que protegeu a senha ficaria vermelha.

### Correção

O texto `undefined` não conta numa regra de nome, em `findings.rs`.

**O que se perde:** uma senha que seja a palavra `undefined`.

### Verificação

`a_field_the_application_hid_with_superjson_is_not_a_finding` e `a_value_that_gives_nothing_away_is_not_a_finding`, em
`crates/hydraleak/src/findings.rs`, falham sem o conserto. À mão, uma página com a saída do superjson 2.2.7 dava o
achado antes e sai limpa agora. O que nada confere: outra versão do superjson, ou outra biblioteca que escreva o tipo de
outro jeito. Um campo de tipo `bigint` ou `Date` continua com dois achados: no lugar dele e na lista de tipos.
