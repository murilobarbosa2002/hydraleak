# Linha de comando

Como chamar o `hydraleak` e o que ele responde. O que cada situação quer dizer está no
[índice](README.md#o-que-cada-situação-quer-dizer), e como baixar ou compilar o programa, em [instalar](install.md).

## O que funciona hoje

**Situação:** Existe.

| Comando | Resposta | Onde sai | Código |
| --- | --- | --- | --- |
| `hydraleak --html conta.html` | Um achado por linha e a conta final. Uma mensagem para cada página não lida | Saída padrão, e as mensagens na de erro | [0, 1 ou 2](#códigos-de-saída) |
| `hydraleak --har sessao.har` | Os achados das respostas de uma [navegação gravada](#como-gravar-uma-navegação), [com os repetidos juntos](output.md#o-text-de-uma-navegação), e a conta final. Uma mensagem para cada resposta não lida | Saída padrão, e as mensagens na de erro | [0, 1 ou 2](#códigos-de-saída) |
| `hydraleak --html conta.html --format jsonl` | O mesmo resultado, [para outro programa](output.md#o-formato-jsonl). Vale também com o `--har` | Saída padrão, e as mensagens na de erro | [0, 1 ou 2](#códigos-de-saída) |
| `hydraleak --help` ou `-h` | A ajuda, em português | Saída padrão | 0 |
| `hydraleak --version` ou `-V` | O nome e o número da versão | Saída padrão | 0 |
| `hydraleak` sem `--html` nem `--har`, sozinho ou só com `--format` ou `--show-values` | `erro: diga o que examinar, como em hydraleak --html conta.html ou hydraleak --har sessao.har` | Saída de erro | 2 |
| `--help` ou `--version` junto de outra opção, como `--html conta.html`, ou um nome como `-V.html` sozinho | `erro: --help e --version só valem sozinhos` e, em outra linha, `se um arquivo tem um nome como -V.html, escreva ./-V.html` | Saída de erro | 2 |
| Uma URL no lugar do arquivo de `--html` | `erro: --html recebe um arquivo, e não uma URL; salve a página antes, com o curl` | Saída de erro | 2 |
| Uma URL no lugar do arquivo de `--har` | `erro: --har recebe um arquivo, e não uma URL; grave a navegação antes, com o navegador` | Saída de erro | 2 |
| `--html` e `--har` no mesmo comando | `erro: --html e --har não vão no mesmo comando` | Saída de erro | 2 |
| Qualquer outro argumento, inclusive um formato que não existe, como `--format wlbr`, e uma URL solta | `erro: argumento inválido; as opções estão em hydraleak --help` e, em outra linha, `uma página salva entra com --html, e uma navegação gravada, com --har; a lista de URLs ainda não é lida` | Saída de erro | 2 |

A ajuda inteira:

```text
Acha dado sensível no que o servidor manda ao navegador: os dados no HTML da página
e as respostas de uma navegação gravada

Uso: hydraleak --html <ARQUIVO>...
     hydraleak --har <ARQUIVO>...

Opções:
      --html <ARQUIVO>...  Examina páginas salvas, sem usar a rede; - é a entrada padrão
      --har <ARQUIVO>...   Examina as respostas de uma navegação gravada (HAR), sem usar a rede; - é a entrada padrão
      --format <FORMATO>   Escolhe a saída: text, para ler, ou jsonl, para outro programa
      --show-values        Mostra o valor de cada achado, como prova; o resultado passa a ter dado de terceiro
  -h, --help               Mostra esta ajuda
  -V, --version            Mostra a versão
```

**A mensagem de argumento inválido não diz qual foi.** O que você digitou pode ser uma URL com um token, e a mensagem
vai para o log de um CI. Num comando longo, confira cada opção com `--help`.

## Entrada

**Situação:** O `--html` e o `--har` existem. A lista de URLs está decidida, sem código
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#a-página-salva) e
[ADR-0022](../adr/0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#o-arquivo)).

| Comando | O que ele lê | Usa a rede? | Situação |
| --- | --- | --- | --- |
| `hydraleak < urls.txt` | Uma lista de URLs, uma por linha, pela entrada padrão | Sim, só nas URLs da lista | Decidido, sem código |
| `hydraleak --html conta.html` | Uma página salva | Não | Existe |
| `hydraleak --html conta.html pedidos.html` | Mais de uma página salva | Não | Existe |
| `hydraleak --html -` | Uma página, pela entrada padrão | Não | Existe |
| `hydraleak --har sessao.har` | As respostas de uma navegação gravada | Não | Existe |
| `hydraleak --har loja.har painel.har` | Mais de uma navegação gravada | Não | Existe |
| `hydraleak --har -` | Uma navegação gravada, pela entrada padrão | Não | Existe |

**Num site que busca os dados por uma API, use o `--har`.** O HTML dele chega quase vazio, e o dado está nas respostas
que vêm depois. O `--html` e o `--har` não vão no mesmo comando: rode um de cada vez.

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

**A codificação.** O arquivo de `--html` é lido em UTF-8, ou em UTF-16 se traz a marca dele, como o que o `>` do Windows
PowerShell 5.1 grava. Um acento que o terminal já trocou ao gravar sai trocado no caminho da chave: salve com
`--output`. Grave uma página por arquivo: um `>>` pode misturar duas codificações, e aí a segunda some sem aviso, e o
código pode ser 0. Uma página com mais de 50 MiB não é lida.

**O arquivo HAR é lido uma resposta por vez, até 512 MiB.** O que passa disso não é examinado. Num arquivo cortado ou
com um erro, é examinado o que veio antes. Nos três casos, o arquivo conta como não lido. Uma resposta [de um tipo que o
programa examina](how-it-works.md#o-caminho-de-uma-resposta), com mais de 50 MiB ou com um JSON de mais de 10 MiB,
também conta como não lida, e as outras são examinadas. O arquivo tem de estar em UTF-8, como o navegador o grava. O
tempo e a memória de um arquivo grande estão em [segurança](../contributing/security.md#um-arquivo-har).

**Em aberto:** o que fazer com uma lista que não traz URLs e com um redirecionamento.

### Como gravar uma navegação

O arquivo HAR é o que a aba de rede do navegador exporta: as requisições e as respostas da navegação. Use um perfil novo
do navegador e uma conta de teste. Os nomes abaixo são os da tela em inglês, no Chrome 159 e no Firefox 162.

**No Chrome:**

1. Antes de abrir o site, abra o DevTools com F12, vá a "Network" e ligue "Keep log". Sem essa opção, só sobra a última
   página. Ligada depois, ela não recupera o que já se perdeu.
2. Limpe o filtro: o arquivo só leva o que a lista mostra.
3. Abra o site e use as telas que você quer examinar.
4. Clique no botão "Export HAR (sanitized)". O "Copy all as HAR" não serve: ele sai sem o corpo de nenhuma resposta.

**No Firefox:**

1. Em `about:config`, ponha `devtools.netmonitor.bodyLimit` em `0`. Com o padrão, uma resposta com mais de 1 MiB sai
   cortada: de uma de 3 MiB sobraram 768 KiB, e o arquivo grava o tamanho inteiro. Um JSON cortado assim conta como não
   lido.
2. Antes de abrir o site, abra o DevTools com F12, vá a "Network" e ligue "Persist Logs", no menu da engrenagem.
3. Limpe o filtro, abra o site e use as telas que você quer examinar.
4. No mesmo menu, escolha "Save All as HAR".

**O arquivo leva a senha digitada no login.** A exportação "sanitized" do Chrome tira os cookies, o `Authorization` e o
texto das mensagens de EventSource, e basta para o `--har`. Ela deixa a senha, o endereço inteiro, os outros cabeçalhos
e o corpo das respostas. No Firefox, essa opção não foi achada. Com ou sem ela, quem recebe o arquivo pode entrar na
conta, com a senha ou com um token das respostas: veja [como guardá-lo](output.md#como-guardar-o-resultado).

**A autorização precisa cobrir cada site do arquivo.** Ele traz as respostas de todos os que a aba abriu, como o de um
pagamento, e o `--har` não escolhe entre eles.

**O navegador não grava tudo.** O corpo de um redirecionamento, por exemplo, falta no arquivo sem que o programa
perceba. A lista está em [como funciona](how-it-works.md#o-que-falta-no-arquivo-sem-aviso).

**O que foi testado,** até 2027-01-01: 124 arquivos do Chrome 159 e do Firefox 162, no Windows e com dados inventados,
72 exportados sem janela e 52 com janela. Quatro dos sem janela foram gravados em HTTPS e HTTP/2, num servidor local.
Quem clicou foi um script. Uma navegação feita por uma pessoa, o Edge e o Safari não foram testados.

## Opções

| Opção | O que faz | Situação |
| --- | --- | --- |
| `-h`, `--help` | Mostra a ajuda | Existe |
| `-V`, `--version` | Mostra a versão | Existe |
| `--html <arquivo>...` | Examina páginas salvas, sem usar a rede. `-` é a entrada padrão | Existe |
| `--har <arquivo>...` | Examina as respostas de uma [navegação gravada](#como-gravar-uma-navegação), sem usar a rede. `-` é a entrada padrão | Existe |
| `--format <formato>` | Escolhe a [saída](output.md): `text` ou `jsonl`. Sem ela, é o `text`. O `wlbr` está decidido, sem código | Existe |
| `--show-values` | Mostra o [valor de cada achado](output.md#o-valor-de-um-achado), como prova. Sem ela, nenhum valor sai | Existe |
| Sem nome definido | O limite de requisições. O valor padrão está em aberto | Decidido, sem código ([ADR-0016](../adr/0016-hydraleak-only-requests-the-urls-it-receives.md#decisão)) |
| Sem nome definido | O timeout, e um cabeçalho para páginas com login | Planejado |
| Sem nome definido | Um [arquivo de regras](rules.md#o-arquivo-de-regras) próprio | Planejado |

**O programa examina uma página por vez,** e vai baixar uma por vez quando a lista de URLs existir. Várias ao mesmo
tempo e um proxy ficam fora da v0.1, sem versão marcada. Se o seu teste passa por um proxy, salve a página com `curl
--proxy <endereço>` e examine o arquivo com `--html`. Se o proxy intercepta HTTPS, passe ao `curl` o certificado dele,
com `--cacert <arquivo>`.

## Códigos de saída

**Situação:** Existe para as páginas salvas e para as navegações gravadas
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-códigos-de-saída)).
A página examinada em parte existe para os frameworks que o programa lê. O formato `wlbr` não tem código.

**Com o `--har`, cada resposta examinada vale como uma página.** Uma que se perdeu, veio cortada ou está num formato que
o programa ainda não lê vale como uma página não lida. Um problema do arquivo inteiro, como um corte, vale como mais uma
não lida.

| Código | Quando |
| --- | --- |
| 0 | Pelo menos uma página foi lida, nada falhou nem ficou em parte, e não há achado |
| 1 | Há achado, mesmo que outra página tenha falhado ou que o resultado não tenha sido escrito até o fim |
| 2 | Não há achado, e uma página ou um payload não foi lido, um arquivo está vazio, não é texto ou parece cortado, uma página foi [examinada em parte](how-it-works.md#uma-página-examinada-em-parte) ou nenhuma foi reconhecida. Também quando o comando está errado, ou quando o resultado não pôde ser escrito e ainda não havia achado |

- **Com `--format wlbr`, um achado não muda o código.** Sai 0 ou 2, para a lista de nomes poder passar a outro programa
  sem parar um script.
- **Nos outros formatos, todo achado dá 1, de qualquer [severidade](rules.md#severidade),** inclusive um que você já
  conferiu, como o e-mail da própria conta. Uma opção para aceitar um achado conhecido não está planejada. Um CI que
  precise disso lê o `jsonl` e decide por ele, como no [exemplo](#parar-só-com-um-achado-high).
- **O 1 pode esconder uma falha.** Se uma página tem achado e outra não foi lida, o código é 1. A página que não foi
  lida sai nas [mensagens](#mensagens) e na conta final.
- **O que o `--har` não examina não muda o código.** Um CSV, um PDF ou um JavaScript comum só entra na [conta por
  tipo](output.md#o-text-de-uma-navegação), e uma imagem, nem isso. Um arquivo que só tem essas respostas dá 2. Um
  pedido que [ficou sem resposta](how-it-works.md#o-que-falta-no-arquivo-sem-aviso) também não muda.
- **Uma navegação longa quase sempre sai com 1 ou 2.** O token na resposta do login, por exemplo, é apontado, e ali ele
  é esperado.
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
| `aviso: o resultado traz os valores achados`, uma vez, com `--show-values` | Existe |
| `examinada em parte:`, com o arquivo ou a resposta, e o motivo: o nome ou o endereço dos dados que faltam, o caminho de um texto com um JSON que não foi lido, ou o aviso de que a página parece cortada ou repete dados demais | Existe |
| A lista de [`lists/frameworks/`](https://github.com/murilobarbosa2002/wordlists-pt-br/tree/main/lists/frameworks), do `wordlists-pt-br`, que serve ao framework reconhecido | Decidido, sem código. O texto está em aberto |
| `não lida:`, com o arquivo ou a resposta, e o motivo | Existe |
| `sem framework conhecido:`, com o arquivo ou a resposta | Existe |

Um comando com vários problemas dá uma linha para cada página:

```text
não lida: pedidos.html: 1 de 1 payload do Inertia não foi lido (cortado)
não lida: vazio.html: o arquivo está vazio
não lida: metade.html: nenhum framework foi reconhecido, e a página parece cortada, porque não tem </html>
não lida: paginas: é uma pasta; passe os arquivos dela
não lida: sessao.har: é um arquivo HAR; examine-o com --har
não lida: angular.html: Angular ainda não é lido por esta versão
não lida: antigo.html: Nuxt (payload em JavaScript) ainda não é lido por esta versão
examinada em parte: conta.html: o Inertia busca depois: orders, stats
examinada em parte: conta-inteira.html: o Inertia não conseguiu calcular: orders
examinada em parte: painel.html: o Livewire busca depois: lazy-orders
examinada em parte: pedido.html: o Next.js (Pages Router) busca depois: pageProps
examinada em parte: catalogo.html: o Nuxt busca depois: /catalogo/_payload.json
examinada em parte: loja.html: a página parece cortada, porque não tem </html>
examinada em parte: perfil.html: o Inertia guarda em props.user.meta um JSON que não foi lido (cortado)
examinada em parte: lista.html: o Nuxt repete demais os mesmos dados, e só os primeiros achados saíram
sem framework conhecido: sobre.html
```

Com o `--har`, no lugar do arquivo saem a posição da resposta nele, a contar de 1, o método e o endereço, só com [a
rota](output.md#o-que-sai-de-um-endereço):

```text
não lida: resposta 2, GET https://loja.exemplo/v1/lista: o JSON não foi lido (cortado)
não lida: resposta 3, GET https://loja.exemplo/v1/errada: o JSON não foi lido (JSON inválido)
não lida: resposta 4, GET https://loja.exemplo/v1/tudo: o JSON não foi lido (grande demais)
não lida: resposta 5, GET https://loja.exemplo/v1/exportar: o corpo passa de 50 MiB
não lida: resposta 6, GET https://loja.exemplo/v1/foto: o corpo está num base64 inválido
não lida: resposta 7, GET https://loja.exemplo/painel: Next.js (App Router) ainda não é lido por esta versão
não lida: resposta 8, GET https://loja.exemplo/livewire/update: o update do Livewire ainda não é lido por esta versão
não lida: resposta 9, GET https://loja.exemplo/v1/linhas: o JSON por linha ainda não é lido por esta versão
sem framework conhecido: resposta 11, GET https://loja.exemplo/ajuda
examinada em parte: resposta 12, GET https://loja.exemplo/v1/clientes: a resposta guarda em data[0].meta e em mais 4 textos um JSON que não foi lido (cortado)
não lida: resposta 1, GET https://api.loja.exemplo/v1/pedidos: o corpo se perdeu, e o arquivo mostra que havia um
examinada em parte: resposta 10, GET https://loja.exemplo/pedidos/…: o Inertia busca depois: total
```

- **Com mais de um arquivo no comando, o nome dele vem antes:** `não lida: loja.har, resposta 2, GET ...`.
- **A mensagem de um corpo perdido, e a de uma página do Inertia ou do Nuxt que deixou dados para depois, só saem no fim
  do arquivo.** Com um service worker, o navegador pode gravar a mesma resposta duas vezes, e só uma com o corpo. Nesse
  caso, a outra não ganha mensagem. Se um payload do mesmo framework da página não foi lido, a dela sai na hora
  ([quando](how-it-works.md#como-ver-o-resto)).

Um problema do arquivo inteiro sai só com o nome dele:

```text
não lida: vazio.har: o arquivo está vazio
não lida: outro.har: o arquivo não é um HAR
não lida: cortado.har: o arquivo está cortado, e só o que veio antes foi examinado
não lida: enorme.har: o arquivo passa de 512 MiB, e só o começo foi examinado
não lida: utf16.har: o arquivo está em UTF-16; exporte-o de novo pelo navegador
não lida: com-erro.har: o arquivo tem um erro no JSON, e só o que veio antes foi examinado
não lida: editado.har: um campo do arquivo não tem a forma de um HAR, e só o que veio antes foi examinado
não lida: sem-resposta.har: o arquivo não tem nenhuma resposta; confira se o site abriu e grave de novo, com a aba de rede aberta antes dele
não lida: so-planilhas.har: nenhuma resposta é de um tipo que esta versão examina
não lida: copiado.har: nenhuma resposta tem corpo; exporte de novo pelo botão de exportar da aba de rede, porque o Copy all as HAR do Chrome não leva os corpos
```

No último caso, as mensagens de cada resposta perdida não saem.

O motivo de um payload é um destes: `cortado`, `JSON inválido`, `forma inesperada`, `grande demais` ou `aninhado
demais`. O que cada um quer dizer está na [tabela dos motivos do `jsonl`](output.md#o-formato-jsonl), com um código no
lugar da frase.

**Trate as mensagens como o resultado.** Uma delas pode trazer o host e a rota de uma resposta, ou o nome ou o endereço
dos dados que faltam. Quando a lista de URLs existir, também a URL, com o token que ela levar. O que não deve aparecer,
e o que pode, está em [o que não deve sair](output.md#o-que-não-deve-sair).

## Exemplos num terminal

**Situação:** Os quatro primeiros existem. Os outros estão decididos, sem código
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#decisão)).

```bash
# Uma página salva
curl --fail --silent --show-error --output conta.html https://loja.exemplo/conta && hydraleak --html conta.html

# A mesma página, sem gravá-la no disco
curl --fail --silent --show-error https://loja.exemplo/conta | hydraleak --html -

# O resultado para outro programa
hydraleak --html conta.html --format jsonl > achados.jsonl

# As respostas de uma navegação gravada
hydraleak --har sessao.har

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
Como baixar o programa no job, conferir e pôr no `PATH` está em [instalar](install.md).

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
