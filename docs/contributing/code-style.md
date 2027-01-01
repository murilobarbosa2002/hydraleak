# Estilo de código

O `rustfmt` e o `clippy` (nível `pedantic`, sem avisos) cuidam da forma. Esta página trata do que eles não veem. Ela
é para código novo: não reescreva uma linha que ninguém pediu para mudar só para segui-la.

**De onde vêm os exemplos.** Um exemplo sem indicação é inventado e mostra só a forma. Um que cita o `wlbr`, o CLI do
projeto irmão, existe: os arquivos estão em [`crates/wlbr/src`][wlbr], e os do programa, em [`bin/wlbr`][wlbr-bin]. Os
que citam o `wlbr-lists` estão em [`crates/wlbr-lists/src`][wlbr-lists].

[wlbr]: https://github.com/murilobarbosa2002/wordlists-pt-br/tree/main/crates/wlbr/src
[wlbr-bin]: https://github.com/murilobarbosa2002/wordlists-pt-br/tree/main/crates/wlbr/src/bin/wlbr
[wlbr-lists]: https://github.com/murilobarbosa2002/wordlists-pt-br/tree/main/crates/wlbr-lists/src

## Idioma

- **Nomes de arquivo, pasta, módulo, função, tipo e variável em inglês.** O que o usuário lê (mensagens do CLI,
  documentação, commits, issues, pull requests) é em português.
- **O código não tem comentários.** Nem `//`, nem `///`, nem `//!`, nem `#` ou docstring no Python. O nome e o teste
  explicam. Se um trecho precisa de um comentário para ser entendido, mude o nome ou separe a função. O motivo de um
  `#[allow]` vai no próprio atributo:
  `#[allow(clippy::cast_precision_loss, reason = "contagens pequenas cabem em f64")]`.
- **A ajuda do CLI vai no atributo do `clap`,** e não em `///`: `#[command(about = "...")]`, como no `Cli`, de
  `bin/hydraleak/cli.rs`, e `#[arg(help = "...")]` na opção que tiver um campo. O `cli.rs` recria o `--help` e o
  `--version` em português, com `Arg::help`.
- Arquivos de configuração (workflows, TOML, `justfile`) podem ter um comentário curto com um porquê que não é óbvio,
  como a escolha de um runner do CI. No `justfile`, a última linha antes de uma receita diz o que ela faz, porque o
  `just --list` a mostra.

## Nomes

- Palavras inteiras: `response`, não `resp`; `error`, não `e`. Aceitos: siglas do domínio (`html`, `json`, `url`, `rsc`,
  `jwt`, `cpf`, `cnpj`), `index` num laço curto e `n` numa contagem de uma linha.
- Um booleano se lê como uma afirmação: `is_valid`, `contains_payload`, `has_rules`.
- Uma função diz o que faz e o que devolve: `find_leaked_keys`, não `process_data`.
- Uma unidade vai no nome: `timeout_ms`, `size_bytes`.
- Arquivos têm o nome do que contêm. `helpers`, `utils`, `common` e `misc` não existem.

## Literais

Um valor que significa algo tem nome. Um número solto obriga quem lê a descobrir o que ele é, e um texto repetido muda
num lugar e fica velho no outro.

### Que forma o valor tem

| O valor | Vira | Exemplo |
| --- | --- | --- |
| Diz em qual de poucos casos se está, e o código decide por ele | Um `enum`, com um `match` sem `_ =>` que engula um caso novo | `OutputFormat::Text`, em `bin/hydraleak/cli.rs`. No `wlbr`, `TermKind` e `SensitiveData` |
| É um limite, um tamanho, um nome ou um caminho | Uma `const` | `LARGEST_PAYLOADS_OF_A_FRAMEWORK`, em `json_reader.rs`. No `wlbr`, `MAX_WORDS`, e no `wlbr-lists`, `RAFT_LIST` |
| É uma marca: um texto que um arquivo, outro ponto do código ou quem usa tem de reconhecer, como o nome de uma tag ou de um atributo | Uma `const`, mesmo com um uso só | `MARK`, em `inertia.rs`, com `data-page` |
| São vários do mesmo tipo, e alguém percorre todos ou usa a ordem | Uma `const` com a lista ou a tabela | `CPF_WEIGHTS`, no `wlbr` |
| É uma frase com um dado dentro, dita em mais de um lugar | Uma função que a monta | `describe_reading`, no `wlbr` |
| Já tem nome na biblioteca padrão ou numa crate | O nome de lá | `ExitCode::FAILURE`, em `bin/hydraleak/report.rs`, em vez de `ExitCode::from(1)` |
| É escolhido por quem usa | Uma opção do comando | O tempo máximo de espera por uma página (planejado) |

