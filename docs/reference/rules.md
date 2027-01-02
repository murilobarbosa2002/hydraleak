# Regras

O que uma regra olha, como conferir um achado e o arquivo de regras. Umas regras olham o nome da chave, outras, a forma
do valor, e algumas, os dois. O que cada situação quer dizer está no [índice](README.md#o-que-cada-situação-quer-dizer).

Quem vai escrever uma regra para o projeto lê
[extratores e regras](../contributing/extractors-and-rules.md#como-entra-uma-regra).

## O que é uma regra

**Situação:** Existe ([ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md)).

Uma regra diz que nome de chave, que forma de valor, ou que nome com que valor, não deveria estar numa página nem na
resposta de uma API. As mesmas regras valem para todos os frameworks e para o JSON de um arquivo HAR. Na página de [como
funciona](how-it-works.md#um-exemplo):

| A regra olha | O que ela acha no exemplo | O que ela não sabe |
| --- | --- | --- |
| O nome da chave | `"password": "$2b$10$exemplo"` | Se o valor é mesmo uma senha. Fora de uma chave como `translations`, um rótulo que vale "Senha" também é achado |
| O valor | `"document": "529.982.247-25"` | Se o número é o CPF de alguém. Sem os pontos e o traço, ele só é achado numa chave de documento ou com `cpf` no nome, porque um em cada cem números de 11 dígitos passa na conta |
| Os dois | Nada, porque a página não tem uma flag. Com `"is_admin": true`, ela seria achada, e com `"document": "52998224725"`, o CPF | De quem é a conta. A da própria conta também é achada |

## As regras de hoje

**Situação:** Existe ([ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md)).

| Regra | Severidade | O que ela acha | Quando é esperado |
| --- | --- | --- | --- |
| `password` | `high` | Senha, ou o hash dela: `password`, `senhaAntiga`, `passwordHash` | Nunca |
| `access-token` | `high` | Um token que entra no lugar da pessoa: `remember_token`, `accessToken`, `plainTextToken` | Na resposta do login, quando o próprio JavaScript da página usa o token para chamar a API, e na tela que mostra o token recém-criado a quem o criou |
| `token` | `medium` | Uma chave chamada só `token` ou `jwt` | Na resposta do login, e num formulário, como o de nova senha do Laravel Breeze |
| `secret` | `high` | Segredo de servidor, chave privada ou a metade secreta de um token em duas partes: `client_secret`, `private_key`, `tokenSecret`. Também uma chave chamada só `secret`, e não `user_secret` | O `client_secret` de um pagamento da Stripe |
| `two-factor` | `high` | Segredo ou código de recuperação do segundo fator: `two_factor_secret`, `manualSetupKey`, `recovery_codes` | Na tela em que a pessoa ativa o segundo fator |
| `cpf` | `medium` | Uma chave com `cpf` no nome | O da própria conta, na página de perfil |
| `cpf-document` | `medium` | Um CPF só com dígitos numa chave de documento: `document`, `numeroDocumento`, `tax_id`, `taxpayer_id`, `registry_code`, `identification`, `identity`, `id_number`, ou `sub` e `preferred_username`, do login do gov.br. O número tem de estar na própria chave, e não num objeto dentro dela | O da própria conta, na página de perfil. Um em cada cem números de 11 dígitos também passa na conta, e perto de uma em cada onze CNHs |
| `admin-flag` | `low` | Uma flag de administrador ligada: `is_admin`, `isSuperuser` ou `super_admin` com `true` ou 1 | A da própria conta, que a tela usa para mostrar o menu. Também um filtro da tela, ou um papel do sistema |
| `password-hash-value` | `high` | Um valor que é um hash bcrypt ou argon2 | Nunca |
| `private-key-value` | `high` | Um valor que é uma chave privada no formato PEM, inteira ou cortada no fim, com a primeira linha e ao menos 40 letras dela. Também em base64, com ao menos 100 letras depois do nome `PRIVATE KEY`, perto de 70 letras da chave | Nunca |
| `two-factor-value` | `high` | Um endereço `otpauth://` com o segredo do segundo fator, de ao menos 16 letras. Também dentro do link de uma imagem de QR code | Na tela em que a pessoa ativa o segundo fator |
| `stripe-key-value` | `high` | Uma chave secreta ou restrita da Stripe, de produção: `sk_live_`, `rk_live_` ou `sk_org_live_`. A `pk_live_` é pública, e a `sk_test_` não conta | Nunca |
| `github-token-value` | `high` | Um token do GitHub: `ghp_`, `github_pat_`, `gho_`, `ghu_`, `ghs_` ou `ghr_` | Nunca |
| `aws-key-id-value` | `low` | O identificador de uma chave da AWS, `AKIA` ou `ASIA`. O segredo dela só é achado pelo nome, como `secretAccessKey` | Na resposta do Cognito, que dá uma chave temporária ao navegador, e no formulário de envio direto ao S3. Fora disso, procure o segredo ao lado |
| `url-password-value` | `high` | Uma URL com a senha dentro, com qualquer esquema, como `postgres://loja:senha@banco.exemplo/loja` e `redis://:senha@cache.exemplo` | Num exemplo de formulário ou de documentação, com uma senha inventada |
| `connection-value` | `high` | Uma conexão, um endereço ou um formulário com a senha num parâmetro chamado `password`, `passwd`, `pwd` ou `senha`, como `Server=banco.exemplo;Uid=loja;Pwd=senha` e `/entrar?usuario=ana&senha=abc`. Num endereço, `pwd` não conta | Num exemplo de formulário ou de documentação, com uma senha inventada |
| `jwt-value` | `medium` | Um valor que é um JWT | Na resposta do login, quando o JavaScript da página o usa, ou uma chave pública, como a `anon` do Supabase |
| `cpf-value` | `medium` | Um valor que é um CPF com pontos e traço, com os dígitos certos | O da própria conta, na página de perfil |
| `email-value` | `medium` | Um valor que é um e-mail | O da própria conta e o de contato do site |

**As que terminam em `-value` olham o valor,** com qualquer nome de chave, e também o próprio nome, quando ele é o dado.
A `admin-flag` olha o nome inteiro e o valor, e a `cpf-document`, uma palavra do nome e o valor, menos em `sub` e
`preferred_username`, que têm de ser o nome inteiro. As outras olham o nome.

- **O nome é comparado por palavras inteiras.** `desenha` e `passwordless` não são achados.
- **Uma palavra que explica o nome cala as regras que olham o nome.** `password_reset_url` é um endereço, e
  `api_token_id`, `personal_access_token_id`, `refresh_token_id` e `reset_token_id` são o identificador de um token: um
  número, um UUID ou um nome. Se a aplicação guarda o próprio token num desses quatro, ele só é achado se uma regra que
  olha o valor conhecer a forma dele, como um JWT ou um token do GitHub. Já `access_token_id`, `auth_token_id`,
  `session_token_id` e `user_token_id` são achados: neles, é mais comum a aplicação guardar o próprio token.
- **O mesmo vale para o identificador de uma chave.** `private_key_id` e `encryption_key_id` são calados. Uma chave
  guardada num deles só é achada se uma regra que olha o valor conhecer a forma dela, como a de uma chave privada ou da
  Stripe. `secret_key_id` e `secret_access_key_id` são achados, porque é comum guardarem o próprio segredo. O endereço
  de um segredo na AWS também é calado quando o nome traz `secret_arn`, como `tokenSecretArn`. `password_arn` e
  `private_key_arn` são achados.
- **O lugar de um token numa resposta também é calado,** quando o nome traz `token_pointer`, como
  `signInResponseRefreshTokenPointer`. Um token guardado numa chave assim só é achado se uma regra que olha o valor
  conhecer a forma dele.
- **O que um provedor de login suporta também é calado,** quando o nome traz `values_supported` ou `types_supported`,
  como `id_token_signing_alg_values_supported`, a lista de algoritmos com que ele pode assinar. Um segredo guardado numa
  chave assim só é achado se uma regra que olha o valor conhecer a forma dele.
- **O valor inteiro tem de ter a forma.** "Fale com ana@loja.exemplo" não é achado, nem um CPF escrito como número fora
  de uma chave de documento, nem uma chave privada no meio de um texto. Um certificado antes ou depois da chave não
  atrapalha. Depois de um endereço `otpauth://`, um texto na mesma linha e sem acento também não. Com acento, quebra de
  linha, tabulação ou um sinal como `<`, `[` ou `{`, o endereço passa calado.
- **Um dado que é o nome da chave também é achado.** Em `{"pedidos": {"ana@loja.exemplo": [1, 2]}}`, a `email-value`
  aponta `pedidos["…0"]`, e o e-mail só sai com `--show-values`. O nome inteiro tem de ter a forma, como está na página
  ou depois de desfeita uma vez a codificação de URL, em que `%40` é `@`. `pedidos de ana@loja.exemplo` não é achado,
  nem um CPF só com dígitos. Se houver um achado debaixo deles, os dois saem no caminho como a posição. Se o valor da
  mesma chave casa com a mesma regra, o achado é um só. No Nuxt, a chave de um `useAsyncData` que é um dado sai duas
  vezes, em `data` e em `_errors`.
- **Uma anotação do OData não é um e-mail.** O Microsoft Graph e o Dynamics 365 põem um `@` no nome da chave, como em
  `pedidos@odata.count`, `membros@delta` e `situacao@OData.Community.Display.V1.FormattedValue`. As regras que só olham
  o valor comparam só o que vem antes do `@` e, se isso não é um dado, o caminho mostra o nome inteiro. Uma anotação
  fora da lista, como `empresa@com.exemplo.estilo` e `Preco@Core.Permissions`, ainda é tomada por um e-mail ([a
  lista](../framework-sources.md#uma-anotação-do-odata-no-nome-de-uma-chave)).
- **Um valor que não entrega nada não é achado:** nulo, vazio, `true`, `false`, 0, 1, o texto `undefined`, uma marca
  posta no lugar do segredo (`REDACTED`, `[REDACTED]` e `UkVEQUNURUQ=`, que é a primeira em base64) ou um texto
  mascarado, como `***.982.247-**`. A marca tem de ser o texto inteiro, em maiúsculas ou minúsculas: uma senha igual a
  ela passa calada, e outra marca, como `[FILTERED]`, é achada. Só a `admin-flag` conta `true` e 1.
- **Um rótulo de tradução é calado** quando está debaixo de uma chave como `translations` ou `errors` e parece texto de
  tela: tem espaço, não tem algarismo ou tem duas letras seguidas japonesas, chinesas, tailandesas, laosianas,
  birmanesas ou do khmer, que não separam as palavras com espaço. Uma senha só de letras, ou com duas dessas letras,
  também passa calada ali dentro. Um texto curto em outra escrita, como `8자까지`, em coreano, ainda é achado à toa. Se há
  uma lista entre os dois, como em `{"errors": [{"password": "Senha"}]}`, o rótulo é achado. O `error` e o `_errors` do
  topo do payload do Nuxt não contam: eles guardam o que uma API devolveu. Para as regras que olham o valor, sozinho ou
  junto com o nome, basta um algarismo para ele deixar de ser um rótulo. Vale também para um dado que seja o nome de uma
  chave ali dentro.
- **Num arquivo HAR, uma tradução e um formulário recusado também são texto de tela.** Uma tradução é um JSON só com
  textos, num endereço com uma palavra como `locales` ou `i18n`. Um formulário recusado é uma resposta 400 ou 422, e
  nela contam os textos das chaves da raiz e os das listas só de textos, como em
  `{"password": ["Este campo é obrigatório."]}`. O que se perde: ali, `flamengo`, `flamengo 81` e um e-mail sem
  algarismo passam calados. `flamengo81` e um CPF são achados. As palavras do endereço e o que ainda sai à toa estão nas
  [fontes](../framework-sources.md#um-texto-de-tela-numa-resposta).
- **Uma chave com espaço ou com cara de e-mail não conta como de tradução,** mesmo que tenha uma palavra como `lang`. Em
  `{"Ana Lang": {"password": "flamengo"}}`, a senha é achada. Debaixo de `ana_lang`, sem espaço, ela ainda passa calada.
  O outro lado: em `{"Error messages": {"password": "Senha"}}`, o rótulo é achado à toa, se não há um `translations`
  acima ou se há uma lista entre os dois.
- **O parâmetro de uma busca no nome da chave não conta como nome para calar um achado.** O Apollo, o Relay e o SWR
  guardam cada busca num nome como `clientes({"lang":"pt"})` ou `/api/clientes?locale=pt`. Debaixo deles, a senha é
  achada, e também em `password({"type":"hash"})`. Um rótulo debaixo de `messages({"lang":"pt"})` continua calado, pelo
  nome da consulta. Um parâmetro que o programa não reconhece, como o de `clientes('lang')`, ainda cala. O outro lado:
  um rótulo debaixo de `conteudo({"tipo":"labels"})` ou de `["messages",{"lang":"pt"}]`, do Pinia Colada, é achado à
  toa.
- **O que está num texto que é um JSON também é olhado** ([como](how-it-works.md#um-json-guardado-num-texto)). O lado
  ruim: um exemplo de código numa página de documentação, com `"password": "123"`, é achado, e o e-mail de contato num
  JSON-LD guardado num texto também.
- **Um lugar que casa com duas regras** dá dois achados, como um hash numa chave `password`, uma chave privada em
  `private_key` ou um `access_token_secret`, que é das regras `access-token` e `secret`. Um `two_factor_secret` com o
  endereço `otpauth://` e um CPF só com dígitos em `cpf_document` também.
- **Uma lista só de textos dá um achado por regra,** na chave dela, com quantos itens tiver. 500 e-mails numa lista
  contam como um achado ([ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md)).
- **O e-mail da própria conta é achado.** Uma página com login de um app feito com o kit do Laravel sai com o código 1
  por causa dele.
- **O token na resposta do login é achado,** e ali ele é esperado. O programa não sabe que endereço é o do login. Um
  arquivo HAR que tem um login assim sai com o código 1 por causa dele.
- **Uma resposta que é inteira um dado também é achada,** mesmo sem nenhuma chave, como um JWT ou um CPF sozinho. Só
  valem as regras que terminam em `-value`, e o `text` mostra `(raiz)` no lugar do caminho.

O que elas deixam passar está nas [consequências do
ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#consequências).

## Como conferir um achado

**Situação:** Existe, em páginas do Inertia, do Livewire 3 e 4, do Next.js com Pages Router e do Nuxt 3 e 4, e nas
respostas de um arquivo HAR.

Um achado é um ponto para conferir, e não uma falha confirmada. Rode de novo com
[`--show-values`](output.md#o-valor-de-um-achado) para ver o valor. Para ver o que está em volta dele, abra o
código-fonte da página e procure pelo último nome do caminho, como `password`.

Se o caminho acaba numa posição, como `props.pedidos["…1"]`, e a regra termina em `-value`, o dado é o nome da chave, o
valor dela ou os dois. Com `--show-values`, sai `nome da chave:` ou `valor:`. Se são os dois, só o valor sai: no Inertia
e no Next.js, a [saída](output.md#o-formato-text) mostra como voltar ao nome, e, no Livewire e no Nuxt, procure no
código-fonte a forma que a regra descreve, como um `@`. Se a regra olha o nome, como a `password`, e o caminho acaba em
`["entrar…0"]`, a palavra que ela achou, ou o próprio segredo, pode estar nos parâmetros que não saíram, como em
`entrar({"senha":"a1"})`.

Num achado do `--har`, abra a resposta pela posição que está na linha, como `resposta 37` ([como achar a resposta e
voltar ao nome de uma chave](output.md#como-achar-a-resposta)), e procure nela. Uma linha que junta vários lugares mostra o primeiro, e o
`jsonl` tem todos.

Depois, responda:

1. **O valor é o que a regra diz?** Um `password` pode valer um rótulo, um `access_token_id` ou um `secret_key_id` pode
   ser só o identificador, um `tokenSecret` pode ser o nome de um segredo guardado em outro lugar, um JWT pode ser uma
   chave pública, `logo@2x.png` tem a forma de um e-mail, e `postgres://user:password@localhost/app` é um exemplo. No
   Next.js, um achado em `query` só repete a URL que você pediu, a não ser que o servidor ponha algo ali. No Nuxt, o que
   está em `config.public` vai para todo mundo de propósito, e a chave `anon` do Supabase, do formato antigo, é um JWT.
   O que não pode estar ali é um segredo.
2. **De quem é o dado?** O e-mail da própria conta, na página de perfil, é esperado. O de outra pessoa é um vazamento.
   Entre com uma segunda conta de teste e compare. Na resposta do login, o token é o da conta que entrou, e também é
   esperado. Numa lista de usuários, não.
3. **A tela usa esse campo?** Se não usa, ele não precisa estar na página nem na resposta, seja de quem for.

Onde o payload está num atributo, como no Livewire, as aspas aparecem como `&quot;`. No Livewire, o caminho é o do dado,
e não o do JSON: `data.user.password` está em `data.user[0].password`, porque ele escreve um array como um par, o valor
e o tipo ([fontes](../framework-sources.md#livewire)). A chave de um model está no segundo item do par: `data.owner.key`
está em `data.owner[1].key`. O número ao lado do nome, como em `Livewire #2`, é o do payload ([saída](output.md)), e nem
sempre o do componente: um que carrega depois conta duas vezes, uma pelo `wire:snapshot` e outra pelos parâmetros. Um
caminho que começa por `data.forMount` é um parâmetro de um componente que carrega depois, e está em base64, no
`x-intersect` ou no `x-init` da tag.

No Nuxt, o caminho também é o do dado. No código-fonte, o número ao lado da chave não é o valor, e sim a posição dele na
lista, contada do zero ([fontes](../framework-sources.md#nuxt)). O nome depois de `data` é a chave que o Nuxt deu à
busca. Ela tem cara de sorteio, e quase sempre sai como a [posição](output.md#o-formato-text), em `data["…0"]`. Quando
sai inteira, como em `data["$fqjc8ezqpeabi"]`, procure por ela no HTML. Com um nome seu, como em `useAsyncData('conta',
...)`, o caminho passa a ser `data.conta`. Um `state.accessToken` está escrito como `$saccessToken`. Um caminho que
começa por `config` está no outro `<script>`, em `window.__NUXT__.config`. O mesmo objeto em dois lugares sai uma vez
só, e o conserto pode ter de ser feito nos dois.

Se o achado se confirma, o conserto é no servidor, e uma senha, uma chave, um token ou o segredo do segundo fator que já
foi numa página ou numa resposta precisa ser trocado. Não use uma credencial achada para entrar no sistema ([aspectos
legais](../legal.md#uso-permitido)). O que fazer em cada framework está no [`README.md`](../../README.md#frameworks).

**Se a regra errou,** abra uma issue com uma página ou um JSON inventado que repita o caso, nunca com o achado nem com o
arquivo HAR.

## Severidade

**Situação:** Existe ([ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#a-severidade)). O
`text` escreve a severidade como no arquivo.

| No arquivo | O que alguém faz com o dado |
| --- | --- |
| `high` | Abre uma conta ou um sistema |
| `medium` | Identifica uma pessoa, ou tem um efeito que o nome não diz |
| `low` | Só ajuda outro ataque, como a lista de quem é administrador |

**A severidade não muda o código de saída.** Um achado de qualquer severidade sai com
[1](command-line.md#códigos-de-saída). O `--format wlbr`, que ainda não tem código, vai ser a exceção. O código 1 vale
para todo achado, sem falar em severidade
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-códigos-de-saída)).

## O arquivo de regras

**Situação:** O formato existe
([ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#o-arquivo)). O arquivo de quem usa é
planejado.

- **As regras do projeto** ficam em [`rules/rules.yaml`](../../rules/rules.yaml) e vão dentro do programa. Para usá-las,
  não é preciso baixar nada.
- **As suas regras** vão num arquivo seu, passado por uma opção que ainda não tem nome. Se elas se somam às do projeto
  ou as substituem está em aberto.
- **Cada regra** tem um identificador, a severidade, uma descrição, as palavras, as expressões regulares ou as duas,
  para o que procura e exemplos do que acha e do que ignora. Um arquivo com erro, ou com um exemplo que não bate, é
  recusado inteiro.
- **O identificador sai em cada achado.** Se você filtra a saída por ele, veja no
  [changelog](../releases/README.md) se uma regra foi renomeada antes de trocar de versão.

O mesmo arquivo vai servir a [outros
projetos](../contributing/extractors-and-rules.md#quem-mais-usa-o-arquivo-de-regras).
