# Não lançado

- **Situação:** Em desenvolvimento
- **Resumo:** A primeira versão final do `hydraleak`, que acha dado sensível no que o servidor manda ao navegador, pelo
  nome da chave e pela forma do valor. Ele examina páginas salvas do Inertia, do Livewire 3 e 4, do Next.js com Pages
  Router e do Nuxt 3 e 4, e as respostas de uma navegação gravada num arquivo HAR, e ainda não baixa páginas. Em relação
  à `0.1.0-rc.1`, acha também uma chave secreta de produção da Stripe, um token do GitHub, o identificador de uma chave
  da AWS, uma URL com senha e um CPF só com dígitos numa chave de documento, e esconde melhor uma chave de provedor ou
  uma senha que está num endereço ou num nome de chave. A partir desta versão, tirar ou renomear um campo do `jsonl`
  muda o número em `format`.

## Adicionado

### As chaves da Stripe, do GitHub e da AWS

Três regras apontam uma chave de provedor pela forma do valor, com quase qualquer nome de chave: `stripe-key-value` e
`github-token-value`, em `high`, e `aws-key-id-value`, em `low`.

**Por quê.** Com um nome como `stripe` ou `github`, a chave passava calada, e a página saía com o código 0.

**Como funciona.** Cada regra pede o prefixo que o provedor documenta e um tamanho mínimo. A da AWS pede os 20
caracteres exatos. O `ghs_` do GitHub é achado no formato antigo e no de 2026, com perto de 520 caracteres. A `pk_live_`
da Stripe, que é pública, não é achada.

**Onde está.** `rules/rules.yaml`.

**Limites.** Passam caladas a chave de teste da Stripe, uma chave no meio de um texto e as de outros provedores. O
segredo da AWS não tem forma própria, e só é achado pelo nome da chave. Um molde só de letras, como a chave seguida de
muitos `x`, é acusado à toa.

**Testes.** Cada forma debaixo de três nomes de chave, e os parecidos que não são achados, em `findings.rs`. Em 22
contratos públicos de API, em 2026-12-31, os achados foram de 1.391 para 1.406: os 15 novos são exemplos da documentação
da AWS e do GitHub, e nenhum sumiu. Em 752 MiB de código público, nenhum nome, enumeração ou identificador sorteado foi
acusado.

