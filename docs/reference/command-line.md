# Linha de comando

Como chamar o `hydraleak` e o que ele responde. O que cada situação quer dizer está no
[índice](README.md#o-que-cada-situação-quer-dizer), e como instalar, no [`README.md`](../../README.md#instalar).

## O que funciona hoje

**Situação:** Existe.

| Comando | Resposta | Onde sai | Código |
| --- | --- | --- | --- |
| `hydraleak --help` ou `-h` | A ajuda, em português | Saída padrão | 0 |
| `hydraleak --version` ou `-V` | O nome e o número da versão | Saída padrão | 0 |
| `hydraleak`, sem opções | `erro: o hydraleak ainda não examina páginas; por enquanto só existem --help e --version` | Saída de erro | 1 |
| Qualquer outro argumento, inclusive `--html`, `--format` e uma URL solta | `erro: argumento inválido; as opções estão em hydraleak --help`, e uma linha que diz por onde as URLs vão entrar | Saída de erro | 2 |

A ajuda inteira:

```text
Acha dado sensível exposto nos payloads de hidratação de páginas web

Uso: hydraleak

Opções:
  -h, --help     Mostra esta ajuda
  -V, --version  Mostra a versão
```

No Windows, a linha de uso diz `hydraleak.exe`.

**A mensagem de argumento inválido não diz qual foi.** O que você digitou pode ser uma URL com um token, e a mensagem
vai para o log de um CI. Num comando longo, confira cada opção com `--help`.

## Entrada

**Situação:** Decidido, sem código
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#a-página-salva)).

| Comando | O que ele lê | Usa a rede? |
| --- | --- | --- |
| `hydraleak < urls.txt` | Uma lista de URLs, uma por linha, pela entrada padrão | Sim, só nas URLs da lista |
| `hydraleak --html conta.html` | Uma página salva | Não |
| `hydraleak --html conta.html pedidos.html` | Mais de uma página salva | Não |
| `hydraleak --html -` | Uma página, pela entrada padrão | Não |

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
Para uma URL só, use `echo "https://loja.exemplo/conta" | hydraleak`, ou um arquivo, se ela leva um token: o comando
fica no histórico do terminal. Para os arquivos de uma pasta, use `hydraleak --html paginas/*.html`: o `bash` troca o
`*` pelos nomes deles.

**Em aberto:** a mensagem para uma pasta, o que fazer com uma lista que não traz URLs, com a codificação da página e com
um redirecionamento, e o tamanho máximo de uma página.

## Opções

| Opção | O que faz | Situação |
| --- | --- | --- |
| `-h`, `--help` | Mostra a ajuda | Existe |
| `-V`, `--version` | Mostra a versão | Existe |
| `--html <arquivo>...` | Examina páginas salvas, sem usar a rede. `-` é a entrada padrão | Decidido, sem código |
| `--format <formato>` | Escolhe a [saída](output.md): `text`, `jsonl` ou `wlbr`. O formato de quem não passa a opção está em aberto | Decidido, sem código |
| Sem nome definido | O limite de requisições. O valor padrão está em aberto | Decidido, sem código ([ADR-0016](../adr/0016-hydraleak-only-requests-the-urls-it-receives.md#decisão)) |
| Sem nome definido | O timeout, e um cabeçalho para páginas com login | Planejado |
| Sem nome definido | Um [arquivo de regras](rules.md#o-arquivo-de-regras) próprio | Planejado |

**O programa vai examinar uma página por vez.** Várias ao mesmo tempo e um proxy ficam fora da v0.1, sem versão marcada.
Se o seu teste passa por um proxy, salve a página com `curl --proxy <endereço>` e, quando o `--html` existir, examine o
arquivo. Se o proxy intercepta HTTPS, passe ao `curl` o certificado dele, com `--cacert <arquivo>`.

## Códigos de saída

**Situação:** Decidido, sem código
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-códigos-de-saída)).
Os códigos de hoje estão na [primeira tabela](#o-que-funciona-hoje).

| Código | Quando |
| --- | --- |
| 0 | Pelo menos uma página foi lida, nada falhou e não há achado |
| 1 | Há achado, mesmo que outra página tenha falhado |
| 2 | Não há achado, e uma página ou um payload não foi lido, uma página foi [examinada em parte](how-it-works.md#uma-página-examinada-em-parte) ou nenhuma foi reconhecida. Também quando o comando está errado |

- **Com `--format wlbr`, um achado não muda o código.** Sai 0 ou 2, para a lista de nomes poder passar a outro programa
  sem parar um script.
- **Nos outros formatos, todo achado dá 1, de qualquer [severidade](rules.md#severidade),** inclusive um que você já
  conferiu, como o e-mail da própria conta. Uma opção para aceitar um achado conhecido não está planejada. Um CI que
  precise disso lê o `jsonl` e decide por ele.
- **O 1 pode esconder uma falha.** Se uma página tem achado e outra não foi lida, o código é 1. A página que não foi
  lida aparece no [`jsonl`](output.md#o-formato-jsonl).
- **Um framework que o programa conhece e ainda não lê conta como página não lida:** sai 2, se não há achado.
- **O 0 tem limites,** que estão em
  [o que um resultado vazio quer dizer](how-it-works.md#o-que-um-resultado-vazio-quer-dizer).

**Não use o código 1 de hoje num script.** Ele quer dizer que o programa não examina páginas. Quando examinar, o 1 vai
querer dizer que há achado.

## Mensagens

As mensagens vão para a saída de erro, como as de hoje já vão, e o resultado, para a saída padrão. Assim, um `>` grava
só o resultado. É a convenção de [estilo](../contributing/code-style.md#erros), e nenhum ADR a decide. Num script,
decida pelo código de saída, e não pelo texto da mensagem, que pode mudar entre versões.

| Mensagem | Situação |
| --- | --- |
| O programa ainda não examina páginas | Existe |
| Argumento inválido | Existe |
| "Examinada em parte", com o endereço dos dados | Decidido, sem código |
| A lista de [`lists/frameworks/`](https://github.com/murilobarbosa2002/wordlists-pt-br/tree/main/lists/frameworks), do `wordlists-pt-br`, que serve ao framework reconhecido | Decidido, sem código. O texto está em aberto |
| A página que não foi lida | Decidido, sem código. O texto, e se ele diz o motivo, está em aberto |
| Nenhuma página foi reconhecida | Planejado |

**Trate as mensagens como o resultado.** Uma delas pode trazer a URL, com o token que ela levar, ou o endereço dos
dados. O que não deve aparecer, e o que pode, está em [o que não deve sair](output.md#o-que-não-deve-sair).

## Exemplos num terminal

**Situação:** Decidido, sem código
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#decisão)). Hoje, com
`--html` ou `--format`, o programa sai com o código 2.

```bash
# Uma página salva
curl --fail --silent --show-error --output conta.html https://loja.exemplo/conta && hydraleak --html conta.html

# A mesma página, sem gravá-la no disco
curl --fail --silent --show-error https://loja.exemplo/conta | hydraleak --html -

# Uma lista de URLs
hydraleak < urls.txt

# As rotas e os nomes de campo da página, para o wlbr do wordlists-pt-br
hydraleak --format wlbr --html conta.html | wlbr target --output alvo.txt
```

- **Se o servidor responder com erro no segundo exemplo,** o `curl` não escreve nada, e o `hydraleak` recebe uma página
  vazia: ele não a reconhece e sai com 2. Se a conexão cair no meio, chega uma página cortada, e ele pode sair com 0.
  Num script, use `set -o pipefail`: nesse caso, o código passa a ser o do `curl`.
- **Os exemplos são para o `bash`.** O PowerShell não aceita o `<`: use `Get-Content urls.txt | hydraleak`. Nele, o
  código de saída fica em `$LASTEXITCODE`, e o `$?` só diz `True` ou `False`.
- **No Windows PowerShell 5.1,** escreva `curl.exe`, porque `curl` sozinho é outro comando. Salve a página num arquivo:
  com o `|`, cada letra com acento pode chegar ao `hydraleak` como `??`.

## Exemplo no CI

**Situação:** Decidido, sem código
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-códigos-de-saída)).
Também não há versão publicada para instalar no CI.

Antes deste script, o job sobe a sua aplicação com dados de teste. O script salva a página, a examina, mostra o motivo e
devolve o código do `hydraleak`:

```bash
curl --fail --silent --show-error --output conta.html http://127.0.0.1:3000/conta || exit 2

code=0
hydraleak --format jsonl --html conta.html > achados.jsonl || code=$?

case "$code" in
  0) echo "nenhum achado nas páginas lidas" ;;
  1) echo "há achado em achados.jsonl" >&2 ;;
  *) echo "a verificação não terminou" >&2 ;;
esac

exit "$code"
```

- **Trate o 2 como falha.** Ignorá-lo deixa o CI verde quando nada foi examinado.
- **Deixe fora deste passo uma página do Nuxt que só traz o endereço dos dados.** Ela é
  [examinada em parte](how-it-works.md#uma-página-examinada-em-parte) e nunca sai com 0, mesmo sem vazamento. Confira o
  `_payload.json` à parte.
- **Use dados inventados, e chaves que só existem no CI.** Uma chave que a aplicação ponha no payload vai para o
  `conta.html`.
- **Num repositório público, não guarde o `conta.html` nem o `achados.jsonl` como artefato, nem os mostre no log.** Quem
  não é do projeto pode ler os dois. Mesmo com dados inventados, o achado aponta uma falha que pode estar em produção.
