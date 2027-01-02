# ADR-0020: Uma regra é uma lista de palavras ou de formas de valor, com exemplos que a provam

## Status

Aceito (2026-12-28). Emendado no mesmo dia: entram as regras que olham a forma do valor, com expressões regulares, e
está decidido quando a `version` sobe. No mesmo dia: uma regra pode olhar o nome da chave e a forma do valor juntos, e a
primeira é a da flag de administrador. Ainda no mesmo dia: o texto `undefined` também não conta numa regra de nome.
Emendado (2026-12-29): o número de um token é calado em quatro nomes. No mesmo dia: o identificador de uma chave é
calado em dois. Ainda no mesmo dia: entra a regra da chave privada, as expressões aceitam quebra de linha e tabulação, e
o rótulo de tela só cala uma regra de valor se o texto não tem algarismo. Por fim, no mesmo dia: entram
`manual_setup_key`, `plain_text_token`, `token_secret` e a regra do endereço que configura o segundo fator, e o endereço
de um segredo na AWS é calado. No fim do dia: um nome que o framework põe acima dos dados não faz deles texto de tela, e
um nome com `token_pointer`, que diz onde um token está numa resposta, é calado. Depois, no mesmo dia: o que um provedor
de login suporta, num nome com `values_supported` ou `types_supported`, é calado. Emendado (2026-12-30): três marcas
postas no lugar de um segredo retirado não contam numa regra de nome. No mesmo dia: as regras que só olham o valor
passam também pelo nome de cada chave. Ainda no mesmo dia: um nome com espaço ou com cara de e-mail não faz texto de
tela. Por fim, no mesmo dia: um dado na raiz de um JSON, sem nenhuma chave, também é achado. Depois, no mesmo dia: numa
navegação gravada, uma tradução e um formulário recusado contam como texto de tela. Emendado (2026-12-31): as regras
passam também pelo que está num texto que é um JSON. No mesmo dia: os parâmetros de uma busca no nome de uma chave não
fazem texto de tela nem desligam uma regra. Por fim, no mesmo dia: com `--show-values`, a saída diz se o dado está no
nome ou no valor. Depois, no mesmo dia: entram as chaves da Stripe, do GitHub e da AWS, e a URL com senha. Entra também
o CPF só com dígitos, numa chave de documento. Emendado (2027-01-01): uma anotação do OData no nome de uma chave não é
um e-mail. No mesmo dia: o teto dos caminhos acompanha o tamanho da página ou da resposta. Emendado (2027-01-02): entra
a conexão com a senha num parâmetro, e uma expressão só roda num texto que tem os sinais que ela exige. No mesmo dia: os
achados de uma página ou de uma resposta também têm um teto. Por fim, no mesmo dia: uma frase numa escrita que não
separa as palavras com espaço, como a japonesa, também é um rótulo de tela.

## Contexto