**Referências.** A emenda no
[ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#a-forma-de-um-valor).

**Para quem usa:** uma chave secreta de produção da Stripe, um token do GitHub e o identificador de uma chave da AWS são
achados com quase qualquer nome de chave. A chave de teste da Stripe só é achada pelo nome da chave, como `secret_key`.
Uma página que na `0.1.0-rc.1` saía com o código 0 pode passar a sair com 1.

### A URL com usuário e senha

A regra `url-password-value`, em `high`, aponta uma URL com a senha dentro, como a de um banco de dados, com qualquer
esquema e quase qualquer nome de chave.

**Por quê.** `postgres://loja:senha@banco.exemplo/loja` passava calada, também debaixo de `databaseUrl`, e a página saía
com o código 0.

**Como funciona.** O valor inteiro tem de ser a URL. O usuário pode faltar, como no Redis, e também o host, como num
socket do PostgreSQL. Uma URL sem senha, uma senha mascarada com `***` e um molde como `[YOUR-PASSWORD]` não são
achados.

**Onde está.** `rules/rules.yaml`.

**Limites.** Passam caladas uma conexão escrita como `Server=banco;Pwd=senha`, a que leva a senha num parâmetro, como
`?password=`, uma URL com um token no lugar do usuário e uma senha com `/`, espaço ou acento sem codificar. Um exemplo
de documentação e uma URL com `REDACTED` no lugar da senha são acusados à toa.

**Testes.** Vinte e seis URLs com senha debaixo de três nomes de chave, e vinte e duas parecidas que não são achadas, em
`findings.rs`. Em 22 contratos públicos de API, em 2026-12-31, entraram 15 achados, todos de exemplos da documentação da
DigitalOcean: 11 são a conexão de um banco, e 4, o endereço de um destino de log. Em 430 MiB de código público, só foram
acusadas URLs com senha de exemplo.

**Referências.** A emenda no
[ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#a-forma-de-um-valor).

**Para quem usa:** uma URL com a senha dentro, como a de um banco de dados, é um achado `high`. Uma página que na
`0.1.0-rc.1` saía com o código 0 pode passar a sair com 1.

### O CPF só com dígitos, numa chave de documento

A regra `cpf-document`, em `medium`, aponta um CPF sem pontos nem traço debaixo de um nome de documento, como
`document`, `numeroDocumento` ou `tax_id`, e em `sub` e `preferred_username`, onde o login do gov.br o devolve.

**Por quê.** Muitos sistemas brasileiros mandam o CPF assim. Ele só era achado debaixo de uma chave com `cpf` no nome.

**Como funciona.** O nome, os 11 dígitos e a conta do CPF têm de bater juntos. As palavras vêm da documentação pública
de meios de pagamento, de lojas, do Banco Central e do gov.br.

**Onde está.** `rules/rules.yaml`. O formato do arquivo não muda.

**Limites.** Um número de 11 dígitos que não é um CPF é acusado à toa em um de cada cem casos, e uma CNH, em perto de um
de cada onze. Passam calados um CPF num nome genérico, como `number` ou `codigo`, ou num objeto dentro da chave, um com
só parte da pontuação e, num número em JSON, o que começa por zero.

**Testes.** Quatorze nomes de chave, com texto, número e lista, e vinte casos que não são achados, em `findings.rs`. Em
22 contratos públicos de API, em 2026-12-31, entraram 9 achados, todos números de exemplo que passam na conta: 6 da VTEX
e 3 do Open Finance Brasil.

**Referências.** A emenda no
[ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#uma-regra-que-olha-a-chave-e-o-valor).

**Para quem usa:** um CPF só com dígitos é achado numa chave de documento, como `document` ou `tax_id`. Uma página que
na `0.1.0-rc.1` saía com o código 0 pode passar a sair com 1.

## Corrigido

### Uma chave de provedor só com letras saía inteira no endereço

Com o `--har`, uma chave da Stripe, do GitHub ou da AWS que só tem letras vira `…` no endereço de uma resposta.

**Por quê.** O pedaço parecia uma palavra, e a chave inteira ia para o resultado e para as mensagens, também sem o
`--show-values`. No caminho, com algarismos no meio, ela já virava `…`. No host, saía também com eles.

**Como funciona.** Um pedaço do caminho ou do host com a forma de uma regra que só olha o valor não é mostrado, também
se a chave está colada a outra palavra. As formas das regras são procuradas juntas, numa expressão só.

**Onde está.** `address.rs`, `rules.rs` e `value_pattern.rs`. O `show_address` agora recebe as regras.

**Limites.** Ainda aparecem um token só de letras que nenhuma regra conhece, como uma chave de teste da Stripe, e, no
host, o identificador da AWS, que o navegador grava em minúsculas.

**Testes.** Cinco chaves inventadas em oito endereços, em `address.rs`, e a saída inteira do programa, em
`navigations.rs`.

**Referências.** A emenda no
[ADR-0022](../adr/0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#o-que-sai) e o
[registro do bug](../bugs/command-line.md#uma-chave-de-provedor-só-com-letras-saía-inteira-no-endereço).

**Para quem usa:** com o `--har`, uma chave da Stripe, do GitHub ou da AWS podia sair inteira no endereço de uma
resposta: no caminho, se só tem letras, e no nome do servidor, também com algarismos. No nome do servidor, o
identificador da AWS ainda aparece. Se você guardou um resultado da `0.1.0-rc.1`, procure uma delas nos endereços,
também nas mensagens. Uma que apareça precisa ser trocada no provedor por quem é dono dela.

### Uma chave de provedor no meio do nome de uma chave saía inteira

Uma chave da Stripe, do GitHub ou da AWS no meio de um nome de chave do JSON, como depois de `cache:` ou num pedaço de
um endereço, não sai mais no caminho do achado. No lugar do nome sai a posição da chave.

**Por quê.** O programa só perguntava às regras se o nome inteiro era a chave. Com poucos algarismos, ou nenhum, ela
também não parecia um texto sorteado, e saía inteira, também sem o `--show-values`. A `0.1.0-rc.1`, que não tem as
regras dessas chaves, mostra até a que está sozinha no nome.

**Como funciona.** A forma de uma regra que só olha o valor é procurada também no meio do nome. Se a chave está nos
parâmetros de uma busca, o que vem antes deles continua a sair. Nos dados que faltam numa página, o nome some inteiro,
e, num endereço, só o pedaço com a chave. No `text` do `--har`, achados que saíam em linhas separadas podem sair numa
só, com a conta.

**Onde está.** `Rules::take_for_data`, em `rules.rs`.

**Limites.** A chave no meio de um nome é escondida, mas não vira um achado: para isso, o nome inteiro tem de ser ela.
Some também um nome comum com essa forma, como `task_live_` seguido de 16 letras ou mais. Nos dados que faltam, um
segredo com uma barra, como um hash de senha, ainda pode sair no endereço.

**Testes.** Duas chaves inventadas em nove nomes, em `findings.rs`, e a saída inteira do programa, em `saved_pages.rs` e
em `navigations.rs`.

**Referências.** A emenda no [ADR-0019](../adr/0019-a-key-path-reads-like-code-and-no-two-places-share-one.md#decisão) e
o [registro do bug](../bugs/rules.md#uma-chave-de-provedor-no-meio-do-nome-de-uma-chave-saía-inteira).

**Para quem usa:** uma chave secreta de produção da Stripe, um token do GitHub ou o identificador de uma chave da AWS
que é o nome de uma chave do JSON, ou está no meio dele, não sai mais no caminho de um achado. Se você guardou um
resultado da `0.1.0-rc.1`, procure uma dessas chaves nos caminhos e nos nomes e endereços dos dados que faltam, também
nas mensagens. Uma que apareça precisa ser trocada no provedor por quem é dono dela.

### A senha de uma URL dentro do caminho aparecia no endereço

A senha de uma URL que está dentro do caminho de outra, como a que passa por um proxy, some do endereço de uma resposta,
com o `--har`, e do endereço dos dados que faltam numa página do Nuxt, com o `--html`. No lugar do usuário, da senha e
do servidor aparece um `…`: `https://proxy.exemplo/x/postgres://…/loja`.

**Por quê.** O endereço era cortado em `?`, `#` e `/`, e com o `--har` também em `;`, antes de o programa olhar a senha.
Se ela tinha um desses sinais, sobrava um pedaço como `loja:senhaficticia`, que parece uma rota. Com o `--html`, a senha
de uma URL sem servidor, como `postgres://loja:senhaficticia@/loja`, aparecia inteira: um `@` sem texto depois dele não
contava como dado.

**Como funciona.** Antes de o caminho ser separado nas barras, some tudo o que está entre um `esquema://` e o servidor
depois do último `@`, se o primeiro pedaço tem um `:`. Sem um `@` adiante, some o resto do caminho, a não ser que depois
do `:` venha uma porta ou nada, como em `root:/planilha.xlsx:/content`. Vale também com uma barra só, como em
`postgres:/`, porque um servidor pode juntar as duas.

**Onde está.** `hide_the_passwords`, em `address.rs`, e `LeftOut::hiding`, em `extraction.rs`.

**Limites.** Um pedaço da senha ainda aparece se ela tem um `?` ou um `#` e, antes dele, um `@`, uma barra logo no
começo ou um começo que parece uma porta, como em `12345/forte?1`. Aparece também numa URL codificada, como
`postgres%3A//`, e numa que não tem a forma `esquema://usuario:senha@`, como a do Oracle. Some à toa o resto de um
caminho como `at://did:plc:exemplo/posts`. Os outros casos estão no ADR-0022.

**Testes.** Dezessete URLs em que a senha some e dez em que a rota fica, em `address.rs`, doze nomes em `extraction.rs`,
e a saída inteira do programa, em `navigations.rs` e em `saved_pages.rs`. De 80 mil senhas sorteadas, em 2027-01-01, a
versão anterior mostrava 4 sinais seguidos ou mais de 6.374, e esta, de 30. Nenhuma de 73.467 rotas de contratos
públicos de API tem um `:/`, e a saída é a mesma de antes, com a rota sozinha ou dentro de uma URL sem porta.

**Referências.** As emendas no
[ADR-0022](../adr/0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#o-que-sai) e no
[ADR-0019](../adr/0019-a-key-path-reads-like-code-and-no-two-places-share-one.md#decisão), e o [registro do
bug](../bugs/command-line.md#a-senha-de-uma-url-dentro-do-caminho-aparecia-no-endereço).

**Para quem usa:** a senha de uma URL que estava dentro do caminho de outra podia aparecer no endereço. Se você guardou
um resultado da `0.1.0-rc.1`, procure um `:/`, um `//` ou um par como `loja:senha` no meio dos endereços, dos caminhos e
dos nomes dos dados que faltam, também nas mensagens. Uma senha que apareça ali, mesmo só um pedaço e mesmo depois de um
`…`, precisa ser trocada por quem é dono dela. Na `0.1.0`, ainda pode aparecer um pedaço de uma senha com `?` ou `#` e,
numa URL codificada ou em outra forma, como a do Oracle e a do SQL Server, a senha no todo ou em parte.

### Uma anotação do OData era tomada por um e-mail

Uma chave como `pedidos@odata.count`, que o Microsoft Graph e o Dynamics 365 põem nas respostas, não é mais um achado da
`email-value`, e o caminho mostra o nome dela.

**Por quê.** Uma resposta do Graph sem nenhum dado saía com achados `medium` falsos e o código 1, e o caminho perdia o
nome: `["…0"]`. No Dynamics, cada registro tem várias chaves assim quando o cliente pede as anotações.

**Como funciona.** As regras que só olham o valor comparam só o que vem antes do `@`, se depois dele há uma de 17
palavras, com `odata.` na frente ou sem ele, ou um de quatro nomes do Dynamics. Antes do `@`, só vale um nome de
variável e, com um nome do Dynamics, também o da tabela na frente, como em `contato.situacao`.

**Onde está.** `annotations_in_names.rs`, `findings.rs` e `rules.rs`.

**Limites.** Uma anotação fora da lista, como `empresa@com.exemplo.estilo` e `Preco@Core.Permissions`, ainda é tomada
por um e-mail. `ana@count`, que poderia ser um usuário e um servidor, aparece no caminho e no nome ou no endereço dos
dados que faltam. Uma regra de nome ainda lê o nome inteiro, e `access_token@odata.context`, que guarda um endereço, é
achado à toa.

**Testes.** Cada uma das 17 palavras, os quatro nomes do Dynamics e 22 nomes parecidos que continuam inteiros, em
`annotations_in_names.rs`, os achados e os caminhos, em `findings.rs`, e uma resposta inteira, em `navigations.rs`. Em
2027-01-01, a documentação do Graph e do Dataverse tinha 154 nomes com um `@` no meio: a versão anterior acusava 141, e
esta, nenhum. Em 45.657 nomes públicos de contratos de API, traduções e tabelas, nada mudou.

**Referências.** A emenda no
[ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#o-dado-que-é-o-nome-da-chave), as
[fontes de cada nome](../framework-sources.md#uma-anotação-do-odata-no-nome-de-uma-chave) e o [registro do
bug](../bugs/rules.md#uma-anotação-do-odata-no-nome-de-uma-chave-saía-como-um-e-mail).

**Para quem usa:** uma chave como `pedidos@odata.count`, das respostas do Microsoft Graph e do Dynamics 365, não é mais
tomada por um e-mail. Uma resposta dessas que na `0.1.0-rc.1` saía com o código 1 pode passar a sair com 0, e o caminho
de um achado debaixo dela mostra o nome da chave, e não `["…0"]`.

### O teto dos caminhos não olhava o tamanho da resposta

Os caminhos dos achados de uma página ou de uma resposta somam até 10 vezes o tamanho dela, e no máximo 10 MiB. Com
`--show-values`, os valores também.

**Por quê.** O teto era de 10 MiB para toda resposta. Um arquivo HAR de 1 MiB, com 30 respostas pequenas de um site
hostil, fazia o `jsonl` escrever 302 MiB. O `text` escrevia 295 com um de 1,6 MiB, em que os nomes e as rotas mudavam.
Um arquivo maior podia encher o disco de quem guarda o resultado.

**Como funciona.** Quem procura os achados recebe o tamanho da página ou da resposta. Passando de 10 vezes ele, ou de 10
MiB, o achado sai sem o caminho, ou sem o valor. Cada resposta gasta só o teto dela, e um site não tira os caminhos de
outro. No `text`, a frase de um valor omitido passa a ser `(omitido, porque os valores já chegaram ao limite)`.

**Onde está.** `findings.rs`, que tem o 10, `found_value.rs`, `examination.rs`, `response.rs` e `shown_value.rs`. O
`PageSearch::new` agora pede o tamanho.

**Limites.** Uma página pequena, quase só de dados e com caminhos muito longos, pode perder o caminho dos últimos
achados. No Nuxt, uma que cita muitas vezes um texto comprido pode perder o valor dos últimos. O `jsonl` ainda sai muito
maior que o arquivo, porque cada achado é uma linha completa: 233 MiB, no pior arquivo de 1 MiB montado sem uma [lista
do Nuxt](#uma-lista-pequena-do-nuxt-prendia-o-programa-e-enchia-o-disco).

**Testes.** Uma página e uma resposta de cada tipo que gastam o teto, em `findings.rs`, `examination.rs` e
`response.rs`. O programa inteiro, com respostas hostis e com uma só de dados que não perde nada, em `navigations.rs` e
`values.rs`. Em 2027-01-01, o arquivo de 1 MiB passou a escrever 22 MiB. A saída de uma navegação inventada de 505 MiB,
com 1,7 milhão de achados, ficou igual, e também a de 112 navegações de teste, feitas com exemplos públicos de APIs ou
gravadas de um servidor local.

**Referências.** As emendas no
[ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#os-achados), no
[ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-formatos) e o
[registro do bug](../bugs/command-line.md#um-arquivo-har-de-1-mib-escrevia-centenas-de-mib-de-caminhos).

**Para quem usa:** os caminhos de uma página ou de uma resposta somam até 10 vezes o tamanho dela, e no máximo 10 MiB, e
os valores do `--show-values` também. Numa pequena com muitos achados, os últimos podem sair com `(caminho omitido)`, e
no `jsonl` com `key_path` `null`.

### Uma lista pequena do Nuxt prendia o programa e enchia o disco

O que o programa monta a partir de uma lista do Nuxt soma até 100 vezes o tamanho dela, e no máximo 10 MiB por página.

**Por quê.** Na lista do Nuxt, um valor é escrito uma vez e citado pela posição, e o limite era de 10 MiB para qualquer
uma. Uma página de 3 KB, com uma lista que cita 760 vezes outra de 760 itens, virava 577 mil valores e levava 2
segundos. Um arquivo HAR de 65 KB com 20 respostas dessas levava de 48 a 61. Se o texto citado era um JSON com dados, um
arquivo de 6 KB fazia o `jsonl` escrever 3,1 GiB.

**Como funciona.** O limite de cada lista sai do tamanho dela. O que passa dele sai como uma falha, `grande demais`, e o
que coube é examinado.

**Onde está.** `devalue.rs`, `nuxt.rs` e `response.rs`.

**Limites.** Uma página em que muitos itens pequenos repetem um texto muito longo sai como não lida: numa inventada, de
10 KB, bastaram 200 itens e um texto de 5 mil letras. Uma lista feita para gastar ainda custa muito, agora em proporção
ao tamanho: a pior montada, num arquivo de 11 KB, escreve 156 MiB.

**Testes.** O limite de uma lista, o de duas na mesma página e duas repetições honestas que cabem, em `devalue.rs`. Uma
página e uma resposta pequenas, em `nuxt.rs` e `response.rs`, e o programa inteiro, em `navigations.rs`. Em 2027-01-01,
a página de 3 KB passou a levar 0,1 segundo, e o arquivo de 6 KB, a escrever 44 MiB. De 6.245 respostas de contratos
públicos de API e de navegações de teste, cada uma repetida 100 vezes numa lista, nenhuma passa do limite. As 112
navegações de teste e as páginas de `testdata/` dão o mesmo resultado de antes.

**Referências.** A emenda no
[ADR-0018](../adr/0018-an-extractor-returns-every-payload-and-a-failed-read-is-never-silent.md#o-payload-do-nuxt) e o
[registro do bug](../bugs/extractors.md#uma-lista-pequena-do-nuxt-prendia-o-programa-e-enchia-o-disco).

**Para quem usa:** uma página ou uma resposta do Nuxt que repete muito um texto longo pode passar a sair como não lida,
com `payload-too-large` no `jsonl`. Sem nenhum achado, o código de saída, que na `0.1.0-rc.1` era 0, passa a ser 2. Uma
lista feita para gastar ainda pode gerar um resultado milhares de vezes maior que o arquivo.

## Testes

### O lab do Inertia carrega o cliente JavaScript

O app de `labs/inertia` carrega o cliente JavaScript oficial do Inertia, que roda no navegador. Aberta num navegador, a
página pede os dados que deixou para depois, e um arquivo HAR gravado nela serve para conferir o `--har`.

**Por quê.** Sem o cliente, a página nunca pedia esses dados. A conferência com respostas de verdade tinha sido feita
numa cópia do app, fora do repositório, e quem quisesse repeti-la precisava montar a cópia de novo.

**Como funciona.** O `Dockerfile` monta o `app.js` com o `@inertiajs/vue3` 2.3.29, para o adaptador 2.0.28, e com o
3.12.0, para o 3.8.0. Os pacotes do npm têm as versões travadas em dois arquivos. Uma página nova, `/conta-aninhada`,
adia um dado que fica dentro de outro, o `auth.notes`.

**Onde está.** `labs/inertia`, `testdata/inertia` e `labs/README.md`, que diz como gravar a navegação.

**Limites.** O lab baixa também a imagem do Node e pacotes do npm: os arquivos de versões listam 92 para um adaptador e
56 para o outro. O tamanho não foi medido. O Dependabot não atualiza os dois arquivos de versões. O arquivo HAR não
entra no repositório, e nenhum teste repete a gravação.

**Testes.** As sete páginas salvas ganharam só a linha do script, e dão os mesmos achados. A
`adapter-3-nested-deferred-safe.html` é a oitava. Em 2027-01-01, o Chrome 159 e o Firefox 162, sem janela, gravaram 24
arquivos no lab: a `/conta-adiada` pediu `orders` e `stats`, a `/conta-aninhada`, no 3.8.0, pediu `auth.notes`, e as
duas saíram como lidas.

**Referências.** O que o navegador pede depois está nas
[fontes](../framework-sources.md#o-que-o-navegador-busca-depois).

### O `--har` em HTTPS e HTTP/2

O `--har` foi conferido com quatro arquivos gravados em HTTPS e HTTP/2, dois do Chrome 159 e dois do Firefox 162.

**Por quê.** Todas as gravações de antes eram em HTTP, e a ferramenta é para sites em HTTPS.

**Como funciona.** O lab do Inertia ficou atrás de um servidor Caddy local, com compressão e uma tela de entrar. O
caminho foi abrir uma página que deixa dados para depois, entrar em outra, voltar e mandar o formulário, com uma senha
fictícia.

**Onde está.** O servidor e os arquivos ficaram fora do repositório. O resultado está no `README.md`, na [linha de
comando](../reference/command-line.md#como-gravar-uma-navegação) e em [testes](../contributing/testing.md).

**Limites.** Quem clicou foi um script, e o navegador não tinha janela. Uma navegação feita por uma pessoa continua sem
teste ([issue 117](https://github.com/murilobarbosa2002/hydraleak/issues/117)).

**Testes.** Cada arquivo deu os 27 achados esperados, e as seis respostas do Inertia foram lidas. A senha digitada está
nos quatro arquivos, e o cookie da sessão, nos dois do Firefox. Nenhum dos dois aparece no resultado, também com o
`--show-values`.

## Documentação

### A instalação, conferida com a versão publicada

A página de instalação diz que comandos foram testados com a `0.1.0-rc.1` publicada, em Windows e Linux, e ganha um
comando de download para um job de CI. A página de CI e o ADR-0015 dizem que o workflow publicou a primeira versão.

**Por quê.** Os comandos só tinham rodado com pacotes do CI que nunca foram publicados, e o do atestado, com um pacote
de outro projeto.

**Onde está.** [`docs/reference/install.md`](../reference/install.md#onde-foi-testado).

**Limites.** O download com o `curl` no Windows, o atestado no Linux, o `sudo install`, a mudança do `Path` da conta no
Windows e a compilação no Linux não foram testados.

### A documentação inteira, relida antes da versão final

A documentação foi comparada com o programa, o código e a configuração do GitHub, e 84 pontos foram achados. Nenhum é
erro do programa. Os links para o `wordlists-pt-br` voltaram a abrir, e a página de CI diz que o secret scanning do
GitHub varre o histórico inteiro, o que ela negava. O ADR-0020 diz que um token numa chave que as regras de nome calam é
achado por qualquer regra que conhece a forma dele, e não só se é um JWT. Ao fechar a versão, a página da saída passou a
dizer que uma regra ou um framework novos podem aparecer no `jsonl` sem o número em `format` mudar, e a das regras, que
uma mensagem de erro em japonês é achada à toa.

**Por quê.** Uma versão final pede essa leitura, porque os textos dela não mudam depois de publicados.

**Onde está.** `docs/`, o `CONTRIBUTING.md`, os modelos de issue, o `CLAUDE.md` e a pasta `.claude`.

**Limites.** As medições, os labs, a gravação num navegador, a parte de Linux da instalação e o conteúdo de parte das
páginas de fora não foram conferidos. A lista inteira está na [issue
136](https://github.com/murilobarbosa2002/hydraleak/issues/136).
