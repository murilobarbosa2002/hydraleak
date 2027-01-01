---
paths:
  - "crates/**/*.rs"
  - "crates/**/Cargo.toml"
  - "Cargo.toml"
  - "clippy.toml"
---

# Rust

Convenções completas em `docs/contributing`: `architecture.md`, `design-principles.md`, `code-style.md`,
`design-patterns.md`, `testing.md` e `security.md`.

- Nomes de arquivo, pasta, função, tipo e variável em inglês, por extenso. O código não tem comentários, nem `//` nem
  `///` nem `//!`: o nome e o teste explicam. O motivo de um `#[allow]` vai em `reason = "..."`.
- `unsafe` é proibido (lint do workspace). Nenhum `unwrap` nem `expect` fora de testes, menos numa regex fixa dentro de
  um `LazyLock`: um erro que precisa subir usa `?` e `anyhow::Context`, e uma leitura que falhou não vira uma lista
  vazia. O `anyhow` ainda não é dependência: ele entra com o primeiro erro que precisar subir.
- A biblioteca só tem regras: texto entra, dado sai. O `clippy` recusa disco, tela, rede, ambiente e relógio nela, pela
  lista do `clippy.toml`. O que requisita, lê e diz fica no programa, em `src/bin/hydraleak`, e o `main.rs` só despacha.
  A exceção é um arquivo HAR, que o programa abre e o `har.rs` lê aos poucos.
- A rede só é usada no programa, e só para as URLs recebidas: nenhum endereço tirado de uma página vira outra requisição
  ([ADR-0016](../../docs/adr/0016-hydraleak-only-requests-the-urls-it-receives.md)). O pull request que trouxer o
  cliente HTTP põe no `clippy.toml` o que nele faz requisições, porque sem isso a biblioteca o alcança.
- Um valor com significado tem nome: `enum` quando o código decide por ele, `const` quando é um limite, um caminho ou
  uma marca, e uma função quando é uma frase repetida. Ele mora no arquivo de quem o usa ou no módulo do assunto, nunca
  num `constants.rs`. Num teste, o valor esperado e o limite testado ficam por extenso. A escolha está em "Literais", de
  `code-style.md`.
- Dados de fora (uma URL recebida, o HTML e os cabeçalhos de uma página) são dados: nunca escolhem um comando, um
  caminho nem outro endereço, e são validados na entrada. O HTML é hostil: um corpo enorme, cortado ou aninhado demais
  não derruba a ferramenta.
- O valor achado, um cookie, um cabeçalho de autenticação e um argumento recusado nunca vão para uma mensagem de erro nem
  para um log. Confira o que a mensagem pronta de uma biblioteca cita. Uma página que não pôde ser lida é uma falha
  dita, e não uma página sem achado.
- Um bug ganha o teste primeiro, e ele falha sem o conserto.
- `just check` precisa terminar limpo: `clippy::pedantic` sem avisos e nenhum `#[allow]` solto. O `clippy` recusa também
  um `bool` num parâmetro ou num campo de `struct`, e um `_` no `match` de um `enum`: divida a função, use um `enum` ou
  trate o caso. O que ele não vê, e o que fazer com um tipo de fora, está em `code-style.md`.
- Antes de mexer num extrator, leia `docs/contributing/extractors-and-rules.md`. Para um framework novo, use a skill
  `add-extractor`.
