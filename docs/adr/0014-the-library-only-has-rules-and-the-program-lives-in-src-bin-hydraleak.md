# ADR-0014: A biblioteca só tem regras, e o programa fica em src/bin/hydraleak, no mesmo pacote

## Status

Aceito (2026-12-27). Emendado (2026-12-27): o proxy e as páginas simultâneas saem do que está planejado para a v0.1.
Emendado de novo (2026-12-27): a biblioteca recebe só o texto da página, sem os cabeçalhos da resposta
([ADR-0018](0018-an-extractor-returns-every-payload-and-a-failed-read-is-never-silent.md)). A decisão é a mesma.
Emendado (2026-12-30): um arquivo HAR é lido na biblioteca, de uma fonte que o programa abre. No mesmo dia: entram os
arquivos da opção `--har` ([ADR-0022](0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md)).
Emendado (2026-12-31): entram o `sveltekit.rs`, o `json_in_text.rs`, o `parameters_in_names.rs`, o `found_value.rs`, o
`shown_value.rs` e o `unread_answers.rs`. Emendado (2027-01-01): entra o `annotations_in_names.rs`. Emendado
(2027-01-02): entra o `scripts_without_spaces.rs`.

## Contexto

O hydraleak vai fazer dois trabalhos. Um é achar o payload num HTML e dizer que campos não deveriam estar ali: entra
texto, sai dado. O outro é ler as URLs, baixar as páginas e mostrar o resultado. É no primeiro que um HTML quebrado ou
hostil causa um erro. Se ele estiver misturado com a rede, cada teste de um extrator precisa de um servidor.