**Um nome de chave suspeito, como `password`, não é um literal do código.** Ele vai para `rules/rules.yaml`, porque é
uma regra ([extratores e regras](extractors-and-rules.md#como-entra-uma-regra)). A marca que um framework usa no HTML é
do extrator dele, e fica no arquivo do extrator.

**`enum` ou `const`?** Pergunte se o código toma outro caminho conforme o valor. Se toma, é um `enum`, porque um caso
novo não compila até cada `match` tratá-lo. Se o valor só é usado, é uma `const`: um `enum` que ninguém compara só
acrescenta um `match` para devolver o texto de volta.

O `clippy` recusa o `_`, e o nome que pega o resto, como `other`, no `match` direto de um `enum`. Só a revisão vê um
`==`, um `matches!`, um `if let` e um `_` num par de valores, num `Option` ou num `Result`, mesmo com um `enum` dentro.
Para separar um caso de um `enum` de fora com muitas variantes, use uma guarda, como a de `ErrorKind::NotFound` em
`is_in_sync`, de `text_files.rs`, no `wlbr-lists`.

### Quando dar um nome

Basta um "sim":

1. **Quem lê precisa saber de fora o que ele é?** `11` só faz sentido para quem sabe quantos dígitos tem um CPF.
2. **Ele aparece em outro lugar, e os dois têm de mudar juntos?**
3. **Alguém pode querer mudá-lo sem mexer no resto?** Um limite e um caminho são assim.

Fica solto o que a linha já explica:

- `0`, `0.0`, `1` e `index + 1`, quando contam, somam, perguntam se está vazio ou pegam o primeiro.
- `windows(2)`, `to_digit(10)` e o `100.0` de uma porcentagem.
- Os números dentro da própria tabela, como os pesos em `CPF_WEIGHTS`. O nome é o da tabela.
- O valor de uma função de uma linha que só confere aquilo. No `wlbr`, `is_a_year` já dá nome ao `19` e ao `20`. Numa
  função com várias contas, como `has_valid_check_digits`, de `pii.rs`, cada valor tem o seu.
- Uma mensagem ou um formato usado num lugar só, e um símbolo da própria sintaxe, como `'/'` e `'.'`.

**Dois valores iguais por motivos diferentes são duas constantes.** Em `pii.rs`, no `wlbr`, o tamanho de um celular com
o DDD e o divisor da conta do CPF são 11: juntar os dois faria um mudar quando só o outro deveria.

### Como se chama e onde mora

- **O nome diz o que o valor é, e não quanto é:** `SHORTEST_TOKEN`, e não `THIRTY_TWO`. Um limite diz de que lado está,
  como em `MAX_`, `MOST_` e `SHORTEST_`. Um tamanho exato termina em `_LENGTH`. Uma medida diz a unidade, menos quando é
  uma contagem de caracteres.
- **Mora no começo do arquivo que o usa, sem `pub`.** Se só uma função o usa, pode ficar dentro dela.
- **Quando um segundo arquivo precisa dele,** vai para o módulo do assunto, e os dois o importam de lá. No `wlbr`,
  `SHORTEST_TOKEN` fica em `pii.rs`, e o `target.rs` o importa. Não existe um `constants.rs`: ele junta valores que não
  têm nada em comum, e todos os arquivos passam a depender dele.
- **O que se calcula a partir de outro não é escrito de novo.** Vale também para uma regex que repete um limite: monte-a
  com a constante, como em `LONG_TOKEN`, de `pii.rs`.
- Uma marca procurada no HTML e um limite do payload são regra e ficam na biblioteca. Um limite da rede, como o tempo
  máximo de espera, um caminho de arquivo e a mensagem do programa ficam no programa
  ([arquitetura](architecture.md#camadas)). A frase que descreve um problema que uma regra acha é dessa regra. Se outra
  regra também a diz, ela fica no módulo do assunto.

### Nos testes

O valor esperado e a entrada que testa um limite são escritos por extenso. Um teste que importa a constante muda junto
com ela e não acusa nada. No `wlbr-lists`, `a_cut_exists_only_above_its_limit`, em `generate.rs`, escreve `1_000` e
`10_000`, e não usa a constante com os cortes. O teste que confere a versão, em `crates/hydraleak/tests/cli.rs`, é uma
exceção: ele usa `CARGO_PKG_VERSION`, porque a versão muda a cada lançamento e o que ele confere é que o programa mostra
a do pacote.

### Textos para pessoas

Um texto que o programa mostra a uma pessoa vem de um lugar só, e nenhuma decisão é tomada comparando-o. Se uma função
ou o teste de uma regra precisa saber qual problema aconteceu, o problema é um `enum`, e a frase sai dele, como em
`Problem`, de `verify.rs`, no `wlbr-lists`. O teste do programa inteiro confere a mensagem, porque é o que a pessoa lê.

O `clippy` não tem lint para número nem para texto solto. Quem confere é a revisão.

## Tipos

- Nada de `unsafe`: o lint do workspace o proíbe.
- Nada de `unwrap` nem `expect` fora dos testes. No programa, um erro sobe com `?` e `anyhow::Context`. O `anyhow` ainda
  não é dependência: ele entra com o primeiro erro que precisa subir. A falha de uma página não sobe: `read_page`, em
  `reading.rs`, devolve o motivo, e o `Report` o mostra com o nome do arquivo e segue para a próxima. A única exceção é
  compilar uma regex fixa dentro de um `LazyLock`: ela só falha se o código estiver errado, e qualquer teste mostra.
- Não use `as` para calar o compilador. Uma conversão que pode perder valor usa `try_from`; quando não há como
  evitar, o `#[allow]` carrega o `reason`.
- Uma forma tem uma declaração. Importe-a; não a escreva de novo.
- Estados que se excluem são um `enum` com dados, não um conjunto de campos `Option`.

## Funções

- Um nível de detalhe por função. Saia cedo em vez de aninhar.
- Mais de quatro parâmetros viram uma `struct` com nomes.
- Um booleano que escolhe entre dois trabalhos vira duas funções. Se ele é um dado, vira um `enum`, porque um `true`
  solto na chamada não diz o que liga ([princípios](design-principles.md#dividir-uma-função)). O `clippy` recusa um
  `bool` num parâmetro e num campo de `struct`. Numa variante de `enum` ele passa. Uma opção de ligar e desligar, que o
  `clap` põe na `struct` `Cli`, é o caso para um `#[allow]` com `reason`.
- Ler e mudar são funções separadas. Uma função pura não imprime, não acessa a rede, não lê variável de ambiente e não
  olha o relógio.

## Compartilhar

- **A mesma função, com o mesmo significado,** vai para o lugar compartilhado quando um segundo módulo precisa dela.
- **Uma abstração nova,** com parâmetros que juntam casos que diferem, espera pela terceira ocorrência. Uma abstração
  errada custa mais que uma cópia.

## Erros

- Trate um erro onde algo pode ser feito a respeito. Senão, deixe-o subir com contexto:
  `.with_context(|| format!("lendo {}", path.display()))`. O erro do `std::fs` não traz o caminho: com um `?` sozinho,
  quem usa lê só "Acesso negado". Isso [já aconteceu no `wlbr`][read-error-bug].
- Nunca ignore um `Result` em silêncio: nem `let _ =`, nem `.ok()` para esconder uma falha. Se ignorar é certo, o
  nome da função ou do teste diz por quê.
- "Não consegui descobrir" não é "não existe". Uma página que não foi baixada, ou um payload que não foi lido, não é uma
  página sem achado: o programa diz qual falhou. No disco, `Path::exists` e `Path::is_dir` respondem "não" nos dois
  casos. Use `try_exists` ou `fs::metadata`, que devolvem o erro.
- A mensagem que uma pessoa lê diz o que aconteceu e o que fazer, em português. O detalhe técnico vem do contexto do
  erro, sem dado pessoal nem segredo: nem o valor achado, nem um cookie, nem um cabeçalho de autenticação, nem o
  argumento recusado, que pode ser uma URL com um token. O arquivo de `--html` ou de `--har` que não abriu não é um
  argumento recusado: a mensagem diz qual foi. A de uma resposta de um HAR diz a posição e só a rota do endereço
  ([ADR-0022](../adr/0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#o-que-sai)). A
  mensagem pronta de uma biblioteca pode trazer um segredo ([já aconteceu](../bugs/command-line.md)).
- Em stdout vai o resultado que alguém redireciona: os achados e a conta final e, no `jsonl`, também uma linha para cada
  página ou resposta. O resto vai para stderr, com `say_if_someone_listens`. O `eprintln!` derruba o programa se a saída
  de erro está fechada, e o `println!`, se é a padrão que está.
- Quem chama o CLI distingue sucesso de falha pelo código de saída, nunca pelo texto da mensagem. Eles são `0` sem
  achado, `1` com achado e `2` para uso errado, página ou resposta não lida ou examinada em parte, ou nenhuma lida
  ([códigos de saída](../reference/command-line.md#códigos-de-saída)).

[read-error-bug]: https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/docs/bugs/lists.md#o-verify-e-o-generate-não-diziam-qual-arquivo-falhou

## Python (`scripts/`)

O Python fica só nos scripts de apoio: os hooks, o changelog, o empacotamento, a conferência dos textos e do registro de
bugs, a comparação da saída do CLI e o que salva as páginas dos labs. Tudo o mais que baixa ou examina uma página é do
`hydraleak`, em Rust ([ADR-0008](../adr/0008-the-cli-is-in-rust-and-repository-tools-are-in-python.md)).

Valem as mesmas regras de idioma, de comentários, de [literais](#literais) e de erros. Uma constante fica em maiúsculas
no começo do arquivo, um conjunto fechado pelo qual o código decide é um `Enum`, e um código HTTP vem de
`http.HTTPStatus`.

Um script sai com `os.EX_OK`, com `PROBLEMS_FOUND` quando achou um problema ou recusou um valor, ou com `2` quando foi
chamado errado. Em `scripts/hooks`, o `2` é o `WRONG_USAGE`, e os dois nomes ficam em `exit_codes.py`. Nas outras
pastas, quem sai com `2` é o `argparse`, e cada pasta declara o seu `PROBLEMS_FOUND`, porque roda sozinha e não importa
nada de outra. Um subcomando do `argparse` diz a função dele com `set_defaults(run=...)`, e o `main` a chama sem
comparar o nome.

Use anotações de tipo, `pathlib` em vez de concatenar caminhos, e passe argumentos de processo como lista
(`subprocess.run([...])`), nunca como uma string para o shell.
