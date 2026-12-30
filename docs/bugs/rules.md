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

## O número de um token saía como o próprio token

- **Data:** 2026-12-29
- **Severidade:** média
- **Commit:** `df539039`
- **Versão:** ainda não lançada

### O que aconteceu

Uma chave que guarda só o número de um token saía com um achado `high` e o código 1:

```text
$ hydraleak --html a.html
high    access-token         Inertia  a.html  props.apiTokenIdBeingDeleted
1 página: 1 lida, 0 em parte, 0 não lidas, 0 sem framework conhecido. 1 achado: 1 high
```

### Causa raiz

A regra `access-token` acha `api_token` dentro do nome, e nenhuma palavra de `unless_words` dizia que o resto do nome
fala do número. Os exemplos do que a regra ignora não tinham um nome assim. O `password_reset_token_id` saía com dois
achados, um pela regra `password` e outro pela `access-token`.

### Como foi encontrado

Na leitura do código público do Laravel Jetstream, para o extrator do Livewire. O nome é de lá. Virou a issue #57.

### Impacto

Nenhum conhecido: nenhuma versão tinha sido publicada. Num CI, uma página com esse número ficaria vermelha.

### Correção

`unless_words` ganhou `api_token_id`, `personal_access_token_id`, `refresh_token_id` e `reset_token_id`.

