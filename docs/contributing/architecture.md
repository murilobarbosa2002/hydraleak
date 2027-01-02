# Convenções de arquitetura

Esta página diz onde entra o código novo. O que o projeto faz, e como usar o CLI, está no
[`README.md`](../../README.md).

**Hoje o programa examina páginas salvas do Inertia, do Livewire 3 e 4, do Next.js com Pages Router e do Nuxt 3 e 4,**
com `--html`, e as respostas de uma navegação gravada num arquivo HAR, com `--har`, e aplica as regras. O que está
marcado como planejado não tem código.

## O fluxo de dados

O caminho de cada página e de cada resposta de um HAR. Falta código para baixar, para extrair os outros frameworks e para
o formato `wlbr`:

```text
ler a entrada      programa     a lista de URLs, uma por linha, as páginas salvas de --html ou o arquivo de --har
baixar             programa     só as URLs recebidas. Com --html e com --har, nada
separar            biblioteca   só com --har: as respostas do arquivo, uma por vez
reconhecer         biblioteca   que framework gerou a página, pelo HTML. Numa resposta, antes, se ela é uma página,
                                um JSON, um formato sem leitor ou um tipo que não é examinado
extrair            biblioteca   o payload, no formato daquele framework. Um JSON comum é o próprio payload
percorrer          biblioteca   cada chave e cada item de lista, com o caminho dela, também num texto que é um JSON
aplicar as regras  biblioteca   em cada chave e valor, inclusive os aninhados
relatar            programa     texto ou JSONL: página, framework, caminho da chave, regra e severidade; o valor, se pedido.
                                Com --har, também o método, a rota e a posição da resposta.
                                Ou as linhas para o wlbr: rotas e nomes de campo
```

- **Cada passo recebe o que o anterior devolveu,** e não sabe como ele foi feito. Um extrator lê do mesmo jeito uma
  página que veio da rede e uma de `testdata/`.
