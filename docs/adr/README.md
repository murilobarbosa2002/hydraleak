# Registros de decisões (ADRs)

Um arquivo por decisão importante: o problema, o que foi decidido, o que isso custa e o que faria rever. Leia o ADR do
assunto antes de propor uma mudança que vá contra ele.

- **Só entra uma decisão confirmada** por quem mantém o repositório. O que está em aberto fica numa issue.
- **O número é sequencial e nunca é reaproveitado.** Um ADR não é apagado nem reescrito para dizer outra coisa: uma
  decisão nova ganha um ADR novo, e o status do antigo passa a ser `Substituído pelo ADR-NNNN`. Um ajuste que mantém a
  decisão muda o status para `Emendado (data)`.
- **O texto é em português, e o nome do arquivo, em inglês**
  ([ADR-0002](0002-documentation-is-in-portuguese-and-file-names-in-english.md)).
- O modelo está na skill `create-adr` (`.claude/skills/create-adr/SKILL.md`). A linha no índice entra no mesmo commit.

| # | Decisão | Status | Data |
| --- | --- | --- | --- |
| [0001](0001-record-architecture-decisions.md) | Registrar as decisões de arquitetura | Aceito | 2026-12-27 |
| [0002](0002-documentation-is-in-portuguese-and-file-names-in-english.md) | A documentação é em português, e os nomes de arquivo, em inglês | Emendado (2026-12-28) | 2026-12-27 |
| [0003](0003-code-is-in-english-and-has-no-comments.md) | O código é em inglês e não tem comentários | Aceito | 2026-12-27 |
| [0004](0004-every-change-starts-as-an-issue-and-reaches-main-through-a-pull-request.md) | Toda mudança começa numa issue e entra na main por um pull request | Emendado (2026-12-27) | 2026-12-27 |
| [0005](0005-commit-messages-are-in-portuguese-detailed-and-checked.md) | Mensagens de commit são em português, detalhadas e verificadas | Aceito | 2026-12-27 |
| [0006](0006-every-fixed-bug-is-recorded-with-its-root-cause.md) | Todo bug corrigido é registrado com a causa raiz, em docs/bugs | Emendado (2026-12-28) | 2026-12-27 |
| [0007](0007-there-is-one-technical-changelog-and-its-index-is-generated.md) | Há um só histórico, o técnico, e o índice é gerado | Emendado (2026-12-27) | 2026-12-27 |
| [0008](0008-the-cli-is-in-rust-and-repository-tools-are-in-python.md) | O CLI é em Rust, e as ferramentas do repositório, em Python | Emendado (2026-12-27) | 2026-12-27 |
| [0009](0009-the-repository-uses-sha-256-objects.md) | O repositório usa o formato de objetos SHA-256 | Emendado (2026-12-27) | 2026-12-27 |
| [0010](0010-macos-stays-out-of-ci.md) | O macOS fica fora do CI | Aceito | 2026-12-27 |
| [0011](0011-main-is-protected-and-only-accepts-merge-commits.md) | A main é protegida e só aceita merge commit | Emendado (2026-12-27) | 2026-12-27 |
| [0012](0012-client-and-real-test-data-never-enter-the-repository.md) | Dados de clientes e de testes reais nunca entram no repositório | Emendado (2026-12-30) | 2026-12-27 |
| [0013](0013-gitleaks-stays-out-of-the-hooks-job.md) | O gitleaks fica fora do job hooks do CI | Emendado (2026-12-29) | 2026-12-27 |
| [0014](0014-the-library-only-has-rules-and-the-program-lives-in-src-bin-hydraleak.md) | A biblioteca só tem regras, e o programa fica em src/bin/hydraleak, no mesmo pacote | Emendado (2027-01-01) | 2026-12-27 |
| [0015](0015-a-signed-tag-publishes-the-version-with-hashes-and-an-attestation.md) | Uma tag assinada publica a versão, com hashes e atestado | Emendado (2026-12-31) | 2026-12-27 |
| [0016](0016-hydraleak-only-requests-the-urls-it-receives.md) | O hydraleak usa a rede só nas URLs recebidas, sem crawling nem varredura em massa | Emendado (2026-12-30) | 2026-12-27 |
| [0017](0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md) | O hydraleak lê páginas salvas com --html e só sai com 0 se nenhuma leitura falhou | Emendado (2027-01-02) | 2026-12-27 |
| [0018](0018-an-extractor-returns-every-payload-and-a-failed-read-is-never-silent.md) | Um extrator devolve cada payload que achou, e uma leitura que falhou nunca some | Emendado (2027-01-01) | 2026-12-27 |
| [0019](0019-a-key-path-reads-like-code-and-no-two-places-share-one.md) | O caminho de uma chave se lê como código, e dois lugares nunca têm o mesmo | Emendado (2027-01-01) | 2026-12-27 |
| [0020](0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md) | Uma regra é uma lista de palavras ou de formas de valor, com exemplos que a provam | Emendado (2027-01-02) | 2026-12-28 |
| [0021](0021-the-profile-card-is-in-english-and-changes-with-the-project.md) | O card do perfil é em inglês e muda junto com o projeto | Aceito | 2026-12-28 |
| [0022](0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md) | O hydraleak lê uma navegação gravada com --har e só mostra a rota de cada endereço | Emendado (2027-01-01) | 2026-12-30 |
