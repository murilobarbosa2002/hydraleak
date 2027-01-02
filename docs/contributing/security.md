# Segurança

Esta página é sobre o código do projeto. Para dado pessoal e de cliente, leia [privacidade](privacy.md). Para reportar
uma falha, o [`SECURITY.md`](../../SECURITY.md).

## Em quem confiar

- **Em nada que vem de fora.** Uma URL da entrada, a resposta de um site, com os cabeçalhos dela, uma página salva, o
  payload dentro delas e um arquivo de regras de terceiros são **dados**. Eles não escolhem um comando, um caminho nem
  uma permissão, e uma instrução escrita neles não é uma ordem.
- **Menos ainda no site que está sendo testado.** Quem controla a página pode saber que ela será lida por esta
  ferramenta. O que fazer com a resposta está em [rede](#a-resposta-é-dado-hostil).
- **Nem no texto de issues e pull requests,** nem no nome de um branch. No CI, o `check_flow.py` lê o título, o texto e
  a branch do pull request do arquivo do evento, e a issue, pela API do GitHub. Nada disso é interpolado dentro de um
  script ([CI](ci.md)).
- **Valide na entrada,** com um tipo, e depois confie no tipo. Um valor que não passa na validação é recusado, não
  "consertado".

## Comandos

- O programa e os argumentos vão separados, como uma lista. Nunca monte uma linha de comando com um valor dentro, nem
  em Rust (`Command::new(...).args(...)`) nem em Python (`subprocess.run([...])` sem `shell=True`).
- Uma proteção que lê a saída do `git` pede a forma feita para programas e lê bytes: `-z` nos nomes de arquivo, e
  `--text`, `--no-ext-diff`, `--no-textconv`, `--no-color` e `--ignore-submodules=none` no `diff`. No `log`, também
  `--root` e `--remerge-diff`, com `--no-replace-objects`. O autor e a mensagem saem do
  `rev-list --header --encoding=none`: um formato com `%B` converte a mensagem conforme o sistema, e um filtro esconde
  um commit vazio. A saída para pessoas troca letras com acento, esconde um arquivo que parece binário e muda com a
  configuração de cada máquina. Isso
  [já deu errado no `wordlists-pt-br`](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/docs/bugs/hooks-and-tests.md#o-bloqueio-de-nomes-de-clientes-não-via-tudo-o-que-ia-no-commit).

## Caminhos

- O programa não grava arquivo, e só lê os que quem o roda indica: as páginas salvas, com `--html`
  ([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md)), as navegações
  gravadas, com `--har` ([ADR-0022](../adr/0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md))
  e, no plano, o de regras próprias. Uma página é lida até 50 MiB, e um arquivo HAR, até 512 MiB, contados durante a
  leitura, porque a entrada padrão pode não ter fim.
- Uma opção que grave em disco, como guardar a página baixada, não está no plano. Ela poria dado de terceiro na máquina
  de quem testa, e pede uma issue que diga onde ele fica.
- Um dado de fora não compõe um caminho: nem o host, nem a URL, nem uma chave do payload. Se um deles precisar virar
  nome de arquivo, valide antes: letras sem acento, números e hífen, sem ponto nem barra. Isso [já deu errado no
  `wordlists-pt-br`](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/docs/bugs/collection.md#o-nome-de-um-setor-podia-levar-a-coleta-a-escrever-fora-da-pasta-dela).
- `data/` e `findings/` são as pastas para o que é só da sua máquina, e o Git as ignora. Ignora também um arquivo HAR,
  em qualquer pasta.

## Rede

O `hydraleak` vai usar a rede, e só o programa a usa: a biblioteca recebe o texto da página, e o `clippy` recusa a rede
nela ([ADR-0014](../adr/0014-the-library-only-has-rules-and-the-program-lives-in-src-bin-hydraleak.md)). O cliente HTTP
ainda não existe. Falar só com as URLs recebidas, uma por vez e com um limite de requisições configurável, está decidido
no ADR-0016. Não usar a rede com `--html` está no ADR-0017, e com `--har`, no ADR-0022. O resto desta seção é a proposta
para ele, a confirmar na issue que o criar, menos o que já tem código: [o arquivo HAR](#um-arquivo-har), os limites do
payload e dos JSON guardados em texto, a busca que não recomeça a cada tag, o nome conferido uma vez só, o escape do
caminho da chave, a troca do nome que é um dado e os tetos dos caminhos, dos valores e dos achados. Menos o arquivo HAR,
eles ficam em `json_reader.rs`, `devalue.rs`, `json_in_text.rs`, `html_pieces.rs`, `places.rs`, `extraction.rs`,
`findings.rs` e `found_value.rs`.

### Com quem ele fala

- **Só com as URLs que recebe** ([ADR-0016](../adr/0016-hydraleak-only-requests-the-urls-it-receives.md)). Ele não segue
  links, não adivinha caminhos e não varre endereços. Um endereço achado na página ou no payload é dado, e nunca vira
  requisição, nem quando ele é o dos dados que faltam no HTML
  ([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#a-página-que-só-traz-o-endereço-dos-dados)).
  Os endereços de um arquivo HAR também não: um teste cita nele um servidor em `127.0.0.1` e confere que ninguém o
  chamou.
- **Com mais ninguém:** nenhuma telemetria, nenhuma busca de versão nova e nenhuma consulta a serviço de terceiros.
- **Num ritmo limitado.** O programa pede uma página por vez, e o limite de requisições é configurável
  ([ADR-0016](../adr/0016-hydraleak-only-requests-the-urls-it-receives.md#decisão)). O plano é o timeout também ser. Quem
  não passa nenhuma opção também tem um limite. Os valores padrão ainda não foram definidos.
- **Os testes não usam a rede externa.** Os de um extrator leem o HTML salvo em `testdata/`. Um teste do cliente HTTP
  fala com um servidor que ele mesmo abre em `127.0.0.1`.

### A resposta é dado hostil

- **HTML quebrado não derruba a ferramenta.** Cada extrator tem teste com página malformada, e o
  [fuzzing](testing.md#fuzzing) é planejado. Um payload que não deu para ler sai como erro daquela página, e as outras
  continuam.
- **Uma resposta enorme não esgota a memória.** A leitura para num tamanho máximo, contado depois de descomprimir:
  poucos megabytes comprimidos podem virar gigabytes. O valor ainda não foi definido.
- **Um payload aninhado demais não estoura a pilha.** A `serde_json` recusa 128 níveis ou mais, e um teste confere com
  5.000. Um extrator que lê outro formato, ou que monta o objeto depois do JSON, precisa do limite dele. O do Nuxt o tem
  em `devalue.rs`, e monta sem recursão. O passo que percorre as chaves recusa um caminho com mais de 127 passos, e isso
  chega tarde para quem monta o objeto: só descartar um `Value` com 20 mil níveis derrubou um programa de teste, numa
  pilha de 2 MiB, em 2026-12-27.
- **Um payload enorme não é lido.** Um extrator lê no máximo 10 MiB por página, somando os payloads do framework dele.
  Um JSON hostil desse tamanho ainda ocupa perto de 1 GiB de memória.
- **Um payload pequeno não vira um enorme.** Na lista do Nuxt, um valor pode ser citado muitas vezes. O que é copiado
  soma até 100 vezes o tamanho da lista, e no máximo 10 MiB por página. Cada citação paga antes de ser lida: um payload
  de 2 MiB, em que a leitura de uma chave repetida não pagava, levou quase três minutos, em 2026-12-29. Só com os 10
  MiB, uma página de 3 KB, em que uma lista cita 760 vezes outra, levava 2 segundos. Medido em 2027-01-01, ela leva 0,1,
  e um arquivo HAR de 3 MiB, com mil respostas iguais a ela, 56.
- **Um texto dentro do outro não multiplica a memória.** Um JSON num texto é aberto com um limite de 10 MiB por página
  ou por resposta, em `json_in_text.rs`, somando as camadas. Sem ele, um corpo de 2 MiB com 120 camadas usou 285 MiB num
  protótipo, e com ele, 22. Em páginas de 7 a 9 MiB feitas para gastar, em 2026-12-31, o dado num texto levou até 2,1
  segundos, numa, e usou até 737 MiB, noutra. O mesmo dado fora de um texto levou até 2,3 segundos e usou até 801 MiB.
- **Uma busca para a frente não recomeça a cada tag.** Procurar o próximo `</svg>` a cada `<script>` levou 38 segundos
  numa página de 480 KB feita para isso, e 0,2 segundo com a posição guardada, medido em 2026-12-28. Quem procura guarda
  a posição, como o `ClosingTags`, em `html_pieces.rs`, e um teste roda duas páginas dessas.
- **Muitos achados não esgotam a memória.** O site escolhe o nome das chaves e quantos achados há. O caminho de um
  achado deixa de ser escrito quando os nomes nele passam de 10 KiB, ou quando os caminhos da página ou da resposta
  chegam a 10 vezes o tamanho dela ou a 10 MiB. O achado sai mesmo assim. E uma página ou uma resposta dá até um achado
  para cada 2 bytes dela, em `findings.rs`: os outros não saem, e ela conta como examinada em parte
  ([ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#os-achados)).
- **Os valores mostrados têm teto.** Com `--show-values`, cada um guarda até 8 KiB, e os de uma página ou de uma
  resposta somam até 10 vezes o tamanho dela, e no máximo 10 MiB, em `findings.rs` e `found_value.rs`. Numa página de
  8,6 MiB com 450 mil achados, a memória foi de 380 para 414 MiB, e o tempo ficou igual, em 2026-12-31. Sem a opção,
  nenhum valor é copiado.
- **Um nome é conferido uma vez, e não a cada achado.** Saber se o nome de uma chave é um dado custa mais que
  escrevê-lo. Com 480 mil achados debaixo de uma chave de 10 KB feita para isso, um protótipo levou 97 segundos
  conferindo de novo a cada um, e 4 guardando a resposta, em 2026-12-29. Quem a guarda é `SeenStep`, em `findings.rs`.
  Um teste roda uma página com 40 mil achados, que sem a resposta guardada passa do limite de tempo dele.
- **Uma resposta que nunca termina não prende o programa.** O timeout vale para a requisição inteira, e não só para a
  conexão.
- **A resposta não escolhe caminho nem comando,** e nada nela é executado: a ferramenta não roda o JavaScript da página.
- **O que vem da página não chega cru ao terminal.** O caminho da chave, o valor de um achado e o nome ou o endereço dos
  dados que faltam no HTML são escritos por quem controla o site. Um caractere de controle neles pode apagar linhas ou
  mudar o que a pessoa lê, então sai escapado. Isso já tem código em `places.rs`, `shown_value.rs` e `report.rs`
  ([ADR-0019](../adr/0019-a-key-path-reads-like-code-and-no-two-places-share-one.md)). No `jsonl`, quem escreve é o
  serializador, e nunca uma concatenação de texto. Dos caracteres de controle, ele só escapa os que vêm antes do espaço:
  o `json_lines.rs` escapa também o DEL e tudo o que não é ASCII.
- **O dado que o programa reconhece num nome de chave é trocado na biblioteca.** No caminho, quem diz o que pode sair é
  `Rules::part_to_show`, e no nome dos dados que faltam numa página, `Rules::take_for_data`. Num endereço,
  `hide_the_passwords`, de `address.rs`, esconde antes a senha de uma URL e o que vem depois do começo de um `jdbc:`. A
  troca é feita em `places.rs` e em `extraction.rs`, antes do `text` e do `jsonl`. Nem todo dado é
  [reconhecido](../adr/0019-a-key-path-reads-like-code-and-no-two-places-share-one.md#consequências). `Place::key` e
  `Place::path` devolvem o nome como ele veio: um formato que os use, como o `wlbr`, precisa fazer a troca.

### Um arquivo HAR

O navegador de quem testa grava o arquivo, mas o corpo, o tipo e parte do endereço de cada resposta são escolhidos pelos
sites. Ele pode trazer também a senha e a sessão de quem gravou
([privacidade](privacy.md#a-saída-da-ferramenta-e-o-html-salvo)).

- **É lido uma resposta por vez,** em `har.rs`, até 512 MiB de arquivo, 50 MiB por corpo e 2 MiB por endereço, tipo ou
  outro texto. O JSON de cada resposta tem o limite de um payload, 10 MiB. Um arquivo maior, cortado ou com um erro é
  examinado até ali e conta como não lido.
- **Os cookies, o corpo das requisições e o valor dos cabeçalhos não são guardados,** menos o do `Content-Length`. Um
  teste troca todos eles e os valores do corpo das respostas, e confere que a saída sem `--show-values` não muda um
  byte. O `Debug` de uma resposta não mostra o corpo nem o endereço dela.
- **De um endereço só sai o que parece rota,** até cerca de 300 bytes, e de um método, só uma palavra de até 20 letras.
  O resto vira `…`, e com ele a forma de uma chave que uma regra conhece, um caractere de controle ou uma sequência de
  escape do terminal. Quem mostrar um deles usa `show_address` ou `show_method`, de `address.rs`, e nunca o texto do
  arquivo
  ([ADR-0022](../adr/0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#o-que-sai)).
- **Um corpo perdido espera o fim do arquivo,** porque outra resposta pode tê-lo. Para isso, `lost_bodies.rs` guarda no
  máximo 300 mil anotações, que dão para ao menos 100 mil respostas. A partir daí, um corpo perdido conta como perdido
  na hora.
- **Uma página que espera dados também espera o fim do arquivo.** O que ela guarda até lá, os nomes, os endereços e um
  tanto fixo por página, tem um teto de 16 MiB para o arquivo todo, em `later_data.rs`. Passando dele, a página sai na
  hora, em parte. Cada lugar traz no máximo 100 nomes: acima disso, a página sai no fim, em parte, mesmo que os dados
  tenham vindo. Os achados não ficam com ela: no `jsonl` já saíram, e no `text` esperam em `joined_lines.rs`. Medido em
  2026-12-30 com arquivos feitos para gastar isso: de 14 a 100 MiB, levaram de 4 a 79 segundos, com até 66 MiB de
  memória.
- **As linhas do `text` também esperam,** para as repetidas saírem numa só. As guardadas têm um teto de 32 MiB juntas,
  em `joined_lines.rs`. Passando dele, elas saem e a junção recomeça, e o mesmo lugar pode aparecer em duas linhas. Foi
  o que aconteceu num arquivo inventado com 250 mil chaves diferentes, em 2026-12-30. O `jsonl` não junta linhas.
- **Uma resposta pequena não dá muitos caminhos longos.** Quem procura os achados recebe o tamanho da página ou da
  resposta, e os caminhos dela somam até 10 vezes isso. Um teto igual para todas deixava um arquivo de 1 MiB, com 30
  respostas de 29 KB, escrever 302 MiB no `jsonl`, e 824 com acentos nos nomes. Com o teto novo, medido em 2027-01-01,
  são 22 MiB, e 36 com os acentos. O dos valores conserta outro caso: um arquivo de 0,9 MiB com uma lista do Nuxt, que
  cita muitas vezes o mesmo texto, foi de 270 para 17 MiB com `--show-values`, e para 11 com o limite da própria lista.
- **O `jsonl` ainda sai muito maior que o arquivo.** Cada achado é uma linha completa, com o nome do arquivo e o
  endereço da resposta. Em 2027-01-02, com um nome de arquivo de 6 letras, um JSON comum de 1 MiB feito para isso
  escreveu 238 MiB, e uma página em que dois frameworks leem o mesmo script, 440. Com uma lista do Nuxt, um arquivo de
  14 KB escrevia 141 MiB, e escreve 6 com o teto dos achados. O pior de 1 MiB escreve 571 MiB, e 604 com
  `--show-values`. Um nome de arquivo muito longo e com letras fora do ASCII, que vai em toda linha, levou isso a 1,03
  GiB. Isso é um [ponto fraco conhecido](#pontos-fracos-conhecidos). A memória não cresce, mas o disco de quem guarda o
  resultado pode encher.

O tempo e a memória residente do programa no `text`, medidos em 2026-12-30 com arquivos inventados, no Windows, com
outros programas rodando na mesma máquina. No `jsonl`, a navegação comum levou 32 segundos:

| Arquivo | Tamanho | Tempo | Memória |
| --- | --- | --- | --- |
| Uma navegação comum, com 1 milhão de achados | 506 MiB | 21 segundos | 9 MiB |
| Só listas de clientes | 506 MiB | 106 segundos | 7 MiB |
| Cada achado com uma chave diferente | 250 MiB | 55 segundos | 42 MiB |
| 299 mil corpos perdidos | 45 MiB | 3 segundos | 66 MiB |
| 299 mil corpos perdidos, com endereços de quase 300 bytes | 119 MiB | 5 segundos | 143 MiB |

A leitura tem um caso pior: um arquivo de 512 MiB com um texto só, que a `serde_json` junta antes de entregar. Ele pediu
517 MiB residentes e 771 reservados.

## Segredos

- Nenhum segredo no código, em arquivo de configuração versionado, em log, em mensagem de erro ou em argumento de um
  comando que o projeto monta. Como quem testa passa o cabeçalho dele está [em aberto](#em-aberto).
- **O cabeçalho que quem testa passa é segredo.** Um `Cookie` ou um `Authorization` abre a sessão de alguém, e o plano é
  aceitar qualquer cabeçalho. O valor nunca aparece em log, em mensagem de erro nem na saída, em nenhum formato. O
  tipo que o guarda não o mostra no `Debug`, e um teste confere que ele não sai. Um erro cita só o nome do cabeçalho.
- **A URL também pode levar um segredo,** na query, em `usuario:senha@` ou no caminho, como o token de uma troca de
  senha. Com `--har`, só saem o host e o que parece rota, e ainda passam um token só de letras que nenhuma regra conhece
  e um pedaço de uma senha numa forma que o programa não conhece, como `sqlserver://banco;password=` ([os
  casos](../adr/0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#consequências)). Com o
  `--html`, no endereço dos dados que faltam, uma senha numa dessas formas pode sair inteira. A URL de uma página
  baixada é parte da saída planejada, e quem guardar o resultado vai guardar esse segredo
  ([privacidade](privacy.md#a-saída-da-ferramenta-e-o-html-salvo)).
- O `gitleaks` roda em todo commit local e, no CI, nos commits de cada PR. O histórico inteiro, quem varre é o secret
  scanning do GitHub ([CI](ci.md#armadilhas-conhecidas)). Um achado é tratado como segredo exposto, não como falso
  positivo, até se provar o contrário.

## Dependências

Antes de adicionar uma, veja se o projeto já resolve o problema, quem a mantém, se ela roda algo na compilação
(`build.rs`) e quanto ela acrescenta. Depois rode `cargo deny check` (licenças, fontes, avisos de segurança) e
`cargo audit`. O CI roda os dois. Uma licença que o `deny.toml` não permite não entra sem uma discussão. Confira também
se o pacote traz o arquivo de licença: sem ele, a versão não é publicada. Num pull request que muda o `Cargo.lock`, quem
mostra isso é o job `build` ([CI](ci.md)).

## Pontos fracos conhecidos

Não os amplie, e diga no PR se uma mudança toca algum deles.

- **As regras são heurísticas.** Uma regra só acha o nome de chave ou o formato de valor que alguém escreveu nela.
  Nenhum achado não prova que a página é segura, e a saída e a documentação não podem dizer que prova.
- **Uma lista do Nuxt feita para gastar ainda prende o programa e enche o disco.** O tempo e o resultado crescem em
  linha reta com o arquivo, mas muito mais do que com um JSON comum. Dos arquivos montados para isso, em 2027-01-02, um
  de 1 MiB escreveu 571 MiB no `jsonl`, e um de 106 KB levou 2,6 segundos. Por essa conta, que é uma projeção, um
  arquivo de 512 MiB escreveria mais de 250 GiB ou levaria mais de três horas.
- **Nada confere o que entra em `testdata/`.** Nenhuma ferramenta sabe se um HTML saiu de um app de `labs/` ou de um
  site real. Quem barra é a revisão ([privacidade](privacy.md#a-saída-da-ferramenta-e-o-html-salvo)).
- **Uma trava de rede só existe na biblioteca.** Que o programa fale só com as URLs recebidas depende de teste e de
  revisão: nenhuma ferramenta recusa uma requisição a mais.
- **Os hooks são locais** e dá para contorná-los. A garantia no servidor é a
  [proteção da `main`](ci.md#o-que-bloqueia-o-merge) e o CI.
- **O bloqueio de nomes de clientes não tem essa garantia.** A lista só existe na máquina de quem a criou, e no CI o
  hook passa com um aviso.
- **Um pull request pode mudar o próprio check,** porque o CI roda a versão dele dos workflows e dos scripts. Num
  fork o token é só de leitura, e o merge depende de quem tem permissão de escrita. A revisão é que pega.

## Em aberto

Falta decidir, antes de escrever o cliente HTTP, e a decisão é de quem mantém o projeto:

- **O redirecionamento.** Ele leva a uma URL que ninguém passou, às vezes em outro host. Seguir sozinho pode mandar uma
  requisição para um sistema sem autorização, ou para um endereço interno da rede de quem testa, com o `Cookie` junto. O
  que se perde em cada caminho está no [ADR-0016](../adr/0016-hydraleak-only-requests-the-urls-it-receives.md).
- **O cabeçalho com URLs de hosts diferentes na entrada.** Se ele for para todas, o `Cookie` de um sistema chega a
  outro.
- **Como o valor do cabeçalho é passado.** Num argumento, ele fica no histórico do shell e na lista de processos da
  máquina.

## Quando algo falha

Recuse. Uma verificação que não pôde rodar não é uma verificação que passou. Uma falha de segurança encontrada no
caminho vai por um relatório privado do GitHub (`SECURITY.md`). Até o conserto ficar pronto, ela não aparece numa issue
pública, numa branch enviada nem no changelog ([o caminho](issues-branches-and-pull-requests.md#a-issue)).
