# ADR-0019: O caminho de uma chave se lê como código, e dois lugares nunca têm o mesmo

## Status

Aceito (2026-12-27). Emendado (2026-12-28): o teto dos caminhos e o número do payload estão decididos. Emendado
(2026-12-29): no Livewire, o caminho é o do dado. No mesmo dia: no Nuxt também. Emendado (2026-12-30): um nome que é,
ele mesmo, um dado sai como a posição da chave. No mesmo dia: as regras que olham o valor comparam o nome também como
veio, antes de desfeita a codificação de URL. Ainda no mesmo dia: a raiz tem um caminho vazio. Por fim, no mesmo dia:
com o `--har`, uma linha do `text` pode valer por vários lugares, e de um endereço só sai a rota. Emendado (2026-12-31):
o caminho segue por dentro de um texto que é um JSON, sem marca. No mesmo dia: os parâmetros de uma busca, num nome de
chave, saem como a posição dela. Emendado (2027-01-01): a forma de uma regra que só olha o valor esconde o nome também
quando está no meio dele. No mesmo dia: no endereço dos dados que faltam, a senha de uma URL some antes de ele ser
separado nas barras, e de um endereço `jdbc:` só sai o começo. Por fim, no mesmo dia: a anotação do OData no nome de uma
chave não conta nos sinais.

## Contexto

Um achado diz onde o dado está, e só mostra o valor se quem roda pede. O caminho da chave é o que leva a pessoa até ele.
Ele aparece em todo achado, e mudar a forma dele depois quebra o script de quem lê o JSONL.

Quem escolhe o nome das chaves é o site testado. Uma chave pode ter um ponto, uma aspa ou um caractere que apaga linhas
do terminal. Também pode ter 1 MB, com milhões de itens dentro.

### Os caminhos descartados

