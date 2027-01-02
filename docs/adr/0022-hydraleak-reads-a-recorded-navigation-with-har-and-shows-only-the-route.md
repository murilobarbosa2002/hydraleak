# ADR-0022: O hydraleak lê uma navegação gravada com --har e só mostra a rota de cada endereço

## Status

Aceito (2026-12-30). Emendado (2026-12-31): um JSON guardado num texto é aberto também numa resposta, que pode sair
examinada em parte. No mesmo dia: um endereço usado como nome de chave sai sem o que vem depois do `?`. Depois, no mesmo
dia: um formato sem leitor é reconhecido também pela forma do corpo. Por fim, no mesmo dia: a chave de um provedor some
do endereço, mesmo só com letras. Emendado (2027-01-01): a senha de uma URL dentro do caminho some antes de ele ser
separado nas barras. No mesmo dia: isso vale também numa URL codificada, e de um endereço `jdbc:` só sai o começo.

## Contexto

O `hydraleak` nasceu para o payload que vai no HTML. Num sistema que busca os dados por uma API, o HTML chega quase
vazio, e o dado sensível vai para o navegador do mesmo jeito: um `GET /v1/clientes` devolve o cliente inteiro, com o CPF
e o hash da senha, e a tela só mostra o nome.

O navegador já tem essas respostas, e a aba de rede dele as exporta num arquivo HAR. O programa não precisa de rede para
examiná-las. Mas o arquivo traz mais do que elas: a senha digitada no login, os cookies e o endereço inteiro de cada
requisição, que pode ter um CPF ou um token no meio.

Um protótipo leu 43 arquivos do Chrome 159 e do Firefox 162 em 2026-12-29, contra um servidor local com dados
inventados. Ele mostrou três coisas que a decisão precisa tratar: um corpo some sem aviso, o tipo declarado erra, e uma
lista de clientes pedida sete vezes enche o terminal.

### Os caminhos descartados

- **Passar a resposta salva ao `--html`.** O programa teria de adivinhar o que é cada arquivo, e quem testa teria de
  salvar uma a uma.
- **Pedir as respostas à API.** Contraria o
  [ADR-0016](0016-hydraleak-only-requests-the-urls-it-receives.md), e pede a sessão de quem testa.
- **Aceitar `--html` e `--har` no mesmo comando.** A conta final misturaria páginas e respostas.
- **Confiar no tipo declarado.** É mais simples. Um JSON chamado de `text/html` passaria sem exame.
- **Mostrar o endereço, trocando só o que uma regra de valor acha.** Mostra mais rota. Num teste com 20 mil valores
  inventados de cada tipo, deixou passar todo UUID, telefone, placa e token.
- **Mostrar só o host.** Não vaza nada do caminho, e quem testa não sabe que rota consertar.
- **Uma opção para mostrar o endereço inteiro.** Alguém a deixaria ligada no CI. A posição da resposta leva até ele.
- **Uma linha para cada achado no `text`.** 1 MiB de clientes deu 13.148 linhas.

## Decisão

### O que a ferramenta diz que faz

**Ela acha dado sensível no que o servidor manda ao navegador:** nos dados que vão no HTML da página e nas respostas de
uma navegação gravada. O payload de hidratação continua sendo o que ela lê melhor. Ela nunca compara com a tela.

### O arquivo

- **`hydraleak --har sessao.har` examina um ou mais arquivos,** e `-` é a entrada padrão. O programa não usa a rede, e
  nenhum endereço do arquivo vira requisição.
- **O arquivo é lido uma resposta por vez,** até 512 MiB. Cada corpo tem o limite de uma página, 50 MiB, e cada JSON, o
  de um payload, 10 MiB. Um arquivo cortado, com um erro ou grande demais é examinado até ali, e conta como não lido.
- **Cookies, corpo das requisições e valores de cabeçalho são pulados, sem guardar.** A exceção é o `Content-Length`,
  que mostra um corpo que se perdeu.
- **Um HAR passado ao `--html` sai como não lido,** e a mensagem manda usar o `--har`. O programa o conhece pelo começo:
  um objeto em que o primeiro campo é `log`.

### O que é examinado

- **O começo do corpo decide antes do tipo declarado.** Imagem, fonte, áudio, vídeo, CSS e JavaScript nunca são
  examinados. De um JavaScript só o começo é olhado, para o payload do Nuxt 2 e a resposta do SolidStart saírem como não
  lidos.
