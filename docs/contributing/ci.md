# CI

O CI roda os mesmos comandos do desenvolvimento local, para um resultado não depender de onde foi gerado. Se
`just check` passa na sua máquina, o job `quality` ainda pode falhar, por exemplo num teste que só vale no outro sistema
ou com um `clippy` mais novo: o CI instala o último Rust estável, e o da sua máquina só muda com `rustup update`.

No primeiro envio, em 2026-12-27, passaram aqui os jobs `quality`, `coverage`, `dependencies`, `hooks`, `secrets` e
`analyze`. O `commits` e o `flow` só rodam em pull request. Do `release.yml`, um pull request só roda o `build`. O
`check` e o `publish` rodam com uma tag, e passaram na primeira, a da `0.1.0-rc.1`, em 2026-12-31.

## O que cada job roda

| Job | O que roda | Equivalente local |
| --- | --- | --- |
| `quality` (Linux e Windows) | `just check`: formatação, `clippy` sem avisos, testes e changelog. Instala o Python 3.12 por causa do changelog | `just check` |
| `oldest-rust` | Os testes, só no Linux, no Rust mais antigo que o projeto promete: o `rust-version` do `Cargo.toml`. Não bloqueia | `rustup toolchain install <versão>` e `cargo +<versão> test --workspace --locked` |
| `coverage` | `cargo llvm-cov`. Não bloqueia | `cargo llvm-cov --workspace --summary-only` |
| `dependencies` | `cargo deny` e `cargo audit` | `just audit` |
| `hooks` | O `pre-commit` em todos os arquivos, **sem** `cargo-fmt`, `cargo-clippy`, `cargo-test` e `gitleaks` (já cobertos por outros jobs) nem `no-commit-to-branch` (falharia no push do merge) | `just hooks` |
| `commits` | Só em PR: `cz check` e `check_commit.py` em cada commit | O hook de mensagem confere cada commit. O `cz check --rev-range origin/main..HEAD` pede `pip install commitizen` e só faz a primeira metade |
| `flow` | Só em PR, também quando o título ou o texto muda: `check_flow.py` confere o título, o `Closes #N`, a branch e a issue ([fluxo](issues-branches-and-pull-requests.md#o-que-confere-cada-regra)) | O hook de push confere o nome da branch |
| `secrets` | `gitleaks-action` nos commits do PR. **Não varre o histórico inteiro** | O hook do gitleaks, em todo commit, na mesma versão |
| `analyze` (CodeQL) | Análise de Rust, em push, PR e uma vez por semana | Sem equivalente local |

O CI não roda os `labs/`, que precisam do Docker e baixam pacotes. Ele confere, no job `hooks`, que cada `compose.yaml`
só publica portas em `127.0.0.1`, e recusa uma forma que não entende. Ninguém confere se o HTML salvo ainda é o que o
lab gera: quem muda um lab roda o `just lab`.

Outro workflow, o `release.yml`, roda quando uma tag `vX.Y.Z` é enviada, e publica a versão:

| Job | O que roda | Permissão |
| --- | --- | --- |
| `check` | `release_tag.py check` e `release_notes.py`: a tag bate com a versão, e o texto dela sai da página. Pergunta ao GitHub se a assinatura da tag vale | Leitura |
| `build` (Windows e Linux) | Os testes, a compilação limpa e o `scripts/release/package.py`. O programa de Windows é montado com o MinGW-w64, e o de Linux, com a musl ([ADR-0015](../adr/0015-a-signed-tag-publishes-the-version-with-hashes-and-an-attestation.md)). Abre o pacote, roda o programa e confere que ele não pede a glibc nem as DLLs do Visual C++, do GCC ou do MinGW-w64 | Leitura |
| `publish` | Os hashes, o atestado e a release. Não baixa o código do repositório | Escrita |

Num pull request que muda o workflow, o `scripts/release/` ou o `Cargo.lock`, só o `build` roda, e nada é publicado. Ele
não é obrigatório: olhe o resultado antes do merge. É ele que mostra se um pacote novo compila nos dois alvos publicados
e se traz a licença: o `quality` usa os alvos padrão do Rust em cada sistema, que são outros. Um sistema novo muda cinco
lugares no código: a matriz, a conferência das licenças e o `sed` do `build`, o número de pacotes que o `publish` espera
e `PLATFORMS`, em `package.py`. A pasta `C:\mingw64` está no workflow e no `package.py`: mude nos dois, porque é dela
que saem os avisos de licença. O `publish` não roda em pull request, então um número errado ali só aparece com a tag já
pública. O porquê está no [ADR-0015](../adr/0015-a-signed-tag-publishes-the-version-with-hashes-and-an-attestation.md).

## O que bloqueia o merge

A `main` é protegida: exige pull request, **oito checks verdes** e as conversas resolvidas, vale também para o dono, só
aceita merge commit e proíbe force push e exclusão
([ADR-0011](../adr/0011-main-is-protected-and-only-accepts-merge-commits.md)). Os oito, com o nome exato que o GitHub
mostra:

- `analyze`
- `commits`
- `dependencies`
- `flow`
- `hooks`
- `quality (ubuntu-latest)`
- `quality (windows-latest)`
- `secrets`

O `coverage` e o `oldest-rust` não são obrigatórios, nem os jobs do `release.yml`: olhe o resultado antes do merge. O
`build` só roda em alguns pull requests, e um check obrigatório que não roda deixa o pull request esperando.

**A proteção é uma configuração do GitHub,** e nenhum arquivo daqui a guarda. Para ver o que está ligado:

```bash
gh api repos/murilobarbosa2002/hydraleak/branches/main/protection
gh api repos/murilobarbosa2002/hydraleak --jq '{allow_merge_commit, allow_squash_merge, allow_rebase_merge}'
```

O primeiro mostra a proteção, e o segundo, os tipos de merge aceitos. Foram testados com a conta de quem mantém.

Um check obrigatório novo exige atualizar a proteção da `main` no GitHub, e um check **renomeado** deixa a `main`
esperando um que nunca roda. Diga isso no PR. O GitHub só aceita como obrigatório um check que
[terminou com sucesso no repositório nos últimos sete dias](https://docs.github.com/en/pull-requests/collaborating-with-pull-requests/collaborating-on-repositories-with-code-quality-features/troubleshooting-required-status-checks).
Um check que só roda em pull request, como o `flow`, só pode ser ligado depois de passar em um.

### A release imutável

Está ligada desde 2026-12-31: os arquivos e a tag de uma versão publicada não se trocam
([ADR-0015](../adr/0015-a-signed-tag-publishes-the-version-with-hashes-and-an-attestation.md)). Também é uma
configuração do GitHub. Para ver se ela continua ligada:

```bash
gh api repos/murilobarbosa2002/hydraleak/immutable-releases --jq .enabled
```

## Armadilhas conhecidas

- **O repositório usa o formato de objetos SHA-256** (hashes de 64 caracteres). O `actions/checkout` precisa estar na
  v7 ou mais nova; a v4 não encontra o commit e todos os jobs falham no checkout
  ([ADR-0009](../adr/0009-the-repository-uses-sha-256-objects.md)).
- **Não há macOS na matriz.** No `wordlists-pt-br`, os runners Apple Silicon ficaram até 20 minutos na fila sem receber
  uma máquina (medido em 2026-12-23), e o macOS Intel será aposentado pelo GitHub. Compilar o `hydraleak` no macOS não
  foi testado ([ADR-0010](../adr/0010-macos-stays-out-of-ci.md)).
- **O gitleaks não roda no job `hooks`:** no `wordlists-pt-br`, o hook dele terminou com `panic` do runtime WASM antes
  de ler qualquer arquivo. O job `secrets` e o hook local cobrem
  ([ADR-0013](../adr/0013-gitleaks-stays-out-of-the-hooks-job.md)).
- **A versão do gitleaks está em dois lugares:** o `rev` do `.pre-commit-config.yaml` e o `GITLEAKS_VERSION` do
  `ci.yml`. Mude os dois juntos. Sem a variável, a action usa a versão que ela traz. Em 2026-12-29 era a mesma, mas pode
  mudar quando a action for atualizada. Um teste dos scripts compara as duas.
- **Os testes não usam a rede externa,** no CI nem na sua máquina: um site fora do ar não pode derrubar um pull request,
  e nenhum job manda requisição para um sistema de terceiros ([segurança](security.md#rede)).
- **O `clippy` não basta para o Rust mais antigo.** Ele recusa no código uma função mais nova que o `rust-version`, mas
  não olha os testes e não vê uma função que mudou de comportamento entre as versões. No 1.85, quatro letras invisíveis
  saíam cruas no caminho de uma chave, com todos os testes verdes no Rust atual. O job `oldest-rust` existe por isso.
  Ele foi visto falhar em 2026-12-28, com uma função do Rust 1.86 dentro de um teste, que o `quality` deixou passar.
- **O `rust-toolchain.toml` manda usar o Rust estável,** também num job que instalou outro. O `oldest-rust` o vence com
  a variável `RUSTUP_TOOLCHAIN`, e mostra o `rustc --version` no log. Sem ela, ele testaria o Rust atual e passaria.
- **O CodeQL pode tomar um teste por um vazamento.** O alerta abre uma conversa no PR, e a `main` não aceita o merge com
  ela aberta, mesmo com o `analyze` verde. Em 2026-12-31, o "segredo" era um texto inventado na mensagem de um
  `assert_eq!`. Confira primeiro se o dado é mesmo inventado. Se for, tire o texto da mensagem e ponha `#[track_caller]`
  na função do teste: a falha passa a mostrar a linha de quem a chamou.
- **O job `secrets` só protege no PR.** No push do merge para a `main` ele roda, mas não lê commit algum, porque pula
  merges. O `gitleaks` não varre o histórico inteiro.
- **Quem varre o histórico inteiro é o secret scanning do GitHub,** que está ligado, e a proteção no envio recusa um
  push com um segredo
  ([documentação](https://docs.github.com/en/code-security/secret-scanning/introduction/about-secret-scanning)). Os dois
  conhecem a forma das chaves dos provedores que o GitHub lista, e a proteção no envio, só de uma parte deles. Uma chave
  privada e uma URL de banco com senha passam, porque os padrões genéricos estão desligados, e uma senha solta eles não
  conhecem. É outra configuração que nenhum arquivo guarda. Para vê-la: `gh api repos/murilobarbosa2002/hydraleak --jq
  .security_and_analysis`.
- **O job `commits` só roda em PR,** então uma mensagem fora do padrão só é pega lá se o hook local foi contornado.
- **Título, corpo e nome de branch de um PR são entrada não confiável:** nunca são interpolados no script nem postos em
  `env`, porque o GitHub imprime essas variáveis no log, que é público. O `check_flow.py` lê o título, o texto e a
  branch do arquivo do evento (`GITHUB_EVENT_PATH`) e não repete o título nem o texto na saída.
- **Um PR roda a versão dele dos workflows e dos scripts,** então pode mudar o próprio check. Um PR que mexe em
  `.github/` ou em `scripts/` depende de quem revisa.
- **No `release.yml`, uma action é presa pelo hash do commit,** com a versão num comentário, e só entram as do GitHub:
  ele publica, e a tag de uma action pode ser movida. O Dependabot atualiza os dois. Os outros workflows, que não
  publicam nada, usam a versão.
- **O que não foi testado num push real não está confirmado.** Diga "não testei" em vez de "deve funcionar".

## Quando o CI falha

1. `gh run list --branch <sua-branch>` e `gh run view <id> --log-failed` mostram o erro.
2. Reproduza localmente com o equivalente da tabela acima.
3. Corrija na branch. Rodar de novo sem entender a causa só esconde um problema: se o mesmo job cair duas vezes, trate
   como defeito real, e não como instabilidade.
4. Não use `--no-verify` nem desligue um check para o PR passar.

O Dependabot abre PRs semanais para as dependências do Cargo e para as actions. Eles não têm issue: são a exceção ao
fluxo, e o `flow` os deixa passar.
