# Mesmos comandos localmente e no CI: `just check` é o que o job `quality` roda.
# O equivalente do job `hooks` é o `just hooks`.
set windows-shell := ["powershell.exe", "-NoLogo", "-Command"]

default: check

# Formata o código.
fmt:
    cargo fmt --all

# Formatação e clippy, sem avisos.
lint:
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings

# Testes unitários e de integração.
test:
    cargo test --workspace

# Formato das páginas de docs/releases e índice do CHANGELOG.md em dia.
changelog-check:
    python scripts/changelog/changelog.py check

# Refaz o CHANGELOG.md a partir das páginas de docs/releases.
changelog-index:
    python scripts/changelog/changelog.py index

# Fecha a versão: cria a página, zera o unreleased.md, muda a versão do workspace e refaz o índice.
release version:
    python scripts/changelog/changelog.py release {{version}}

# Mostra o texto da GitHub Release de uma versão fechada.
release-notes version:
    python scripts/changelog/release_notes.py {{version}}

# Cria e assina, só neste computador, a tag de uma versão fechada. O envio é à mão.
tag version commit="HEAD":
    python scripts/changelog/release_tag.py create {{version}} --commit {{commit}}

# Tudo o que o CI exige no código e no changelog.
check: lint test changelog-check

# Fica sem o hook que recusa commit na main, porque ele falharia para quem só confere os arquivos com a main aberta.
# Hooks do pre-commit em todos os arquivos (precisa do pre-commit instalado).
hooks $SKIP="no-commit-to-branch":
    pre-commit run --all-files

# Sobe o app de labs/<name>, salva as páginas dele em testdata/<name> e o derruba (precisa do Docker).
lab name:
    python scripts/labs/save_pages.py {{name}}

# Auditoria de dependências (precisa de cargo-deny e cargo-audit instalados).
audit:
    cargo deny check
    cargo audit

# Binário otimizado em target/release/hydraleak.
build:
    cargo build --release -p hydraleak
