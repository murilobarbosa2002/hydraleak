# Montar a máquina

O projeto é feito para Windows e Linux, os dois sistemas do CI. O macOS não é testado.

## O que instalar

| Ferramenta | Para quê | Como |
| --- | --- | --- |
| Rust | Compilar o `hydraleak`. O `rust-toolchain.toml` escolhe o canal estável e traz `clippy` e `rustfmt` | [rustup.rs](https://rustup.rs), ou `winget install Rustlang.Rustup` no Windows |
| Um linker de C | O Rust precisa de um para montar o programa | Windows: aceite o Visual Studio que o `rustup` oferece, ou instale as Build Tools com "Desktop development with C++" ([requisitos](https://rust-lang.github.io/rustup/installation/windows-msvc.html)). Linux: GCC ou Clang, como no pacote `build-essential` do Ubuntu |
| Git 2.36 ou mais novo | O hook de envio lê os merges com o `--remerge-diff`, que surgiu nessa versão | [git-scm.com](https://git-scm.com) |
| `just` | Rodar os mesmos comandos do CI | `winget install Casey.Just`, ou `cargo install just` |
| Python 3.12 ou mais novo | O `just check` (confere o changelog com `scripts/changelog`) e os hooks. O comando tem de responder como `python` | [python.org](https://www.python.org) |
| `pre-commit` | Instalar os hooks de commit | Windows: `python -m pip install --user pre-commit pytest`. Ubuntu: [num ambiente virtual](#o-python-no-ubuntu). O `pytest` é para rodar os testes dos scripts à mão |
| `gh` | Issues, pull requests e o acompanhamento do CI | [cli.github.com](https://cli.github.com) |
| `cargo-deny` e `cargo-audit` | Auditar dependências (opcional; o CI roda os dois) | `cargo install cargo-deny cargo-audit --locked` |

Um terminal aberto antes da instalação não enxerga o `cargo` nem o `just`. No Windows, o `cargo` fica em
`%USERPROFILE%\.cargo\bin`.

O Docker serve só para os apps de `labs/`: o `just lab` os roda e salva as páginas deles, e o do Inertia serve também
para [gravar uma navegação](../../labs/README.md#gravar-uma-navegação). Os testes não precisam dele: eles leem o HTML já
salvo em `testdata/` ([extratores e regras](extractors-and-rules.md)). Na primeira vez, os labs do Inertia e do Livewire
baixam as imagens do PHP e do Composer e os pacotes do Laravel. O do Inertia baixa também a imagem do Node e os pacotes
do cliente JavaScript dele. O do Next.js e o do Nuxt baixam a imagem do Node e os pacotes deles. Os do Next.js ocupam
até 370 MB depois de instalados, e os do Nuxt e do cliente do Inertia não foram medidos.

### O Python no Ubuntu

O Python do sistema recusa o `pip`, também com `--user`, e não traz o comando `python`, que o `just check` chama. Um
ambiente virtual, fora da pasta do repositório, resolve os dois:

```bash
sudo apt install python3-venv
python3 -m venv ~/.venvs/hydraleak
source ~/.venvs/hydraleak/bin/activate
python -m pip install pre-commit pytest
```

Rode a linha do `source` em cada terminal novo, antes do `just check` e do `just hooks`. Num Ubuntu 26.04 foram testados
a criação do ambiente, o `pre-commit install`, a conferência do changelog e o `python -m pytest scripts`. O `just check`
e o `just hooks` inteiros, não. No Ubuntu do CI rodam o `just check` e os hooks, menos os do `cargo` e o gitleaks, que
têm os seus jobs.

## Primeira vez

```bash
git clone https://github.com/murilobarbosa2002/hydraleak.git
cd hydraleak
pre-commit install   # instala os hooks de commit, de mensagem e de push
just check           # formatação, clippy, testes e changelog
```

Se o `pre-commit` não estiver no `PATH`, o que é comum no Windows com `--user`, rode `python -m pre_commit install`. O
mesmo vale para `just hooks`: o equivalente é `python -m pre_commit run --all-files`, que na `main` acusa o hook que
recusa commit nela.

`just check` é o que o job `quality` do CI roda, em Linux e Windows. Rode também o `just hooks`: um pull request só de
texto passa no primeiro e pode falhar no segundo. O `just hooks` só lê o que o Git já conhece: dê `git add` num arquivo
novo antes. O que passa aqui ainda pode falhar no outro sistema, e o CI tem outros
jobs ([CI](ci.md)).

## A partir de um fork

Quem não tem permissão de escrita neste repositório envia a mudança por um fork. O `gh` cria o fork e o clone, com o
fork em `origin` e este repositório em `upstream`:

```bash
gh repo fork murilobarbosa2002/hydraleak --clone
cd hydraleak
pre-commit install
git fetch upstream
git worktree add --no-track -b fix/42-descricao-curta ../hydraleak-42 upstream/main
cd ../hydraleak-42
```

Faça a mudança e os commits nessa pasta, rode `just check` e `just hooks`, e envie:

```bash
git push -u origin fix/42-descricao-curta
gh pr create --repo murilobarbosa2002/hydraleak
```

- Onde estas páginas dizem `git fetch origin` e `origin/main`, use `git fetch upstream` e `upstream/main`.
- Até você ter um commit ou um pull request mergeado aqui, o CI só roda depois que quem mantém
  [aprova a execução](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/approve-runs-from-forks).
- O merge é de quem mantém.
- O nome da branch segue o padrão, com o número da issue: o hook de push recusa outro. No GitHub, num fork, isso é só um
  aviso.
- Um fork deste repositório, que usa hashes SHA-256, ainda não foi testado. Se algo falhar, conte na issue.

## Os comandos do dia a dia

| Comando | O que faz |
| --- | --- |
| `just check` | `lint`, `test` e `changelog-check` de uma vez |
| `just fmt` | Formata o código |
| `just lint` | Confere a formatação e roda o `clippy` sem avisos |
| `just test` | `cargo test --workspace` |
| `cargo run -p hydraleak -- --help` | Compila e roda o programa, sem instalar |
| `just changelog-index` | Refaz o `CHANGELOG.md` a partir de `docs/releases` |
| `just changelog-check` | Confere o formato das páginas de `docs/releases` e se o índice está em dia |
| `just hooks` | Os hooks da etapa de commit, em todos os arquivos, menos o que recusa commit na `main`. O gitleaks, o bloqueio de nomes de clientes e o limite de 2 MB leem só o que está no stage. Os hooks de mensagem e de envio rodam no commit e no push |
| `just lab <nome>` | Sobe o app de `labs/<nome>`, como `inertia` ou `next-pages-router`, salva as páginas em `testdata/<nome>` e o derruba. Precisa do Docker |
| `just audit` | `cargo deny check` e `cargo audit` |
| `just build` | O binário otimizado em `target/release/hydraleak` |
| `just release X.Y.Z` | Fecha uma versão. Só quem mantém: leia [`docs/releases/README.md`](../releases/README.md) antes |
| `just release-notes X.Y.Z` | Mostra o texto da GitHub Release de uma versão fechada |
| `just tag X.Y.Z` | Cria e assina a tag de uma versão fechada, sem enviá-la. Só quem mantém, e com uma [chave de assinatura](../releases/README.md#publicar-a-versão) |
| `python -m pytest scripts` | Os testes dos scripts Python (hooks, changelog, empacotamento, labs, refatoração, escrita e registro de bugs) |

## Uma worktree por issue

Cada issue tem a sua branch numa pasta própria, para não trocar de branch onde outra pessoa ou outro agente trabalha:

```bash
git fetch origin
git worktree add --no-track -b fix/42-descricao-curta ../hydraleak-42 origin/main
```

O `--no-track` impede que a branch nasça ligada à `main` do GitHub. No primeiro envio, use
`git push -u origin fix/42-descricao-curta`.

Quando o PR for mergeado: `git worktree remove ../hydraleak-42` e `git branch -d fix/42-descricao-curta`.

Os hooks do `pre-commit` valem em toda worktree, e a lista local de nomes de clientes é lida do `.git` comum a todas
([privacidade](privacy.md#a-lista-local-de-nomes-bloqueados)).

## O que não rodar

- **`git add -f` em algo de `data/`, de `findings/` ou num arquivo HAR:** eles são só da sua máquina, e o Git os ignora
  de propósito. Podem ter a saída da ferramenta, HTML de um site real e senhas ([privacidade](privacy.md)).
- **`--no-verify`:** os hooks existem para barrar o que o CI barraria depois.
- **`git stash`, `git gc` e `git worktree prune`:** as worktrees dividem o mesmo `.git`, e esses comandos mexem no que é
  de todas. Na própria pasta, um `git stash -u` guarda também a mudança que liga um hook, e no `wordlists-pt-br` [ele
  parou de
  rodar](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/docs/bugs/workflow-and-process.md#guardar-o-trabalho-com-git-stash--u-desligou-o-hook-que-estava-em-teste).
- **O `hydraleak` contra um sistema que não é seu,** sem autorização por escrito, nem para testar uma mudança no código.
  Para isso servem os apps de `labs/`.