**O que não foi feito:** calar `id`, que esconderia `id_token`, ou todo `token_id`. Em código público, `access_token_id`,
`auth_token_id`, `session_token_id` e `user_token_id` às vezes guardam o próprio token. Eles continuam achados, muitas
vezes à toa ([números](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#consequências)).

**O que se perde:** um token guardado num dos quatro nomes calados não é mais achado, a não ser que seja um JWT, que a
regra `jwt-value` acha pela forma.

### Verificação

`the_number_of_a_token_is_not_a_finding`, em `crates/hydraleak/src/findings.rs`, falha sem o conserto. Os exemplos de
`rules/rules.yaml` recusam o arquivo inteiro se `accessTokenId`, `auth_token_id`, `session_token_id`, `user_token_id` ou
`secret_access_key_id` deixarem de ser achados. O que nada confere: o que esses campos guardam em páginas reais.

## O identificador de uma chave saía como a própria chave

- **Data:** 2026-12-29
- **Severidade:** média
- **Commit:** `f2828b30`
- **Versão:** ainda não lançada

### O que aconteceu

O campo `private_key_id`, que só diz qual é a chave privada, saía com um achado `high` e o código 1:

```text
$ hydraleak --html a.html
high    secret               Inertia  a.html  props.private_key_id
1 página: 1 lida, 0 em parte, 0 não lidas, 0 sem framework conhecido. 1 achado: 1 high
```

### Causa raiz

A mesma do [número de um token](#o-número-de-um-token-saía-como-o-próprio-token): a regra `secret` acha `private_key`
dentro do nome, e nenhuma palavra de `unless_words` dizia que o resto do nome fala do identificador.

### Como foi encontrado

No plano da issue #57, ao testar nomes parecidos com os da issue. Virou a issue #62.

### Impacto

Nenhum conhecido: nenhuma versão tinha sido publicada. Num CI, uma página com esse identificador ficaria vermelha.

### Correção

`unless_words` ganhou `private_key_id` e `encryption_key_id`.

**O que não foi feito:** calar `key_id`, que esconderia `secret_key_id` e `secret_access_key_id`. Em código público, eles
muitas vezes guardam o próprio segredo. Os dois continuam achados, às vezes à toa
([números](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#consequências)).

**O que se perde:** uma chave guardada em `private_key_id` ou `encryption_key_id` não é mais achada pelo nome, nem
num nome que contém um dos dois, como `SSH_PRIVATE_KEY_ID_RSA`. No mesmo dia, a regra `private-key-value` passou a
achar uma chave privada em PEM pela forma.

### Verificação

`the_identifier_of_a_key_is_not_a_finding_and_the_key_beside_it_is`, em `crates/hydraleak/src/findings.rs`, falha sem o
conserto. Os exemplos de `rules/rules.yaml` recusam o arquivo inteiro se `secret_key_id` ou `secret_access_key_id`
deixarem de ser achados. O que nada confere: o que esses campos guardam em páginas reais.

## O lugar de um token numa resposta saía como o próprio token

- **Data:** 2026-12-29
- **Severidade:** média
- **Commit:** `a3db6eec`
- **Versão:** ainda não lançada

### O que aconteceu

Um site com o módulo `@sidebase/nuxt-auth` no provedor `local` saía com um achado `high` e o código 1, em toda página:

```text
$ hydraleak --html a.html
high    access-token         Nuxt  a.html  config.public.auth.provider.refresh.token.signInResponseRefreshTokenPointer
1 página: 1 lida, 0 em parte, 0 não lidas, 0 sem framework conhecido. 1 achado: 1 high
```

O valor é `/refreshToken`, o campo da resposta da API em que o token vem.

### Causa raiz

A mesma do [número de um token](#o-número-de-um-token-saía-como-o-próprio-token): a regra `access-token` acha
`refresh_token` dentro do nome, e nenhuma palavra de `unless_words` dizia que o resto do nome fala do lugar dele. O caso
só apareceu com o extrator do Nuxt: o módulo grava as opções dele na configuração pública, que vai em toda página e
passou a ser examinada.

### Como foi encontrado

Na revisão do extrator do Nuxt, ao passar pelo programa os padrões do módulo. Virou a issue #75.

### Impacto

Nenhum conhecido: nenhuma versão tinha sido publicada. Num CI, um site com esse módulo no provedor
`local` ficaria vermelho.

### Correção

`unless_words` ganhou `token_pointer`, depois de uma [medida em código
público](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#consequências).

**O que não foi feito:** calar `pointer`, que esconderia também um nome em que a palavra vem antes do segredo, como
`pointerAccessToken`.

**O que se perde:** um token guardado numa chave com `token_pointer` no nome só é achado se for um JWT.

### Verificação

`where_a_token_is_in_an_answer_is_not_a_finding_and_the_token_is`, em `crates/hydraleak/src/findings.rs`, falha sem o
conserto. O exemplo `signInResponseRefreshTokenPointer`, em `rules/rules.yaml`, recusa o arquivo inteiro se a palavra
sair, e `pointerAccessToken`, se ela virar `pointer`. Os padrões da 1.5.0 do módulo foram passados à mão, e saíram sem
achado: nenhum teste os guarda.

## O que um provedor de login suporta saía como um token

- **Data:** 2026-12-29
- **Severidade:** média
- **Commit:** `9e142c84`
- **Versão:** ainda não lançada

### O que aconteceu

Um payload com os campos do documento público de um provedor de OpenID Connect saía com um a seis achados `high`,
nos documentos lidos, e o código 1:

```text
$ hydraleak --html a.html
high    access-token         Inertia  a.html  props.provedor.id_token_signing_alg_values_supported
1 página: 1 lida, 0 em parte, 0 não lidas, 0 sem framework conhecido. 1 achado: 1 high
```

O valor é uma lista de algoritmos, como `RS256`.

### Causa raiz

A mesma do [número de um token](#o-número-de-um-token-saía-como-o-próprio-token): a regra `access-token` acha `id_token`
ou `access_token` dentro do nome, e nenhuma palavra de `unless_words` dizia que o resto do nome fala do que o provedor
suporta.

### Como foi encontrado

Ao passar pelas regras respostas inventadas no formato de APIs públicas, para planejar a leitura de um arquivo HAR (#79).
Virou a issue #81.

### Impacto

Nenhum conhecido: nenhuma versão tinha sido publicada. Numa leitura de 309 documentos de provedores, guardados em
repositórios públicos, 306 tinham ao menos um achado falso.

### Correção

`unless_words` ganhou `values_supported` e `types_supported`, depois de uma [medida em documentos
públicos](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#consequências).

**O que não foi feito:** calar `supported`, que esconderia também um nome em que a palavra vem antes do segredo, como
`supportedLoginPassword`. Também não foram calados `id_token_signed_response_alg` e `id_token_signing_alg`, que deram 4
achados falsos naqueles documentos.

**O que se perde:** um segredo guardado numa chave com uma das duas palavras só é achado se uma regra que olha o valor
conhecer a forma dele.

### Verificação

`what_a_login_provider_supports_is_not_a_finding_and_the_token_is`, em `crates/hydraleak/src/findings.rs`, falha sem o
conserto. Os exemplos de `rules/rules.yaml` recusam o arquivo inteiro se uma das duas palavras sair, ou se elas virarem
`supported`. O documento de exemplo da especificação foi passado à mão, e saiu sem achado: nenhum teste o guarda.

## Uma marca posta no lugar da senha saía como a senha

- **Data:** 2026-12-30
- **Severidade:** média
- **Commit:** `eabef9f1`
- **Versão:** ainda não lançada

### O que aconteceu

Um payload em que o servidor já tinha trocado o hash da senha por uma marca saía com um achado `high` e o código 1:

```text
$ hydraleak --html a.html
high    password             Inertia  a.html  props.users[0].passwordHash
1 página: 1 lida, 0 em parte, 0 não lidas, 0 sem framework conhecido. 1 achado: 1 high
```

O valor é `UkVEQUNURUQ=`, que é `REDACTED` em base64. O mesmo acontecia com `REDACTED` e `[REDACTED]`.

### Causa raiz

A mesma da [senha que a aplicação escondeu](#uma-senha-que-a-aplicação-escondeu-saía-como-achado): a lista do que não
conta numa regra de nome não tinha as marcas que um servidor põe no lugar do segredo. O `[REDACTED]` já era conhecido: o
ADR-0020 o citava entre os acusados à toa, sem dizer que servidor o manda.

### Como foi encontrado

Ao passar pelas regras respostas inventadas no formato de APIs públicas, para planejar a leitura de um arquivo HAR (#79).
A resposta que o Firebase dá ao restaurar a sessão era uma delas. Virou a issue #82.

### Impacto

Nenhum conhecido: nenhuma versão tinha sido publicada. Num CI, a página que protegeu a senha ficaria vermelha.

### Correção

`says_nothing`, em `findings.rs`, ganhou as três marcas, comparadas com o texto inteiro. O motivo de cada uma está no
[ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#que-valor-conta-numa-regra-de-nome):
duas vêm do código de um produto, e `REDACTED`, sem colchetes, de uma contagem em arquivos públicos.

**O que não foi feito:** calar `<redacted>`, `[FILTERED]` e as marcas do Metabase e do Superset, nem `xxxxx`, `hidden` e
`masked`, que podem ser a senha de verdade.

**O que se perde:** uma senha igual a uma das três marcas.

### Verificação

`a_secret_the_server_replaced_by_a_mark_is_not_a_finding_and_the_secret_is`, em `crates/hydraleak/src/findings.rs`,
falha sem o conserto, e também se a comparação passar a valer para um pedaço do texto. O que nada confere: a resposta de
um Firebase ou de um Grafana de verdade, porque as duas foram lidas no código deles.
