# Não lançado

- **Situação:** Em desenvolvimento
- **Resumo:** A base do projeto: o esqueleto do `hydraleak`, que só mostra a ajuda e a versão, com as convenções, os
  hooks, o CI e a publicação de versões. Ele ainda não examina páginas.

## Adicionado

### O esqueleto do `hydraleak`

O programa responde a `--help` e `--version`. Rodado sem opções, ele diz em stderr que ainda não examina páginas e sai
com o código 1.

**Por quê.** Com um programa que compila, os hooks, o CI e o empacotamento têm o que conferir desde o primeiro commit, e
o primeiro extrator entra numa estrutura já definida.

**Como funciona.** O pacote tem duas partes. A biblioteca só tem regras, e o `clippy` recusa nela disco, tela, ambiente,
relógio e rede. O programa fica em `src/bin/hydraleak`. A biblioteca ainda está vazia.

**Onde está.** `crates/hydraleak` e `clippy.toml`.

**Limites.** Não há extrator, regra nem leitura de URL, e as pastas `rules/`, `testdata/` e `labs/` não existem.

**Testes.** `crates/hydraleak/tests/cli.rs` confere a ajuda, a versão e a execução sem opções.

**Referências.** [ADR-0008](../adr/0008-the-cli-is-in-rust-and-repository-tools-are-in-python.md),
[ADR-0014](../adr/0014-the-library-only-has-rules-and-the-program-lives-in-src-bin-hydraleak.md) e
[ADR-0016](../adr/0016-hydraleak-only-requests-the-urls-it-receives.md).

**Para quem usa:** ainda não há o que usar. O programa mostra a ajuda e a versão, e avisa que não examina páginas.

## Build e publicação

### Os hooks, o CI e a publicação de versões

Os hooks locais conferem formatação, `clippy`, testes, segredos, nomes de clientes, a escrita dos textos, a mensagem do
commit e o nome da branch. O CI repete essas conferências, menos a dos nomes de clientes, e acrescenta a auditoria das
dependências, o CodeQL e as regras do pull request. Uma tag assinada publica a versão, com hashes e atestado.

**Por quê.** Um dado de cliente ou um segredo que chega a um repositório público não se desfaz, e o `hydraleak` lida com
os dois. As conferências precisam existir antes do primeiro envio.

**Como funciona.** O `just check` roda na sua máquina o mesmo que o job `quality`, e o `just hooks`, os hooks em todos
os arquivos. Os dois rodam antes de uma mudança ser dada como pronta. Cada mudança começa numa issue e
entra na `main` por um pull request que a fecha. A `main` é protegida no GitHub: o merge pede os oito checks verdes e as
conversas resolvidas, e só o merge commit é aceito.

**Onde está.** `justfile`, `.pre-commit-config.yaml`, `.github/workflows/` e `scripts/`.

**Limites.** A publicação de versões ainda não rodou neste repositório. A release imutável está desligada, e será ligada
antes da primeira versão. O bloqueio de nomes de clientes só protege na máquina em que a lista existe, em
`.git/blocked-clients.txt`: no CI, o hook passa com um aviso.

**Referências.** [ADR-0004](../adr/0004-every-change-starts-as-an-issue-and-reaches-main-through-a-pull-request.md),
[ADR-0011](../adr/0011-main-is-protected-and-only-accepts-merge-commits.md),
[ADR-0012](../adr/0012-client-and-real-test-data-never-enter-the-repository.md) e
[ADR-0015](../adr/0015-a-signed-tag-publishes-the-version-with-hashes-and-an-attestation.md).

## Documentação

### As convenções, as decisões e as instruções de trabalho

`docs/` traz as convenções por área, 16 decisões registradas, a base legal, onde cada framework põe os dados no HTML e
os guias do registro de bugs e deste changelog. `CLAUDE.md` e `.claude/` trazem as regras, as skills e os agentes de
revisão para quem usa o Claude Code. Quem não tem permissão de escrita acha o caminho em "A partir de um fork", em
`docs/contributing/setup.md`.

**Por quê.** O fluxo, os commits e as conferências já são usados no
[`wordlists-pt-br`](https://github.com/murilobarbosa2002/wordlists-pt-br), do mesmo mantenedor. Quem trabalha num
projeto conhece o outro.

**Onde está.** O mapa está em [`docs/README.md`](../README.md).

**Limites.** As páginas sobre extratores, regras, `labs/` e `testdata/` descrevem o que foi planejado, e não o que
existe. O caminho por um fork não foi testado neste repositório, de hashes SHA-256.
