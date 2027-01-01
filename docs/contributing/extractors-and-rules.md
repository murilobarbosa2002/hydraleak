# Extratores e regras

Os extratores e as regras são o produto. Um extrator que perde um payload faz a página parecer limpa. Uma regra que
aponta o que não é problema ensina a pessoa a ignorar o relatório. Esta página diz como cada um entra, o que o prova e o
que nunca entra. **As regras deste assunto moram só aqui:** o [`CONTRIBUTING.md`](../../CONTRIBUTING.md) traz um resumo
e aponta para cá.

**Hoje existem os extratores do Inertia, do Livewire 3 e 4, do Next.js com Pages Router e do Nuxt 3 e 4,** cada um com o
lab e as páginas dele, em `labs/` e `testdata/`. Existem também as regras, em `rules/rules.yaml`. O programa usa os
dois, com `--html` e com `--har`. O que está abaixo é o caminho que cada um segue. Os dados e os nomes de página nos
exemplos são inventados. As regras são as de `rules/rules.yaml`.

## O que é escrito à mão e o que é gerado

| Caminho | Quem escreve | O que é |
| --- | --- | --- |
| `rules/rules.yaml` | Uma pessoa | **Fonte da verdade** das regras. O binário o leva embutido |
| `labs/<framework>/` | Uma pessoa | Um app mínimo por framework, com uma página que vaza e uma segura, com dados fictícios |
| `testdata/<framework>/` | O app de `labs/` | O HTML de cada página, salvo como o app o mandou. É o que os testes leem |
| Um arquivo Rust por framework, na biblioteca, como `crates/hydraleak/src/inertia.rs` | Uma pessoa | O extrator: reconhece o framework e extrai o payload ([arquitetura](architecture.md#para-onde-vai)) |
| [`docs/framework-sources.md`](../framework-sources.md) | Uma pessoa | Onde cada framework põe os dados, no HTML ou numa resposta que o navegador busca depois, com a fonte oficial e a data |

**Nunca edite um HTML de `testdata/` à mão.** Mude o app em `labs/` e salve a página de novo. Um HTML ajustado para o
teste passar prova só que o extrator lê o que foi escrito para ele. O caso que nenhum app produz, como um HTML cortado
no meio, fica escrito no próprio teste, ou vem do [fuzzing](testing.md#fuzzing).

## Como entra um framework

A ordem importa: a fonte diz onde procurar, o lab mostra o que o framework manda, e só então o extrator é escrito.

1. **Abra a issue** com o modelo `.github/ISSUE_TEMPLATE/new-framework.yml`, que serve também para uma regra.
2. **Ache a fonte oficial.** A documentação do framework ou o código-fonte dele têm de dizer onde os dados ficam, no
   HTML ou na resposta que o navegador busca depois, e em que versão. Registre em
   [`framework-sources.md`](../framework-sources.md) o link e a data da consulta. Se a fonte não diz, escreva "a
   confirmar" e pare: um extrator feito de memória acha o payload de uma versão que ninguém conferiu.
3. **Faça o app mínimo em `labs/<framework>/`,** com Docker Compose ouvindo só em `127.0.0.1` e com a versão do
   framework fixada. Ele tem duas páginas:
   - **uma que vaza:** passa um objeto de usuário inteiro para a página, com hash de senha e token fictícios;
   - **uma segura:** a mesma tela, que passa só os campos que usa. Ela não mostra um dado que uma regra aponta, como o
     e-mail, porque o teste exige zero achados nela.

   O `compose.yaml` sobe o app, com cada porta escrita como `127.0.0.1:<porta>:<porta>`, uma por linha: o `just lab` e
   um teste recusam qualquer outra forma. O `pages.json` diz que página vira que arquivo. Se duas versões escrevem o
   payload de formas diferentes, o lab roda as duas, como o do Inertia.
4. **Salve o HTML de cada página em `testdata/<framework>/`** com `just lab <framework>`. Ele sobe o app, salva cada
   resposta com o `curl`, como ela veio, e derruba tudo. Rodar de novo tem de gerar o mesmo HTML. O "salvar como" do
   navegador não serve: ele grava a página depois que o JavaScript rodou, e o payload pode ter mudado ou sumido. Leia
   cada arquivo antes do commit: um servidor de desenvolvimento pode escrever nele o caminho de uma pasta sua ou o nome
   da sua máquina.
5. **Escreva o extrator** no arquivo dele, com a mesma interface dos outros: reconhecer a página e extrair o payload.
   Ele recebe o texto da página e devolve uma `Extraction`
   ([ADR-0018](../adr/0018-an-extractor-returns-every-payload-and-a-failed-read-is-never-silent.md)). Não baixa nada,
   não lê arquivo, não usa outro extrator e não decide se um campo é sensível, que é o trabalho das regras. Percorrer as
   chaves e escrever o caminho de cada uma é um passo comum a todos, em `places.rs`. O HTML vem de um servidor em que
   ninguém confia: há um limite de tamanho e de profundidade, e a falha não leva o trecho em que ocorreu, porque ele é
   dado da página. Separe as tags com `read_pieces`, em `html_pieces.rs`, que já cuida de SVG, comentário e página
   cortada. Um payload em JSON é lido com um `JsonReader`, de `json_reader.rs`, um só para a página inteira: ele tem o
   limite de tamanho e diz por que a leitura falhou. Depois, tire o framework de `unread_framework.rs`, acrescente-o ao
   `enum` `Framework` e à lista `ALL`, em `framework.rs`. O `id` dele, que sai no `jsonl`, é o nome da pasta em
   `testdata/`: um teste confere. Se o framework busca os dados depois num formato próprio, como o `_payload.json` do
   Nuxt, o arquivo dele reconhece e lê também essa resposta, e `examine_json`, em `response.rs`, a manda para lá. Sem um
   leitor, ela tem de continuar saindo como não lida. Se `media_type.rs` ou `unread_answers.rs` já a reconhece, dê a ela
   uma variante própria em `UnreadFormat`, como a `LivewireUpdate`, em vez de apagar a linha: lida como um JSON comum,
   ela passaria por limpa ou daria o achado com o caminho errado. Leia o código que escreve a resposta em cada versão
   que a página de fontes cita, e na última: o Livewire 4.3.0 criou uma forma que a 3 não tem. Diga também, em
   `later_data.rs`, que resposta de um arquivo HAR completa a página: sem isso, ela continua em parte.
6. **Teste** o que está em [os testes de um extrator](#os-testes-de-um-extrator).
7. **Atualize os textos** que a linha "Um framework" da tabela de
   [documentação em dia](documentation.md#mudou-isto-atualize-aquilo) cita, e registre a mudança em
   [`unreleased.md`](../releases/unreleased.md).

Um pull request traz um framework só. O lab pode ir num commit antes do extrator, para quem revisa ver primeiro o que o
framework manda. O HTML vai com o extrator: um teste recusa uma pasta de `testdata/` sem um.

### Os testes de um extrator

| O caso | O que prova |
| --- | --- |
| A página que vaza | O framework é reconhecido, o payload sai inteiro, com a rota, e cada chave tem o caminho certo, como `props.orders[0].customer.password` |
| A página segura | O payload sai, e nenhuma regra aponta nada nele. É o teste de falso positivo |
| A página de outro framework | O extrator não a reconhece como dele |
| A marca do framework, antes de ele ter extrator | `unread_framework.rs` o reconhece pela tag, pelo atributo ou pelo código do `<script>`, e não por um texto que fala da marca |
| A página cortada em cada posição | Antes da marca, ela é de outro framework. Da marca ao fim do payload, é uma falha. Depois, o payload sai inteiro |
| Um payload malformado, aninhado demais ou grande demais | O extrator diz que não conseguiu ler. Ele não derruba o programa nem devolve um payload vazio |
| Um payload que o extrator monta, como a lista do Nuxt | Um ciclo, uma citação que dobra a cada nível, uma posição que não existe e um texto longo citado muitas vezes terminam logo. O que foi montado sai, e a falha sai ao lado |
| Uma página que não traz um dado que ela cita | O nome sai com o payload, em `left_out`, no conjunto do que a página busca depois ou no do que falhou no servidor, e os dados que vieram continuam lá. Sem nenhum nome, os conjuntos saem vazios |
| Uma lista de nomes que o framework usa para si, como o `deferredProps` do Inertia | Um grupo chamado `password` não é um achado. Dentro de `props`, a mesma chave é dado da aplicação, e fica |
| A resposta que o navegador busca depois, se há leitor para ela | Ela dá os mesmos achados da página, com os mesmos caminhos. Está em `response.rs` |
| Uma página sem dados | O payload sai vazio, e não é uma falha. No Laravel, um `props` vazio sai como `[]`, e não como `{}` |
| Entrada qualquer, por [fuzzing](testing.md#fuzzing) (planejado) | Nenhum HTML derruba a ferramenta |

**Um extrator dá três respostas diferentes:** a página não é deste framework, é e o payload saiu (mesmo vazio), ou é e
ele não conseguiu ler. A terceira é uma falha, e o programa tem de dizê-la: quem recebe um relatório vazio entende que a
página está limpa ([estilo](code-style.md#erros)).

**O payload que saiu pode não ter tudo.** Se o HTML só traz o nome de uma parte dos dados, como no Inertia, ou o
endereço, como no Nuxt, o extrator o devolve junto com o payload, em `left_out`, para o programa dizer que a página foi
examinada em parte
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#a-página-que-só-traz-o-nome-dos-dados)).

### Uma versão nova do framework

Quando uma versão muda o lugar ou o formato dos dados, o HTML da versão antiga **continua** em `testdata/`, porque os
sites que a usam continuam no ar. Acrescente o da nova ao lado, com a versão no nome, e atualize a fonte e a data. O
Livewire é um caso: a versão 2, ainda não lida, usa o atributo `wire:initial-data`, e a 3 e a 4, o `wire:snapshot`.

Nem sempre a versão decide o lugar. No Inertia, o JSON vai numa tag `<script>` ou no atributo `data-page` da `div` raiz,
conforme o adaptador do servidor e a configuração dele. O extrator procura os dois, sem deduzir a versão, e `testdata/`
guarda os dois casos ([fontes](../framework-sources.md)).

### O que está planejado, e em que ordem

A v0.1 lê o Inertia, o Livewire 3 e 4, o Next.js com Pages Router e o Nuxt 3 e 4. Depois dela:

| Versão | Frameworks |
| --- | --- |
| v0.2 | SvelteKit, Angular e o Next.js com App Router, que usa o payload RSC |
| v0.3 | SolidStart. Em estudo: Remix e React Router, Astro, Leptos e React on Rails |

**Os frameworks da tabela já são reconhecidos pela marca padrão, e a página sai como não lida até o extrator
existir** ([códigos](../reference/command-line.md#códigos-de-saída)). Tratá-la como desconhecida a esconderia: ao lado
de uma página lida, ela passaria por limpa. O App Router fica assim na v0.1 inteira. O React não documenta o formato do
RSC. O payload vem em pedaços, em várias tags `<script>`, e o tipo de cada linha só foi lido no código do React 19.2.0
([fontes](../framework-sources.md#nextjs-app-router)).

## Como entra uma regra

As regras ficam em `rules/rules.yaml`. O formato do arquivo, como um nome é comparado e que valor conta estão no
[ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#decisão).

1. **Diga o que ela acha e por que aquilo não deveria estar na página.** Uma regra de formato, como a de um token, cita
   a documentação pública do formato.
2. **Escolha entre o nome da chave, o valor ou os dois juntos.** Se cada um serve sozinho, são duas regras. Se um só diz
   algo com o outro, é uma regra com os dois.

   | A regra olha | Pega | Erra quando | Exemplos |
   | --- | --- | --- | --- |
   | O nome da chave | O campo com um nome conhecido, mesmo que o valor não tenha forma própria | A palavra tem outro sentido ali | `password`, `senha`, `remember_token`, `cpf` |
   | O valor | O dado com forma própria, com qualquer nome de chave, ou quando ele é o próprio nome | Um dado comum tem a mesma forma | Hash bcrypt, chave privada, endereço `otpauth://`, JWT, CPF válido, e-mail |
   | Os dois | O nome conhecido que só interessa com certo valor | O nome é de outra coisa, e o valor bate | `is_admin` com `true` ou 1 |

3. **Dê a severidade** pelo que alguém consegue fazer com aquele dado, com o [sentido de cada
   nível](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#a-severidade), e escreva isso no pull
   request. Duas regras que expõem a mesma coisa têm a mesma.
4. **Escreva um caso positivo e um negativo,** nos `examples` da regra. O arquivo é recusado se um deles não bate, e um
   teste exige um exemplo para cada palavra e para cada expressão regular. O negativo é o parecido mais provável, e não
   um texto qualquer:

   | Regra | Positivo | Negativo que vale a pena |
   | --- | --- | --- |
   | Nome `password` | `passwordHash` | `password_reset_url`, que é um endereço |
   | Nome `senha` | `senhaAntiga` | `desenha` e `resenha`, que têm `senha` no meio |
   | Nome `token` | `token` | `csrf_token`, que a página precisa levar |
   | Nome `api_token` | `api_token` | `api_token_id`, que é o número dele |
   | Valor com forma de CPF | `529.982.247-25` | `529.982.247-24`, com um dígito errado, e `52998224725`, que pode ser um pedido |
   | Valor com forma de chave privada | O começo do PEM e 40 letras de base64 | Um certificado, uma chave pública e um molde, como `YOUR_PRIVATE_KEY` |
   | Os dois, no CPF só com dígitos | `document: 52998224725` | `pedido: 52998224725`, e `document: 52998224724`, com um dígito errado |
   | Os dois, na flag de administrador | `is_admin: true` | `is_admin: false`, e `isAdminRoute: true`, que é de uma tela |

   O valor que não entrega nada, como nulo, vazio, booleano, mascarado ou uma marca como `[REDACTED]`, e o rótulo de
   tradução são tratados igual para todas as regras que só olham o nome, em `findings.rs`. A [lista
   inteira](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#que-valor-conta-numa-regra-de-nome) não
   está no `rules.yaml`: outro programa que o leia precisa repeti-la. Numa regra com os dois, quem diz que valor conta é a expressão regular, mas nulo, objeto e um texto
   sem algarismo debaixo de uma chave como `errors` nunca contam.

   Se a regra ainda acha um nome parecido, como `api_token_id`, acrescente a `unless_words` a palavra que o explica. Ela
   vale para toda regra que olha o nome da chave. **Prefira a palavra composta à curta:** `id` calaria `id_token`, que é
   um token, e `key_id` calaria `secret_access_key_id`, nome que alguns projetos públicos dão à chave secreta da AWS.
   Ponha em `found` o nome que ela não pode calar.

5. **Rode a regra em todas as páginas de `testdata/`.** Um achado novo numa página segura é um defeito da regra, e não
   da página. A meta é zero falso positivo nas páginas seguras.
6. **Diga o impacto** em quem usa o arquivo, como está [abaixo](#quem-mais-usa-o-arquivo-de-regras).

**Uma regra de valor é um palpite.** O CPF mostra o tamanho do erro: os dois últimos dígitos são calculados a partir dos
nove primeiros, então um em cada cem números de 11 dígitos passa na conta. Por isso a `cpf-value` pede os pontos e o
traço, e a `cpf-document`, que aceita só dígitos, pede também o nome de um documento na chave. O caminho ajuda quem lê a
decidir, e o relatório o traz.

**Uma regra que só olha o valor também olha o nome de cada chave.** Um nome com a forma dela [vira
achado](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#o-dado-que-é-o-nome-da-chave) e sai do
caminho, com a posição da chave no lugar
([ADR-0019](../adr/0019-a-key-path-reads-like-code-and-no-two-places-share-one.md#consequências)). Confira se ela não
acha um nome comum de campo. A forma dela também é procurada no meio do nome, para tirá-lo do caminho, e no meio de cada
pedaço de um endereço: o dos dados que faltam numa página e, com o `--har`, [o de cada
resposta](../adr/0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#o-que-sai). Uma
expressão sem um prefixo próprio esconde nomes e rotas comuns.

**A ferramenta não sabe de quem é o dado.** Numa página de perfil, o e-mail da própria conta é esperado, e o de outra
pessoa é um vazamento. Uma página só não distingue os dois, e a descrição da regra diz isso.

Uma regra com um nome de chave que só existe num sistema, ou feita para um cliente, não entra. Quem precisa dela vai
usar a opção de regras próprias (planejada), com o arquivo fora do repositório.

### Quem mais usa o arquivo de regras

O mesmo `rules.yaml` vai servir a uma extensão de Burp e a templates Nuclei, que ficam em outros projetos e ainda não
existem. Quando existirem:

- **O arquivo não diz tudo o que o programa faz.** Quem o ler precisa também abrir os textos que são um JSON, calar o
  que não entrega nada, reconhecer um texto de tela, ler um nome com os parâmetros de uma busca e sem eles
  ([ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#que-valor-conta-numa-regra-de-nome))
  e, nas regras que olham só o valor, passar também pelo nome de cada chave, sem a anotação do OData e também depois de
  desfeita a codificação de URL, e por um dado solto na raiz ([o dado que é o nome da
  chave](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#o-dado-que-é-o-nome-da-chave)).
- **Acrescentar uma regra** não quebra a leitura do arquivo em nenhum dos dois, se ela usa os campos e as construções de
  expressão regular que já estão no formato. Em Java, ela ainda pode ficar lenta num texto hostil, como a
  `two-factor-value` ([ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#consequências)).
- **Mudar o formato,** com um campo novo, renomeado ou com outro sentido, ou com uma construção nova nas expressões,
  quebra quem o lê: um campo ou uma construção desconhecida recusa o arquivo. A mudança tem a issue dela, e o pull request diz o que cada projeto precisa mudar.
- **Renomear ou apagar uma regra** muda a saída do `hydraleak`, que traz o nome da regra em cada achado. Quem filtra o
  JSONL por esse nome para de achar o que procurava. Registre no changelog, na linha "Para quem usa".

Uma expressão regular só usa o [subconjunto do
ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#a-forma-de-um-valor), que Rust, Go e Java
leem igual. `\d`, `^` e `(?i)`, por exemplo, ficam de fora. O arquivo é recusado se ela sai dele.

## O que nunca entra

Nem em `testdata/`, nem em `labs/`, nem em `rules/`, nem num teste, numa issue ou num pull request:

- **O HTML de um site real,** inteiro ou em parte, **nem anonimizado.** O dado que ninguém viu está no payload, e uma
  chave esquecida basta.
- **Um arquivo HAR,** nem o de um app de `labs/` ([privacidade](privacy.md#dado-pessoal)).
- **A saída do `hydraleak` contra um site real:** a URL, o caminho da chave ou o valor.
- Nome de cliente, de empresa ou de pessoa, domínio, IP ou rota de um sistema real, e um nome de chave que só se conhece
  por causa de um teste.
- Senha, token, chave ou cookie de verdade, mesmo já trocado.
- Um app de `labs/` que ouve fora de `127.0.0.1`: ele vaza de propósito.
- Código que segue links, adivinha caminhos ou varre endereços
  ([ADR-0016](../adr/0016-hydraleak-only-requests-the-urls-it-receives.md)).

Um bug achado num site real chega aqui como um caso novo em `labs/` que repete o formato com dados inventados. Se o
formato só dá para mostrar com o HTML do site, descreva-o em palavras. Veja [privacidade](privacy.md).

### Dados fictícios

- **Nomes e endereços:** `Ana Exemplo`, `ana@loja.exemplo`, `https://loja.exemplo`.
- **Documentos:** `529.982.247-25`, o CPF de exemplo que [os testes do
  `wlbr`](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/crates/wlbr/src/pii.rs) já usam, ou um número
  montado pelo próprio teste a partir de uma base inventada. Também o CPF `111.444.777-35` e o CNPJ
  `11.222.333/0001-81`, de algarismos repetidos.
- **Senhas, hashes e tokens:** de um usuário fictício, fixos no código do lab, e nunca usados em outro lugar. Um hash
  gerado a cada execução mudaria o HTML.
- **Chaves privadas:** 40 letras de base64 inventadas, nunca uma chave gerada. O `gitleaks` 8.24.3 recusa um texto com
  64 caracteres ou mais entre a primeira linha de uma chave e o `KEY` da última: com 40 letras, um bloco passa ou não
  conforme o nome dele. No `rules.yaml`, o exemplo não tem a última linha, e nenhum texto depois dele acaba em `KEY` e
  cinco traços. Num teste em Rust, o nome do bloco fica numa variável, como na função `pem`, de `findings.rs`.
- **Chaves de provedor:** o prefixo, `exemploinventado` e algarismos em ordem, e nada mais. No `rules.yaml`, um
  caractere vai escrito como `\x5f` ou `\x45`, que o YAML desfaz, e num teste em Rust o texto é montado em partes. Num
  texto em Markdown, descreva a chave em palavras. Sem isso, o `gitleaks` recusa quase todas, e a proteção do GitHub
  pode recusar o envio. Escrita assim, ele também não vê uma chave de verdade: confira a olho.
- **O segredo do segundo fator:** `SEGREDODEEXEMPLO` ou `EXEMPLO2EXEMPLO7`, que têm as 16 letras do mínimo e são base32. O
  `gitleaks` recusou três segredos inventados com cara de sorteados.

O `gitleaks` roda em todo commit local e nos commits de cada pull request, e um token fictício com cara de verdadeiro
pode fazê-lo recusar. Ele aceitou os do lab do Inertia: um hash bcrypt e um `remember_token` escrito em palavras. Se
recusar, troque o valor por um que ele aceite e que a regra ainda pegue. Não desligue a conferência por conta própria:
uma exceção é decisão de quem mantém o repositório.

## Fontes

Toda fonte, com a data em que foi consultada, vai em [`framework-sources.md`](../framework-sources.md). Vale a
documentação oficial do framework ou o código-fonte dele, num link que não muda, como o de uma tag ou de um commit. Um
artigo ou um relato ajuda a achar a fonte, e não a substitui.

Da fonte saem fatos: o nome da tag, do atributo e do campo. Nenhum trecho de texto ou de código dela é copiado.

## Licenças

Tudo neste repositório é MIT, inclusive as regras, os apps de `labs/` e o HTML de `testdata/`. Um app criado por um
gerador, como o `create-next-app`, traz arquivos do modelo dele: confira a licença antes de acrescentá-los e deixe só o
que a página usa. Uma regra copiada de outra ferramenta traz a licença dela junto: escreva a sua a partir da
documentação do formato.

## Medição

Nada foi medido em páginas reais. O que se mediu das regras de valor, em textos públicos, está no
[ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#consequências). O que se mediu das
[anotações do OData](../framework-sources.md#uma-anotação-do-odata-no-nome-de-uma-chave) e dos [arquivos de
tradução](../framework-sources.md#um-texto-de-tela-numa-resposta) está nas fontes. Não há número de frameworks cobertos
na prática, de falsos positivos fora das páginas de `labs/` nem de tempo por página: não afirme nenhum. Quando houver
uma medição, ela sai com a data, a versão e o que foi examinado.

## Revisão

As regras e o HTML de teste são conteúdo público. **Um pull request que mexe em `rules/`, `testdata/` ou `labs/` só é
mergeado depois do ok de quem mantém o repositório,** mesmo com o CI verde. O texto dele diz o que foi acrescentado, de
onde veio e o que não foi testado. Use a skill `review-rules` e o agente `privacy-reviewer` antes de abrir.