- **O HTML e o JSON do Inertia e do Nuxt passam pelos leitores que já existem,** e o resto do JSON, só pelas regras.
- **Um JSON guardado num texto é aberto,** como numa página
  ([ADR-0018](0018-an-extractor-returns-every-payload-and-a-failed-read-is-never-silent.md#um-json-guardado-num-texto)).
  Se um deles não foi lido, a resposta sai como examinada em parte.
- **Um formato conhecido e sem leitor sai como não lido, com o nome.** Ele é reconhecido pelo tipo, pelo endereço ou
  pela forma do corpo, porque o servidor pode declarar outro tipo. Lido como um JSON comum, ele passaria por limpo ou
  daria o achado errado ([os formatos](../framework-sources.md#o-que-o-navegador-busca-depois)).
- **Uma tradução e um formulário recusado contam como texto de tela**
  ([quando](../framework-sources.md#um-texto-de-tela-numa-resposta)).
- **Um corpo que o arquivo mostra que existia e não traz conta como não lido.** Um que não deixou sinal, como o de um
  redirecionamento, passa sem aviso: a documentação diz quais.
- **Uma página do Inertia ou do Nuxt que deixou dados para depois é completada pela resposta que os traz,** se ela vem
  depois no arquivo e os payloads daquele framework nela foram lidos. No Inertia, é a do mesmo site, com o mesmo
  `component` e o mesmo `url`, e o nome tem de estar em `props`. No Nuxt, é a lista que vem do endereço que a página
  cita, com o que vem depois do `?`. Se veio tudo, a página conta como lida. Na dúvida, ela continua em parte.
- **O que não foi examinado é contado por tipo,** como CSV, PDF e JavaScript, e não muda o código de saída.

### O que sai

- **De um endereço, só sai o que parece rota:** palavra, versão, como `v1`, e palavra com até 3 algarismos no fim, como
  `oauth2`, também ligadas por `-`, `_`, `.` ou `:`. O resto vira `…`. Não saem o que vem depois do `?`, do `#` e do `;`
  nem o `usuario:senha@`. Vale no `text`, no `jsonl`, nas mensagens e no endereço dos dados que faltam numa página do
  arquivo. Uma palavra que o programa já toma por dado num nome de chave, como um texto sorteado, também vira `…`, e com
  ela o pedaço em que cabe inteira a forma de uma regra que só olha o valor, como uma chave da Stripe só com letras,
  também colada a outra palavra.
- **A senha de uma URL dentro do caminho some antes de ele ser separado nas barras,** com o usuário e o servidor, porque
  ela pode ter uma barra, e um pedaço dela parece rota. Num proxy,
  `https://proxy.exemplo/x/postgres://loja:senha/forte@banco.exemplo/loja` sai como
  `https://proxy.exemplo/x/postgres://…/loja`. O que a denuncia é um `esquema:/`, com uma barra ou mais, seguido de um
  pedaço com `:`. Se há um `@` adiante, some tudo até a barra depois do servidor, contado do último `@`. Se depois dele
  ainda há um `:` que não é de uma porta, o `@` é o de um usuário que é um e-mail, e some até o fim. Se não há um `@`, o
  `?` ou o `#` da senha pode ter cortado o endereço, e some até o fim. A exceção, só sem um `@` adiante, é uma porta, de
  1 a 5 algarismos, ou nada depois do `:`, como em `root:/planilha.xlsx:/content`, a forma do [Microsoft
  Graph](https://learn.microsoft.com/en-us/graph/onedrive-addressing-driveitems). O outro caminho era esconder só o
  pedaço com o `:`, e o meio da senha continuaria a aparecer.
- **Uma URL codificada segue a mesma regra:** o `:`, a `/` e o `@` contam também como `%3A`, `%2F` e `%40`. O
  [`quote`](https://docs.python.org/3/library/urllib.parse.html#urllib.parse.quote) do Python codifica o `:` e o `@` e
  deixa a `/`, e o
  [`encodeURIComponent`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/encodeURIComponent)
  do JavaScript codifica os três. O que sobra do endereço não é decodificado, e com o `--har` cada pedaço ainda passa
  pela regra da rota: `postgres%3A` vira `…`. Se a senha está no meio de um pedaço, porque a `/` também está codificada,
  o pedaço inteiro vira `…`, e o que está em volta dela não aparece. Isso só vale se o próprio `esquema:/` está
  codificado. Numa URL escrita sem codificar, o `%40` de uma rota como `/clientes/ana%40loja.exemplo` é o de um e-mail,
  e não o fim de uma senha.
- **De um endereço `jdbc:`, só sai o começo, como `jdbc:oracle:…`,** e some tudo o que vem depois. Cada banco põe a
  senha num lugar: depois de uma barra, no
  [Oracle](https://docs.oracle.com/en/database/oracle/oracle-database/19/jjdbc/data-sources-and-URLs.html), num
  parâmetro, no [SQL Server](https://learn.microsoft.com/en-us/sql/connect/jdbc/building-the-connection-url) e no
  [H2](https://h2database.com/html/features.html#database_url), ou entre parênteses, no
  [MySQL](https://dev.mysql.com/doc/connector-j/en/connector-j-reference-jdbc-url-format.html). Se o nome do banco não
  parece uma rota, como o `p6spy`, sai só `jdbc:…`. Conta como `jdbc:` um `jdbc` que não é o fim de outro nome, com um
  segundo `:` antes da primeira barra. Assim, `com.oracle.database.jdbc:ojdbc11:23.3.0`, o nome de uma biblioteca, e
  `/docs/jdbc:drivers` não contam. O outro caminho era mostrar também o que vem depois do servidor, como em
  `jdbc:mysql://…/loja`, se a senha está na forma `usuario:senha@`. Ele mostrava um pedaço da senha com os parênteses do
  MySQL e com uma URL com porta antes do `jdbc:`. As fontes desta regra e da anterior foram consultadas em 2027-01-01.
- **O host sai,** porque quem testa precisa saber de que sistema é a resposta. Viram `…` os pedaços de um número com 7
  algarismos ou mais, também com ponto ou hífen no meio, um UUID, um pedaço com a forma inteira de uma dessas regras e
  um com mais de 40 letras.
- **O caminho da chave continua como o [ADR-0019](0019-a-key-path-reads-like-code-and-no-two-places-share-one.md) diz.**
  Um endereço usado como nome de chave no corpo sai sem o que vem depois do `?`, com os limites de lá, e o resto dele
  não passa pela regra da rota.
- **A posição da resposta no arquivo sai junto,** a contar de 1, para achá-la quando o endereço vem incompleto.
- **O `text` junta numa linha os achados da mesma regra,** no mesmo método e no mesmo endereço mostrado, em que o
  caminho só muda numa posição: o número do item de uma lista ou a de um nome trocado por `…`, no todo ou em parte. A
  linha mostra o primeiro caminho e diz quantos lugares são, e em quantas respostas. As linhas de um arquivo só saem
  depois que ele foi lido, ou quando as guardadas passam de 32 MiB.
- **O `jsonl` não junta nada.** Cada achado e cada linha `page` ganham `method`, `url` e `entry`, a posição, e o
  `summary` ganha `not_examined`, com a conta por tipo. O `framework` de um JSON comum é `json`. Com o `--html`, esses
  campos não existem.
- **Cada resposta examinada vale como uma página,** no código de saída e nas contas. Um arquivo que não abriu, veio
  cortado ou não tinha nada para examinar ganha a sua linha `page`, sem `url`, e conta como não lido.

## Consequências

- **A ferramenta fica parecida com outras que leem HAR.** O que a separa são as regras brasileiras, como a do CPF, e a
  leitura dos payloads de hidratação.
- **Some um pouco de rota.** Em 20.950 pedaços fixos das rotas de 4.138 APIs públicas, 304 viram `…` sem precisar, como
  `2fa`, `events.k8s.io` e `2010-04-01`. Um nome feito de palavras muito curtas, como `getAllByOrgId`, também some,
  porque parece sorteado: nenhum dos 20.950 é assim. Duas rotas escondidas podem sair iguais, e o `text` as junta.
- **Ainda sai um dado que parece palavra:** `ana.exemplo`, `ana90`, um assunto, como em `/exames/hiv`, um nome ou um
  token no subdomínio e um token que só tem letras e que nenhuma regra conhece, como uma chave de teste da Stripe. O
  navegador grava o host em minúsculas, e ali o identificador de uma chave da AWS perde a forma. Em 20 mil tokens
  sorteados de 20 letras e algarismos, saíram 88, e com 32, 12. O resultado continua sendo dado de terceiro.
- **Cada endereço mostrado é comparado com as formas das regras.** Numa navegação de 3.000 respostas pequenas, são 40
  milésimos de segundo a mais. Num arquivo feito para isso, com 100 mil endereços de 290 bytes, o tempo vai de 2 para 9
  segundos.
- **Some também a rota que tem a forma de uma chave no meio de uma palavra,** como `task_live_` seguido de 16 letras ou
  mais, e uma palavra comprida só de maiúsculas com `ASIA` no meio.
- **Some também uma rota que parece a senha de uma URL:** o resto do caminho em `at://did:plc:exemplo/posts` e depois de
  uma lista de servidores, como a do MongoDB. Numa URL com porta e um `@` adiante, como
  `https://loja.exemplo:8443/v1/@escopo/pacote`, some do servidor ao `@escopo`, também se ela é o endereço dos dados da
  própria página. De 73.467 rotas de contratos públicos de API, em 2027-01-01, nenhuma tem um `:/`, e 33 têm um `@`: só
  elas mudam, e só dentro de uma URL com porta, codificada ou não. Numa URL codificada com uma porta e um `%3F`, some
  também o que vem depois dela no endereço.
- **Somem o servidor, o nome do banco e o resto do endereço depois de um `jdbc:`,** mesmo sem senha, como em
  `jdbc:postgresql://banco.exemplo:5432/loja`. Some também o resto depois de um nome como `app:jdbc:pool:size`, que não
  é um endereço.
- **A forma que passa de um pedaço ainda sai:** um JWT curto no host, partido pelos pontos.
- **Um pedaço da senha de uma URL dentro do caminho ainda pode sair** se ela tem um `?` ou um `#` e, antes dele, um `@`,
  uma barra logo no começo ou um começo que parece uma porta, como em `12345/forte?1`. De 40 mil senhas sorteadas com
  `?`, `#` e outros sinais, em 2027-01-01, 30 mostraram 4 sinais seguidos ou mais. De 40 mil só com letras, algarismos,
  `/`, `+` e `=`, nenhuma. De 112 mil em quatorze formas, as codificadas, as do `jdbc:` e a comum, no mesmo dia,
  nenhuma: cada forma deu sempre o mesmo endereço. Nas formas sem codificar, esse sorteio não tinha `?` nem `#`. A regra
  só conhece `esquema://usuario:senha@servidor` e o `jdbc:`. Não conhece uma URL codificada duas vezes, como
  `postgres%253A//`, nem uma codificada só em parte, como `postgres://loja%3Asenha`, uma senha num parâmetro fora do
  `jdbc:`, como em `sqlserver://banco;password=senha`, um usuário com uma barra, como em `ldap://LOJA/ana:senha@`, um
  token sem `:`, nem uma senha que tem um `jdbc:` dentro dela. Também não olha o endereço da própria resposta, em que um
  navegador não grava uma senha com barra. Nesses casos, cada pedaço segue a regra da rota.
- **Duas linhas do `text` podem esconder uma diferença:** um item da lista que é o único com senha aparece como um lugar
  a menos na conta. O `jsonl` mostra todos.
- **Uma linha `page` do `jsonl` passa a ser também uma resposta,** e o `framework` ganha um valor que não é framework.
  Por isso a opção entra antes da primeira versão publicada.
- **Uma navegação longa quase sempre sai com 1 ou 2.** O token na resposta do login é apontado, e ali ele é esperado. Um
  CI que precise de mais lê o `jsonl`.
- **O arquivo é mais perigoso que a página.** Quem o recebe pode entrar na conta de quem gravou. Ele não entra no
  repositório ([ADR-0012](0012-client-and-real-test-data-never-enter-the-repository.md)), nem o de um app de `labs/`.
- **Uma página pode ser completada por uma resposta de outra visita.** Se a mesma página foi aberta duas vezes e só na
  segunda o dado veio, as duas contam como lidas. O dado da primeira, se era outro, ninguém viu.
- **A página de espera do Next.js e o componente do Livewire que carrega depois** continuam em parte, mesmo com a
  resposta no arquivo.

## Rever quando

Um navegador mudar o que grava no arquivo, ou a maioria das respostas de uma navegação comum vier num formato sem
leitor.