As regras dizem que chave não deveria estar numa página. O arquivo delas vai servir também a uma extensão de Burp, em
Java, e a templates Nuclei, em Go ([quem mais
usa](../contributing/extractors-and-rules.md#quem-mais-usa-o-arquivo-de-regras)). Mudar o formato depois quebra os três.

Dois erros são fáceis:

- **Procurar um pedaço do nome.** `desenha` tem `senha` no meio, e `password_reset_url` é um endereço.
- **Olhar só o nome.** `translations.login.password` vale "Senha", e `password` pode valer `null`.

### Os caminhos descartados

- **Uma expressão regular para o nome da chave.** Uma só, gerada para `password`, teve 1.013 caracteres para separar as
  palavras e as exceções, e Rust, Go e Java discordam no que `\d`, `\w` e `$` aceitam.
- **Uma lista de exceções em cada regra.** `url` e `at` se repetiriam em quase todas, e uma esquecida viraria ruído.
- **Cortar achados quando são muitos.** Quem lê teria de saber que a lista está incompleta, e uma conta à parte é fácil
  de não mostrar.
- **Um achado por lugar,** mesmo com duas regras. O resultado dependeria da ordem do arquivo, e uma regra nova
  esconderia outra.
- **Severidade em português no arquivo.** O Burp e o Nuclei usam os nomes em inglês.

## Decisão

### O arquivo

`rules/rules.yaml` vai dentro do binário. A biblioteca o lê com a `yaml_serde`.

| Campo | O que é |
| --- | --- |
| `version` | `1`. Um programa que não conhece o número recusa o arquivo |
| `interface_text` | Palavras de uma chave que guarda texto de tela, como `translations` |
| `unless_words` | Palavras que desligam as regras de nome de chave, como `url` |
| `id` | Letras minúsculas sem acento, algarismos e hífen, a começar por uma letra. Sai em cada achado |
| `severity` | `high`, `medium` ou `low` |
| `description` | Em português: o que é o dado, e quando o achado é esperado |
| `key_words` | Palavras em qualquer posição do nome da chave |
| `whole_keys` | A chave inteira, sem acento e sem contar maiúsculas. Separa `token` de `_token` |
| `value_patterns` | Expressões regulares da [forma do valor](#a-forma-de-um-valor) |
| `value_check` | Uma conta que o valor também precisa passar. Hoje só existe `cpf` |
| `examples` | Em `found`, o que a regra acha. Em `ignored`, o que ela deixa passar. São chaves numa regra de nome, valores numa regra de valor e pedaços de payload, como `is_admin: true`, numa que olha os dois |

- **Uma regra olha a chave, o valor ou os dois.** A de nome tem `key_words`, `whole_keys` ou os dois. A de valor tem
  `value_patterns`, e o `value_check` se precisar. A que tem nome e `value_patterns` só acha quando [os dois
  batem](#uma-regra-que-olha-a-chave-e-o-valor).
- Uma palavra é escrita em letras minúsculas sem acento e algarismos, e duas seguidas são ligadas por `_`.
- **Um arquivo com erro é recusado inteiro:** um campo desconhecido, um `id` repetido, uma palavra que nunca seria
  comparada, uma expressão fora do subconjunto ou um exemplo que não bate.
- **O nome simples, como `cpf`, é da regra que olha a chave.** A que olha o valor, sobre o mesmo assunto, ganha um
  sufixo: `cpf-value`.

### Como um nome é comparado

O nome é partido em palavras em tudo que não é letra nem número, antes de uma maiúscula que vem depois de uma minúscula,
antes da última maiúscula de uma sigla seguida de minúscula (`APIToken` é `API` e `Token`) e entre letra e número.
Letra, número e maiúscula são o que o Unicode diz.

Palavras seguidas são comparadas juntas: `api_token` acha `api_token`, `apiToken`, `APIToken` e `apitoken`.

Um nome com os parâmetros de uma busca, como `clientes({"lang":"pt"})`, é lido [com eles e sem
eles](#que-valor-conta-numa-regra-de-nome).

### A forma de um valor

- **O valor inteiro tem de casar com uma das expressões,** fora o espaço, a tabulação e a quebra de linha das pontas.
  "Fale com ana@loja.exemplo" não é achado.
- **Só um texto é comparado,** quando a regra não diz o nome da chave. Um número JSON não: um CPF que começa por zero já
  perdeu o zero, e completar com zeros faria de 1% dos horários um CPF.
- **As expressões usam um subconjunto que Rust, Go e Java leem igual.** Pode: texto em ASCII, `\` antes de pontuação
  (menos `<` e `>`), `\n`, `\r`, `\t`, `[...]`, `(?:...)`, `|`, `?`, `*`, `+` e `{n,m}` até 1000, sem zero à esquerda.
  Não pode: `^`, `$`, `.` sem barra, `\d`, `\w`, `\s`, `(?i)`, `[^...]`, `&&` e um grupo repetido, que estourou a pilha
  do Java num teste. `value_pattern.rs` recusa o que não está na lista.
- **Sozinho, o CPF só é achado com pontos e traço,** e se os dígitos verificadores batem. Um em cada cem números de 11
  dígitos passa na conta: numa página com 200 telefones, isso daria ao menos um falso em 87% dos sorteios.
- **`unless_words` não vale aqui:** uma palavra como `name` explica um nome, e não muda o que o valor é.
  `interface_text` só cala um texto sem algarismo, como um e-mail de exemplo num `placeholder`. O espaço não conta: uma
  chave privada tem espaço e não é um rótulo.
- **Uma chave privada é achada pelo começo, com 40 letras de base64 em seguida.** A última linha não é exigida, porque
  uma chave cortada ainda entrega uma parte. A quebra de linha pode ser de verdade, estar escrita como `\n` no texto,
  ter virado espaço ou ter sumido. O outro caminho era trocar toda quebra por espaço antes de comparar. Cada leitor
  teria de repetir esse passo, e um que não confere os exemplos deixaria de achar a chave sem ninguém notar. Em base64,
  o começo do PEM e o nome `PRIVATE KEY` bastam, seguidos de 100 letras: o molde de uma chave tem menos.
- **O segredo do segundo fator é achado no endereço `otpauth://`,** com 16 letras ou mais de base32 em `secret=`. É o
  tamanho que o Laravel Fortify [gera por
  padrão](https://github.com/laravel/fortify/blob/2b87fb46adb2d80a6aa89ccbf92e09baedf95832/src/Actions/EnableTwoFactorAuthentication.php#L41).
  A [RFC 4226](https://www.rfc-editor.org/rfc/rfc4226) pede 128 bits, que dão 26 letras, e exigir isso perderia o
  Fortify. O endereço conta também dentro do link de uma imagem de QR code, codificado ou não. Depois de `otpauth://`, a
  expressão aceita espaço, porque o nome da conta pode ter um. Por isso, um texto depois do endereço não atrapalha, se
  não tem acento, quebra de linha, tabulação nem um sinal como `<`, `[` ou `{`. Antes dele, o espaço não é aceito, e um
  texto como `Copie: ` esconde o endereço.
- **Uma chave de provedor é achada pelo prefixo que ele documenta,** com um tamanho mínimo, para um molde como
  `sk_live_YOUR_SECRET_KEY` não contar. Na Stripe e no GitHub não há máximo, porque ele muda: o GitHub pede suporte a
  tokens maiores desde 2021. Os mínimos da Stripe e do `github_pat_` são escolha do projeto: a documentação só diz o
  prefixo. O `ghs_` tem dois formatos, o de 40 caracteres e o de 2026, que é `ghs_`, o número do aplicativo e um JWT,
  com perto de 520.
- **Da Stripe, só contam a chave secreta e a restrita de produção,** também as de organização. A `pk_live_` é pública
  por definição, e a `sk_test_` não mexe em dinheiro de verdade.
- **Da chave de acesso da AWS, só o identificador tem forma própria,** com 20 caracteres exatos: sem isso, todo texto
  longo em maiúsculas que comece por `AKIA` ou `ASIA` casaria. O segredo são 40 letras sem prefixo, e só é achado pelo
  nome da chave, como `secretAccessKey`. O identificador é `low` porque sozinho só ajuda outro ataque, e vai ao
  navegador de propósito na resposta do Cognito e no formulário de envio direto ao S3.
- **Uma URL com a senha dentro é achada com qualquer esquema,** na forma `esquema://usuário:senha@host`, também com um
  prefixo, como `jdbc:mysql:loadbalance:`, sem o usuário e sem o host. A senha precisa ter uma letra ou um algarismo,
  para `***` não contar. Um `/` nela não é aceito: sem isso, `https://loja.exemplo:8080/@escopo/pacote` contaria. Um `?`
  e um `#` só contam depois de uma letra, porque uma porta só tem algarismos. `<`, `[` e `{` não são aceitos, porque são
  o começo de um molde, como `[YOUR-PASSWORD]`. Depois do host, só vem uma porta de até cinco algarismos: assim, a
  imagem `docker://nginx:1.25@sha256:...` não conta.
- **Uma conexão com a senha num parâmetro é achada pelo nome do parâmetro:** `password`, `passwd`, `pwd` ou `senha`, em
  maiúsculas ou minúsculas, com um `=` e um valor. Ele vem depois de um `?`, de um `&` ou de um `;`, ou abre o texto, se
  outro parâmetro vem em seguida. São as formas do [SQL
  Server](https://learn.microsoft.com/en-us/dotnet/api/microsoft.data.sqlclient.sqlconnection.connectionstring), do
  [MySQL](https://mysqlconnector.net/connection-options/), do
  [ODBC](https://learn.microsoft.com/en-us/sql/odbc/reference/syntax/sqldriverconnect-function) e do [PostgreSQL em
  Java](https://jdbc.postgresql.org/documentation/use/), lidas em 2027-01-01, e também a de um formulário, como
  `usuario=ana&senha=inventada`. `password=inventada` sozinho não conta, porque pode ser um pedaço de texto. O outro
  caminho era pedir também algo com cara de banco, como `Server=` ou `://`, e `/entrar?senha=inventada` passaria calado.
- **Num endereço, `pwd` não conta.** O link de uma reunião ou de uma gravação do
  [Zoom](https://developers.zoom.us/docs/api/meetings/) leva `?pwd=`, e uma agenda o mostra de propósito. Com `;`, ou
  abrindo o texto, ele é o nome do SQL Server e do ODBC.
- **O valor da senha precisa ter uma letra ou um algarismo,** e antes do primeiro não pode vir `*`, `<`, `[` nem `{`:
  `****` e `{password}` não contam. A exceção é uma conexão separada por `;`, em que o ODBC manda pôr entre chaves um
  valor com sinais: `{inven;tada}` conta, porque tem um dos sinais que pedem as chaves, e `{senha}` e `{0}`, que são
  moldes, não.
- **Uma expressão só roda num texto que tem os sinais que ela exige,** como o `=` na da conexão e o `@` na de e-mail. O
  `value_pattern.rs` tira esses sinais da própria expressão. Isso só poupa tempo e não muda o que é achado: outro leitor
  do arquivo não precisa fazer o mesmo.
- **As fontes dos formatos,** consultadas em 2026-12-28: [bcrypt](https://www.php.net/manual/en/function.crypt.php),
  [argon2](https://github.com/C2SP/C2SP/blob/fc7f312aff098ed080f3dd5a3da4fd820be17a2e/phc-strings.md),
  [JWT](https://www.rfc-editor.org/rfc/rfc7519),
  [e-mail](https://html.spec.whatwg.org/multipage/input.html#valid-e-mail-address) e a [conta do
  CPF](http://web.archive.org/web/20230114144555/http://www.receita.fazenda.gov.br/aplicacoes/atcta/cpf/funcoes.js). As
  da chave privada, em 2026-12-29: a [RFC 7468](https://www.rfc-editor.org/rfc/rfc7468), o
  [OpenSSL](https://docs.openssl.org/master/man1/openssl-format-options/), a [chave antiga com
  senha](https://docs.openssl.org/master/man3/PEM_read_bio_PrivateKey/), o
  [OpenSSH](https://github.com/openssh/openssh-portable/blob/V_10_0_P1/sshkey.c#L72) e o
  [PGP](https://www.rfc-editor.org/rfc/rfc9580). A do endereço do segundo fator, no mesmo dia: a [documentação do Google
  Authenticator](https://github.com/google/google-authenticator/wiki/Key-Uri-Format). As das chaves de provedor, em
  2026-12-31: a [Stripe](https://docs.stripe.com/keys), o GitHub, com [os
  prefixos](https://docs.github.com/en/authentication/keeping-your-account-and-data-secure/about-authentication-to-github#githubs-token-formats),
  [o tamanho](https://github.blog/changelog/2021-03-31-authentication-token-format-updates-are-generally-available/), [o
  alfabeto](https://github.blog/engineering/platform-security/behind-githubs-new-authentication-token-formats/) e [o
  `ghs_` novo](https://github.blog/changelog/2026-10-02-stateless-github-app-installation-tokens-rolled-out/), e a AWS,
  com [os prefixos](https://docs.aws.amazon.com/IAM/latest/UserGuide/reference_identifiers.html) e [um
  exemplo](https://docs.aws.amazon.com/IAM/latest/UserGuide/id_credentials_access-keys.html). As da URL com senha, no
  mesmo dia: a [RFC 3986](https://www.rfc-editor.org/rfc/rfc3986#section-3.2.1), o
  [PostgreSQL](https://www.postgresql.org/docs/current/libpq-connect.html#LIBPQ-CONNSTRING-URIS) e o
  [MySQL](https://dev.mysql.com/doc/connector-j/en/connector-j-reference-jdbc-url-format.html), para o `jdbc:`.

### O dado que é o nome da chave

Uma aplicação pode guardar os pedidos num objeto em que a chave é o e-mail do cliente, e então o e-mail só existe no
nome: `{"pedidos": {"ana@loja.exemplo": [1, 2]}}`. Uma página assim saía como limpa.

- **As regras que só olham o valor passam também pelo nome de cada chave,** com a mesma severidade. O caminho do achado
  é o da própria chave, e nele sai a posição no lugar do nome
  ([ADR-0019](0019-a-key-path-reads-like-code-and-no-two-places-share-one.md#decisão)). O `rules.yaml` não diz isso:
  outro programa que o leia precisa fazer o mesmo.
- **O nome inteiro tem de ter a forma,** como um valor. Ele é comparado como veio e também depois de desfeita uma vez a
  codificação de URL, porque `ana%40loja.exemplo` é um e-mail e o caminho já esconde esse nome. Só a forma decodificada
  não basta: em `otpauth://totp/Caf%C3%A9?secret=...`, o acento que aparece não cabe na expressão, que só aceita ASCII.
  O que se perde: um valor só é comparado como veio, e `ana%40loja.exemplo` num valor passa calado.
- **Uma anotação do OData não conta como parte do nome.** O OData, usado pelo Microsoft Graph e pelo Dynamics 365,
  escreve `pedidos@odata.count` ao lado de `pedidos`, e a `email-value` tomava o nome por um e-mail. As regras que só
  olham o valor comparam só o que vem antes do `@`, e, se isso não é um dado, o caminho mostra o nome inteiro. Conta
  como anotação uma lista fechada, com [a fonte de cada
  nome](../framework-sources.md#uma-anotação-do-odata-no-nome-de-uma-chave): 17 palavras, com `odata.` na frente ou sem
  ele, e quatro nomes do Dynamics. Antes do `@`, só um nome de variável: `ana.souza@odata.count` continua a ser um
  e-mail. Com um nome do Dynamics, vale também o da tabela na frente, como em `contato.situacao`. O outro caminho era
  aceitar qualquer palavra depois de `odata.`, e um e-mail como `ana@odata.exemplo` passaria calado. O que se perde:
  `ana@count` e `ana@odata.type`, que poderiam ser um usuário e um servidor, aparecem no caminho. Uma anotação fora da
  lista continua a ser acusada, como `empresa@com.exemplo.estilo`, que a aplicação cria, e `Preco@Core.Permissions`, do
  próprio OData.
- **As regras de nome e o texto de tela ainda leem a anotação.** Sem ela, `senha@odata.type`, que guarda o nome de um
  tipo, seria achado como uma senha. O que se perde: `access_token@odata.context`, que guarda um endereço, é achado à
  toa, e `secret@OData.Community.Display.V1.FormattedValue` passa calado, porque a regra pede o nome `secret` inteiro.
  Um nome como `messages@odata.context` não cala a senha debaixo dele.
- **O nome e o valor da mesma chave dão um achado só, para cada regra.** Dois sairiam em linhas iguais. O que se perde:
  sem `--show-values`, o achado não diz se o dado está no nome, no valor ou nos dois. Com ela, diz qual, e, se são os
  dois, só o valor sai
  ([ADR-0017](0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-formatos)).
- **`interface_text` cala um nome sem algarismo,** se a palavra está numa chave acima dele, sem um item de lista no
  meio. As palavras do próprio nome não contam para ele.
- **Os nomes que o extrator tira do conteúdo continuam de fora,** como os de `deferredProps`
  ([ADR-0018](0018-an-extractor-returns-every-payload-and-a-failed-read-is-never-silent.md#decisão)).

### Uma regra que olha a chave e o valor

`is_admin` só interessa quando está ligada, e as regras de nome ignoram `true` e 1. A regra `admin-flag` diz os nomes em
`whole_keys` e o valor em `value_patterns: ['true|1']`.

- **O valor que conta é o que casa com a expressão,** e a lista de valores das regras de nome não vale aqui. Um booleano
  ou um número é comparado como o JSON o escreve.
- **Nulo e objeto não contam,** e uma lista conta uma vez, na chave dela, se um item casa.
- **`unless_words` vale, porque a regra olha o nome.** `interface_text` só cala um texto sem algarismo: um `true` do
  JSON não é rótulo de tela.
- **Os exemplos são pedaços de payload, e quem os prova é a própria busca.** Assim o arquivo mostra também o valor que
  não é achado, como `is_admin: false`.

O outro caminho era um campo só para "vale com `true` ou 1". Ele pede menos código, e não serviria a uma regra como a do
CPF só com dígitos numa chave de documento.

O CPF só com dígitos usa a mesma forma, na regra `cpf-document`: o nome é de um documento, o valor tem 11 dígitos, em
texto ou em número, e os dois últimos batem na conta.

- **As palavras vêm da documentação pública de quem manda um CPF assim,** consultada em 2026-12-31: `document`
  ([VTEX](https://github.com/vtex/openapi-schemas), [Pagar.me](https://docs.pagar.me/reference/criar-cliente-1), [Melhor
  Envio](https://docs.melhorenvio.com.br/reference/exibir-informacoes-de-item-do-carrinho.md)), `documento`
  ([Bling](https://developer.bling.com.br/referencia), em `numeroDocumento`), `tax_id`
  ([PagBank](https://developer.pagbank.com.br/reference/criar-pedido) e o
  [DICT](https://www.bcb.gov.br/content/estabilidadefinanceira/pix/API-DICT.html) do Banco Central), `taxpayer_id`
  ([Zoop](https://docs.zoop.co/reference/post_v1-marketplaces-marketplace-id-buyers.md)), `registry_code`
  ([Vindi](https://app.vindi.com.br/api/v1/docs)), `identification`
  ([Nuvemshop](https://tiendanube.github.io/api-documentation/resources/customer) e [Open
  Finance](https://github.com/OpenBanking-Brasil/openapi)), `identity`
  ([Cielo](https://docs.cielo.com.br/ecommerce-cielo/reference/criar-pagamento-credito.md)) e `id_number` ([Stripe
  Identity](https://docs.stripe.com/api/identity/verification_sessions/object)). O login do
  [gov.br](https://acesso.gov.br/roteiro-tecnico/iniciarintegracao.html) devolve o CPF em `sub` e em
  `preferred_username`, que só contam como nome inteiro. Um nome que só uma API pública usa também entra, porque muitas
  lojas o repassam.
- **Os nomes genéricos ficam de fora,** como o `number` do Mercado Pago, o `codigo` do Portal da Transparência e a
  `chave` do Pix: neles cabe um telefone, um pedido ou um endereço. Por isso, um CPF dentro de um objeto, como
  `{"identification": {"number": "52998224725"}}`, passa calado.
- **O que se perde:** um número de 11 dígitos que não é um CPF é acusado à toa em 1% dos casos, medido com 200 mil
  números de cada tipo: o CUIT da Argentina, o RUC do Peru e um celular com DDD. Com o NIS, são 0,2%. Com a CNH, são 9%,
  porque as contas das duas se parecem, e ela também identifica uma pessoa. O falso cresce com a lista: com 200 números
  de boleto ou de título em `numeroDocumento`, sai ao menos um em 87% dos sorteios. Passam calados um CPF com só parte
  da pontuação, como `529982247-25`, e, num número em JSON, o que começa por zero, porque o zero some.

### Que valor conta numa regra de nome

- **Não contam:** nulo, `true`, `false`, 0 e 1, também escritos como texto; os textos `undefined`, `REDACTED`,
  `[REDACTED]` e `UkVEQUNURUQ=`; um texto sem letra nem algarismo diferente de zero; um texto com três `*` ou `•`
  seguidos; e um objeto, cujas chaves são olhadas uma a uma.
- **Uma lista conta uma vez,** na chave dela, se um item, mesmo numa lista dentro dela, for um texto ou um número que
  conta.
- **Um texto que é um JSON conta duas vezes:** como o texto que é e pelo que está dentro
  ([ADR-0018](0018-an-extractor-returns-every-payload-and-a-failed-read-is-never-silent.md#um-json-guardado-num-texto)).
  `{"password": "{\"password\": \"a1\"}"}` dá um achado em `password` e outro em `password.password`. Uma lista que está
  num texto conta na chave do texto. Se o texto é o item de outra lista, a lista de dentro só passa pelas regras que
  olham o valor, e conta no item. O `rules.yaml` não diz isso: outro programa que o leia precisa abrir os textos.
- **O `undefined` vem do superjson,** que guarda numa lista à parte o tipo do que o JSON não escreve. Um campo que a
  aplicação escondeu vai como `null`, e a lista diz `"user.password": ["undefined"]`. O outro caminho era pular a lista
  toda, em `_superjson` ou `meta.values`. Ele esconderia o vazamento de uma aplicação que use `meta.values` para os seus
  dados.
- **As três marcas ficam no lugar de um segredo que foi retirado antes da resposta.** `UkVEQUNURUQ=` é `REDACTED` em
  base64. O [código do emulador do
  Firebase](https://github.com/firebase/firebase-tools/blob/74c6c2f6ec3787652c1d4be0a75ec6c5a28f8923/src/emulator/auth/operations.ts#L2461-L2467)
  diz que o serviço de verdade manda isso em `passwordHash`. A API de provisionamento do Grafana devolve
  [`[REDACTED]`](https://github.com/grafana/grafana/blob/3a81c7b15481a6e8818711a8c54be86358aa5bf3/pkg/services/ngalert/provisioning/contactpoints.go#L133-L137)
  no lugar dos segredos dos pontos de contato, a não ser que o pedido seja pelo valor aberto. As duas foram lidas no
  código, e não testadas contra um servidor.
- **`REDACTED`, sem colchetes, entra pela contagem,** porque não foi achado um produto que o mande ao navegador. Em
  1.688 arquivos JSON públicos, lidos em 2026-12-29, ele apareceu em chaves de senha ou token de 49 repositórios, contra
  18 de `[REDACTED]`. `<redacted>` apareceu em 15, também sem um produto conhecido, e continua acusado. Um texto só de
  `x` apareceu em 93, e continua acusado porque pode ser a senha de verdade, como `hidden` e `masked`. Os arquivos
  vieram de buscas por essas marcas e por outras: os números comparam uma com a outra, e não dizem com que frequência
  elas aparecem num site.
- **A marca tem de ser o texto inteiro,** sem os espaços das pontas e sem diferenciar maiúsculas. O outro caminho era
  calar todo texto com `redacted` dentro, que esconderia a senha aberta em `fakeHash:salt=a1:password=redacted-1`, a
  forma que o emulador do Firebase devolve.
- **A lista do que não conta fica no código, e não no `rules.yaml`.** Outro programa que leia o arquivo precisa
  repeti-la.
- **Um rótulo de tela é calado com duas condições.** A chave, ou uma acima dela, tem uma palavra de `interface_text`,
  sem um item de lista no meio. E o valor tem espaço, não tem algarismo ou tem duas letras seguidas de uma escrita que
  não separa as palavras com espaço.
- **Bastam duas letras seguidas japonesas, chinesas, tailandesas, laosianas, birmanesas ou do khmer.** Nessas escritas,
  [o espaço não marca onde uma palavra acaba](https://www.unicode.org/reports/tr29/tr29-49.html), e uma frase como
  `パスワードは8文字以上にしてください。`, que pede uma senha de 8 caracteres ou mais, era tomada por uma senha. Em 2027-01-02, 22.154
  mensagens de quatro pacotes públicos foram postas debaixo de `errors.password`, com `password` no lugar de cada nome e
  8 no de cada número. Eram o `php.json` do
  [Laravel-Lang](https://github.com/Laravel-Lang/lang/tree/8d5af55156159255a8df79d7a6ff9179a184cef5/locales), os erros
  do [rails-i18n](https://github.com/svenfuchs/rails-i18n/tree/c874ad5186cd1d245ce9820c704967b4ecff60ef/rails/locale),
  dois módulos do [Django](https://github.com/django/django/tree/de3886e0126ca7eaec894471dce073b23ca791a0/django) em 8
  idiomas e nove idiomas do
  [Zod](https://github.com/colinhacks/zod/tree/5a99d217c8632356dc8eebb9ba9cfc2259fcc936/packages/zod/src/v4/locales).
  Antes, 161 eram achadas, e agora 40: datas, horas e nomes curtos, como `IPv4`, e nenhum erro de formulário. As 121 que
  saíram são em japonês ou em chinês, menos uma, em birmanês. As outras três escritas entram pelo que o Unicode diz
  delas.
- **O 2 é uma escolha.** Com três letras, voltariam 5 mensagens, e duas são erros de formulário, como `太長（最多8個字）`, que
  diz que um texto passou de 8 letras. Com uma, sairiam mais 17, todas datas ou horas, como `1月`, e uma senha com uma
  letra dessas, como `Senha1龯`, passaria calada. O que se perde com duas: debaixo de `errors` ou de `translations`, uma
  senha com algarismo e duas dessas letras seguidas passa calada, como já passava uma com espaço. Ficaram de fora o
  coreano, que separa as palavras e em que um texto curto como `8자까지` ainda é achado à toa, e as outras escritas sem
  espaço, como a tibetana e a javanesa. O `rules.yaml` não diz nada disso: outro programa que o leia precisa fazer o
  mesmo.
- **Um nome com espaço, ou com um `@` como o de um e-mail, não faz texto de tela,** mesmo com uma dessas palavras. Em
  `{"Ana Lang": {"password": "flamengo"}}`, o `lang` é de um sobrenome, e a senha passava calada. O nome é olhado sem o
  espaço das pontas e depois de desfeita uma vez a codificação de URL, e o `@` é o dos [sinais do
  ADR-0019](0019-a-key-path-reads-like-code-and-no-two-places-share-one.md#decisão), aqui sem descontar a anotação do
  OData. Debaixo de `translations`, sem um item de lista no meio, um nome assim continua dentro do texto de tela. O
  outro caminho para o nome de pessoa era deixar como estava. Um achado falso a pessoa confere e descarta, e uma senha
  calada ninguém vê. O `rules.yaml` não diz isso: outro programa que o leia precisa fazer o mesmo.
- **Num nome com parâmetros, a palavra de tela tem de vir antes deles.** O Apollo Client, o Relay e outras bibliotecas
  guardam cada consulta num nome como `clientes({"lang":"pt"})`, e o SWR, num endereço como `/api/clientes?locale=pt`
  ([quem escreve](../framework-sources.md#um-parâmetro-no-nome-de-uma-chave)). O `lang` ali é um argumento, e a senha
  debaixo dele passava calada. `messages({"lang":"pt"})` continua a ser texto de tela, pelo nome da consulta, menos se
  um argumento tem espaço ou um e-mail.
- **Uma regra que olha o nome passa por ele com os parâmetros e sem.** Em `password({"type":"hash"})`, o `type` é uma
  das `unless_words`, e o valor passava calado. Basta uma das duas leituras casar. O outro caminho era ler só o que vem
  antes. Ele perderia um achado: `entrar({"senha":"a1"})`, com um texto como valor, tem o segredo no próprio nome. Os
  exemplos do arquivo de regras são lidos do mesmo jeito.
- **Os parâmetros começam** no `?` que tem algo depois ou no primeiro `(`, `{`, `[`, `@`, `#` ou aspa de um nome com
  argumentos, o que vier antes. O `:` logo antes deles sai junto: de `Cliente:{"placa":"ABC1D23"}` fica `Cliente`. Um
  nome tem argumentos se a primeira aspa dupla vem logo depois de `(`, `{`, `[`, `:`, `,`, `@` ou `$`, se depois do
  primeiro `(` há uma palavra e `:`, se tem um `({})`, que o Apollo 3 escreve quando nenhuma variável foi passada, ou se
  é uma lista ou um objeto do SWR: começa por `@`, ou por `#` e tem um `:`, com ou sem `$inf$` na frente, e acaba em
  vírgula. O que vem depois de um espaço não conta, por causa de uma frase como `Esqueceu a senha? Clique aqui`, menos
  numa lista ou num objeto do SWR e no `?` de um nome que começa por `/`, `http://` ou `https://`, com ou sem `$inf$` na
  frente. Em 2026-12-31, nenhum dos 53.870 nomes públicos de contratos de API, traduções e tabelas tinha parâmetros por
  essa regra. O `rules.yaml` não diz nada disso: outro programa que o leia precisa fazer o mesmo.
- **Os outros sinais de que um nome é um dado não contam aqui.** Eles tomam por dado nomes que são mesmo de tradução,
  como `defaultI18nKey`, um campo da API da Okta, ou um pacote com um número, como `translations-1735516800`. O que se
  perde: o que está debaixo de um identificador com uma palavra de tela, como `cliente_1234567_lang`, ainda passa
  calado.
- **Um nome do framework acima dos dados não conta como tela.** O `error` e o `_errors` do topo do Nuxt guardam o corpo
  que uma API devolveu, e um e-mail nele passaria calado. O extrator diz onde os dados começam
  ([ADR-0018](0018-an-extractor-returns-every-payload-and-a-failed-read-is-never-silent.md#decisão)). Um `errors` da
  aplicação, dentro deles, continua sendo tela.
- **Uma tradução e um formulário recusado contam como tela sem nenhuma palavra de `interface_text`,** numa resposta de
  uma navegação gravada
  ([ADR-0022](0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#o-que-é-examinado)). Sem
  isso, os dois davam um `high` falso. Na tradução, o corpo só tem textos, o endereço é como `/locales/pt.json`, e tudo
  conta. Numa resposta 400 ou 422, conta o valor de cada chave da raiz, em texto ou numa lista de textos, como em
  `{"password": ["Este campo é obrigatório."]}`, e também toda lista só de textos debaixo de uma chave, em qualquer
  nível. O que se perde: ali, um valor que parece um rótulo passa calado, como a senha `flamengo`. As condições e o que
  ainda sai à toa estão em [fontes](../framework-sources.md#um-texto-de-tela-numa-resposta). O `rules.yaml` não diz
  isso: outro programa que o leia precisa fazer o mesmo.

### A severidade

`high` abre uma conta ou um sistema. `medium` identifica uma pessoa ou tem um efeito que o nome não diz. `low` só ajuda
outro ataque.

### Os achados

- **Duas regras no mesmo lugar dão dois achados,** como `password` e `password-hash-value` num hash, ou `access-token` e
  `secret` em `access_token_secret`.
- **Uma lista dá um achado por regra,** na chave dela.
- **Um dado na raiz de um JSON, sem nenhuma chave, também é achado,** como num JSON que é só um JWT entre aspas ou uma
  lista de e-mails. Nenhuma página lida hoje tem essa forma, e uma resposta de uma navegação gravada pode ter. Só as
  regras que não pedem o nome da chave valem ali. Os textos soltos numa lista na raiz dão um achado por regra, com o
  [caminho vazio](0019-a-key-path-reads-like-code-and-no-two-places-share-one.md#decisão), e o que está num objeto
  dentro dela tem o achado dele, como em `[2].email`. O `rules.yaml` não diz isso: outro programa que o leia precisa
  fazer o mesmo.
- **Uma página ou uma resposta dá até um achado para cada 2 bytes do tamanho dela.** Passando disso, só saem os
  primeiros, e ela conta como [examinada em
  parte](0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-códigos-de-saída). Só uma
  lista do Nuxt chega lá: nela, um texto é escrito uma vez e citado quantas vezes o site quiser, como valor ou como nome
  de chave em muitos `Map`, e cada citação pode dar os mesmos achados de novo. Num JSON comum, a forma mais densa que
  foi montada dá um achado a cada 4,3 bytes. Um script montado para dois frameworks lerem dá um a cada 2,2.
- **O teto dos achados existe por causa do disco.** Cada achado é uma linha do `jsonl`, com o endereço da resposta. Um
  arquivo HAR de 14 KB, com uma lista feita para isso, escrevia 141 MiB, e escreve 6. Três de 1 MiB escreviam de 1,4 a
  mais de 2 GiB, e escrevem de 441 a 511 MiB. O pior que foi montado para o teto novo escreve 571, e 604 com
  `--show-values`. O 2 é uma escolha: com um achado por byte, por conta, ele passaria de 1 GiB.
- **O que se perde com ele:** numa página comum que repete muito um texto cheio de dados, faltam achados. Num exemplo
  inventado, quarenta linhas curtas que citam o mesmo texto com dez contatos dão 1.200 achados, e saem 982. Os que
  faltam podem ser os mesmos dados em outras linhas, ou um dado que só estava no fim. Um site hostil pode pôr muitos
  achados `medium` na frente de um `high`. O aviso de que a página saiu em parte é o que diz isso.
- **Três outros caminhos para esse teto foram descartados.** Um limite menor para os [textos
  abertos](0018-an-extractor-returns-every-payload-and-a-failed-read-is-never-silent.md#um-json-guardado-num-texto),
  proporcional à página, deixaria sem ler itens comuns que repetem um JSON de 1 KB, e não pega os nomes que muitos `Map`
  citam. Não abrir de novo um texto igual calaria o segundo lugar de um dado em qualquer página, e também não pega esses
  nomes. E um teto para o arquivo HAR inteiro teria o defeito do teto dos caminhos, abaixo.
- **O caminho de um achado pode faltar:** quando os nomes nele passam de 10 KiB, ou quando os caminhos da página ou da
  resposta, somando os payloads, já chegaram a 10 vezes o tamanho dela ou a 10 MiB, o que vier antes. O achado sai com a
  regra, e com o caminho ausente.
- **O teto dos caminhos acompanha o tamanho de cada página ou resposta.** Com 10 MiB para todas, um arquivo HAR de 1
  MiB, com 30 respostas pequenas, fazia o `jsonl` escrever 302 MiB. Um teto fixo para o arquivo inteiro foi descartado:
  ele teria de deixar passar os 53 MB de caminhos de uma navegação comum de 505 MiB, e um site hostil o gastaria no
  lugar dos outros sites da gravação. O 10 é uma escolha. Em 112 navegações, feitas com exemplos públicos de APIs ou
  gravadas de um servidor local, os caminhos somaram até 0,55 vez a resposta. Nas inventadas, só de dados e a 10 ou 11
  nomes de profundidade, de 4,5 a 7,3 vezes. O teto dos valores, com `--show-values`, segue a mesma conta. Os dois só
  tiram o caminho ou o valor, e o achado sai.

## Consequências

- Os exemplos valem para os três projetos: quem escreve outro leitor sabe se ele compara igual.
- **O Nuclei perde precisão.** Um template não separa palavras nem olha as chaves de cima, então acusaria a mais.
- **Um nome colado só é achado se está na lista:** `novasenha` sim, `senhausuario` e `CPFcliente` não. O plural também
  não: `access_tokens` passa.
- **Uma palavra de `unless_words` cala alguns dados de verdade,** como `import_url_password`, um `totp_secret_uri` que
  não seja um endereço `otpauth://` e um `api_token_id` em que a aplicação guarde o próprio token, a não ser que uma
  regra que olha o valor conheça a forma dele.
- **O número de um token só é calado em quatro nomes:** `api_token_id`, `personal_access_token_id`, `refresh_token_id` e
  `reset_token_id`. O outro caminho era a palavra `token_id`, que cala todos. Em 2026-12-29, 699 trechos de arquivos
  públicos do GitHub, de código e de documentação, foram lidos um a um. Eles vêm dos 60 primeiros arquivos da busca de
  cada nome, e 253 não dizem o que o campo guarda. Com `api_token_id`, `refresh_token_id` e `password_reset_token_id`, o
  campo é o próprio token em 3 de 260. Com `access_token_id`, `auth_token_id`, `session_token_id` e `user_token_id`, em
  18 de 439. O LoopBack manda o `accessTokenId` no [cabeçalho de
  autenticação](https://github.com/strongloop/loopback-sdk-angular/blob/efa8f377de45b195df02298e9e0e5c13c37954be/lib/services.template.ejs#L394-L395).
  O `personal_access_token_id` quase não aparece na amostra. Ele entra porque se refere à tabela
  `personal_access_tokens` do Laravel Sanctum, em que o `id` é [o número da
  linha](https://github.com/laravel/sanctum/blob/831c8bc41f91ede68982f28d9aa23084db9a7a4b/database/migrations/2019_12_14_000001_create_personal_access_tokens_table.php#L15).
- **O identificador de uma chave só é calado em dois nomes:** `private_key_id`, que o Google põe ao lado de
  `private_key` para [dizer qual é a
  chave](https://github.com/googleapis/google-auth-library-python/blob/2ea24b03436765fa3cf279ce148482ff6332136b/google/auth/crypt/base.py#L74-L111),
  e `encryption_key_id`. Numa leitura igual à do token, no mesmo dia, nenhum de 113 trechos com esses nomes mostra a
  própria chave, e 31 não dizem o que o campo guarda. Os 53 de `private_key_id` são todos de documentação. Um nome como
  `SSH_PRIVATE_KEY_ID_RSA`, em que `id_rsa` é o arquivo da chave, também é calado, e a chave ali só é achada pela forma:
  a busca do GitHub deu 29 arquivos com nomes assim, contra 187 mil com `private_key_id`. A palavra `key_id` calaria
  também `secret_key_id` e `secret_access_key_id`, em que o campo é o segredo em 18 de 57 trechos e em 28 de 63.
- **O segredo do segundo fator é achado em `manual_setup_key`, e não em `setup_key`.** O nome vem do kit inicial do
  Laravel com Livewire. Numa leitura igual à do token, no mesmo dia, 65 de 229 trechos com `setup_key` ou `setupKey`
  guardam um segredo, e só 4 são do segundo fator. A maior parte dos outros 61 registra uma máquina numa rede ou cria o
  primeiro administrador, e para eles a descrição da regra estaria errada. Outros 122 trechos guardam outra coisa, como
  `setup_key: "A"` numa lista de produtos, e 42 não dizem. Com `manual_setup_key`, são 44 de 81, todos do segundo fator:
  20 guardam outra coisa, e 17 não dizem.
- **O endereço de um segredo na AWS é calado,** se o nome traz `secret_arn`: `tokenSecretArn` diz onde o segredo está, e
  não o que ele é. A palavra vale para todas as regras de nome, e cala também `client_secret_arn` e
  `db_password_secret_arn`.
- **O lugar de um token numa resposta é calado,** se o nome traz `token_pointer`. No provedor `local`, o módulo
  `@sidebase/nuxt-auth` põe a opção
  [`signInResponseRefreshTokenPointer`](https://github.com/sidebase/nuxt-auth/blob/v1.5.0/src/module.ts#L81), com o
  valor `/refreshToken`, na configuração pública do Nuxt, que vai em toda página. Em 2026-12-29, oito buscas no GitHub
  deram 719 arquivos públicos, até 100 por busca. Em 130 deles, o trecho que a busca devolve tem um nome que as regras
  achavam e a palavra cala. Em 83, ele traz também o valor: um caminho, como `/refresh_token`, ou um texto vazio, e
  nenhum token. O outro caminho era a palavra `pointer`, que calaria também um nome em que ela vem antes do segredo,
  como `pointer_client_secret`, caso que a busca não mediu. O que se perde: um token numa chave assim só é achado se uma
  regra que olha o valor conhecer a forma dele.
- **O que um provedor de login suporta é calado,** se o nome traz `values_supported` ou `types_supported`. O documento
  público do [OpenID Connect](https://openid.net/specs/openid-connect-discovery-1_0.html#ProviderMetadata) tem de trazer
  `id_token_signing_alg_values_supported`, com uma lista de algoritmos. A segunda palavra cala
  `id_token_types_supported`, da [extensão em que a própria pessoa é o
  provedor](https://openid.net/specs/openid-connect-self-issued-v2-1_0.html). Em 2026-12-29, 309 desses documentos,
  guardados em repositórios públicos, deram 495 achados, e com as duas palavras dão 5. O outro caminho era a palavra
  `supported`, que dá os mesmos 5 e calaria também um nome em que ela vem antes do segredo, como
  `supportedLoginPassword`. O que se perde: um segredo numa chave assim só é achado se uma regra conhecer a forma do
  valor.
- **Passam calados nas regras de nome** as senhas `0000`, `undefined` e as iguais a uma das três marcas, uma senha com
  `***` no meio, `password: {"hash": "..."}` e, debaixo de `translations` ou `errors`, uma senha só de letras ou com
  espaço. O mesmo vale debaixo de um nome de pessoa ou de usuário que tenha uma palavra de tela e nenhum espaço, como
  `ana_lang`, e debaixo de um parâmetro que o programa não reconhece, como o de `clientes('lang')` ou o de
  `%2Fapi%2Fclientes%3Fpage%3D1%26lang%3Dpt`. Uma senha escrita num argumento, como a que o Relay guarda em
  `entrar(senha:"a1")`, passa se o valor da chave é um objeto ou se outro argumento explica o nome, como um `name`.
  Também passa o segredo do segundo fator em `setupKey`, em `totp_setup_key` ou no desenho do QR code, como `qrCodeSvg`.
- **A flag da própria conta é achada.** Quem testa com conta de administrador a vê em toda página que manda a conta. Uma
  regra que só olhasse dentro de listas a calaria, e calaria também a do perfil de outra pessoa. O ruído é pequeno: em
  278 arquivos `HandleInertiaRequests.php` públicos e diferentes, que citam `admin` e dizem o que vai em toda página do
  Inertia, 110 têm um dos onze nomes, e só 13 deles não mandam também o e-mail ou o usuário inteiro. A leitura foi por
  expressão regular, em 2026-12-28.
- **Passam calados na regra da flag** `admin` sozinho, que no GitHub e no Gitea é a permissão sobre um repositório,
  `site_admin`, que é um nome do GitHub, `role: "admin"`, e um valor como `"sim"`, `"True"` ou 2. Procurar `admin` em
  qualquer nome acusaria uma tela, como `isAdminRoute`, e uma configuração, como `show_in_admin_bar`, do WordPress.
- **O e-mail da própria conta é achado.** O kit do Laravel manda a conta logada em toda página, então toda página com
  login de um app feito com ele sai com o código 1.
- **Abrir os textos traz pouco ruído em contratos de API.** Em 8.687 exemplos públicos, de 17 conjuntos, 275 textos eram
  um JSON, e saíram 5 achados novos, sobre 1.294: três são dados como os que a regra procura, e dois, um `Token` de
  estorno que pode não abrir nada. Dos exemplos, 339 são eventos, e não respostas, e 2.179 foram montados com o exemplo
  de cada campo. Em textos que são conteúdo, há mais: 27 e-mails de contato em 575 exemplos de JSON-LD, e 5 `high`
  falsos em 1.086 esquemas do SchemaStore. Medido em 2026-12-31. Nenhum desses é a página de uma aplicação.
- **Passam calados nas regras de valor** o CPF só com dígitos fora de uma chave de documento, como no Mercado Pago, um
  token depois de `Bearer`, "Nome <email>", um hash com prefixo, como os do Django e o `{bcrypt}` do Spring, um e-mail
  sem algarismo debaixo de `errors`, e uma chave privada com texto antes ou depois, sem a primeira linha, no formato do
  PuTTY ou do PGP com um cabeçalho, como `Version`. Em base64 quebrado em linhas, também passa a que tem a quebra no
  meio de `PRIVATE KEY`. Do segundo fator, passam o endereço com menos de 16 letras no segredo, o que tem um acento sem
  codificar, no nome da conta ou num texto depois dele, porque as expressões só aceitam ASCII, o codificado duas vezes e
  o `otpauth-migration`, com que o Google Authenticator exporta contas: em 76 trechos públicos com ele, nenhum mostra um
  servidor que o ponha numa página. Das chaves de provedor, passam a `sk_test_` da Stripe, a chave no meio de um texto,
  as de outros provedores, os prefixos `ABIA` e `ACCA` e um identificador com mais de 20 caracteres, da AWS, e um `ghu_`
  que ganhe o formato novo do `ghs_`. São acusados à toa um molde só de letras, como a chave seguida de muitos `x`, o
  identificador de exemplo da documentação da AWS e um texto de 20 letras maiúsculas que comece por `ASIA`, como o nome
  de uma região sem espaços. De uma conexão, passam a do Oracle na forma `loja/senha@banco` e a do Go sem `://`, a que
  separa os parâmetros por espaço, como `host=banco password=senha`, do PostgreSQL, por vírgula ou por parênteses, a que
  tem um acento, uma quebra de linha ou uma tabulação, a senha com espaço, a que começa por `&`, `=`, `>`, `]` ou `}`, a
  que vem depois de um `:`, como em `jdbc:db2://banco/loja:password=senha`, a que está num endereço seguido de um texto,
  o `?pwd=` e um segredo com outro nome, como o `AccountKey=` do Azure. De uma URL, passam a com um token no lugar do
  usuário, como `https://token@host`, e a senha com espaço, acento, aspas, `/`, `<`, `[`, `{` ou uma barra invertida sem
  codificar. São acusados à toa um exemplo de documentação, como `postgres://user:password@localhost/app`, uma URL ou
  uma conexão com `REDACTED` ou `xxxxx` no lugar da senha, um endereço como `?password=false`, um molde sem chaves, como
  `:password`, `%s` ou `$SENHA`, e um código em JavaScript numa linha só, com `;password=`.
- **O Nuclei lê o HTML cru,** em que o PHP escreve `/` como `\/`. Mais da metade dos hashes bcrypt tem uma barra e não
  casaria, nem um endereço `otpauth://`.
- A `regex-lite` é mais lenta que a `regex` e pesa 80 KB no binário, contra mais de 1 MB. Na versão compilada com
  `--release`, uma página com um valor só, de 10 MiB, feito para isso, levou até 4 segundos. Em 2027-01-02, com a regra
  da conexão, uma página assim cheia de `pwd=` foi de 0,5 para 4,0 segundos.
- **Em Java, a expressão do segundo fator precisa de um limite de tamanho.** Quando o texto não casa, o Java tenta de
  novo a partir de cada `otpauth` e de cada `secret=`, e o tempo cresce umas oito vezes quando o texto dobra: 4 segundos
  com 15 KB e 33 com 30 KB, num texto hostil. A da URL com senha tem o mesmo problema, menor: até 2,4 segundos com 20 KB
  e 6,6 com 40 KB, entre dez textos feitos para isso. A da conexão também: no Python, que volta atrás como o Java, um
  texto hostil de 40 KB levou 4,8 segundos. A `regex-lite` e o Go não têm isso.
- **Um nome de chave que só tem o dado no meio não dá achado,** como `pedidos de ana@loja.exemplo`, nem um CPF só com
  dígitos, pelo mesmo motivo que num valor. O caminho esconde os dois, e uma página em que não haja mais nada sai com 0.
- **Uma página com mil clientes debaixo do e-mail de cada um tem mil achados a mais,** um por cliente. Uma estrutura que
  repete a chave repete o achado: no Nuxt, a chave de um `useAsyncData` está em `data` e em `_errors`, e um e-mail nela
  dá dois.
- **Um nome de chave comum quase nunca tem a forma de um dado.** Em 2026-12-30, de 53.870 nomes públicos, de contratos de
  API, traduções e tabelas, um deu achado: um e-mail de exemplo numa tradução. Não foi medido com que frequência um site
  usa um dado como nome de chave.
- **Uma página feita de nomes fica mais lenta.** No mesmo dia, com 10 MiB, uma de 883 mil chaves curtas levou 2,7
  segundos, contra 1,5 antes. Uma com um nome só, feito para gastar tempo, levou 6,2, contra 2,1. Com um `%` nesse nome,
  que faz ele ser comparado duas vezes, foram 9,9. A máquina tinha outros programas rodando. O tempo cresce na proporção
  do tamanho da página.
- **Com o superjson, um campo de tipo `bigint` ou `Date` dá dois achados:** no lugar dele e na lista de tipos.
- **Um rótulo debaixo de uma chave que é uma frase é acusado à toa,** se nenhuma chave acima dela é de tela ou se há um
  item de lista entre as duas. É o caso de `{"Error messages": {"password": "Senha"}}` e de `{"Password error": "Senha
  errada"}`. O mesmo vale para uma chave de cache com um espaço num argumento, como `translations({"ns":"login form"})`,
  e para um nome com um idioma ou uma versão depois do `@`, como `messages@pt` e `i18n@9.2.2`. Vale ainda para uma
  consulta que só no argumento diz ser de tradução, como `conteudo({"tipo":"labels"})`, e para uma lista do SWR ou do
  Pinia Colada, como `["messages",{"lang":"pt"}]`, em que nada vem antes dos parâmetros. No Relay, vale para o registro
  de um campo debaixo de uma consulta, como `client:root:pagina(idioma:"pt"):labels`. Em 2026-12-30, de 53.870 nomes de
  chave públicos, 2.109 tinham uma palavra de `interface_text`. Desses, 19 tinham também um espaço: são frases de dois
  arquivos de tradução, e nenhuma tem uma palavra de senha, token, segredo ou CPF. Nenhum tinha um `@` como o de um
  e-mail.
- **São acusados à toa** um `access_token_id` ou um `api_token_ids` que só tem números, um `secret_key_id` que só diz
  qual é a chave, um `password_arn` ou um `private_key_arn` que só traz o endereço, um `tokenSecret` que só traz o nome
  de um segredo guardado em outro lugar, um `id_token_signing_alg`, um `id_token_signed_response_alg`, um
  `id_token_encrypted_response_alg` ou um `id_token_encrypted_response_enc`, que só trazem o nome de um algoritmo, a
  tela que mostra o token recém-criado, a chave `anon` do Supabase, que é um JWT público, o e-mail de contato do site,
  um nome de arquivo como `logo@2x.png`, um molde de chave privada com 40 letras seguidas no lugar dela, contando a
  barra e o `n` de uma quebra escrita como `\n`, um endereço `otpauth://` de exemplo com 16 letras seguidas no lugar do
  segredo, `"N/A"`, as marcas `<redacted>`, `[FILTERED]`, `**MetabasePass**`, do Metabase, e dez letras `X`, do
  Superset, uma palavra que pode ser a senha, como `hidden`, a tela de nova senha do Laravel Breeze, que manda `token`,
  e a de pagamento da Stripe, que manda `client_secret`.
- `api_key` ainda não tem regra, e espera uma issue: ela pode ser pública, como a do Firebase.
- A `yaml_serde` e a `libyaml-rs`, que ela usa, têm código `unsafe`. Elas só leem o arquivo de regras, nunca a página.
- **Nada foi medido em páginas reais.** As regras de valor foram medidas em 2026-12-28 em 493 mil textos públicos: os
  exemplos das especificações de API da Stripe, do GitHub, do GitLab, do Kubernetes, do Supabase Auth e do Pix,
  respostas da API pública do GitHub, dados fictícios e traduções de projetos abertos. Saíram 2.880 e-mails, um JWT de
  exemplo e nenhum hash nem CPF. As palavras vêm da documentação pública do Laravel, do Django, da Stripe, do Supabase,
  da Mux e da AWS, da especificação do OpenID Connect, do código do `@sidebase/nuxt-auth`, de contratos públicos de API,
  da lista de parâmetros do `wordlists-pt-br` e de conhecimento geral. Os dois tetos são uma escolha. A regra da chave
  privada entrou depois dessa medição. Em 2026-12-29, ela foi testada com 106 chaves geradas pelo `openssl`, pelo
  `ssh-keygen` e pelo `gpg`, cada uma escrita de 14 jeitos, e com 21 textos parecidos: achou 101. As outras cinco têm
  texto em volta da chave: quatro antes e uma depois. Em base64, achou 102. Nenhum dos parecidos foi achado. As duas
  expressões dela deram o mesmo resultado em Rust, Go e Java, com 882 valores. A regra do segundo fator também entrou
  depois da medição. Em 2026-12-29, ela achou 19 de 21 jeitos de escrever o endereço e, de 12 textos parecidos, acusou
  um molde com 16 letras `X`. A expressão dela deu o mesmo resultado em Rust, Go e Java, com 581 valores tirados de
  código público ou montados.
- **Um campo novo recusa o arquivo num programa antigo,** mesmo um opcional. Depois da primeira versão publicada, cada
  campo novo sobe a `version`, e também cada construção nova que as expressões aceitem: um programa antigo recusaria o
  arquivo do mesmo jeito. Antes dela, a `version` continua `1`, porque ninguém tem um programa antigo.
- **As expressões das chaves de provedor e da URL com senha** deram o mesmo resultado em Rust, Go e Java com 7.778
  valores, montados a partir de exemplos inventados, em 2026-12-31. As da conexão só foram comparadas em Rust e em
  Python, com 30 mil valores, em 2027-01-02.
- Com letras raras do Unicode, um leitor em Go ou em Java pode comparar diferente.

## Rever quando

A extensão de Burp ou os templates Nuclei começarem e o formato não servir a um deles, ou quem usa a ferramenta relatar
que uma palavra da lista mais atrapalha que ajuda.
