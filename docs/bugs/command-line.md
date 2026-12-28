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

## Uma página cortada antes dos dados passava por limpa

- **Data:** 2026-12-28
- **Severidade:** média
- **Commit:** `a5a0418e`

### O que aconteceu

Uma página que chegou cortada antes da tag dos dados saía como "sem framework conhecido". Ao lado de uma página limpa, a
execução terminava com 0:

```text
$ hydraleak --html cortada.html limpa.html
sem framework conhecido: cortada.html
2 páginas: 1 lida, 0 em parte, 0 não lidas, 1 sem framework conhecido. 0 achados
```

### Causa raiz

O programa só conhece um framework pela marca dele. Cortada antes da marca, a página não tem nenhuma, e era tratada como
a de um site que não usa nenhum framework conhecido. Essa situação não muda o código de propósito, porque uma lista de
páginas costuma ter alguma assim. O teste do extrator cortava a página em todas as posições e esperava "outro framework"
antes da marca: isso está certo para o extrator, e ninguém conferia o que o programa fazia com a resposta.

### Como foi encontrado

No plano do extrator do Next.js, em que a tag dos dados vem depois de toda a tela, e o corte antes dela é mais provável.
Depois foi reproduzido com uma página do lab do Inertia.

### Impacto

Nenhum conhecido: nenhuma versão tinha sido publicada. Num script, uma página que ninguém examinou passaria por limpa.

### Correção

Uma página de texto, sem framework conhecido e sem `</html>`, conta como não lida, e a mensagem diz que ela parece
cortada.

**O que se perde:** o HTML permite omitir essa tag, e uma página completa sem ela passa a dar 2. Um `</html>` dentro de
um script ou de um comentário esconde o corte.

### Verificação

`a_page_of_the_lab_is_never_unknown_wherever_it_is_cut`, em `crates/hydraleak/src/examination.rs`, corta duas páginas do
lab em todas as posições, e `a_page_cut_before_the_data_is_never_a_clean_page`, em
`crates/hydraleak/tests/saved_pages.rs`, roda o programa. Os dois falham sem o conserto. O que nada confere: uma página
cortada depois do primeiro payload, em que o programa lê o que chegou.
