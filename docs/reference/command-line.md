# Linha de comando

Como chamar o `hydraleak` e o que ele responde. O que cada situação quer dizer está no
[índice](README.md#o-que-cada-situação-quer-dizer), e como instalar, no [`README.md`](../../README.md#instalar).

## O que funciona hoje

**Situação:** Existe.

| Comando | Resposta | Onde sai | Código |
| --- | --- | --- | --- |
| `hydraleak --html conta.html` | Um achado por linha e a conta final. Uma mensagem para cada página não lida | Saída padrão, e as mensagens na de erro | [0, 1 ou 2](#códigos-de-saída) |
| `hydraleak --html conta.html --format jsonl` | O mesmo resultado, [para outro programa](output.md#o-formato-jsonl) | Saída padrão, e as mensagens na de erro | [0, 1 ou 2](#códigos-de-saída) |
| `hydraleak --help` ou `-h` | A ajuda, em português | Saída padrão | 0 |
| `hydraleak --version` ou `-V` | O nome e o número da versão | Saída padrão | 0 |
| `hydraleak`, sem opções | `erro: diga que página examinar, como em hydraleak --html conta.html` | Saída de erro | 2 |
| `--help` ou `--version` junto de `--html conta.html`, ou um nome como `-V.html` sozinho | `erro: --help e --version só valem sozinhos` | Saída de erro | 2 |
| Uma URL no lugar do arquivo de `--html` | `erro: --html recebe um arquivo, e não uma URL; salve a página antes, com o curl` | Saída de erro | 2 |
| Qualquer outro argumento, inclusive um formato que não existe, como `--format wlbr`, e uma URL solta | `erro: argumento inválido; as opções estão em hydraleak --help` | Saída de erro | 2 |

A ajuda inteira:

```text
Acha dado sensível exposto nos payloads de hidratação de páginas web

Uso: hydraleak --html <ARQUIVO>...

Opções:
      --html <ARQUIVO>...  Examina páginas salvas, sem usar a rede; - é a entrada padrão
      --format <FORMATO>   Escolhe a saída: text, para ler, ou jsonl, para outro programa
  -h, --help               Mostra esta ajuda
  -V, --version            Mostra a versão
```

**A mensagem de argumento inválido não diz qual foi.** O que você digitou pode ser uma URL com um token, e a mensagem
vai para o log de um CI. Num comando longo, confira cada opção com `--help`.

## Entrada

**Situação:** O `--html` existe. A lista de URLs está decidida, sem código
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#a-página-salva)).

| Comando | O que ele lê | Usa a rede? | Situação |
| --- | --- | --- | --- |
| `hydraleak < urls.txt` | Uma lista de URLs, uma por linha, pela entrada padrão | Sim, só nas URLs da lista | Decidido, sem código |
| `hydraleak --html conta.html` | Uma página salva | Não | Existe |
| `hydraleak --html conta.html pedidos.html` | Mais de uma página salva | Não | Existe |
| `hydraleak --html -` | Uma página, pela entrada padrão | Não | Existe |

**Salve a página com o `curl`,** como ela veio na resposta. O "salvar como" do navegador grava a página depois que o
JavaScript rodou, e o payload pode ter mudado ou sumido. Ela traz todos os valores do payload: salve-a fora de qualquer
repositório, junto com os [dados do teste](output.md#como-guardar-o-resultado).

**Uma página com login** precisa da sua sessão, que não deve ficar no histórico do terminal:

1. Num editor, e não com `echo`, escreva a linha `Cookie: ...` num arquivo fora de qualquer repositório.
2. Passe-o ao `curl` com `--header "@sessao.txt"`, sem `--location`: um redirecionamento pode levar a sua sessão a outro
   endereço.
3. Abra o `conta.html`. Sem uma sessão válida, o servidor pode mandar a tela de login ou um redirecionamento, que o
   `--fail` não trata como erro.
4. Apague o arquivo da sessão no fim.

**O que não entra:** uma URL ou um arquivo solto, sem opção, e uma pasta no lugar do arquivo
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-caminhos-descartados)).
Quando a lista de URLs existir, para uma URL só, use `echo "https://loja.exemplo/conta" | hydraleak`, ou um arquivo, se
ela leva um token: o comando fica no histórico do terminal.

Para os arquivos de uma pasta, o `bash` troca o `*` pelos nomes, e o PowerShell não:

```bash
hydraleak --html paginas/*.html
```

```powershell
hydraleak --html (Resolve-Path -Relative paginas/*.html)
```

Sem o `-Relative`, cada linha do resultado leva a sua pasta e o seu nome de usuário.

**O Windows limita o tamanho de um comando.** Com centenas de arquivos, o PowerShell pode dizer que o nome do arquivo é
muito grande. Nesse caso, o programa não rodou, e o `$LASTEXITCODE` é o do comando anterior: passe menos arquivos por
vez.

**A codificação.** O arquivo é lido em UTF-8, ou em UTF-16 se traz a marca dele, como o que o `>` do Windows PowerShell
5.1 grava. Um acento que o terminal já trocou ao gravar sai trocado no caminho da chave: salve com `--output`. Grave uma
página por arquivo: um `>>` pode misturar duas codificações, e a segunda página não é lida. Um arquivo com mais de 50
MiB não é lido.

**Em aberto:** o que fazer com uma lista que não traz URLs e com um redirecionamento.

## Opções

| Opção | O que faz | Situação |
| --- | --- | --- |
| `-h`, `--help` | Mostra a ajuda | Existe |
| `-V`, `--version` | Mostra a versão | Existe |
| `--html <arquivo>...` | Examina páginas salvas, sem usar a rede. `-` é a entrada padrão | Existe |
| `--format <formato>` | Escolhe a [saída](output.md): `text` ou `jsonl`. Sem ela, é o `text`. O `wlbr` está decidido, sem código | Existe |
| Sem nome definido | O limite de requisições. O valor padrão está em aberto | Decidido, sem código ([ADR-0016](../adr/0016-hydraleak-only-requests-the-urls-it-receives.md#decisão)) |
| Sem nome definido | O timeout, e um cabeçalho para páginas com login | Planejado |
| Sem nome definido | Um [arquivo de regras](rules.md#o-arquivo-de-regras) próprio | Planejado |

**O programa vai examinar uma página por vez.** Várias ao mesmo tempo e um proxy ficam fora da v0.1, sem versão marcada.
Se o seu teste passa por um proxy, salve a página com `curl --proxy <endereço>` e examine o arquivo com `--html`. Se o
proxy intercepta HTTPS, passe ao `curl` o certificado dele, com `--cacert <arquivo>`.

## Códigos de saída

**Situação:** Existe para as páginas salvas
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-códigos-de-saída)).
A página examinada em parte existe para os frameworks que o programa lê. O formato `wlbr` não tem código.

| Código | Quando |
| --- | --- |
| 0 | Pelo menos uma página foi lida, nada falhou nem ficou em parte, e não há achado |
| 1 | Há achado, mesmo que outra página tenha falhado |
| 2 | Não há achado, e uma página ou um payload não foi lido, um arquivo está vazio, não é texto ou parece cortado, uma página foi [examinada em parte](how-it-works.md#uma-página-examinada-em-parte) ou nenhuma foi reconhecida. Também quando o comando está errado ou o resultado não pôde ser escrito |

- **Com `--format wlbr`, um achado não muda o código.** Sai 0 ou 2, para a lista de nomes poder passar a outro programa
  sem parar um script.
- **Nos outros formatos, todo achado dá 1, de qualquer [severidade](rules.md#severidade),** inclusive um que você já
  conferiu, como o e-mail da própria conta. Uma opção para aceitar um achado conhecido não está planejada. Um CI que
  precise disso lê o `jsonl` e decide por ele, como no [exemplo](#parar-só-com-um-achado-high).
- **O 1 pode esconder uma falha.** Se uma página tem achado e outra não foi lida, o código é 1. A página que não foi
  lida sai nas [mensagens](#mensagens) e na conta final.
- **Um framework que o programa conhece e ainda não lê conta como página não lida.** Vale também para uma página do
  Inertia que tem um componente do Livewire 2: os achados do Inertia saem, e sem nenhum o código é 2.
- **O 0 tem limites,** que estão em
  [o que um resultado vazio quer dizer](how-it-works.md#o-que-um-resultado-vazio-quer-dizer).

## Mensagens

As mensagens vão para a saída de erro, e o resultado, para a saída padrão. Assim, um `>` grava só o resultado. Elas são
as mesmas com `text` e com `jsonl`
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-formatos)). Num
script, decida pelo código de saída ou pelo `jsonl`, e não pelo texto da mensagem, que pode mudar entre versões.

| Mensagem | Situação |
| --- | --- |
| Uso errado, sempre com `erro:` na frente | Existe |
| `erro: o resultado não pôde ser escrito`, como num disco cheio | Existe |
| `examinada em parte:`, com o arquivo e o motivo: o nome ou o endereço dos dados que faltam, ou o aviso de que a página parece cortada | Existe |
| A lista de [`lists/frameworks/`](https://github.com/murilobarbosa2002/wordlists-pt-br/tree/main/lists/frameworks), do `wordlists-pt-br`, que serve ao framework reconhecido | Decidido, sem código. O texto está em aberto |
| `não lida:`, com o arquivo e o motivo | Existe |
| `sem framework conhecido:`, com o arquivo | Existe |

Um comando com vários problemas dá uma linha para cada página:

```text
não lida: pedidos.html: 1 de 1 payload do Inertia não foi lido (cortado)
não lida: vazio.html: o arquivo está vazio
não lida: metade.html: nenhum framework foi reconhecido, e a página parece cortada, porque não tem </html>
não lida: paginas: é uma pasta; passe os arquivos dela
não lida: angular.html: Angular ainda não é lido por esta versão
não lida: antigo.html: Nuxt (payload em JavaScript) ainda não é lido por esta versão
examinada em parte: conta.html: o Inertia busca depois: orders, stats
examinada em parte: conta-inteira.html: o Inertia não conseguiu calcular: orders
examinada em parte: painel.html: o Livewire busca depois: lazy-orders
examinada em parte: pedido.html: o Next.js (Pages Router) busca depois: pageProps
examinada em parte: catalogo.html: o Nuxt busca depois: /catalogo/_payload.json
examinada em parte: loja.html: a página parece cortada, porque não tem </html>
sem framework conhecido: sobre.html
```

O motivo de um payload é um destes: `cortado`, `JSON inválido`, `forma inesperada`, `grande demais` ou `aninhado
demais`.

**Trate as mensagens como o resultado.** Uma delas pode trazer a URL, com o token que ela levar, ou o nome ou o endereço
dos dados que faltam. O que não deve aparecer, e o que pode, está em [o que não deve
sair](output.md#o-que-não-deve-sair).

## Exemplos num terminal

**Situação:** Os três primeiros existem. Os outros estão decididos, sem código
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#decisão)).

```bash
# Uma página salva
curl --fail --silent --show-error --output conta.html https://loja.exemplo/conta && hydraleak --html conta.html

# A mesma página, sem gravá-la no disco
curl --fail --silent --show-error https://loja.exemplo/conta | hydraleak --html -

# O resultado para outro programa
hydraleak --html conta.html --format jsonl > achados.jsonl

# Uma lista de URLs
hydraleak < urls.txt

# As rotas e os nomes de campo da página, para o wlbr do wordlists-pt-br
hydraleak --format wlbr --html conta.html | wlbr target --output alvo.txt
```

- **Se o servidor responder com erro no segundo exemplo,** o `curl` não escreve nada, e o `hydraleak` recebe uma página
  vazia, que conta como não lida, e sai com 2. Se a conexão cair no meio, chega uma página cortada. Se o corte veio
  antes do fim do primeiro payload, ela conta como não lida. Se veio depois, ele examina o que chegou, avisa do corte e
  sai com 1 ou 2. Um `</html>` em qualquer ponto antes do corte o esconde, como num script, num comentário ou no
  `srcdoc` de um `<iframe>`, e o código pode ser 0. Com `set -o pipefail`, ele passa a ser o do `curl`.
- **Os exemplos são para o `bash`.** O PowerShell não aceita o `<`: use `Get-Content urls.txt | hydraleak`. Nele, o
  código de saída fica em `$LASTEXITCODE`, e o `$?` só diz `True` ou `False`.
- **No Windows PowerShell 5.1,** escreva `curl.exe`, porque `curl` sozinho é outro comando. Salve a página num arquivo:
  com o `|`, cada letra com acento pode chegar ao `hydraleak` como `??`.

## Exemplo no CI

**Situação:** Os códigos existem
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-códigos-de-saída)).
Não há versão publicada para instalar no CI.

Antes deste script, o job sobe a sua aplicação com dados de teste. O script salva a página, a examina, mostra o motivo e
devolve o código do `hydraleak`:

```bash
curl --fail --silent --show-error --output conta.html http://127.0.0.1:3000/conta || exit 2

code=0
hydraleak --html conta.html > achados.txt || code=$?

case "$code" in
  0) echo "nenhum achado nas páginas lidas" ;;
  1) echo "há achado em achados.txt" >&2 ;;
  *) echo "a verificação não terminou" >&2 ;;
esac

exit "$code"
```

- **Trate o 2 como falha.** Ignorá-lo deixa o CI verde quando nada foi examinado.
- **Uma página do Inertia que busca dados depois sai com 2,** mesmo sem vazamento. Ponha no `curl` o [cabeçalho que traz
  tudo](how-it-works.md#como-ver-o-resto), e o código volta a dizer se há achado. Se um dado com `rescue` falhar no
  servidor, a página continua em parte.
- **Uma página de espera do Next.js também sai com 2.** Salve-a de um dos [dois jeitos que a
  completam](how-it-works.md#como-ver-o-resto).
- **Deixe fora deste passo uma página do Nuxt que só traz o endereço dos dados.** Ela é [examinada em
  parte](how-it-works.md#uma-página-examinada-em-parte) e nunca sai com 0, mesmo sem vazamento. Confira o
  `_payload.json` à parte.
- **Use dados inventados, e chaves que só existem no CI.** Uma chave que a aplicação ponha no payload vai para o
  `conta.html`.
- **Num repositório público, não guarde o `conta.html`, o `achados.txt` nem o `achados.jsonl` como artefato, nem os
  mostre no log.** Quem não é do projeto pode lê-los. Mesmo com dados inventados, o achado aponta uma falha que pode
  estar em produção.

### Parar só com um achado `high`

O código 1 sai com um achado de qualquer severidade. Para deixar passar os outros, leia o `jsonl` com o
[`jq`](https://jqlang.org/), que já vem nas máquinas do GitHub Actions:

```bash
hydraleak --html conta.html --format jsonl > achados.jsonl || true

jq --slurp --exit-status '
  .[-1].type == "summary"
  and .[-1].read > 0
  and .[-1].partial + .[-1].unread == 0
  and all(.[]; .severity != "high")
' achados.jsonl
```

- **As três primeiras condições são o que o código 2 diria.** Sem elas, uma página que não foi lida, um comando errado e
  um arquivo cortado deixariam o CI verde.
- **O `jq` sai com 0 só se tudo for verdade.** Testado em 2026-12-29 com o `jq` 1.8.1: uma página limpa e uma só com
  achado `medium` dão 0. Um achado `high`, uma página não lida ou em parte, nenhuma página reconhecida, um arquivo vazio
  e um cortado dão outro número.
- **Uma página sem framework conhecido ao lado de uma lida passa,** como no código 0. Para recusá-la também, some
  `.[-1].unknown == 0`.
