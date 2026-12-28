# Saída

O que cada formato entrega, o que não deve sair e como guardar o resultado. Nenhum formato tem código ainda. O que cada
situação quer dizer está no [índice](README.md#o-que-cada-situação-quer-dizer).

Os exemplos usam a página `conta.html`, de [como funciona](how-it-works.md#um-exemplo). Eles foram escritos à mão, e os
marcados como proposta podem mudar.

## Qual formato usar

**Situação:** Decidido, sem código
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-formatos)).
O desenho de cada linha está em aberto.

| `--format` | Para quê | Traz os achados? | Registra a página que não foi lida? |
| --- | --- | --- | --- |
| `text` | Ler no terminal | Sim | Não. Ela sai nas [mensagens](command-line.md#mensagens) |
| `jsonl` | Guardar, ou ler com outro programa | Sim | Sim |
| `wlbr` | Montar uma lista de palavras do alvo com o `wlbr target` | Não, só rotas e nomes de campo | Não. Ela sai nas mensagens |

## O formato `text`

**Situação:** Decidido, sem código
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-formatos)). Os
campos e o desenho da linha estão em aberto, menos a forma do caminho da chave
([ADR-0019](../adr/0019-a-key-path-reads-like-code-and-no-two-places-share-one.md)).

O plano é cada achado trazer a página, o framework, o caminho da chave, a regra e a severidade. Proposta:

```text
alta   conta.html  Inertia  props.user.password       password
média  conta.html  Inertia  props.user.email          email
média  conta.html  Inertia  props.orders[0].document  cpf-value
```

O caminho pode faltar num achado, quando é grande demais
([ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#os-achados)). Como mostrar isso está em
aberto, nos dois formatos.

Este formato é para pessoas, e pode mudar entre versões. Um programa deve ler o `jsonl`.

## O formato `jsonl`

**Situação:** Decidido, sem código
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-formatos)). Os
campos estão em aberto, menos a forma do caminho da chave, a mesma do `text`: `props.users[0].email`. Um nome vazio, que
começa por número ou que tem um ponto ou outro símbolo vai entre colchetes e aspas, como `props.textos["pedidos.index"]`
([ADR-0019](../adr/0019-a-key-path-reads-like-code-and-no-two-places-share-one.md)).

Cada linha é um objeto JSON: um achado, ou uma página que não foi lida. Proposta, com um campo `type` que separa o
achado da página:

```json
{"type":"finding","source":"conta.html","path":"props.user.password","rule":"password","severity":"high"}
{"type":"page","source":"catalogo.html","status":"partial","data_url":"/catalogo/_payload.json"}
```

A segunda linha é de uma página do Nuxt [examinada em parte](how-it-works.md#uma-página-examinada-em-parte). Como o
`jsonl` mostra essa página está em aberto. A proposta tem também `framework`, `url` e, na página, `reason`, o motivo de
ela não ter sido lida inteira.

**Um arquivo vazio só diz algo com o código 0 ao lado.** Um comando errado também deixa o arquivo vazio, e sai com 2.

**Em aberto:** se o `jsonl` mostra a página sem framework conhecido. Numa lista em que outra página foi lida, ela não
muda o código, e o arquivo pode não a citar. Para ter certeza de cada página, rode o programa com uma por vez: sozinha,
ela dá o código 2.

## O formato `wlbr`

**Situação:** Decidido, sem código
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-formatos)).
O desenho da linha está em aberto.

O [`wlbr target`](https://github.com/murilobarbosa2002/wordlists-pt-br#uma-lista-sob-medida-para-o-alvo), do
`wordlists-pt-br`, monta uma lista de palavras com o vocabulário de um alvo. Este formato entrega a ele as rotas e os
nomes de campo que estão no payload:

- **Rotas e nomes de campo, sem o valor de cada campo.** Uma rota ou um nome pode ser, ele mesmo, um dado. Se um trecho
  do payload parece usar dado como nome de chave, como um e-mail, nenhum nome daquele trecho sai. Como reconhecer esse
  trecho está em aberto.
- **A ligação é só por texto.** O `hydraleak` escreve, o `wlbr` lê, e nenhum dos dois chama o outro.
- **Um achado não muda o [código de saída](command-line.md#códigos-de-saída).**

Proposta, com uma linha por página:

```text
/conta?user=&name=&email=&password=&orders=&id=&document=
```

Com `wlbr target --output alvo.txt`, o `wlbr` grava duas listas: as palavras das rotas em `alvo.txt` e os nomes de campo
em `alvo-parameters.txt`.

**Leia a lista antes de entregá-la a alguém.** Um nome de pessoa usado como chave, como em `{"maria": 3}`, tem a forma
de um nome de campo e pode sair. As rotas e os nomes são do sistema testado, mesmo sem nenhum valor.

## O que não deve sair

| O quê | Onde | Situação |
| --- | --- | --- |
| O valor que está na página | No formato `wlbr` | Decidido, sem código |
| O valor que está na página | Nos formatos `text` e `jsonl` | Planejado |
| O valor do cabeçalho que você passa, como um `Cookie` | Em nenhuma saída nem mensagem | Planejado |
| O trecho de um payload que não pôde ser lido | Em nenhuma mensagem | Decidido, sem código no programa ([ADR-0018](../adr/0018-an-extractor-returns-every-payload-and-a-failed-read-is-never-silent.md)) |
| Um argumento inválido, como uma URL digitada direto no comando | Na mensagem de erro | Existe |

**O que pode sair mesmo assim,** no resultado ou nas mensagens:

- **A URL,** com o token, o documento ou o `usuario:senha@` que ela levar.
- **O caminho da chave,** quando a aplicação usa um dado como nome de chave, como um e-mail.
- **A rota,** no formato `wlbr`, quando um trecho dela é um dado, como em `/clientes/52998224725`. O que fazer com esse
  trecho está em aberto.
- **O endereço dos dados** de uma página examinada em parte.

Por isso o resultado é dado de terceiro, mesmo sem nenhum valor ([privacidade][private-output]).

## Como guardar o resultado

**Situação:** Decidido, sem código
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#decisão)).

```bash
hydraleak --format jsonl --html conta.html > achados.jsonl 2> mensagens.txt
echo "$?" > codigo.txt
```

- **Guarde os três.** O código diz se há achado ou, sem achado, se algo falhou. O que não foi lido está nas mensagens e
  no JSONL: com o código 1, só eles mostram uma falha.
- **Guarde-os com os dados do teste,** fora de qualquer repositório, inclusive um privado. O `alvo.txt` do `wlbr` e a
  página salva, que traz todos os valores, vão junto. Por quanto tempo guardar está em
  [aspectos legais](../legal.md#as-páginas-baixadas-e-os-achados).
- **No PowerShell,** grave o código com `$LASTEXITCODE > codigo.txt`: o `$?` só diz `True` ou `False`. No Windows
  PowerShell 5.1, o `>` grava em UTF-16 ([documentação][powershell-encoding]), e muitos leitores de JSONL esperam UTF-8.
  O PowerShell 7 grava em UTF-8.

[private-output]: ../contributing/privacy.md#a-saída-da-ferramenta-e-o-html-salvo
[powershell-encoding]:
https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_character_encoding?view=powershell-5.1
