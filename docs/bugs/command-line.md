# Bugs: linha de comando

O índice, as severidades e o modelo de entrada estão no [README](README.md).

## O erro de argumento repetia a URL digitada, com o token dela

- **Data:** 2026-12-27
- **Severidade:** média
- **Commit:** `4c11efd5`

### O que aconteceu

Quem digitava uma URL direto no comando, em vez de passá-la pela entrada padrão, lia a URL inteira na mensagem de erro,
e em inglês:

```text
$ hydraleak "https://loja.exemplo/x?token=ficticio"
error: unexpected argument 'https://loja.exemplo/x?token=ficticio' found
```

### Causa raiz

O `main` chamava `Cli::parse`, que escreve a mensagem do `clap` e encerra o programa. Essa mensagem cita o argumento ou
o valor recusado. A regra de não pôr segredo numa mensagem de erro já existia, em
[estilo](../contributing/code-style.md#erros), e só foi pensada para as mensagens que o projeto escreve. A ajuda já
tinha sido traduzida, e os erros não.

### Como foi encontrado

Na revisão de privacidade da documentação técnica. A página dizia o que nunca aparece numa mensagem, e o código foi
conferido contra ela. Depois foi reproduzido com um token fictício.

### Impacto

Nenhum conhecido: nenhuma versão tinha sido publicada, e o programa ainda não examina páginas. Num CI, o token iria para
o log.

### Correção

O `main` usa `Cli::try_parse` e escreve a própria mensagem, em português, sem o argumento. Ela diz por onde as URLs vão
entrar. O código continua 2.

**O que se perde:** a mensagem não diz qual argumento é inválido.

### Verificação

`an_invalid_argument_is_refused_without_repeating_what_was_typed`, em `crates/hydraleak/tests/cli.rs`, falha sem o
conserto. Ele confere uma URL solta, uma opção desconhecida e um valor numa opção que não aceita nenhum. O que nada
confere: a mensagem de outra biblioteca que entrar no projeto. Quem revisa olha.
