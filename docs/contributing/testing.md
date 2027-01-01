# Testes

Um teste vale o que ele pega. Antes de confiar em um, quebre o código de propósito: ele tem de falhar.

- **Uma quebra de propósito pode deixar rastro.** O `proptest`, quando entrar, grava o caso que falhou em
  `crates/hydraleak/proptest-regressions/`. Apague o arquivo antes do commit: só o caso de um bug de verdade fica.
- **Uma quebra numa cópia pode rodar o programa antigo.** O `cargo` decide pela data do arquivo, e algumas cópias guardam
  a original, como o `shutil.copytree` e o `cp -p`. Atualize a data do que você copiou, e desconfie da rodada inteira se
  passar uma quebra que você sabe ser pega
  ([um resultado falso](../bugs/workflow-and-process.md#quebrar-o-código-de-propósito-deu-um-resultado-falso)).
- **Um bug ganha o seu teste primeiro,** e ele falha pelo motivo relatado. Depois vem a correção. Veja o teste falhar
  sem ela, e pelo motivo certo: um teste que falha por um erro da própria preparação não prova nada.
- **Teste o que pode ser observado:** o que a função devolve, o que foi escrito, o código de saída. Não qual função
  interna foi chamada.
- **O nome diz o comportamento,** não a função: `without_options_it_says_how_to_examine_a_page`.
- **Cubra as bordas:** vazio, falha, resposta cortada, duas vezes seguidas, o servidor que responde 500.
- **Um limite de tempo não se prova pelo código de saída.** No Windows, o programa derrubado pelo `timeout` do
  `assert_cmd` sai com `1`, o código de um achado. Confira também o que foi escrito. Em `tests/running/mod.rs`, a função
  `run` mede o tempo e falha com uma mensagem própria. Um teste que roda o programa sem ela não tem essa conferência.
- **Um teste que falha é um defeito,** no código ou no teste. Descubra qual antes de mudar qualquer um dos dois. "Já
  estava falhando" não é resposta, e nunca se enfraquece um teste para ele passar.

## Qual nível

| O quê | Como | Hoje |
| --- | --- | --- |
| Uma decisão da biblioteca | Uma função pura, num `#[cfg(test)] mod` no mesmo arquivo. O padrão | Os extratores, em `inertia.rs`, `livewire.rs`, `next_pages_router.rs` e `nuxt.rs`, a lista do Nuxt, em `devalue.rs`, o caminho das chaves, em `places.rs`, que valor conta, em `findings.rs`, a leitura de um HAR, em `har.rs`, o estado de cada resposta dele, em `response.rs`, `lost_bodies.rs`, `later_data.rs`, `whole_field.rs`, `sveltekit.rs`, `unread_answers.rs` e `outcome.rs`, e o que aparece de um endereço, em `address.rs`. O que conta como texto de tela numa resposta também está em `response.rs` |
| Um extrator | O HTML de `testdata/<framework>/`, com a página que vaza e a segura, e a página cortada em cada posição | O do Inertia, o do Livewire, o do Next.js com Pages Router e o do Nuxt. O `tests/extractors.rs` roda todos os extratores contra todas as páginas |
| Uma regra de `rules/rules.yaml` | Os exemplos `found` e `ignored` dela, no próprio arquivo, e todas as páginas seguras | As de nome de chave, as de valor e as que olham os dois |
| Uma propriedade que vale para toda entrada | `proptest`: todo CPF válido com pontos e traço é achado, e com um dígito verificador trocado não é | Planejado |
| Entrada quebrada ou hostil | [Fuzzing](#fuzzing) em cada extrator | Planejado |
| O CLI inteiro | `assert_cmd` contra o binário: `crates/hydraleak/tests/cli.rs`, `saved_pages.rs`, `navigations.rs` e `values.rs` | A ajuda, a versão, o uso errado, o `--html` com cada forma de uma página não ser lida, e o `--har` com [uma navegação gravada](#uma-navegação-gravada). Nos dois, os códigos de saída, a saída fechada e os formatos `text` e `jsonl`. O valor de um achado, com `--show-values`, e a falta dele sem a opção |
| Os scripts Python | `pytest`, ao lado de cada script: `scripts/hooks/`, `scripts/changelog/`, `scripts/release/`, `scripts/labs/`, `scripts/refactoring/`, `scripts/writing/` e `scripts/bugs/` | Existe |

Faça mock só do que é lento, pago ou aleatório. O único serviço de fora simulado é a API do GitHub, por um servidor
local em `scripts/hooks/test_check_flow.py`. Um mock de um módulo nosso testa o que imaginamos que ele faz.

## Extratores e regras

Destes testes, hoje existem os dos quatro extratores e os das regras, sem o fuzzing. O caminho completo de um extrator e
de uma regra está em [extratores e regras](extractors-and-rules.md). Aqui está o que os testes têm de provar.

- **Toda regra tem um caso positivo e um negativo.** Sem o negativo, uma regra que aponta tudo passa. O negativo é o
  parecido mais provável: para o nome `password`, `password_reset_url`.
- **A página segura é o teste de falso positivo.** Todas as regras rodam contra ela, e o teste exige zero achados. Uma
  regra nova que aponta algo ali está errada, e não a página.
- **O teste confere o achado inteiro:** o framework, o caminho da chave, a regra e a severidade. Contar achados não
  basta, porque um achado no caminho errado conta igual a um no certo.
- **O HTML vem só de `labs/`,** com dados fictícios. O de um site real não entra, nem anonimizado
  ([o que nunca entra](extractors-and-rules.md#o-que-nunca-entra)).

| O teste | Prova | Não prova |
| --- | --- | --- |
| O extrator com `testdata/` | Ele lê o HTML que aquela versão do framework gerou | Que outra versão põe os dados no mesmo lugar |
| A página segura | Nenhuma regra aponta nada nela | Que as regras não erram em outra página |
| O caso positivo de uma regra | A regra pega aquela grafia | Que ela pega as outras grafias do mesmo nome |
| O fuzzing | As entradas geradas não derrubaram o extrator | Que o payload saiu certo |

### Fuzzing

Planejado para todo extrator: HTML quebrado, cortado ou hostil não pode derrubar a ferramenta. A página vem de um
servidor em que ninguém confia, e um pânico pode parar o programa no meio da lista de URLs.

A ferramenta ainda não foi escolhida. O que já se sabe:

- O [`cargo-fuzz`](https://github.com/rust-fuzz/cargo-fuzz) não roda no Windows e pede um compilador `nightly`
  (consultado em 2026-12-27). O `rust-toolchain.toml` daqui fixa o canal `stable`.
- Em 2026-12-27, um programa avulso estragou ao acaso as páginas que vazam, de `testdata/inertia`, mais de 700 mil
  vezes, e nenhuma derrubou o extrator. Ele não está no repositório, e nada repete essa conferência.
- O `wlbr` usa o `proptest` no canal `stable`, no Windows e no Linux, dentro do `just test`. Ele gera entradas a partir
  de uma descrição, sem medir que partes do código elas alcançam.

Uma entrada que derrubou um extrator vira um teste comum, escrito por extenso, antes do conserto.

## Uma navegação gravada

Nenhum arquivo HAR entra no repositório, nem o de um app de `labs/` ([privacidade](privacy.md#dado-pessoal)). Cada teste
monta o seu no próprio código, com respostas inventadas: em `tests/navigations.rs`, com as funções `entry` e `har`.

| O teste | Prova | Não prova |
| --- | --- | --- |
| Uma navegação de 27 respostas, nos dois formatos, em `navigations.rs` | Uma resposta lida, em parte, perdida, cortada, quebrada, sem leitor ou não examinada dá a linha, a mensagem e a conta exatas | Que um navegador grava o arquivo assim |
| A troca dos valores do corpo, dos cookies, dos cabeçalhos, do corpo das requisições e do que vem depois do `?`, em `navigations.rs` | Sem `--show-values`, nenhum deles muda um byte da saída | Que o nome de uma chave ou uma palavra do endereço não é um dado |
| Um servidor em `127.0.0.1`, citado no arquivo, em `navigations.rs` | Nenhum endereço do arquivo vira requisição | |
| O arquivo cortado em cada posição, em `har.rs` | As respostas que acabaram antes do corte são lidas, e o corte é dito | |
| Uma tabela de endereços, em `address.rs` | Um CPF, um CNPJ, um e-mail, um telefone, uma placa, um UUID, um token e uma chave de provedor só com letras viram `…` | Que todo dado vira `…`: um que parece palavra [ainda aparece](../adr/0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#consequências) |
| Uma página do lab que deixou dados para depois, com a resposta certa e com as erradas, em `navigations.rs` e em `later_data.rs` | Ela só conta como lida com a resposta do lugar certo, que vem depois dela e pôde ser lida | Que um Inertia ou um Nuxt de verdade manda a resposta assim: as respostas são inventadas, e as de verdade só foram [vistas fora do repositório](../framework-sources.md#o-que-o-navegador-busca-depois) |
| Uma página de cada framework e uma resposta com um JSON num texto, em `saved_pages.rs` e `navigations.rs`, e os textos que não são lidos, em `json_in_text.rs` | O dado é achado, com o caminho, e o que não foi aberto deixa a página examinada em parte | Que uma aplicação de verdade escreve assim: os textos são inventados, na forma que está nas [fontes](../framework-sources.md#um-json-dentro-de-um-texto) |
| Uma navegação que escreve 37 MiB no `text`, em `navigations.rs`, e 40 linhas de 1 MiB, em `joined_lines.rs` | As linhas saem ao passar de 32 MiB, e a mesma linha se repete depois | A memória que o programa usa |

**O arquivo de um navegador só foi lido fora do repositório.** Foram 124, do Chrome 159 e do Firefox 162, no Windows e
com dados inventados: 72 exportados sem janela e 52 com janela, com os cliques feitos por um script. Quatro dos sem
janela foram gravados em HTTPS e HTTP/2, no lab do Inertia atrás de um servidor local. Nenhum teste repete essa
conferência. Para refazer à mão a parte do Inertia, use o [lab dele](../../labs/README.md#gravar-uma-navegação). Não
foram testados o Edge, o Safari nem uma navegação feita por uma pessoa.

## Rede e dados

- **Nenhum teste usa a rede externa,** nem localmente nem no CI. O teste de um extrator lê o HTML de `testdata/`. O da
  parte que baixa a página (planejada) fala com um servidor que o próprio teste abre em `127.0.0.1`, numa porta que o
  sistema escolhe.
- **Os apps de `labs/` não rodam no `just test`.** Eles servem para gerar o HTML de `testdata/`, e o do Inertia também
  para gravar uma navegação à mão. Pedem o Docker, que quem muda uma regra não precisa ter.
- **Nenhum dado real em fixture.** Use valores que você inventou, ou gere. Os [testes de CPF e CNPJ do
  `wlbr`](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/crates/wlbr/src/pii.rs) montam números válidos
  a partir de uma base. Nunca um domínio, uma chave ou uma rota que veio de um cliente: veja [privacidade](privacy.md).

## Um teste que roda `git`

Dentro de um hook, o `git` define variáveis como `GIT_DIR` e `GIT_INDEX_FILE`, e um subprocesso as herda. Um teste que
cria um repositório temporário sem limpá-las age sobre o repositório **real**: isso [aconteceu no
`wordlists-pt-br`][git-test-bug] e deixou o repositório principal dele marcado como `bare`. Todo subprocesso de teste
que roda `git` passa um ambiente sem as variáveis `GIT_*` herdadas e `stdin=subprocess.DEVNULL`. Veja
`scripts/hooks/test_block_client_terms.py`. A configuração global também entra no teste, como a de assinar todo commit.
`scripts/changelog/test_release_tag.py` a desliga por inteiro, com `GIT_CONFIG_GLOBAL` e `GIT_CONFIG_NOSYSTEM`.

[git-test-bug]: https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/docs/bugs/hooks-and-tests.md#um-teste-que-roda-git-agiu-no-repositório-real

## Outros sistemas

- Um caminho é montado com `Path` e `PathBuf`, também no valor esperado: no Windows o separador é outro.
- Quebra de linha é LF, em arquivo gerado e em fixture (`.gitattributes` garante isso no Git). Um HTML de `testdata/`
  que o app mandou com CRLF entra no Git com LF. Se o teste depende do CR, escreva a entrada no próprio teste. Os hooks
  que tiram espaço no fim da linha e acertam a quebra final não mexem em `testdata/`.
- Não dependa do fuso horário, do idioma do sistema nem da ordem dos arquivos numa pasta.
- Para simular um arquivo que não abre, ponha uma pasta no lugar dele: a leitura e a gravação falham no Windows e no
  Linux.
- Para simular um link que o sistema não consegue seguir, use um link para si mesmo. É o caso em que `Path::exists` e
  `Path::is_dir` respondem "não" sem ter descoberto, e uma pasta no lugar do arquivo não o mostra. O `wlbr` tem funções
  prontas para os dois casos, `while_unreadable` e `link_folder`, em
  [`tests/cli.rs`](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/crates/wlbr/tests/cli.rs).
- Um teste que só faz sentido num sistema é pulado nos outros pelo nome (`#[cfg(windows)]` ou `#[ignore = "motivo"]`),
  nunca com um `return` antecipado, que conta como sucesso.

## Refatorar com segurança

Refatorar é mudar a forma sem mudar o que o programa faz, em passos pequenos que funcionam um a um
([Fowler](https://refactoring.com/)). Se muda um achado, uma mensagem ou um código de saída, é outro trabalho, com a
issue dele.

1. **Grave antes de mexer** a saída do programa: os arquivos, o stdout, o stderr e o código de saída, como
   [abaixo](#gravar-e-comparar-a-saída). Num script, o `pytest` faz esse papel.
2. **Cubra o que você vai mexer e nenhum teste vê.** O teste entra num commit só dele, antes da mudança, e você o vê
   falhar com o código quebrado de propósito. A gravação roda só na sua máquina, e não no CI: ela basta para mover
   código, e não para mudá-lo. Do `--help`, os testes do CLI conferem só alguns trechos, e o resto só a gravação vê.
3. **Mova antes de mudar, em commits separados.** No commit que move só mudam o lugar, os `mod` e `use`, a visibilidade
   e o recuo, e nenhuma asserção muda. O hook roda o `clippy` e os testes em todo commit que toca Rust, e só os testes
   quando mudam `rules/`, `testdata/` ou `docs/framework-sources.md`, então mover e acertar os `use` vão juntos. Num
   commit que troca um tipo, um teste que lê o campo trocado muda a pergunta, e nunca o valor esperado. Para revisar,
   este comando esmaece o que só trocou de lugar: `git show --color-moved=dimmed-zebra
   --color-moved-ws=allow-indentation-change`.
4. **Um passo verde por vez.** Depois de cada passo, rode `cargo test -p hydraleak` e a comparação. Se algo falhar,
   desfaça o passo e tente um menor, em vez de consertar por cima.
5. **Compare de novo no fim** e escreva o resultado no pull request.

No caminho:

- **Um comportamento estranho fica como está** e vira uma issue, porque
  [alguém pode depender dele](https://michaelfeathers.silvrback.com/characterization-testing). A exceção é dado pessoal
  ou de cliente numa saída: pare e avise quem mantém.
- **Uma função extraída não ganha um teste só por existir,** se um teste do mesmo arquivo [já passa por
  ela](https://blog.cleancoder.com/uncle-bob/2017/10/03/TestContravariance.html). Um extrator é testado pela entrada
  dele: dividir o arquivo em funções não pode mudar nenhum teste. Uma regra que só um teste do CLI alcança ganha o dela.
- **Um teste que lê o código não acompanha a mudança.** No `wlbr`, `the_binary_never_embeds_list_files`, em
  [`tests/third_party.rs`](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/crates/wlbr/tests/third_party.rs),
  lê a pasta `src`: se o código sair dela, o teste continua verde sem ler o que saiu. Aqui nenhum teste lê o código
  hoje.
- **Não salve de novo o HTML de `testdata/` nem mude `rules/` durante uma refatoração**.
  O teste compararia o código novo com uma entrada nova, e aprovaria o próprio erro. No fim, estes dois comandos não
  podem mostrar nada nessas pastas: `git status --short` e
  `git diff --stat $(git merge-base origin/main HEAD) -- testdata rules`.

### Gravar e comparar a saída

`scripts/refactoring/cli_snapshot.py` roda três casos: sem opções, `--version` e `--help`. Ele guarda tudo o que sai, e
acusa um caso que termina com um código de saída diferente do esperado. Ele recusa gravar dentro do repositório, para a
saída do programa não ir num commit.

Antes de mexer:

```bash
cargo build -p hydraleak
python scripts/refactoring/cli_snapshot.py record target/debug/hydraleak ../hydraleak-snapshot/before
```

Depois de cada passo:

```bash
cargo build -p hydraleak
python scripts/refactoring/cli_snapshot.py record target/debug/hydraleak ../hydraleak-snapshot/after
python scripts/refactoring/cli_snapshot.py compare ../hydraleak-snapshot/before ../hydraleak-snapshot/after
```

"Nada mudou" quer dizer que a saída é a mesma, byte a byte. A gravação só vale na mesma máquina, porque algumas
mensagens trazem o texto do sistema, como a de um resultado que não pôde ser escrito. Se falta um caso que a sua mudança
toca, acrescente-o em `CASES` **antes** de mexer no código e grave o `before` de novo. Todas as worktrees veem a mesma
`../hydraleak-snapshot`: com mais de uma aberta, ponha o número da issue no nome.

### Os refactorings que mais servem aqui

Cite o nome do catálogo do Fowler no corpo do commit: quem revisa já sabe o que esperar. Os exemplos de `scripts/` já
têm a forma final. Os outros são inventados, porque o código que eles citam ainda não existe.

| Refactoring | Quando | Exemplo |
| --- | --- | --- |
| [Move Function](https://refactoring.com/catalog/moveFunction.html) | A função mora longe do assunto dela | Uma função que confere se um valor é um JWT, escrita dentro de um extrator, vai para o módulo das regras |
| [Extract Function](https://refactoring.com/catalog/extractFunction.html) | Um trecho aceita um nome | Num extrator, o trecho que junta os pedaços do payload antes de lê-lo |
| [Split Phase](https://refactoring.com/catalog/splitPhase.html) | Uma função lê, decide e monta a saída | Uma função que acha o campo e já escreve a linha do relatório vira duas: uma devolve os achados, e a outra os escreve |
| [Remove Flag Argument](https://refactoring.com/catalog/removeFlagArgument.html) | Um booleano escolhe entre dois trabalhos | `find_unreleased_problems` e `find_version_problems`, em `scripts/changelog/changelog.py`, no lugar de um booleano em `check_page`. Em Rust, o `clippy` recusa um `bool` num parâmetro |
| [Replace Magic Literal](https://refactoring.com/catalog/replaceMagicLiteral.html) | Um número ou um texto sem nome precisa de explicação, ou se repete | `fetch_issue`, em `scripts/hooks/check_flow.py`, compara com `HTTPStatus.GONE`, e não com `410` ([literais](code-style.md#literais)) |
| [Replace Primitive with Object](https://refactoring.com/catalog/replacePrimitiveWithObject.html) | Um valor simples carrega uma regra | O caminho de uma chave guardado num texto só ([newtype](design-patterns.md#newtype)) |

Para trocar a assinatura de uma função com muitos usos, ponha a nova ao lado da antiga, migre os usos e apague a antiga
no mesmo pull request ([Parallel Change](https://martinfowler.com/bliki/ParallelChange.html)). Com poucos usos, troque
todos num commit só: o compilador acha cada um.

## Rodando

```bash
just test                                # cargo test --workspace
cargo test -p hydraleak nome_do_teste    # um teste só
python -m pytest scripts                 # todos os scripts de scripts/
just check                               # o job quality do CI: lint, testes e changelog
```

O `just check` **não** roda os testes dos scripts. Quem os roda é o `just hooks`, o hook de commit, se a mudança toca
`scripts/`, `labs/`, o `.pre-commit-config.yaml`, o `.gitignore` ou o `ci.yml`, e o job `hooks` do CI.

Rode o que a mudança toca e depois `just check` e `just hooks` até o fim. Diga o que você rodou, em que sistema, e o que
não rodou.
