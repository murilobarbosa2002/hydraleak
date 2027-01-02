# Bugs: regras

O índice, as severidades e o modelo de entrada estão no [README](README.md).

## Uma senha que a aplicação escondeu saía como achado

- **Data:** 2026-12-28
- **Severidade:** média
- **Commit:** `95939b17`
- **Versão:** `0.1.0-rc.1`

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
- **Versão:** `0.1.0-rc.1`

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
- **Versão:** `0.1.0-rc.1`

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
- **Versão:** `0.1.0-rc.1`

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

- **Data:** 2026-12-30
- **Severidade:** média
- **Commit:** `9e142c84`
- **Versão:** `0.1.0-rc.1`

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
- **Versão:** `0.1.0-rc.1`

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

## Um dado que só existia como nome de chave saía como página limpa

- **Data:** 2026-12-30
- **Severidade:** média
- **Commit:** `1929c020`
- **Versão:** `0.1.0-rc.1`

### O que aconteceu

Uma página que entrega um e-mail e um CPF como nomes de chave saía sem achado, com o código 0:

```html
<script data-page="app" type="application/json">
{"component": "Pedidos", "props": {"pedidos": {"ana@loja.exemplo": [1, 2], "529.982.247-25": [3]}}}
</script></html>
```

```text
1 página: 1 lida, 0 em parte, 0 não lidas, 0 sem framework conhecido. 0 achados
```

### Causa raiz

A busca separava o que uma regra olha em nome e valor. O nome só passava pelas regras de palavras, que procuram
`password` ou `cpf`, e as de forma, como a de e-mail, só recebiam o valor. O ADR-0019 já dizia que o nome de uma chave
pode ser um dado, mas só por causa do caminho que sai no achado. Nenhuma página dizia que as regras de forma não olham
esse nome, fora os de `deferredProps` e do `memo` do Livewire.

### Como foi encontrado

Ao escrever a issue #83, que trata do mesmo nome no caminho do achado. Uma página inventada, só com um e-mail e um CPF
como nomes de chave, saiu com o código 0. Virou a issue #84.

### Impacto

Nenhum conhecido: nenhuma versão tinha sido publicada. Num CI, a página que vaza ficaria verde.

### Correção

