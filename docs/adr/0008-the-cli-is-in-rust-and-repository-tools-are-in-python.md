# ADR-0008: O CLI é em Rust, e as ferramentas do repositório, em Python

## Status

Aceito (2026-12-27). Emendado (2026-12-27): o script que salva as páginas dos labs também é em Python. A decisão é a
mesma.

## Contexto

O plano do projeto deixou a linguagem do CLI entre Rust e Go. As duas geram um binário único, que quem testa baixa e
roda sem instalar um interpretador, e as duas têm ferramentas de reconhecimento em uso.

- **Go** é a língua mais comum da área: `waybackurls`, `hakrawler` e as ferramentas da ProjectDiscovery são em Go. Quem
  as usa já instala com `go install`, e há mais código de referência.
- **Rust** é a língua que quem mantém o projeto já conhece, e a do `wlbr`, o CLI do
  [`wordlists-pt-br`](https://github.com/murilobarbosa2002/wordlists-pt-br). Os lints, os hooks, o CI e o workflow que
  publica a versão já existem lá para Rust, e o `feroxbuster` e o `dalfox` mostram que ele serve a este tipo de
  ferramenta.

Os hooks de commit têm outro público, que é quem desenvolve o projeto. O `pre-commit`, que os roda, já depende de
Python.

## Decisão

- **O `hydraleak` é em Rust,** em `crates/hydraleak`. Tudo o que baixa uma página, extrai um payload ou aplica uma regra
  é dele.
- **Os hooks, o changelog, o empacotamento, a conferência dos textos e o apoio à refatoração são em Python,** em
  `scripts/`, só com a biblioteca padrão. Eles não vão para quem usa a ferramenta.
- **O script que salva as páginas dos labs também é em Python,** e é a única exceção à regra de baixar uma página. Ele
  só pede páginas de um lab que ouve em `127.0.0.1`, com o `curl`. O `hydraleak` não serve para isso: ele seria testado
  com o HTML que ele mesmo salvou.
- **Não há uma terceira linguagem nas ferramentas.** Um `justfile` junta os comandos. Os apps de `labs/` são a
  exceção: cada um usa a linguagem do framework que mostra, como PHP no Laravel e JavaScript no Next.js.

## Consequências

- O projeto abre mão do `go install` e das bibliotecas de reconhecimento em Go. Quem só conhece Go não contribui com
  facilidade.
- Quem usa baixa o binário pronto ([ADR-0015](0015-a-signed-tag-publishes-the-version-with-hashes-and-an-attestation.md))
  ou compila com o Rust instalado.
- Quem contribui precisa de Rust e de Python, porque o `just check` usa os dois. Quem mexe num lab precisa também do
  Docker.
- São duas suítes de teste: `cargo test`, no `just check`, e `pytest`, no hook de commit e no job `hooks`.

## Rever quando

Os scripts em Python crescerem a ponto de precisar de dependências, ou de repetir uma regra que já está no `hydraleak`.