- **O caminho é de mão única.** Nada que está na página volta para o passo de baixar: nem link, nem script, nem chamada
  de API ([ADR-0016](../adr/0016-hydraleak-only-requests-the-urls-it-receives.md)). O que fazer com um redirecionamento
  para outro host [está em
  aberto](../adr/0016-hydraleak-only-requests-the-urls-it-receives.md#em-aberto-redirecionamento-para-outro-host).
- **O arquivo HAR não é lido de uma vez.** O programa o abre, e o `har.rs` entrega cada resposta a `examine_navigation`,
  que a examina e a relata antes de receber a próxima. Só esperam o fim do arquivo as linhas do `text`, que saem juntas,
  um corpo perdido, que outra resposta pode ter, e uma página do Inertia ou do Nuxt que deixou dados para depois, que
  outra resposta pode completar
  ([ADR-0022](../adr/0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md)).
- **O valor achado só entra no relatório com `--show-values`.** Sem ela, a biblioteca nem o copia: o `Finding` diz onde
  o dado está. A opção chega à busca por `Wanted`, junto com as regras.
- **Uma página que falha não é uma página sem achado,** e não para as outras. As opções `--html` e `--format`, o código
  de saída de cada caso e o que sai quando o HTML só traz o nome ou o endereço dos dados estão no
  [ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md).

## Quero mudar isto, abro aquilo

Os arquivos são os de hoje, em `crates/hydraleak`. Os de `src/bin/hydraleak/` são o programa, e os outros de `src/`, a
biblioteca. Quem acrescenta um extrator ou a rede acrescenta a linha aqui no mesmo pull request.

| Quero mudar | Abro |
| --- | --- |
| Um argumento, uma opção ou o texto de ajuda | `src/bin/hydraleak/cli.rs`: `Cli`. O `help_template` põe os títulos da ajuda em português |
| O que o programa faz ao rodar, e as mensagens de uso errado | `src/bin/hydraleak/main.rs`: `main` |
| O que um extrator devolve, ou os motivos de uma falha de leitura | `src/extraction.rs`: `Extraction`, `Payload` e `Unreadable` |
| Que frameworks existem | `src/framework.rs`: `Framework`, com a lista `ALL`, o nome, o `id` do `jsonl` e a chamada de cada extrator |
| Que framework é conhecido e ainda não é lido, ou a marca dele | `src/unread_framework.rs`: `UnreadFramework` |
| Como as tags e os scripts são separados, inclusive numa página cortada | `src/html_pieces.rs`: `read_pieces` |
| Como uma página do Inertia é reconhecida e lida | `src/inertia.rs`: `extract` |
| Como uma página do Livewire 3 e 4 é reconhecida e lida, e como o par dele é desfeito | `src/livewire.rs`: `extract` |
| Como uma página do Next.js com Pages Router é reconhecida e lida | `src/next_pages_router.rs`: `extract` |
| Como uma página do Nuxt 3 e 4 é reconhecida e lida, com a configuração pública e o endereço dos dados | `src/nuxt.rs`: `extract` |
| Como a lista do Nuxt vira o dado, ou os limites da montagem | `src/devalue.rs`: `Unfolder` |
| O que é um literal JavaScript simples | `src/javascript_literal.rs`: `write_as_json` |
| O limite de tamanho dos payloads em JSON, ou o motivo de um JSON não ser lido | `src/json_reader.rs`: `JsonReader` |
| Como um arquivo HAR é lido ou reconhecido pelo começo, o que se guarda de cada resposta ou os limites dele | `src/har.rs`: `read_har` e `starts_as_a_har` |
| O caminho de uma navegação gravada, do arquivo ao relatório, ou a mensagem de um arquivo que não foi lido inteiro | `src/bin/hydraleak/navigation.rs`: `examine_navigation` e `describe_the_end` |
| O que aparece de um endereço ou de um método gravado no HAR, ou como um texto é reconhecido como endereço | `src/address.rs`: `show_address`, `show_method` e `is_an_address`. Quem esconde a senha de uma URL dentro do caminho é `hide_the_passwords`, que o `LeftOut::hiding`, de `src/extraction.rs`, também usa. A forma de uma regra de valor no meio de um pedaço é `Rules::know_a_shape_inside`, em `src/rules.rs`, com o `AnyPattern` de `src/value_pattern.rs` ([ADR-0022](../adr/0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#o-que-sai)) |
| Quando uma resposta de um HAR é examinada, se perdeu, veio cortada ou é de um formato sem leitor | `src/response.rs`: `examine_response`, com `starts_as_a_page`, em `src/html_pieces.rs`, e `has_a_whole_field`, em `src/whole_field.rs`. Um corpo perdido que a outra resposta do service worker tem não conta: `src/lost_bodies.rs`, `LostBodies` |
| Quando uma página que deixou dados para depois é completada por outra resposta do arquivo | `src/later_data.rs`: `LaterData`. Quem espera o fim do arquivo é `Navigation`, em `src/bin/hydraleak/navigation.rs` |
| Como o JSON que o Inertia ou o Nuxt busca depois é reconhecido e lido | `src/inertia.rs`: `is_a_page_object` e `read_payload`. `src/nuxt.rs`: `is_a_file_of_the_data` e `read_file`. Quem os chama é `examine_json`, em `src/response.rs` |
| Quando uma resposta conta como texto de tela, por ser uma tradução ou um formulário recusado | `src/text_of_the_screen.rs`: `find_text_of_the_screen` |
| O que o tipo declarado de uma resposta quer dizer, que formato conhecido ainda não tem leitor, ou o nome de um tipo na conta do que não foi examinado | `src/media_type.rs`: `MediaType::of`, `UnreadFormat` e `Kind`. A forma do corpo de um formato sem leitor fica em `src/unread_answers.rs`: `find_in_a_text` e `find_in_a_json`, que usam `is_an_update` e `is_an_old_update`, de `src/livewire.rs`, e `is_an_answer_with_data`, de `src/sveltekit.rs`, com `is_a_list_of_positions`, de `src/devalue.rs` |
| Que textos são abertos por serem um JSON, o limite deles ou quando um que não foi lido é dito | `src/json_in_text.rs`: `TextOpener` e `ClosedTexts`. Quem os abre no caminho é `pick_from_places`, em `src/places.rs` |
| Que lugares do payload são olhados, como o caminho de cada um é escrito ou até que profundidade | `src/places.rs`: `pick_from_places` e `Place::path_showing`. `Place::path` escreve todos os nomes, e só os testes o usam. O que está na raiz, sem nenhuma chave, é olhado por `PageSearch`, em `src/findings.rs` ([ADR-0019](../adr/0019-a-key-path-reads-like-code-and-no-two-places-share-one.md)) |
| Como os bytes de uma página viram texto, ou quando ela conta como vazia, ilegível ou cortada | `src/examination.rs`: `examine_page` |
| Quando uma página conta como lida, em parte, não lida ou sem framework conhecido, e por que motivos | `src/outcome.rs`: `Outcome::of`. Uma resposta de um HAR passa antes por `Verdict::of`, que separa as que não contam |
| Que caractere sai escapado na tela | `src/visible_text.rs` |
| Como um arquivo é aberto, e uma página, lida | `src/bin/hydraleak/reading.rs`: `open` e `read_page` |
| O tamanho máximo de uma página, que vale também para o corpo de uma resposta de um HAR | `src/examination.rs`: `LARGEST_PAGE_IN_MEBIBYTES` |
| As linhas do `text`, a conta final, a mensagem de uma página ou de uma resposta não lida, ou o código de saída | `src/bin/hydraleak/report.rs`: `Report` |
| Como o arquivo e a resposta aparecem numa linha, numa mensagem ou no `jsonl` | `src/bin/hydraleak/source.rs`: `Source` e `PlaceInAFile` |
| Que achados de um HAR viram uma linha só no `text`, ou o teto das linhas guardadas | `src/bin/hydraleak/joined_lines.rs`: `JoinedLines` |
| Os campos do `jsonl`, o código de um motivo ou o que sai escapado nele | `src/bin/hydraleak/json_lines.rs`: `Line` e `Cause` |
| Que valor sai com `--show-values`, e até que tamanho | `src/found_value.rs`: `ValueKeeper`. Quem diz o que a regra aceitou é `find_rules`, em `src/findings.rs`. Como ele aparece em cada formato é `src/bin/hydraleak/shown_value.rs` |
| Que chave uma regra acha, ou a severidade dela | `rules/rules.yaml`, na raiz do repositório |
| O formato do arquivo de regras, ou o que o recusa | `src/rules.rs`: `Rules::read` ([ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md)) |
| Como um nome de chave é partido em palavras | `src/key_words.rs`: `KeyWords` |
| Que nome de chave é, ele mesmo, um dado | `src/data_in_names.rs`: `looks_like_data`, com os sinais, `may_name_a_person`, com o que nunca faz texto de tela, `cut_an_address`, com o e-mail ou a senha que o corte dos parâmetros partiu ao meio, e `src/rules.rs`: `Rules::take_for_data`, que junta a forma das regras de valor, também no meio do nome. Quanto de um nome sai no caminho é `Rules::part_to_show`. Quem troca o nome é `Place::path_showing`, em `src/places.rs`, e `LeftOut::hiding`, em `src/extraction.rs` |
| Que anotação do OData, como a de `pedidos@odata.count`, não conta no nome de uma chave | `src/annotations_in_names.rs`: `without_the_annotation`. Quem a usa é `find_rules`, em `src/findings.rs`, para o achado, e `Rules::take_for_data`, em `src/rules.rs`, para o caminho e os dados que faltam |
| Onde começam os parâmetros no nome de uma chave, como os argumentos de uma consulta do Apollo | `src/parameters_in_names.rs`: `before_the_parameters`. Quem decide com ele fica em `src/rules.rs`: `Rules::hold_text_of_the_screen`, `KeyReadings`, para as regras de nome, e `Rules::part_to_show`, para o caminho |
| O que uma expressão regular do arquivo pode ter | `src/value_pattern.rs`: `ValuePattern::read` |
| A conta do CPF | `src/cpf.rs` |
| Que valor conta numa regra que só olha o nome, que nome passa pelas regras de valor, quando um rótulo é calado ou o teto dos caminhos e o dos achados | `src/findings.rs`: `PageSearch`. Que chave guarda texto de tela é `Rules::hold_text_of_the_screen`, em `src/rules.rs` |
| Que escritas não separam as palavras com espaço, para uma frase nelas ser um rótulo | `src/scripts_without_spaces.rs`: `has_words_without_spaces` |
| O que vale para todos os extratores e regras contra todas as páginas salvas | `tests/extractors.rs` |
| Que lints a biblioteca não pode desligar | `src/lib.rs`: o `forbid` |
| Que funções e tipos a biblioteca não pode usar | `clippy.toml`, na raiz do repositório |
| O que é conferido no programa inteiro | `tests/cli.rs`, para os argumentos, `tests/saved_pages.rs`, para o `--html`, `tests/navigations.rs`, para o `--har`, e `tests/values.rs`, para o `--show-values`. O que os três últimos dividem fica em `tests/running/mod.rs` |
| Uma dependência | `Cargo.toml` do pacote, e o `deny.toml`, na raiz, se a licença não estiver na lista ([segurança](security.md#dependências)) |
| O número da versão | Nada à mão: o `just release` muda o `Cargo.toml` da raiz ([versões](../releases/README.md#fechar-uma-versão)) |

O `clap` diz que um argumento é inválido, e o programa escreve a mensagem: a do `clap` é em inglês e repete o que foi
digitado. O código de saída é 2, o mesmo que o `clap` usa.

## Camadas

A direção é uma só: o programa usa as regras, e uma regra não usa o programa, a rede, o disco nem a tela. O porquê e as
travas estão no [ADR-0014](../adr/0014-the-library-only-has-rules-and-the-program-lives-in-src-bin-hydraleak.md).

**A palavra "regra" tem dois sentidos aqui.** A camada de regras é a biblioteca inteira: tudo o que decide a partir de
valores, inclusive um extrator. Uma regra de detecção é uma entrada de `rules/rules.yaml`, como a do nome `password`.

### Hoje

| Camada | Guarda | Pode usar |
| --- | --- | --- |
| Regras | A biblioteca, em `src/`: o `lib.rs`, com as travas, o que um extrator devolve, a lista dos frameworks, a dos conhecidos e ainda não lidos, os extratores do Inertia, do Livewire 3 e 4, do Next.js com Pages Router e do Nuxt 3 e 4, o passo que percorre as chaves, as regras, o exame de uma página inteira, a leitura de um arquivo HAR, o exame de cada resposta dele e o que aparece de um endereço | A biblioteca padrão, sem disco, tela, rede, ambiente nem relógio, e crates que só transformam dados |
| Programa | `src/bin/hydraleak/`: `main.rs` (o ponto de entrada), `cli.rs` (os argumentos), `reading.rs` (a leitura), `navigation.rs` (uma navegação gravada, do arquivo ao relatório), `report.rs` (a saída e o código), `source.rs` (o nome do arquivo e da resposta na saída), `joined_lines.rs` (as linhas juntas do `text`), `json_lines.rs` (as linhas do `jsonl`) e `shown_value.rs` (o valor de um achado) | Tudo |

A biblioteca não consegue importar o programa, porque os dois são crates diferentes. E o `clippy` recusa o disco, a
tela, a rede, o ambiente e o relógio dentro dela:

- O `lib.rs` liga cinco lints com `forbid`, e nenhum `#[allow]` da biblioteca os desliga. Dois leem a lista do
  `clippy.toml`, e três recusam `println!`, `eprintln!`, `dbg!` e parecidos.
- Quem recusa é o `just lint`, o hook de commit e o CI. O `cargo build` aceita.
- A lista é função por função: uma função nova da biblioteca padrão ou de uma crate passa até entrar nela. **Ao
  acrescentar uma linha,** use o que ela proíbe num arquivo da biblioteca e veja o `just lint` recusar. Um caminho
  escrito errado só gera um aviso, e o lint continua verde.
- **O cliente HTTP não está na lista, porque ainda não foi escolhido.** Os tipos e as funções dele que fazem requisições
  entram no `clippy.toml` no mesmo pull request que o traz. Sem isso, a biblioteca o alcança: as dependências são do
  pacote, e não de cada lado.
- Um `println!` dentro de uma `macro_rules!` da própria biblioteca também passa. Ela não tem nenhuma hoje.

### Para onde vai

O que está planejado já tem lado. O nome dos arquivos sai na issue de cada parte.

| Parte (planejada) | Lado |
| --- | --- |
| Os outros extratores | Biblioteca, com **um arquivo por framework**, todos com a [mesma interface](../adr/0018-an-extractor-returns-every-payload-and-a-failed-read-is-never-silent.md) |
| Ler as URLs da entrada padrão e o arquivo de regras próprias | Programa |
| **A rede:** baixar as páginas, uma por vez, com limite de requisições, cabeçalhos e timeout | Programa |
| Escrever o formato `wlbr` | Programa |

- **Um extrator não usa outro,** e isso só a revisão confere. O que dois usam fica num módulo próprio, com o nome do
  assunto.
- **Um extrator não decide o que é sensível.** Isso é das regras, que valem para todos os frameworks
  ([extratores e regras](extractors-and-rules.md)).
- **As regras são dado, e não código.** `rules/rules.yaml` vai embutido no binário, e quem usa a ferramenta pode passar
  um arquivo próprio, que o programa lê e entrega à biblioteca como texto.
- **Nada solto em `src/bin/`.** Ali, cada arquivo vira outro binário: o que é do programa fica em `src/bin/hydraleak/`.

## Onde fica uma regra

1. **Uma decisão sem entrada nem saída** (esta página é do Nuxt, esta chave tem nome de senha, este número é um CPF
   válido) é uma função pura, na biblioteca.
2. **Um efeito** (rede, disco, tela) fica no programa e chama essa função. Ele recebe como argumento aquilo de que
   depende, como o endereço ou o limite de tempo, para um teste trocar por um servidor em `127.0.0.1`.
3. **Um ponto de entrada** valida os argumentos, chama e responde. Uma regra de negócio ali teria de ser escrita de
   novo para quem usar a biblioteca por outro caminho.

A regra nasce na biblioteca, mesmo que só o programa a chame.

Dado de fora é validado na entrada e vira um tipo: o arquivo de regras vira `Rules`, e uma linha da entrada padrão vai
virar uma URL já interpretada. O resto do código confia no tipo ([analise, não
valide](design-patterns.md#analise-não-valide)). O HTML continua sendo texto hostil até o extrator devolver o payload
([segurança](security.md#a-resposta-é-dado-hostil)).

## Onde fica o estado

É a escolha mais difícil de desfazer.

| O quê | Onde | No Git? |
| --- | --- | --- |
| Onde cada framework põe os dados | [`docs/framework-sources.md`](../framework-sources.md), com a fonte e a data | Sim. É a fonte da verdade para quem escreve um extrator |
| As regras | `rules/rules.yaml` | Sim. É a fonte da verdade, e o binário a leva embutida |
| Os apps que geram o HTML de teste | `labs/<framework>/` | Sim, com dados fictícios |
| O HTML de teste | `testdata/<framework>/` | Sim, mas **gerado** pelos apps de `labs/`: ninguém o edita |
| O que mudou | `docs/releases/` | Sim. O `CHANGELOG.md` é gerado a partir dela |
| O que a ferramenta achou, a lista de URLs de um teste, as páginas que quem testa salvou e os arquivos HAR | Fora do repositório, com quem testa | **Nunca** ([privacidade](privacy.md)) |

O programa não guarda nada entre uma execução e outra: não há cache, banco nem arquivo de configuração. Um cache ou um
banco guardaria dado de um alvo na máquina de quem testa, e pede uma issue que diga onde ele fica e por quanto tempo.

O que pode ser calculado a partir de outra coisa não é guardado à mão. Hoje isso vale para o `CHANGELOG.md`, e o CI
falha se ele não bate com as páginas (`just changelog-check`). Nada vai conferir sozinho se um HTML de `testdata/` ainda
é o que o app de `labs/` gera, porque isso pede o Docker: quem revisa pergunta.

## Arquivos grandes

O maior arquivo de `src/` é o `har.rs`, com cerca de 550 linhas de código, fora os testes. O `wlbr`, o CLI do projeto
irmão, mostra como um cresce: o
[`target.rs`](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/crates/wlbr/src/target.rs) dele juntou a
leitura de uma linha, a limpeza dos nomes e o aviso de dado sensível, e depois teve de ser dividido em módulos.

- Comportamento novo nasce no seu próprio módulo, e quem já existe recebe a chamada.
- O `main.rs` só despacha: ler as URLs, baixar e relatar ganham cada um o seu arquivo.
- O extrator de um framework que passa a ter partes, como a leitura dos pedaços do RSC, vira uma pasta com o nome dele.
  Uma parte que lê um formato de fora dele, como a lista da biblioteca `devalue` ou um literal JavaScript, fica num
  módulo em `src/`.
- A divisão de um arquivo tem a issue dela. Não adiante um pedaço numa issue de outro assunto.
- Mova primeiro e mude depois, em commits separados ([testes](testing.md#refatorar-com-segurança)).
- Não abra uma refatoração de um arquivo grande junto com uma correção.

## Módulo novo

Um módulo novo tem um motivo para mudar, descrito pelo nome. Se o nome precisa de "e", são dois. A biblioteca continua
sem entrada nem saída: se a regra nova precisa de um arquivo ou de uma página, quem lê ou baixa é o programa, em
`src/bin/hydraleak/`. A exceção é o arquivo HAR, que o programa abre e o `har.rs` lê aos poucos
([ADR-0014](../adr/0014-the-library-only-has-rules-and-the-program-lives-in-src-bin-hydraleak.md#decisão)).
