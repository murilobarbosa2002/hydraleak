---
paths:
  - ".github/**"
  - "justfile"
  - ".pre-commit-config.yaml"
  - "deny.toml"
  - "rust-toolchain.toml"
---

# Workflows, hooks e CI

Convenções completas em `docs/contributing/ci.md` e `docs/contributing/setup.md`.

- O CI roda os mesmos comandos do desenvolvimento local: `just check`, no job `quality`, e os hooks do `just hooks`, no
  job `hooks`. Mude o `justfile` e o CI junto.
- O repositório usa o formato de objetos SHA-256: `actions/checkout` na v7 ou mais nova. Confira a versão de uma
  action antes de escrever: o Dependabot mostra as atuais.
- O macOS não está na matriz: no `wordlists-pt-br`, os runners Apple Silicon ficaram até 20 minutos na fila sem receber
  uma máquina (medido em 2026-12-23).
- O gitleaks roda no job `secrets` (só nos commits do PR) e em todo commit local, mas não no job `hooks`: no
  `wordlists-pt-br`, ele travou ali com `panic` do runtime WASM.
- Título, corpo e nome de branch de um PR são entrada não confiável: nunca interpolados no script. Leia-os do arquivo do
  evento (`GITHUB_EVENT_PATH`), como o `check_flow.py`: uma variável em `env` sai no log, que é público.
- Um check obrigatório novo exige atualizar a proteção da `main` no GitHub, e um check renomeado a deixa esperando um
  que nunca roda. Diga isso no PR.
- Nenhum workflow escreve na `main`: tudo entra por pull request. Nenhum workflow requisita uma página de fora: os
  testes não usam a rede externa.
- O `release.yml` publica a versão: só actions do GitHub, presas pelo hash do commit, escrita só no job `publish`, e
  nada do repositório roda nele
  ([ADR-0015](../../docs/adr/0015-a-signed-tag-publishes-the-version-with-hashes-and-an-attestation.md)).
- O que não foi testado num push real não está confirmado. Diga "não testei" em vez de "deve funcionar".