`find_in`, em `findings.rs`, passa o nome de cada chave pelas regras que só olham o valor, como veio e depois de desfeita
uma vez a codificação de URL. O caminho já trocava esse nome pela posição da chave. As escolhas estão no
[ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#o-dado-que-é-o-nome-da-chave).

**O que não foi feito:** apontar um nome que só tem o dado no meio, como `pedidos de ana@loja.exemplo`, e um CPF só com
dígitos. Um valor assim também não é achado.

**O que se perde:** se o nome e o valor da mesma chave casam com a mesma regra, o achado é um só, e não diz em qual dos
dois o dado está.

### Verificação

`a_page_with_data_only_in_the_names_of_the_keys_is_never_a_clean_page`, em `crates/hydraleak/tests/saved_pages.rs`, roda
o programa com a página acima e falha sem o conserto. `a_name_that_a_rule_of_value_finds_is_data`, em
`crates/hydraleak/src/rules.rs`, usa como nome cada exemplo `found` das regras de valor. O que nada confere: com que
frequência um site usa um dado como nome de chave.

## O segredo do segundo fator saía no caminho quando o nome tinha um acento codificado

- **Data:** 2026-12-30
- **Severidade:** média
- **Commit:** `1929c020`
- **Versão:** `0.1.0-rc.1`

### O que aconteceu

Um endereço `otpauth://` usado como nome de chave saía inteiro no caminho do achado, se o nome da conta tinha um acento
escrito como `%C3%A9`:

```text
high    password             Inertia  a.html  props.qr["otpauth://totp/Caf%C3%A9?secret=SEGREDODEEXEMPLO"].password
```

Sem o acento, saía a posição da chave, como devia.

### Causa raiz

`take_for_data`, em `rules.rs`, só comparava o nome depois de desfeita a codificação de URL. A `two-factor-value` é a
única regra de valor que aceita `%`, e só aceita ASCII: com o `%C3%A9` ela casa, e com o `é` não. Os exemplos `found`
que o teste usava como nome não tinham acento.

### Como foi encontrado

Na revisão do conserto anterior, que passou a usar a mesma comparação para procurar achados: três revisores deram ao
programa o mesmo endereço como valor e como nome, e só o valor era achado. O defeito já estava na `main`, desde a #83.

### Impacto

Nenhum conhecido: nenhuma versão tinha sido publicada. Dos 53.870 nomes de chave públicos medidos na #84, nenhum era um
endereço desses. Não se sabe com que frequência isso acontece num site.

### Correção

O nome é comparado das duas formas, como veio e decodificado, no caminho e na busca. Os outros sinais de que um nome é um
dado continuam só na forma decodificada, porque os algarismos da codificação contam como um número: `Pedidos%20%2810%29`
tem oito sem letra entre eles, e sairia como a posição.

**O que não foi feito:** reconhecer o endereço com um acento sem codificar, como `otpauth://totp/Café?secret=...`, ou com
um texto antes. As expressões só aceitam ASCII, e esse nome ainda sai inteiro no caminho.

### Verificação

`a_name_that_loses_its_shape_when_decoded_is_found_as_it_came_and_never_shown`, em `crates/hydraleak/src/findings.rs`,
falha se a busca ou o caminho deixar de olhar o nome como veio. `a_name_that_a_rule_of_value_finds_is_data`, em
`crates/hydraleak/src/rules.rs`, falha se um dos dois deixar de olhar o nome decodificado.

## O sobrenome Lang escondia a senha da pessoa

- **Data:** 2026-12-30
- **Severidade:** média
- **Commit:** `b25b262d`
- **Versão:** `0.1.0-rc.1`

### O que aconteceu

Numa página que guarda os clientes debaixo do nome de cada um, uma senha só de letras, ou com espaço, de quem se chama
Lang passava calada, e também um e-mail sem algarismo. O código era 0:

```html
<script data-page="app" type="application/json">
{"component": "Clientes", "props": {"clientes": {"Ana Lang": {"password": "flamengo"}}}}
</script></html>
```

```text
1 página: 1 lida, 0 em parte, 0 não lidas, 0 sem framework conhecido. 0 achados
```

Com `Ana Exemplo`, a mesma página dava um achado `high`. Com `ana.lang@loja.exemplo`, a senha também passava calada.

### Causa raiz

`lang` está em `interface_text`, a lista das palavras de uma chave que guarda texto de tela. A lista foi escrita para
nomes como `lang` e `_nextI18Next`, e a busca a comparava com qualquer nome de chave, também com o de uma pessoa. Debaixo
de texto de tela, uma senha sem algarismo ou com espaço é tomada por um rótulo.

### Como foi encontrado

Ao consertar a #84. Se as palavras do próprio nome contassem para ele, o `lang` de `ana.lang@loja.exemplo` calaria o
achado desse e-mail. Uma página inventada com `Ana Lang` mostrou que a senha debaixo do nome já passava calada. Virou a
issue #89.

### Impacto

Nenhum conhecido: nenhuma versão tinha sido publicada.

### Correção

`hold_text_of_the_screen`, em `rules.rs`, não conta um nome com espaço nem um com um `@` como o de um e-mail. O porquê
está no
[ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#que-valor-conta-numa-regra-de-nome).

**O que não foi feito:** reconhecer um nome sem espaço, como `ana_lang`. O que está debaixo dele ainda passa como texto
de tela.

**O que se perde:** um rótulo debaixo de uma frase usada como chave, como `Error messages`, ou de um nome como
`messages@pt`, é acusado à toa se nenhuma chave acima dele é de tela ou se há um item de lista entre os dois.

### Verificação

`a_password_under_the_name_of_a_person_is_never_a_clean_page`, em `crates/hydraleak/tests/saved_pages.rs`, roda o
programa com a página acima e falha sem o conserto. `a_name_with_a_space_or_an_email_does_not_make_text_of_the_screen`,
em `crates/hydraleak/src/findings.rs`, falha se um dos dois sinais sair, e também se entrarem outros, que tomariam por
dado um nome como `translations-1735516800`.

## Uma senha num JSON guardado como texto saía como página limpa

- **Data:** 2026-12-31
- **Severidade:** média
- **Commit:** `813500d4` e `33bebdb7`
- **Versão:** `0.1.0-rc.1`

### O que aconteceu

Uma resposta com uma coluna que o servidor devolve sem abrir saía como limpa, com o código 0:

```json
{"data": [{"id": 1, "meta": "{\"email\":\"ana@loja.exemplo\",\"password\":\"inventada-1\"}"}]}
```

```text
1 resposta: 1 lida, 0 em parte, 0 não lidas, 0 sem framework conhecido. 0 achados
```

O mesmo acontecia no HTML, como no cache do urql numa página do Next.js, e com a resposta de um formulário do SvelteKit.

### Causa raiz

A busca descia em objetos e em listas, e um texto era sempre o fim do caminho. A referência dizia esse limite, mas o
resultado, não: a página saía como lida, igual a uma sem senha. No SvelteKit, o texto guarda uma lista em que os números
são posições de outros valores, e o programa também não o conhecia.

### Como foi encontrado

Na etapa em que o `--har` passou a ler o JSON que os frameworks buscam depois (#79). A resposta de uma ação do SvelteKit
foi lida no código dele, e uma inventada com a mesma forma saiu como limpa. Virou a issue #91.

### Impacto

Nenhum conhecido: nenhuma versão tinha sido publicada.

### Correção

`json_in_text.rs` abre o texto que é, inteiro, um JSON, e `places.rs` segue por dentro dele. O que não foi lido deixa a
página ou a resposta examinada em parte. A resposta do SvelteKit é reconhecida antes, em `sveltekit.rs`, e sai como não
lida. O porquê está no
[ADR-0018](../adr/0018-an-extractor-returns-every-payload-and-a-failed-read-is-never-silent.md#um-json-guardado-num-texto).

**O que não foi feito:** abrir um JSON com outro texto em volta, uma linha de JSON embaixo da outra e um JSON no nome de
uma chave. Um com um erro logo no começo também passa sem aviso.

**O que as revisões mostraram:** decidir em dois lugares se um texto foi cortado deixou passar, em três rodadas, um corte
no meio de um número, de um acento e de um texto entre aspas. Hoje a decisão está só em `explain`, e a prova que serviu
foi cortar o texto em cada posição, e não escolher os cortes à mão.

### Verificação

`data_in_a_json_kept_as_a_text_is_found_in_every_form` e
`a_json_kept_as_a_text_that_was_not_opened_leaves_the_answer_in_part`, em `crates/hydraleak/tests/navigations.rs`, rodam
o programa com cada forma e falham sem o conserto. `a_json_that_was_not_read_says_why`, em
`crates/hydraleak/src/json_in_text.rs`, tem os cortes e os erros. A resposta do SvelteKit está em
`crates/hydraleak/src/sveltekit.rs`.

## O argumento de uma consulta calava a senha debaixo dela

- **Data:** 2026-12-31
- **Severidade:** média
- **Commit:** `4044cb17`
- **Versão:** `0.1.0-rc.1`

### O que aconteceu

O Apollo Client guarda cada consulta num nome de chave com os argumentos dela. Com um argumento `lang`, uma senha só de
letras e um e-mail sem algarismo passavam calados, com o código 0:

```json
{"ROOT_QUERY": {"clientes({\"lang\":\"pt\"})": {"email": "maria@loja.exemplo", "password": "flamengo"}}}
```

Com `clientes({"nome":"maria"})`, os dois eram achados. Em `{"password({\"type\":\"hash\"})": "a1"}`, qualquer senha
passava calada. O mesmo valia para os nomes do Relay, do SWR e do Redux Toolkit.

### Causa raiz

O nome da chave era partido em palavras inteiro, com os argumentos. `lang`, `locale` e `messages` estão em
`interface_text`, e `type`, `name` e `min`, em `unless_words`: as duas listas foram escritas para o nome de um campo, e
nenhuma página do lab tinha um nome com argumentos.

### Como foi encontrado

Na pesquisa para a #94, sobre os parâmetros que saem no caminho do achado. Uma página inventada com um argumento
`locale` saiu limpa. Ao escrever os testes, a mesma pergunta foi feita às `unless_words`, e o segundo caso apareceu.

### Impacto

Nenhum conhecido: nenhuma versão tinha sido publicada.

### Correção

`parameters_in_names.rs` acha onde os parâmetros começam. A palavra de texto de tela tem de vir antes deles, e uma regra
de nome olha a chave com eles e sem eles. O porquê está no
[ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#que-valor-conta-numa-regra-de-nome).

**O que não foi feito:** reconhecer um parâmetro com aspa simples, como `clientes('lang')`, o de um endereço todo
codificado, como `%2Fclientes%3Fpage%3D1%26lang%3Dpt`, e o que a aplicação escreve em texto livre, como `clientes-lang-pt`.

**O que se perde:** um rótulo debaixo de uma consulta que só diz ser de tradução no argumento, como
`conteudo({"tipo":"labels"})`, é acusado à toa.

### Verificação

`a_password_under_a_query_with_arguments_is_never_a_clean_page`, em `crates/hydraleak/tests/saved_pages.rs`, roda o
programa com os dois casos e falha sem o conserto. `the_parameters_in_a_name_do_not_make_text_of_the_screen` e
`the_parameters_in_a_name_do_not_turn_a_rule_off`, em `crates/hydraleak/src/findings.rs`, têm as formas de cada
biblioteca.

## O nome de uma pessoa saía no caminho, dentro dos parâmetros de uma busca

- **Data:** 2026-12-31
- **Severidade:** média
- **Commit:** `e2045d1e`
- **Versão:** `0.1.0-rc.1`

### O que aconteceu

O SWR, o Apollo Client e outras bibliotecas escrevem os parâmetros de uma busca no nome da chave. O caminho do achado
mostrava o nome inteiro, com o que a pessoa tinha buscado:

```text
high    password             Next.js (Pages Router)  a.html  props.pageProps.fallback["/api/clientes?nome=maria-silva&placa=ABC1D23"].password
```

O mesmo valia para `clientes({"nome":"maria-silva"})`, do Apollo, e para os nomes do Relay, do Redux Toolkit e do Pinia
Colada, no `text`, no `jsonl` e nas mensagens.

### Causa raiz

O programa esconde um nome de chave que parece um dado, por cinco sinais, como o `@` de um e-mail e os algarismos de um
CPF. Um nome de pessoa e uma placa não têm sinal nenhum. A referência já dizia esse limite, e ninguém tinha notado que
há nomes em que se sabe onde o dado está: depois do `?` ou dentro dos parênteses.

### Como foi encontrado

Ao escrever a regra que mostra só a rota do endereço de uma resposta gravada (#79). O mesmo endereço, como nome de chave
no corpo, saía inteiro. Virou a issue #94, que falava só de endereços. Rodar os pacotes mostrou as outras formas.

### Impacto

Nenhum conhecido: nenhuma versão tinha sido publicada.

### Correção

`Rules::part_to_show`, em `rules.rs`, deixa sair só o que vem antes dos parâmetros, e `places.rs` põe a posição da chave
no lugar deles. O porquê está no
[ADR-0019](../adr/0019-a-key-path-reads-like-code-and-no-two-places-share-one.md#decisão).

**O que a revisão mostrou:** a primeira versão procurava o sinal de um dado só no pedaço que sobrava do corte. Em
`https://ana:segredo@servidor/b?filtro={"a":"b"}`, o corte caía no `@`, e a senha, que antes ficava escondida, passava a
sair. Uma mudança que corta um texto precisa conferir o texto inteiro, e não só o que sobrou. `cut_an_address`, em
`data_in_names.rs`, faz isso.

**O que não foi feito:** esconder um parâmetro sem a forma conhecida, como `Cliente:maria-silva` e
`/clientes;nome=maria-silva`. A lista está no ADR.

### Verificação

`the_parameters_in_a_name_come_out_as_its_position` e `a_name_cut_inside_an_email_or_a_password_is_hidden_whole`, em
`crates/hydraleak/src/findings.rs`, têm as formas de cada biblioteca e as senhas cortadas pelo meio.
`a_hidden_name_is_written_as_its_position_and_never_as_another_place`, em `places.rs`, confere que dois lugares nunca
saem iguais. `the_lines_of_two_queries_are_joined_only_if_they_have_the_same_name`, em
`crates/hydraleak/tests/navigations.rs`, roda o programa inteiro.

## Uma chave de provedor no meio do nome de uma chave saía inteira

- **Data:** 2027-01-01
- **Severidade:** média
- **Commit:** `7b144517`
- **Versão:** `0.1.0`

### O que aconteceu

Com uma chave da Stripe, do GitHub ou da AWS no meio de um nome de chave do JSON, o caminho do achado mostrava a chave
inteira, no `text` e no `jsonl`, também sem o `--show-values`. Acontecia com a chave depois de `cache:` e num pedaço de
um endereço usado como nome. Com o `--html`, ela saía também no endereço dos dados que faltam numa página do Nuxt.

### Causa raiz

O programa esconde um nome que é um dado, e um dos sinais é a forma de uma regra de valor. Essa forma era comparada com
o nome inteiro, como se compara um valor. Para achar um dado isso está certo, e para esconder, não: basta que ele esteja
no nome. Com muitos algarismos, a chave ainda sumia, porque parecia um texto sorteado, e isso disfarçava o defeito.

### Como foi encontrado

Na revisão do conserto da [chave que saía no
endereço](command-line.md#uma-chave-de-provedor-só-com-letras-saía-inteira-no-endereço), na issue #118, ao procurar a
mesma chave nos outros lugares da saída.

### Impacto

Nenhum conhecido. A `0.1.0-rc.1`, publicada, tem o defeito: quem passar adiante um resultado dela pode passar junto uma
chave que a aplicação usou num nome.

### Correção

`Rules::take_for_data`, em `rules.rs`, procura a forma também no meio do nome. O porquê está no
[ADR-0019](../adr/0019-a-key-path-reads-like-code-and-no-two-places-share-one.md#decisão).

**O que não foi feito:** acusar a chave que está no meio de um nome. Ela some do caminho e não vira um achado, como a
que está no meio de um valor.

### Verificação

`a_key_of_a_provider_inside_a_name_never_is_in_the_path`, em `crates/hydraleak/src/findings.rs`, e
`no_key_of_a_provider_inside_a_name_or_an_address_comes_out_in_any_format`, em `crates/hydraleak/tests/saved_pages.rs`,
falham sem o conserto. O que nada confere: com que frequência uma aplicação usa uma chave dessas num nome.

## Uma anotação do OData no nome de uma chave saía como um e-mail

- **Data:** 2027-01-01
- **Severidade:** média
- **Commit:** `a3957d94`
- **Versão:** `0.1.0`

### O que aconteceu

Uma resposta do OData, como as do Microsoft Graph e do Dynamics 365, tem chaves como `pedidos@odata.count` e
`situacao@OData.Community.Display.V1.FormattedValue`. A `email-value` dava um achado `medium` para cada uma, e uma
resposta sem nenhum dado saía com o código 1. O caminho de um achado debaixo delas perdia o nome, e o de `membros@delta`
também, que não tem ponto e não virava achado.

### Causa raiz

As regras que só olham o valor passaram a olhar também o nome de cada chave, porque uma aplicação pode usar um e-mail
como nome. A expressão de um e-mail aceita qualquer texto com um ponto depois do `@`, e serve para um valor, em que
quase nada mais tem essa forma. Num nome de chave, o OData usa o mesmo `@` para outra coisa, e os testes não tinham um
nome assim.

### Como foi encontrado

Na revisão da regra que olha o nome das chaves, antes da `0.1.0-rc.1`. Ficou escrito como limite daquela versão e virou
a issue #100.

### Impacto

A `0.1.0-rc.1`, publicada, tem o defeito. Numa resposta do Dynamics em que o cliente pediu as anotações, com várias
chaves assim em cada registro, os achados falsos escondem os verdadeiros, e um CI que só olha o código de saída falha à
toa. Não se sabe de ninguém que tenha passado por isso.

### Correção

`without_the_annotation`, em `annotations_in_names.rs`, tira do nome uma anotação conhecida antes de as regras o
compararem. A lista e o porquê dela estão no
[ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#o-dado-que-é-o-nome-da-chave).

**O que ainda é acusado à toa:** uma anotação fora da lista, como `empresa@com.exemplo.estilo` e
`Preco@Core.Permissions`, e um nome como `access_token@odata.context`, achado por uma regra de nome.

### Verificação

`an_annotation_of_odata_in_a_name_is_not_an_email_and_stays_in_the_path`, em `crates/hydraleak/src/findings.rs`, e
`an_answer_of_odata_without_data_is_a_clean_one`, em `crates/hydraleak/tests/navigations.rs`, falham sem o conserto. O
que nada confere: uma resposta gravada de um Graph ou de um Dynamics de verdade.

## Uma mensagem de erro em japonês saía como uma senha

- **Data:** 2027-01-02
- **Severidade:** média
- **Commit:** `7e59211b`
- **Versão:** ainda não lançada

### O que aconteceu

Uma página que só mostrava o erro de um formulário em japonês dava um achado `high`, e o código era 1:

```html
<script data-page="app" type="application/json">
{"component": "Conta", "props": {"errors": {"password": "パスワードは8文字以上にしてください。"}}, "url": "/conta"}
</script></html>
```

A frase pede uma senha de 8 caracteres ou mais. Com a mesma mensagem em português, não havia achado.

### Causa raiz

Debaixo de uma chave como `errors`, um texto contava como rótulo de tela se tinha espaço ou não tinha algarismo. O
espaço servia para separar uma frase de uma senha, e isso só vale numa escrita que separa as palavras com ele. O japonês
e o chinês, por exemplo, não separam.

### Como foi encontrado

Em 2026-12-30, com a mensagem do Laravel-Lang em japonês para uma senha curta, posta numa página inventada. O registro
da época não diz em que trabalho isso apareceu. Virou a issue #93.

### Impacto

A `0.1.0` e a `0.1.0-rc.1`, publicadas, têm o defeito, e as notas das duas o citam. Quem testa um site em japonês recebe
um `high` falso em cada erro de senha com um número e sem espaço, e pode deixar de ler os outros. Em chinês, acontece
com parte das mensagens do Rails e do Django. As do Laravel-Lang em chinês e em tailandês têm espaço e já passavam
caladas.

### Correção

`has_words_without_spaces`, em `scripts_without_spaces.rs`, diz se um texto tem duas letras seguidas de seis dessas
escritas, e ali ele conta como rótulo. Quais são, e o porquê de serem duas letras, está no
[ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#que-valor-conta-numa-regra-de-nome).

**O que se perde:** debaixo de `errors` ou de `translations`, uma senha com algarismo e duas dessas letras seguidas
passa calada.

**O que não foi feito:** o coreano, que separa as palavras, e as outras escritas sem espaço, como a tibetana. Um texto
curto em coreano, como `8자까지`, e uma data como `1月` ainda são achados à toa.

### Verificação

`a_message_of_a_script_without_spaces_is_a_label_even_with_a_number`, em `crates/hydraleak/src/findings.rs`,
`the_messages_of_a_refused_form_are_text_of_the_screen`, em `response.rs`, e
`an_error_message_in_japanese_is_not_a_password`, em `crates/hydraleak/tests/saved_pages.rs`, falham sem o conserto.
`a_password_without_two_of_those_letters_under_a_label_is_still_a_finding`, em `findings.rs`, falha se bastar uma letra
ou se a latina, a cirílica, a grega ou a coreana entrar na lista. O que nada confere: uma página de verdade nessas
línguas.
