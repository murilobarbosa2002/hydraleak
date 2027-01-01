# Design patterns

Parta do problema. Se nenhuma linha desta página descreve o seu, escreva a função simples.

O nome de um padrão ajuda a conversar, mas não justifica código. O
[catálogo de padrões do Rust](https://rust-unofficial.github.io/patterns/patterns/index.html) avisa que os recursos da
linguagem dispensam muitos deles, e que padrão demais só acrescenta complexidade.

**De onde vêm os exemplos.** O que está marcado como planejado ainda não foi escrito, e o que está marcado como exemplo
é inventado, com nomes que o código real pode não usar. Os do `wlbr`, o CLI do projeto irmão, existem: os arquivos estão
em [`crates/wlbr/src`][wlbr], e os do programa, em [`bin/wlbr`][wlbr-bin]. Os comandos que geram as listas ficam em
outro pacote, o [`wlbr-lists`][wlbr-lists]. Quem escrever o primeiro caso daqui troca o exemplo no mesmo pull request.

[wlbr]: https://github.com/murilobarbosa2002/wordlists-pt-br/tree/main/crates/wlbr/src
[wlbr-bin]: https://github.com/murilobarbosa2002/wordlists-pt-br/tree/main/crates/wlbr/src/bin/wlbr
[wlbr-lists]: https://github.com/murilobarbosa2002/wordlists-pt-br/tree/main/crates/wlbr-lists/src

## Por problema

| Problema | Padrão | Onde |
| --- | --- | --- |
| Uma decisão que não precisa de rede, de disco nem de tela | Função pura | `extract`, em `inertia.rs`, e `Rules::read`, em `rules.rs`. No `wlbr`, `contains_personal_data` e `build_target_lists` |
| Um processamento em etapas | Linha de montagem: cada etapa recebe o que a anterior devolveu | Baixar, reconhecer, extrair, percorrer, aplicar as regras e relatar. O primeiro ainda não tem código |
| Muitos formatos de fora para a mesma pergunta | Cada extrator converte o formato do framework numa forma só, e as regras só conhecem essa | `Payload`, em `extraction.rs`, que todo extrator devolve |
| Dado que pode ser calculado | Derivado: calculado, nunca guardado à mão | O `CHANGELOG.md`, que sai de `docs/releases/` |
| Garantir que o derivado está em dia | Comparar o que está no Git com o que seria gerado | `just changelog-check`, no CI |
| Uma saída que pode levar um dado sensível | Apontar onde o dado está, e só copiar o valor se quem roda pede | `Report`, em `bin/hydraleak/report.rs`: severidade, regra, framework, arquivo e caminho da chave. O `ValueKeeper`, em `found_value.rs`, só copia o valor com `Values::Kept`. De um endereço gravado num HAR, `show_address`, em `address.rs`, só mostra o que parece rota. No `wlbr`, o aviso do `target` diz a linha, e não o dado |
| Um texto de fora que o resto do código vai usar | [Analise, não valide](#analise-não-valide): a entrada vira um tipo | Exemplo: cada linha do stdin vira uma `Url`. No `wlbr`, `parse_url` devolve `Option<Url>` |
| Uma propriedade que vale para qualquer entrada | Teste de propriedades e [fuzzing](testing.md#fuzzing) | Nenhum HTML derruba um extrator (planejado). No `wlbr`, todo CPF válido é detectado (`proptest`) |
| Um comportamento que muda sem mudar o código | Dado num arquivo, lido por uma função só | As regras, em `rules/rules.yaml`, lidas por `Rules::read` |
| Um índice escrito à mão que precisa citar todos os arquivos | Um teste compara o índice com a pasta | `tests/extractors.rs` compara `Framework::ALL` com as pastas de `testdata/`. No `wlbr-lists`, `tests/frameworks.rs` confere `docs/framework-sources.md` |

## Antes de criar uma `trait`

Fique com a primeira opção que resolve:

1. **Uma função pura.**
2. **Um `enum` com `match`,** quando os casos são conhecidos. Com um caso novo, o código
   [não compila](https://doc.rust-lang.org/book/ch06-02-match.html) até cada `match` tratá-lo. Um `==` e uma tabela não
   avisam: ao acrescentar um caso, procure também com `git grep` onde o `enum` é comparado.
3. **Um passo recebido como parâmetro,** com `impl Fn`, ou `impl FnMut` se ele puder acumular algo, como em
   `pick_from_places`, em `places.rs`, que recebe o que procurar em cada lugar.
4. **Uma `trait` da biblioteca padrão,** como `Iterator`, `TryFrom` ou `Display`.
5. **Uma `trait` nossa,** só com duas implementações reais e uma função genérica que receba as duas. Sem essa função, a
   `trait` [não faz nada que um método comum não faça](https://matklad.github.io/2020/08/15/concrete-abstraction.html).
   Com ela, não é preciso esperar a terceira ocorrência que o [estilo](code-style.md#compartilhar) pede. Hoje não há
   nenhuma.

**A interface dos extratores é o item 2.** O conjunto dos frameworks é conhecido na compilação: `Framework`, em
`framework.rs`, é um `enum`, e um `match` chama o extrator de cada um
([ADR-0018](../adr/0018-an-extractor-returns-every-payload-and-a-failed-read-is-never-silent.md)).

## Analise, não valide

Uma função que confere e devolve `bool` joga fora o que descobriu, e quem vem depois confere de novo ou confia. Uma
função que devolve um tipo guarda a prova
([Parse, don't validate](https://lexi-lambda.github.io/blog/2019/11/05/parse-don-t-validate/)).

- **Converta uma vez, na entrada.** No `wlbr`, `parse_url`, em `url_terms.rs`, devolve `Option<Url>`. Depois dela,
  `names_in`, `page_key` e `find_sensitive_data` recebem `&Url`, e nenhuma confere o endereço de novo.
- **Confira tudo antes de agir.** No `wlbr`, `create_target_lists`, em `bin/wlbr/target.rs`, recusa o destino ruim e a
  entrada sem nomes antes de gravar o primeiro arquivo. Exemplo daqui: um arquivo de regras com erro é recusado antes da
  primeira requisição, e não no meio da lista de URLs.
- **Não dê um tipo a um palpite.** Uma regra de valor erra: um texto com a forma de um e-mail pode ser `logo@2x.png`. Um
  tipo `Cpf` na saída prometeria uma certeza que ela não tem. O achado diz que regra casou, e quem lê decide.

### Newtype

Um newtype é uma `struct` com um campo só, privado, criada por uma função que garante a regra. Ele
[não custa nada na execução](https://rust-unofficial.github.io/patterns/patterns/behavioural/newtype.html).

- **Crie um** quando o valor tem uma regra que o tipo de baixo não mostra.
- **Não crie** para o nome de uma chave, que é só texto: sobrariam métodos de repasse.
- **Dê acesso por um método com nome,** como `as_str` ou `contains`, e não por
  [`Deref`](https://rust-unofficial.github.io/patterns/anti_patterns/deref.html), que abre todos os métodos do tipo de
  dentro.

`AnyPattern`, em `value_pattern.rs`, é um: ele só nasce por `of`, e quem o usa só pergunta se um texto tem uma das
formas. `ValuePattern`, no mesmo arquivo, segue a ideia, mas guarda também o texto da expressão. `Tag`, em
`html_pieces.rs`, é parecido e não é um: ele esconde o tipo da `html5gum`, mas leva também o texto da tag, que
`values_of` relê. `Place`, em `places.rs`, também não é: ele guarda os passos, e só `path_showing` escreve o texto, com
os nomes que são um dado escondidos. Guardado como `String`, com os nomes juntados por ponto, o caminho de
`{"user.email": 1}` seria igual ao de `{"user": {"email": 1}}`. Ele não é um newtype porque leva também o valor.

Um argumento ou um campo que diz um entre poucos casos é um `enum`, e não um `bool`, que o `clippy` recusa nos dois:

- **`Plural`, em `variations.rs`, no `wlbr`:** `variations(name, kind, Plural::Add)` diz o que um `true` esconderia.
- **`OutputFormat`, em `cli.rs`:** `Text` e `Jsonl` são os casos de hoje, e o `wlbr` vai ser o terceiro. Um `is_json`
  não teria lugar para o terceiro formato
  ([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-formatos)).
- **`Extraction`, em `extraction.rs`:** a página não é deste framework (`AnotherFramework`), ou é, e vem uma lista
  (`Recognized`), em que cada item é um `Payload` ou o motivo da falha. Um `bool` ao lado de uma lista deixaria existir
  um payload de uma página que não é do framework.

## Os padrões clássicos

São os do livro *Design Patterns*, conhecido como GoF. A maioria já vem pronta na linguagem: use a forma da segunda
coluna, sem criar uma `struct` ou uma `trait` com o nome do padrão. O link explica a forma em Rust. Em Decorator, Chain
of Responsibility e Factory Method, a ligação com o nome do padrão é nossa, e não do link.

| Padrão | O que vira em Rust | Um caso |
| --- | --- | --- |
| Strategy | [Uma função ou closure como parâmetro](https://rust-unofficial.github.io/patterns/patterns/behavioural/strategy.html). Com casos fixos, um `match` | `has_number`, em `pii.rs`, no `wlbr`, recebe a regra que aplica a cada número |
| Command | [Um `enum` de subcomandos e um `match`](https://docs.rs/clap/latest/clap/_derive/_tutorial/index.html) | `Command`, em `cli.rs`, e `run`, em `main.rs`, no `wlbr`. O `hydraleak` não tem subcomandos. Sem `trait` com `execute`: nada é enfileirado nem desfeito |
| Iterator | [Adaptadores em cadeia](https://doc.rust-lang.org/book/ch13-02-iterators.html) | `combine`, em `combine.rs`, no `wlbr-lists`. Com vários acumuladores, um laço se lê melhor, como o de `read_pieces`, em `html_pieces.rs` |
| Decorator | [Um adaptador em volta de outro iterador](https://doc.rust-lang.org/std/iter/index.html) | Cada `.filter(...)` do mesmo `combine`. Um filtro a mais é uma linha a mais, com uma função que tem nome |
| Adapter | Uma função pura que converte o formato de fora no nosso | `extract`, em `inertia.rs`: a página vira uma `Extraction`, com um `Payload` ou uma falha para cada payload achado. No `wlbr`, `decode_file`, em `text_decoding.rs`: UTF-8, UTF-16 e Latin-1 viram `String`, e a regra só conhece texto |
| Facade | O que o módulo deixa `pub` | Os extratores, como `inertia.rs`, são módulos privados no `lib.rs`, e o programa não os vê. Uma página chega a eles por `Framework::extract`, e a resposta que o navegador busca depois, por `examine_json`, em `response.rs`. Não use `pub use` para isso: num código que não é publicado como biblioteca, ele só [cria dois caminhos para o mesmo item](https://rust-analyzer.github.io/book/contributing/style.html) |
| Chain of Responsibility | Uma sequência de `if` com saída cedo, ou [`find_map`](https://doc.rust-lang.org/std/iter/trait.Iterator.html) | `pluralize`, em `variations.rs`, no `wlbr`: a primeira regra que serve responde. Uma regra nova tem de entrar na ordem certa |
| Factory Method | [Uma função associada ao tipo](https://rust-lang.github.io/api-guidelines/predictability.html#c-ctor), como `new`, ou `TryFrom` quando a conversão pode falhar | `Rules::read`, em `rules.rs`: cria o conjunto de regras a partir do texto do YAML, e devolve um `InvalidRules` se ele tiver um erro |
| Singleton | [`LazyLock`](https://doc.rust-lang.org/std/sync/struct.LazyLock.html), só para uma constante | As regex de `pii.rs`, no `wlbr`. O que muda de uma execução para outra, como um cabeçalho ou um limite, é um argumento, nunca um `static` |

Estes três não entram hoje:

| Padrão | Por que não | O que fazer se o problema aparecer |
| --- | --- | --- |
| Builder | As `struct` nossas são pequenas. A que tem mais campos opcionais, `Response`, em `har.rs`, é montada num lugar só. O de uma biblioteca, como o de um cliente HTTP, se usa como ela o oferece | Criar um só com [muitos campos opcionais ou uma construção com efeito](https://rust-lang.github.io/api-guidelines/type-safety.html) |
| State | O programa roda uma vez e termina. Os tipos que mudam, como `PageSearch`, `LaterData` e `Report`, mudam uma conta, uma posição, uma fila ou uma lista, e não o que sabem fazer | [Um tipo por estado](https://doc.rust-lang.org/book/ch18-03-oo-design-patterns.html), para a transição errada não compilar |
| Template Method | [Rust não tem herança de `struct`](https://doc.rust-lang.org/book/ch18-01-what-is-oo.html) | Uma função para a parte comum, que recebe pronto o que varia. Não uma `trait` com método padrão só para dividir código |

Os extratores vão parecer pedir um Template Method, porque todos reconhecem a página, acham uma marca no HTML e leem o
que está nela. O `wlbr-lists` teve o mesmo caso com os comandos `generate` e `combine`, que geram, comparam ou gravam e
avisam. O que tinham em comum coube em funções comuns, em
[`text_files.rs`](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/crates/wlbr-lists/src/bin/wlbr-lists/text_files.rs):
`is_in_sync` compara, `write_list` grava, e as mensagens iguais saem de `describe_written` e `describe_outdated`. O
resto é de cada um. Aqui, a parte comum são `read_pieces`, em `html_pieces.rs`, que separa as tags e os scripts, e
`JsonReader`, em `json_reader.rs`, que lê um payload em JSON com o limite de tamanho.

## Quando não usar

- **Estado global mutável:** esconde uma dependência e vaza entre testes. Uma regex compilada uma vez (`LazyLock`) é
  constante, não estado, e pode ficar. O lint `unsafe_code` barra o uso de um `static mut`, mas não um `static` com
  `Mutex`: quem pega é a revisão.
- **Um cache:** só com uma medição, e com a regra que o esvazia no mesmo lugar.
- **`async` onde não há espera:** a biblioteca recebe a página pronta, e nenhuma função dela é `async`. O
  programa vai baixar uma página por vez
  ([ADR-0016](../adr/0016-hydraleak-only-requests-the-urls-it-receives.md#decisão)), e a escolha entre um cliente HTTP
  `async` e um bloqueante ainda não foi feita.
- **Uma opção de linha de comando para cada detalhe:** um limite que ninguém pediu para mudar é uma constante com nome.

Um padrão que não está aqui e que vai limitar o código seguinte, ou um segundo para um problema desta página, precisa de
um [ADR](../adr/README.md).