O `wlbr`, do [`wordlists-pt-br`](https://github.com/murilobarbosa2002/wordlists-pt-br), começou com os dois misturados.
Em 2026-12-26, quatro arquivos da biblioteca dele liam ou gravavam no disco, e uma regra do produto morava no `main.rs`,
onde nenhum teste unitário a alcançava. Separar levou [cinco passos, cada um com uma issue e um pull
request](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/docs/adr/0019-the-library-only-has-rules-and-the-program-lives-in-src-bin-wlbr.md).
Aqui ainda não há extrator nem requisição, e nada precisa ser movido.

A saída óbvia é um segundo pacote só com as regras, um `hydraleak-core`. Ela não compensa:

- **A fronteira já existe.** Um pacote com biblioteca e programa
  [já são duas crates](https://doc.rust-lang.org/book/ch07-01-packages-and-crates.html). O programa importa a
  biblioteca, e a biblioteca não tem como importar o programa.
- **O segundo pacote também não barra o disco nem a rede.** A biblioteca padrão
  [entra em toda crate](https://doc.rust-lang.org/reference/names/preludes.html) sem `no_std`, e `std::fs` e `std::net`
  continuariam ao alcance das regras.
- **O que ele daria a mais:** as regras não poderiam usar o `clap` nem o cliente HTTP, quando ele entrar. O `clippy`
  cobre o cliente com mais linhas na lista dele, como está [abaixo](#as-travas).
- **O que ele custaria:** um segundo manifesto, uma exceção no `deny.toml` e mais uma versão para o `just release`
  atualizar, que hoje só muda a do `hydraleak` no `Cargo.lock`. A exceção viria porque o `deny.toml` recusa dependência
  sem versão definida, e uma por caminho
  [conta como tal](https://raw.githubusercontent.com/EmbarkStudios/cargo-deny/main/docs/src/checks/bans/cfg.md).

Um pacote só também é a escolha de algumas ferramentas maiores. O `bat` guarda o programa em
[`src/bin/bat`](https://github.com/sharkdp/bat/tree/master/src/bin/bat), e o `cargo-deny` tem
[um arquivo por subcomando](https://github.com/EmbarkStudios/cargo-deny/tree/main/src/cargo-deny). O que se copia
deles é o lugar dos arquivos, e não a biblioteca sem disco.

## Decisão

- **Um pacote, com duas partes.** `crates/hydraleak/src/` é a biblioteca e só tem regras: texto entra, dado sai, sem
  disco, tela, ambiente, relógio nem rede. `crates/hydraleak/src/bin/hydraleak/` é o programa: argumentos, leitura das
  URLs, requisições, mensagens e código de saída.
- **A rede entra no programa.** Ele baixa a página e passa à biblioteca o texto da resposta.
- **O programa chama as regras, e elas nunca o chamam.** Quando uma regra precisa de um arquivo, como o de regras
  próprias, planejado, o programa o lê e passa o texto. Nenhuma `trait` é criada só para isso.
- **Um arquivo HAR é lido na biblioteca, e o programa só o abre.** Ele pode ter centenas de MiB, e passar o texto
  inteiro, como se faz com uma página, gastaria essa memória. Por isso `har.rs` recebe um `Read`, que um teste troca
  por um texto, e entrega uma resposta por vez. Dos cabeçalhos, ele olha o nome e só lê o valor do `Content-Length`,
  que mostra um corpo que sumiu. Um extrator continua sem receber nenhum.
- **Um extrator não usa outro.** Cada framework tem o seu arquivo, com a mesma interface (reconhecer e extrair), e o que
  dois usam fica num módulo próprio. A interface está no
  [ADR-0018](0018-an-extractor-returns-every-payload-and-a-failed-read-is-never-silent.md).

O que existe hoje:

```text
crates/hydraleak/
  src/lib.rs                  as travas
  src/extraction.rs           o que um extrator devolve
  src/framework.rs            a lista dos frameworks
  src/unread_framework.rs     os frameworks conhecidos e ainda não lidos
  src/html_pieces.rs          as tags e os scripts de uma página
  src/json_reader.rs          um payload em JSON, com o limite de tamanho
  src/json_in_text.rs         um JSON guardado num texto, aberto com o limite dele
  src/har.rs                  um arquivo HAR, uma resposta por vez
  src/response.rs             o corpo de uma resposta, dos bytes aos achados
  src/media_type.rs           o que o tipo declarado de uma resposta quer dizer
  src/text_of_the_screen.rs   se uma resposta é uma tradução ou um formulário recusado
  src/sveltekit.rs            as respostas do SvelteKit, que ainda não têm leitor
  src/unread_answers.rs       a forma das respostas conhecidas e sem leitor
  src/whole_field.rs          se um JSON quebrado já tinha um campo inteiro, ou acaba no meio
  src/lost_bodies.rs          os corpos perdidos que outra resposta do arquivo tem
  src/later_data.rs           os dados que uma página espera e outra resposta traz
  src/address.rs              o que aparece de um endereço, só a rota
  src/inertia.rs              o extrator do Inertia
  src/livewire.rs             o extrator do Livewire 3 e 4
  src/next_pages_router.rs    o extrator do Next.js com Pages Router
  src/nuxt.rs                 o extrator do Nuxt 3 e 4
  src/devalue.rs              a lista do devalue: a do Nuxt desfeita, e a do SvelteKit reconhecida
  src/javascript_literal.rs   um literal JavaScript simples, escrito como JSON
  src/places.rs               cada chave do payload, com o caminho dela
  src/rules.rs                o arquivo de regras, lido e conferido
  src/key_words.rs            um nome de chave partido em palavras
  src/data_in_names.rs        os sinais de que um nome de chave é um dado
  src/annotations_in_names.rs a anotação do OData no nome de uma chave
  src/parameters_in_names.rs  onde começam os parâmetros de uma busca no nome de uma chave
  src/scripts_without_spaces.rs  que escritas não separam as palavras com espaço
  src/value_pattern.rs        o subconjunto de expressões regulares das regras
  src/cpf.rs                  a conta dos dígitos verificadores
  src/findings.rs             as regras aplicadas a um payload
  src/found_value.rs          o valor de um achado, se foi pedido, com os limites dele
  src/examination.rs          os bytes de uma página, do texto aos achados
  src/outcome.rs              o estado de uma página ou resposta examinada, e os motivos dele
  src/visible_text.rs         o que o terminal obedeceria ou esconderia
  src/bin/hydraleak/main.rs   o ponto de entrada e o código de saída
  src/bin/hydraleak/cli.rs    os argumentos
  src/bin/hydraleak/reading.rs  a leitura de um arquivo ou da entrada padrão
  src/bin/hydraleak/navigation.rs  as respostas de um HAR, uma a uma, até o relatório
  src/bin/hydraleak/source.rs   o arquivo ou a resposta de que uma linha fala
  src/bin/hydraleak/report.rs   as linhas da saída e o código de saída
  src/bin/hydraleak/joined_lines.rs  os achados que saem numa linha só do text
  src/bin/hydraleak/json_lines.rs  os campos e os códigos do jsonl
  src/bin/hydraleak/shown_value.rs  como o valor de um achado sai em cada formato
  tests/cli.rs                o programa inteiro, rodado como quem usa o roda
  tests/extractors.rs         cada extrator contra todas as páginas de testdata
  tests/saved_pages.rs        o programa com --html
  tests/navigations.rs        o programa com --har
  tests/values.rs             o programa com --show-values
  tests/running/mod.rs        o que os três acima usam para rodar o programa
```

O que está planejado já tem lado:

| Parte | Lado |
| --- | --- |
| Extrair os outros frameworks | Biblioteca, com um arquivo por framework |
| Ler as URLs da entrada padrão e o arquivo de regras próprias | Programa |
| Baixar as páginas, uma por vez, com limite de requisições, cabeçalhos e timeout | Programa |
| Escrever o formato `wlbr` | Programa |

### As travas

Elas estão ligadas desde o esqueleto, antes da primeira regra:

- **`clippy.toml`,** com `disallowed-methods` e `disallowed-types`, recusa disco, rede, ambiente, processo e relógio. A
  lista inclui `Path` e `PathBuf`, porque `Path::exists`
  [lê o disco](https://doc.rust-lang.org/std/path/struct.Path.html) sem citar `std::fs`.
- **`clippy::print_stdout`, `clippy::print_stderr` e `clippy::dbg_macro`** recusam `println!`, `eprintln!`, `dbg!` e
  parecidos. Uma escrita direta em `std::io::stdout()` escapa delas. Por isso `stdin`, `stdout` e `stderr`, de
  `std::io`, estão em `disallowed-methods`.
- **`forbid` no `lib.rs`** liga as cinco, também nos testes que moram na biblioteca, e impede um `#[allow]` ali dentro.

A lista veio do `wlbr`. Em 2026-12-27, cada linha dela foi vista recusar um uso proibido, com o `clippy` 0.1.100, num
pacote de teste com este `clippy.toml`. Duas linhas tratam da crate `url`, que ainda não é dependência daqui.

Três detalhes desligam ou quebram uma trava:

- O `clippy.toml` vale para o pacote inteiro, com o programa e os testes. As proibições ficam desligadas no
  `Cargo.toml` da raiz, e só o `lib.rs` as liga,
  [como no `ruff`](https://raw.githubusercontent.com/astral-sh/ruff/main/clippy.toml).
- O `forbid` não pode ir para o `Cargo.toml`. O `derive` do `clap` libera o grupo `clippy::style` inteiro
  [no código que gera](https://raw.githubusercontent.com/clap-rs/clap/master/clap_derive/src/derives/subcommand.rs), e
  liberar um grupo com um lint em `forbid` é um erro de compilação.
- Um caminho escrito errado no `clippy.toml`
  [só gera um aviso](https://raw.githubusercontent.com/rust-lang/rust-clippy/rust-1.100.0/clippy_config/src/types.rs),
  mesmo com `-D warnings`, e um erro no nome da crate, nem isso. Uma linha nova só vale depois de vista recusar um uso
  proibido.

**Quando o cliente HTTP entrar,** os tipos e as funções dele que fazem requisições entram no `clippy.toml` no mesmo pull
request. Sem isso, a biblioteca o alcança, porque o manifesto é um só.

## Consequências

- Uma regra e um extrator são testados com texto, sem servidor nem pasta temporária. O fuzzing planejado chama o
  extrator direto.
- O binário [tem o nome da pasta](https://doc.rust-lang.org/cargo/guide/project-layout.html), `hydraleak`, sem
  configuração no `Cargo.toml`.
- São mais arquivos do que num programa só, e uma mudança pode tocar os dois lados.
- O `clippy` recusa no hook de commit, no `just lint` e no CI. O `cargo build` aceita.

**O que nenhuma ferramenta garante.** Quem revisa confere:

- O programa não tem uma regra dentro dele, e um arquivo tem um só motivo para mudar.
- Dentro da biblioteca, um extrator não usa outro, e nada usa o `clap`.
- O cliente HTTP está na lista do `clippy.toml`, e por inteiro.
- A biblioteca não usa uma função da biblioteca padrão que falta na lista. A proibição é
  [função por função](https://doc.rust-lang.org/clippy/lint_configuration.html#disallowed-methods), e não por módulo.
- O programa só faz requisições às URLs que recebe ([ADR-0016](0016-hydraleak-only-requests-the-urls-it-receives.md)).

## Rever quando

Alguém de fora precisar das regras como biblioteca, ou o cliente HTTP aparecer na biblioteca apesar das travas. Com as
regras já separadas, criar o segundo pacote é quase só mover a pasta.
