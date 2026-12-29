# Saída

O que cada formato entrega, o que não deve sair e como guardar o resultado. Só o `text` tem código. O que cada situação
quer dizer está no [índice](README.md#o-que-cada-situação-quer-dizer).

Os exemplos usam a página `conta.html`, de [como funciona](how-it-works.md#um-exemplo). O do `text` é o que o programa
deu. Os outros foram escritos à mão, e os marcados como proposta podem mudar.

## Qual formato usar

**Situação:** O `text` existe, e é o que sai sem a opção `--format`. Ela e os outros dois estão decididos, sem código
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-formatos)).

| `--format` | Para quê | Traz os achados? | Registra a página que não foi lida? |
| --- | --- | --- | --- |
| `text` | Ler no terminal | Sim | Não. Ela sai nas [mensagens](command-line.md#mensagens) |
| `jsonl` | Guardar, ou ler com outro programa | Sim | Sim |
| `wlbr` | Montar uma lista de palavras do alvo com o `wlbr target` | Não, só rotas e nomes de campo | Não. Ela sai nas mensagens |

## O formato `text`

**Situação:** Existe
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-formatos)).

```text
$ hydraleak --html conta.html
medium  cpf-value            Inertia  conta.html  props.orders[0].document
medium  email-value          Inertia  conta.html  props.user.email
high    password             Inertia  conta.html  props.user.password
1 página: 1 lida, 0 em parte, 0 não lidas, 0 sem framework conhecido. 3 achados: 1 high, 2 medium
```

- **Cada achado é uma linha:** a [severidade](rules.md#severidade), a [regra](rules.md#as-regras-de-hoje), o framework,
  o arquivo e o [caminho da chave](../adr/0019-a-key-path-reads-like-code-and-no-two-places-share-one.md). O caminho vem
  por último, porque o site escolhe o tamanho dele.
- **A última linha conta as páginas e os achados.** Ela também vai para a saída padrão, para um arquivo guardado dizer
  se a página estava limpa. Uma página com um payload que falhou conta como não lida, mesmo que outro payload dela tenha
  dado achado. Uma [examinada em parte](how-it-works.md#uma-página-examinada-em-parte) não conta como lida: o que veio
  no HTML foi examinado, e a mensagem diz o que ficou fora dele, ou que a página parece cortada.
- **`Inertia #2`** é o segundo payload da página. O número só aparece quando há mais de um, e conta os que falharam.
- **`(caminho omitido)`** quer dizer que o caminho é grande demais, ou que os caminhos da página já somaram 10 MiB
  ([ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#os-achados)). O achado vale do mesmo
  jeito.
- **O nome do arquivo sai como você o passou,** menos um caractere de controle ou invisível, que sai como `\u{1b}`.

Este formato é para pessoas, e pode mudar entre versões. Um programa deve ler o `jsonl`, quando ele existir.

## O formato `jsonl`

**Situação:** Decidido, sem código
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-formatos)). Os
campos estão em aberto, menos a forma do caminho da chave, a mesma do `text`: `props.users[0].email`. Um nome vazio, que
começa por número ou que tem um ponto ou outro símbolo vai entre colchetes e aspas, como `props.textos["pedidos.index"]`
([ADR-0019](../adr/0019-a-key-path-reads-like-code-and-no-two-places-share-one.md)).

O caminho pode faltar num achado, quando é grande demais. Como mostrar isso está em aberto.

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
| O valor que está na página | No formato `text` | Existe |
| O valor que está na página | No formato `jsonl` | Planejado |
| O valor do cabeçalho que você passa, como um `Cookie` | Em nenhuma saída nem mensagem | Planejado |
| O trecho de um payload que não pôde ser lido | Em nenhuma mensagem | Existe |
| Um argumento inválido, como uma URL digitada direto no comando | Na mensagem de erro | Existe |

**O que pode sair mesmo assim,** no resultado ou nas mensagens:

- **A URL,** com o token, o documento ou o `usuario:senha@` que ela levar.
- **O caminho do arquivo,** como você o passou: um caminho absoluto leva o nome do usuário e o da pasta.
- **O caminho da chave,** quando a aplicação usa um dado como nome de chave, como um e-mail.
- **A rota,** no formato `wlbr`, quando um trecho dela é um dado, como em `/clientes/52998224725`. O que fazer com esse
  trecho está em aberto.
- **O nome ou o endereço dos dados** de uma página examinada em parte. O nome sai na mensagem como a página o escreveu,
  e pode ter um dado, como um e-mail. O endereço sai sem o que vem depois do `?`, e o caminho dele ainda pode ter um
  dado, como em `/clientes/ana@loja.exemplo/_payload.json`.

Por isso o resultado é dado de terceiro, mesmo sem nenhum valor ([privacidade][private-output]).

## Como guardar o resultado

**Situação:** Existe para o `text`. Quando o `jsonl` existir, ele é o melhor para guardar.

```bash
hydraleak --html conta.html > achados.txt 2> mensagens.txt
echo "$?" > codigo.txt
```

- **Guarde os três.** O código diz se há achado ou, sem achado, se algo falhou. O que não foi lido está nas mensagens, e
  a conta final diz quantas páginas foram.
- **Guarde-os com os dados do teste,** fora de qualquer repositório, inclusive um privado. O `alvo.txt` do `wlbr` e a
  página salva, que traz todos os valores, vão junto. Por quanto tempo guardar está em
  [aspectos legais](../legal.md#as-páginas-baixadas-e-os-achados).
- **No PowerShell,** grave o código com `$LASTEXITCODE > codigo.txt`: o `$?` só diz `True` ou `False`. No Windows
  PowerShell 5.1, o `>` grava em UTF-16 ([documentação][powershell-encoding]), e o PowerShell 7, em UTF-8. No 5.1, rode
  antes `[Console]::OutputEncoding = [Text.Encoding]::UTF8`: sem isso, um acento no caminho da chave pode sair trocado
  no arquivo.

[private-output]: ../contributing/privacy.md#a-saída-da-ferramenta-e-o-html-salvo
[powershell-encoding]:
https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_character_encoding?view=powershell-5.1