- **JSON Pointer,** `/props/users/0/email` ([RFC 6901](https://www.rfc-editor.org/rfc/rfc6901)). É um padrão, e não
  distingue o item de uma lista de uma chave chamada `0`.
- **O caminho normalizado do JSONPath,** `$['props']['users'][0]['email']` ([RFC
  9535](https://www.rfc-editor.org/rfc/rfc9535#name-normalized-paths)). É um padrão e não se repete. Cada nome vai entre
  quatro símbolos, `['` e `']`, e a pessoa lê isso em todo achado.
- **Juntar os nomes com ponto, sem escapar nada.** A chave `a.b` e a chave `b` dentro de `a` teriam o mesmo caminho.
- **Escrever o caminho de todos os lugares.** Um milhão de itens dentro de uma chave de 1 MB daria 1 TB de texto.

## Decisão

- **O caminho é escrito como `props.users[0].email`.** Um item de lista é o número dele entre colchetes.
- **Um nome só fica solto se tem o que o Unicode chama de letra ou número, e `_`, e não começa por número.** Uma letra
  com acento conta, se for um caractere só. Os outros vão entre colchetes e aspas: `props.textos["pedidos.index"]`,
  `props["0"]`, `props[""]`.
- **O que não está debaixo de nenhuma chave fica na raiz, e o caminho dela é vazio:** `""` no `jsonl` e `(raiz)` no
  `text`. No `jsonl`, `null` já quer dizer que o caminho foi omitido. Só um JSON que é um texto ou uma lista com um
  texto tem um dado assim. Nenhuma página lida hoje tem essa forma, e uma resposta de uma navegação gravada pode ter,
  como a que é só um token. Uma chave de nome vazio continua a sair como `[""]`.
- **Num texto que é um JSON, o caminho segue por dentro dele, sem marca:** `data[0].meta.password`, em que `meta` é um
  texto. Um valor é um texto ou um objeto, e não os dois, então dois lugares continuam sem ter o mesmo caminho. O outro
  caminho era marcar a passagem, como `JSON.parse(data[0].meta).password`. Ele avisa quem vai abrir o JSON, e quebra
  quem filtra o resultado pelo começo do caminho. O que se perde: no `jq`, é preciso um `fromjson` ali ([como
  fazer](../reference/output.md#como-achar-a-resposta)).
- **No Livewire, o caminho é o do dado, e não o do JSON cru:** `data.user.password`, e não `data.user[0].password`. Ele
  escreve cada array como um par, e o `[0]` de cada nível não diz nada a quem lê o código do componente. O que se perde:
  quem abre o JSON com o `jq` precisa pôr o `[0]` de volta, ou o `[1]` na chave de um model.
- **No Nuxt, o caminho também é o do dado:** `data.account.user.password`. O JSON cru é uma lista de posições, e o
  caminho nela seria só um número. Os tipos em volta de um valor não aparecem, e `state.accessToken` está escrito como
  `$saccessToken`. Numa lista com muitos buracos, em que o `devalue` só grava os itens que existem, o número é a ordem
  entre eles, e não o original. Nas outras, o buraco sai nulo, e o número é o original. Num `Map`, uma chave simples
  vira nome, e um par que não pode virar, como o que tem um objeto na chave, vai para uma lista chamada `entries`. O que
  se perde: nenhum programa segue esse caminho no JSON cru.
- **Dentro das aspas, `"` e `\` levam uma barra antes.** Um caractere de controle, inclusive os de direção do texto, um
  invisível e um acento escrito à parte saem como `\u{1b}`.
- **Um nome que é, ele mesmo, um dado sai como a posição da chave:** `props.clientes["…3"].password`, e não
  `props.clientes["ana@loja.exemplo"].password`. O resultado vai para o log de um CI e para um relatório, e quem o lê
  não espera um dado pessoal ali. A posição conta a partir de 0, na ordem dos bytes do nome, em que as chaves são
  percorridas. No JSON cru, `jq '.props.clientes | keys[3]'` devolve o nome. No Livewire e no Nuxt esse comando não
  serve, porque o caminho não é o do JSON cru. Um nome de verdade que começa por `…`, ou que acaba em `…` e algarismos,
  sai com esse sinal escapado, como `\u{2026}`.
- **Os parâmetros de uma busca também saem como a posição da chave,** e o que vem antes deles fica:
  `ROOT_QUERY["clientes…1"].password`, e não `ROOT_QUERY["clientes({\"nome\":\"maria\"})"].password`. O Apollo, o Relay,
  o SWR e outras bibliotecas os escrevem no nome ([quem
  escreve](../framework-sources.md#um-parâmetro-no-nome-de-uma-chave)), e um nome de pessoa ou uma placa ali não tem
  sinal nenhum. Onde os parâmetros começam está no
  [ADR-0020](0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#que-valor-conta-numa-regra-de-nome). O nome
  some inteiro em quatro casos: não há nada antes deles, o que há parece um dado, uma regra que só olha o valor acha o
  nome todo, como num endereço `otpauth://`, ou o corte cai no meio de um e-mail ou de um `usuario:senha@servidor`, como
  em `ana:segredo?1@loja.exemplo`. O corte cai no meio em dois casos: o que sobrou tem um `:` fora do `://` e há um `@`
  depois dele, ou depois dele há o `@` de um e-mail, sem `=` nem aspa entre os dois. O `@` conta também escrito `%40`. O
  outro caminho era sumir sempre com o nome inteiro: no `ROOT_QUERY`, toda consulta com argumentos sairia como `["…1"]`,
  e ninguém saberia qual vazou.
- **Cinco sinais dizem que um nome é um dado.** O primeiro é a forma de uma regra que só olha o valor, no nome todo ou
  no meio dele, como uma chave da Stripe depois de `cache:` ou num pedaço de um endereço. Os outros são um `@` com um
  texto dos dois lados, contando antes dele os sinais que um e-mail aceita, como `_` e `!`, menos a barra, por causa de
  nomes como `pacotes/@loja`, e depois o `[` de um endereço IPv6; 7 algarismos ou mais, sem nenhuma letra entre eles; um
  UUID; e um trecho de 12 letras ou algarismos seguidos, ou mais, com cara de sorteio. Ele tem cara de sorteio se troca
  entre letra e algarismo 4 vezes ou mais, ou se as palavras têm em média menos de 3 caracteres. O nome é conferido
  depois de desfeita uma vez a codificação de URL, em que `%40` é `@`. O primeiro sinal olha também o nome como veio: um
  endereço `otpauth://` com um acento codificado perde a forma quando ele é desfeito. Num nome como
  `pedidos@odata.count`, a [anotação do
  OData](0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#o-dado-que-é-o-nome-da-chave) não conta, e os
  sinais olham só o `pedidos`.
- **O nome e o endereço dos dados que faltam numa página seguem a regra dos cinco sinais,** e não a dos parâmetros. O
  nome some inteiro, porque não tem posição. Num endereço, que começa por `/`, `http://` ou `https://` e não tem `?`, só
  some o pedaço entre barras que tem o sinal: `/clientes/…/_payload.json`. Antes disso, o usuário, a senha e o servidor
  de uma URL que está dentro dele viram um `…` só, porque a senha pode ter uma barra:
  `/p/postgres://…/loja/_payload.json`. De um endereço `jdbc:`, só sai o começo, e some também o `/_payload.json`:
  `/p/jdbc:oracle:…`. [O que conta como
  senha](0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#o-que-sai) é igual com o
  `--har`. Com o `--har`, some mais: [só fica o que parece
  rota](0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#o-que-sai).
- **Dois lugares do mesmo payload nunca têm o mesmo caminho.** Um teste compara todas as combinações de até três passos
  com os nomes mais difíceis.
- **Com o `--har`, uma linha do `text` pode valer por vários lugares,** se neles o caminho só muda no número do item de
  uma lista ou na posição de um nome trocado. Em `["clientes…1"]`, o `clientes` também tem de ser igual. Sai o primeiro
  caminho, com a conta: `data[0].password (350 lugares, em 7 respostas)`. O que mais precisa ser igual está no
  [ADR-0022](0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#o-que-sai). No `jsonl`,
  cada lugar continua com a sua linha e o seu caminho, e a saída do `--html` não muda.
- **`pick_from_places`, em `places.rs`, percorre o payload inteiro** e entrega cada chave e cada item de lista,
  inclusive os que são um objeto ou uma lista. O caminho só é escrito quando alguém o pede.
- **Um caminho tem no máximo 127 passos,** o máximo que a `serde_json` lê. Acima disso, a função devolve a falha
  `TooDeep`, sem nenhum resultado parcial. Dentro de um texto que é um JSON, os passos continuam a conta, e um que
  passaria do limite não é aberto: só ele conta como não lido.

## Consequências

- Quem conhece JavaScript ou `jq` lê o caminho sem explicação.
- As chaves saem na ordem dos bytes do nome, com `Zebra` antes de `abacate`, e não na ordem da página, porque é assim
  que a `serde_json` as guarda.
- **Uma chave repetida no mesmo objeto conta uma vez,** com o último valor, como no navegador. O primeiro continua no
  HTML, e a ferramenta não o examina.
- **O caminho ainda pode ter um dado que os sinais não veem:** nome de pessoa, nome de usuário, placa, passaporte, o
  CNPJ novo com letras e pontos, uma senha que parece palavra, um usuário num servidor com o nome de uma anotação do
  OData, como `ana@count`, um e-mail com o nome entre aspas, um dado codificado duas vezes, um e-mail ou um
  `usuario:senha@servidor` com `/`, `)`, `;` ou outro `@` logo antes do `@`, uma URL sem servidor e com uma barra na
  senha, como `postgres://loja:senha/forte@/loja`, um endereço `otpauth://` com um acento sem codificar e um texto
  antes, um endereço IPv6 ou MAC, um IPv4 com até 6 algarismos, um código de até 11 letras, um código longo partido por
  um sinal, como `-`, `_`, `+` ou `/`, um token só de maiúsculas ou só de minúsculas que nenhuma regra conhece, e um
  parâmetro sem a forma que o programa conhece, como em `Cliente:maria-silva`, `cliente-maria-silva`,
  `/clientes#maria-silva`, `/clientes;nome=maria-silva`, `%2Fclientes%3Fnome%3Dmaria` e `clientes/maria
  silva?placa=ABC1D23`, que tem um espaço e não começa por `/` nem por `https://`. Aparece também a senha de uma conexão
  que nenhuma regra conhece, como `jdbc:oracle:thin:loja/flamengo@//banco.exemplo/loja`. O que vem antes dos parâmetros
  segue a mesma lista: `/clientes/maria-silva?cpf=52998224725` sai como `/clientes/maria-silva…0`. De tokens sorteados
  com maiúsculas, minúsculas e algarismos, passaram 6,7% dos de 12 letras e 3% dos de 16. Com `_` e `-` no sorteio,
  passaram 15% dos de 21 letras, e de 16 letras em base32, 29%. Por isso a documentação não promete que nenhum dado
  aparece ([privacidade](../contributing/privacy.md)).
- **Num endereço, um dado que tem uma barra vira dois pedaços ou mais, e cada um é conferido sozinho.** Um CNPJ em
  `/clientes/00.000.000/0000-00` sai como `/clientes/…/0000-00`. De 1.000 hashes bcrypt sorteados, 569 tinham uma barra,
  e 358 desses deixaram um pedaço à mostra, em 2026-12-30. Se nenhum pedaço tem o sinal, o dado sai inteiro, como em
  `/clientes/529982/24725`. Com a barra escrita como `%2F`, ele some inteiro. A senha de uma URL segue outra regra, com
  [os limites dela](0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#consequências). Com
  o `--html`, se a senha começa como uma porta, aparecem também o usuário e esse começo:
  `/p/postgres://loja:12345/forte`.
- **Some também um nome útil,** como uma data, um código de barras, um horário, como `08:00-18:00`, e uma versão, como
  `vue@3.4.1`. No Nuxt, a chave automática do `useFetch` quase sempre vira `data["…0"]`: em 20 mil sorteadas na mesma
  forma, foram 90% das do Nuxt 4 e 99,6% das do Nuxt 3. A de um componente de servidor perde junto o nome dele. Uma
  lista ou um objeto do SWR ou do Pinia Colada perde a rota, e uma rota escrita como expressão regular, como a
  `/wp/v2/posts/(?P<id>[\d]+)` do índice do WordPress, o que vem depois do `(`. O mesmo vale para uma rota com um trecho
  opcional, como `/clientes/:id?/editar`, e para um seletor de CSS, como `&:has(input:checked)`.
- **Os limites foram medidos em 2026-12-29 e 2026-12-30.** Em 45.657 nomes públicos de contratos de API, traduções e
  tabelas, que não serviram para escolhê-los, 18 são trocados à toa, como `openInANewTab`. Em 249 achados nos exemplos
  de seis APIs públicas, nenhum caminho mudou. Naqueles 45.657 nomes, trocar todo trecho de 32 caracteres seguidos, no
  lugar do último sinal, perderia 3.053, e mostrar só o nome com forma de variável, 5.268. Não foi medido com que
  frequência um site usa um dado como nome de chave.
- **A posição muda se uma chave entra ou sai do objeto,** como num item de lista. Quem compara duas execuções vê
  caminhos trocados.
- **Uma regra nova que só olha o valor também passa a esconder nomes de chave,** até os que só têm a forma dela no meio,
  como `task_live_` seguido de 16 letras ou mais. Com as regras de 2027-01-01, procurar no meio não escondeu nenhum a
  mais daqueles 45.657 nomes.
- **Procurar a forma no meio do nome custa mais do que comparar o nome todo.** Numa página com 9 MB de nomes de dados
  que faltam, o tempo foi de 2 para 3,4 segundos. Numa página comum, não muda.
- **Dois nomes que faltam numa página e são dados viram um `…` só,** e a conta deles fica menor.
- **Os caminhos podem esgotar a memória.** A chave pode ser enorme, e o site também escolhe quantos achados há dentro
  dela: 200 achados numa chave de 5 MiB dão 1 GB. Por isso quem procura os achados tem um teto para os caminhos, e o
  achado que passa dele sai sem o caminho
  ([ADR-0020](0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#os-achados)).
- **Dois payloads da mesma página podem ter o mesmo caminho,** como dois componentes do Livewire. Por isso a saída
  `text` põe o número do payload ao lado do framework, como `Inertia #2`. Ele conta também os que falharam.
- Um nome em hebraico ou árabe sai como está, e um programa que reordena o texto pode mostrar os passos trocados. Um
  nome em hindi ou tailandês pode sair com escapes.
- **Quem diz o que é letra e o que é invisível é a biblioteca padrão do Rust,** e a resposta muda com a versão.
  `places.rs` tem uma lista dos brancos que ela deixa passar, e a lista pode não estar completa. Em 2026-12-27, 4.290
  caracteres de controle, de formato, de espaço ou invisíveis foram conferidos no Rust 1.85 e no 1.100, e todos saíram
  escapados.

## Rever quando

Quem lê o JSONL precisar entregar o caminho a uma ferramenta que só aceita um dos dois padrões.
