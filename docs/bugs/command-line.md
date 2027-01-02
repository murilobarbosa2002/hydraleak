# Bugs: linha de comando

O índice, as severidades e o modelo de entrada estão no [README](README.md).

## O erro de argumento repetia a URL digitada, com o token dela

- **Data:** 2026-12-27
- **Severidade:** média
- **Commit:** `4c11efd5`
- **Versão:** `0.1.0-rc.1`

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
- **Versão:** `0.1.0-rc.1`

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
cortada depois do primeiro payload, em que o programa lê o que chegou. Outro conserto, de 2026-12-29, [trata desse
corte](#uma-página-cortada-entre-dois-componentes-passava-por-limpa).

## Uma página cortada no meio de um acento recebia o conselho errado

- **Data:** 2026-12-28
- **Severidade:** baixa
- **Commit:** `ebb34e8a`
- **Versão:** `0.1.0-rc.1`

### O que aconteceu

Num download interrompido no meio de uma letra com acento, a mensagem sugeria uma página comprimida e o
`curl --compressed`. O certo era só salvar de novo:

```text
$ hydraleak --html corte.html
não lida: corte.html: nenhum framework foi reconhecido, e há bytes que não são texto em UTF-8; se a página veio comprimida, salve-a com curl --compressed
1 página: 0 lidas, 0 em parte, 1 não lida, 0 sem framework conhecido. 0 achados
```

### Causa raiz

Uma letra com acento ocupa dois bytes em UTF-8. Com um só deles no fim do arquivo, a leitura falha, e o programa não
separava essa falha da de um byte inválido no meio da página, que é o sinal de uma página comprimida.

O teste que corta as páginas do lab em toda posição não pegou o caso, porque só usava duas do Inertia, que não têm
acento. Uma do Next.js tem um antes da marca dos dados, e agora está no teste.

### Como foi encontrado

Na revisão do conserto da página cortada antes dos dados, sem virar issue. Voltou na conferência do registro de bugs.

### Impacto

Nenhum conhecido: nenhuma versão tinha sido publicada. O código de saída já era o certo, 2. Nas páginas de `docs`, em
português, cerca de 2% dos cortes cairiam no meio de uma letra.

### Correção

`decode_utf_8`, em `examination.rs`, separa a letra pela metade no fim do arquivo dos outros bytes inválidos. Sem
framework conhecido e sem `</html>`, a página parece cortada.

**O que continua com a mensagem antiga:** uma página em UTF-16 cortada no meio de uma letra, e uma que tem `</html>` e
acaba em meia letra.

### Verificação

`a_page_cut_in_the_middle_of_a_letter_looks_cut`, em `crates/hydraleak/src/examination.rs`, corta textos com letras de
dois, três e quatro bytes em toda posição, e falha sem o conserto. O teste das páginas do lab,
`a_page_of_the_lab_is_never_unknown_wherever_it_is_cut`, também falha.

## Uma página cortada entre dois componentes passava por limpa

- **Data:** 2026-12-29
- **Severidade:** média
- **Commit:** `141a6d47`
- **Versão:** `0.1.0-rc.1`

### O que aconteceu

Uma página do Livewire que chegou cortada entre dois componentes saía como lida, com o código 0. O que vinha depois do
corte não foi examinado, e nada avisava:

```text
$ hydraleak --html painel.html
1 página: 1 lida, 0 em parte, 0 não lidas, 0 sem framework conhecido. 0 achados
```

### Causa raiz

A conferência do `</html>` só valia para uma página sem framework conhecido. A regra foi escrita quando só o Inertia era
lido, e ele costuma ter um payload por página: depois dele, o corte não leva dado. O ADR-0017 citava o limite. No
Livewire, cada componente tem o seu payload. O extrator dele entrou sem mudar a regra, com o limite já registrado na
issue #59.

### Como foi encontrado

Na revisão do extrator do Livewire, na issue #56. Virou a issue #59.

### Impacto

Nenhum conhecido: nenhuma versão tinha sido publicada. Num script, um vazamento num componente que não chegou passaria
por página limpa.

### Correção

Uma página com os dados lidos e sem `</html>` sai como examinada em parte, em todo framework que o programa lê. Os
achados do que chegou continuam saindo.

**O que se perde:** uma página completa que omite essa tag passa a sair com 2 se não houver achado.

**O que continua escapando:** um `</html>` em qualquer ponto antes do corte o esconde, como num script, num comentário ou
no `srcdoc` de um `<iframe>`. Uma página salva por um navegador também: ele fecha as tags que faltam.

### Verificação

`a_page_of_the_lab_is_only_clean_when_its_end_arrives`, em `crates/hydraleak/src/examination.rs`, corta uma página de
cada framework em toda posição, e `a_page_cut_after_the_first_data_is_examined_in_part`, em
`crates/hydraleak/tests/saved_pages.rs`, roda o programa. Os dois falham sem o conserto. O que nada confere: quantas
páginas completas omitem o `</html>`. De 218 projetos públicos com Livewire ou Inertia, um tinha páginas assim.

## Uma chave de provedor só com letras saía inteira no endereço

- **Data:** 2026-12-31
- **Severidade:** média
- **Commit:** `f0785634`
- **Versão:** `0.1.0`

### O que aconteceu

Com o `--har`, uma chave da Stripe, do GitHub ou da AWS feita só de letras, num pedaço do caminho, saía inteira no
endereço da resposta. Ela ia para o `text`, o `jsonl` e as mensagens, também sem o `--show-values`. No host, saía também
com algarismos.

### Causa raiz

O endereço só mostra o que parece rota, e uma chave só de letras é uma palavra como outra. O ADR-0022 aceitava esse
limite, porque nada distinguia um token de uma palavra. Quando entraram as regras que conhecem a forma dessas chaves, na
issue #114, o endereço continuou sem perguntar a elas.

### Como foi encontrado

Na revisão das regras de chave de provedor, na issue #114, com chaves inventadas.

### Impacto

Nenhum conhecido. A `0.1.0-rc.1`, publicada, tem o defeito: quem passar adiante um resultado do `--har` dela pode passar
junto uma chave que estava no endereço.

### Correção

Um pedaço do caminho ou do host em que cabe inteira a forma de uma regra que só olha o valor vira `…`, também com a
chave colada a outra palavra. Os limites estão no
[ADR-0022](../adr/0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#consequências).

### Verificação

`a_key_of_a_provider_is_hidden_even_with_only_letters`, em `crates/hydraleak/src/address.rs`, e
`a_key_of_a_provider_in_an_address_never_comes_out`, em `crates/hydraleak/tests/navigations.rs`, falham sem o conserto.
O que nada confere: um arquivo gravado por um navegador de verdade, e com que frequência uma chave só tem letras.

## A senha de uma URL dentro do caminho aparecia no endereço

- **Data:** 2027-01-01
- **Severidade:** média
- **Commit:** `19b2019f`
- **Versão:** `0.1.0`

### O que aconteceu

Com uma URL com senha dentro do caminho de outra, como
`https://proxy.exemplo/x/postgres://loja:ficticia/forte@banco.exemplo/loja`, um pedaço da senha aparecia no endereço da
resposta, com o `--har`, se ela tinha `/`, `;`, `?` ou `#`. Com o `--html`, aparecia no endereço dos dados que faltam
numa página do Nuxt, se ela tinha `/`, `?` ou `#`, e inteira se a URL não tinha servidor. Ia para o `text`, o `jsonl` e
as mensagens, também sem o `--show-values`.

### Causa raiz

O programa separava o endereço nesses sinais e só depois olhava cada pedaço. O que denuncia a senha é o que está em
volta dela, o `esquema://` de um lado e o `@` do outro, e o corte tirava os dois. Sobrava `loja:ficticia`, que tem a
forma de uma rota. Uma senha sem esses sinais fica num pedaço só, com o `@`, e já sumia: isso disfarçava o defeito.

### Como foi encontrado

Na revisão do conserto da [chave de provedor no
endereço](#uma-chave-de-provedor-só-com-letras-saía-inteira-no-endereço), na issue #118, com URLs inventadas. O caso do
`--html` apareceu depois, na conferência da issue #125.

### Impacto

Nenhum conhecido. A `0.1.0-rc.1`, publicada, tem o defeito: quem passar adiante um resultado dela pode passar junto uma
senha que estava num endereço, no todo ou em parte.

### Correção

`hide_the_passwords`, em `address.rs`, troca o usuário, a senha e o servidor por `…` antes de o caminho ser separado nas
barras, nos dois lugares. O porquê está no
[ADR-0022](../adr/0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#o-que-sai).

**O que ainda aparece:** um pedaço de uma senha com `?` ou `#` que, antes dele, tem um `@`, começa por uma barra ou
parece uma porta, e, até o [conserto
seguinte](#a-senha-de-uma-url-codificada-ou-de-um-jdbc-aparecia-no-endereço), a de uma URL codificada ou de um `jdbc:` ([os
casos](../adr/0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#consequências)).

### Verificação

`the_password_of_a_url_inside_the_path_never_is_shown`, em `crates/hydraleak/src/address.rs`,
`the_password_of_a_url_inside_an_address_never_comes_out`, em `crates/hydraleak/tests/navigations.rs`, e
`no_password_of_a_url_in_the_address_of_the_data_comes_out_in_any_format`, em `crates/hydraleak/tests/saved_pages.rs`,
falham sem o conserto. O que nada confere: com que frequência uma aplicação põe uma URL com senha no caminho de outra.

## Um arquivo HAR de 1 MiB escrevia centenas de MiB de caminhos

- **Data:** 2027-01-01
- **Severidade:** média
- **Commit:** `52cf7a90`
- **Versão:** `0.1.0`

### O que aconteceu

Um arquivo HAR de 1 MiB, com 30 respostas de 29 KB feitas para isso, fazia o `--format jsonl` escrever 302 MiB, e 824
com acentos nos nomes das chaves. O `text` junta as linhas iguais e escapava desse arquivo, mas escrevia 295 MiB com um
de 1,6 MiB, em que os nomes e as rotas mudavam. Com `--show-values`, um de 0,9 MiB escrevia 270 MiB, quase tudo valores.

### Causa raiz

O caminho de um achado repete os nomes que estão acima dele, e o site escolhe os nomes e quantos achados há. O teto dos
caminhos era de 10 MiB por página, e servia para a memória: com o `--html`, cada página é um arquivo que a pessoa
escolheu. O `--har` passou a usar o mesmo teto em cada resposta, e num arquivo cabem quantas respostas o site quiser. O
teto dos valores tinha o mesmo desenho, e no Nuxt um texto escrito uma vez pode ser o valor de muitas chaves.

### Como foi encontrado

Na medição do `--har` com arquivos feitos para gastar memória, antes da `0.1.0-rc.1`. Ficou escrito como limite
conhecido e virou a issue #95, que dizia que o `text` não tinha o problema. Os casos do `text` e dos valores apareceram
na conferência dela, e o do Nuxt, na revisão do conserto.

### Impacto

A `0.1.0-rc.1`, publicada, tem o defeito: um resultado guardado num arquivo pode encher o disco. Não se sabe de ninguém
que tenha passado por isso.

### Correção

`PageSearch::new`, em `findings.rs`, recebe o tamanho da página ou da resposta, e os caminhos dela somam até 10 vezes
isso, e no máximo 10 MiB. Os valores, em `found_value.rs`, também. O porquê de o teto não ser um só para o arquivo
inteiro está no [ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#os-achados).

**O que ainda acontece:** o teto não limita quantos achados saem, e cada um é uma linha completa. O pior arquivo montado
sem uma lista do Nuxt, de 1 MiB, escreve 233 MiB no `jsonl`. Com ela, um de 6 KB ainda escrevia 3,1 GiB, até o [conserto
seguinte](extractors.md#uma-lista-pequena-do-nuxt-prendia-o-programa-e-enchia-o-disco).

### Verificação

`small_answers_with_many_long_paths_do_not_write_a_huge_result`, em `crates/hydraleak/tests/navigations.rs`,
`a_small_answer_that_cites_a_long_value_many_times_shows_it_a_few_times`, em `crates/hydraleak/tests/values.rs`, e os
testes do teto em `findings.rs`, `examination.rs` e `response.rs` falham sem o conserto. O que nada confere: com que
frequência uma página de verdade passa de 10 vezes o tamanho dela.

## A senha de uma URL codificada ou de um `jdbc:` aparecia no endereço

- **Data:** 2027-01-01
- **Severidade:** média
- **Commit:** `94ff4aa8`
- **Versão:** ainda não lançada

### O que aconteceu

Com uma URL codificada dentro do caminho de outra, como `postgres%3A//loja%3Aficticia/bem/forte%40banco.exemplo/loja`,
um pedaço da senha aparecia no endereço da resposta, com o `--har`, se ela tinha duas barras. Um `jdbc:oracle:thin:` ou
um `jdbc:sqlserver:` mostrava um pedaço com uma barra só. Com o `--html`, a senha podia sair inteira no endereço dos
dados que faltam. Ia para o `text`, o `jsonl` e as mensagens, também sem o `--show-values`.

### Causa raiz

O programa só reconhecia a senha entre um `esquema://` e um `@`, escritos assim. Codificados, os sinais não eram vistos.
No Oracle, a senha vem depois de uma barra, e no SQL Server, num parâmetro, sem nenhum `@`.

### Como foi encontrado

Na revisão do conserto da [senha de uma URL dentro do
caminho](#a-senha-de-uma-url-dentro-do-caminho-aparecia-no-endereço), na issue #125, com URLs inventadas. Ficou escrito
como limite e virou a issue #128.

**O que a revisão mostrou:** o primeiro conserto ainda mostrava `jdbc:mysql://…/loja` quando a senha estava na forma
`usuario:senha@`. Um pedaço dela continuava a aparecer com os parênteses do MySQL e com uma URL com porta antes do
`jdbc:`, e a regra não via nomes como `jdbc:p6spy:`. Por isso a exceção saiu.

### Impacto

Nenhum conhecido. A `0.1.0` e a `0.1.0-rc.1`, publicadas, têm o defeito: quem passar adiante um resultado delas pode
passar junto uma senha que estava num endereço, no todo ou em parte. Não se sabe com que frequência uma aplicação põe um
endereço desses no caminho de outro.

### Correção

`hide_the_passwords`, em `address.rs`, reconhece os sinais também codificados, e de um `jdbc:` só deixa o começo. O
porquê está no
[ADR-0022](../adr/0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#o-que-sai), e o que
ainda aparece, nas
[consequências](../adr/0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#consequências).

### Verificação

`the_password_of_an_encoded_url_inside_the_path_never_is_shown`, `only_the_start_of_a_jdbc_url_is_shown` e
`nothing_after_the_start_of_a_jdbc_url_leaves_the_address`, em `crates/hydraleak/src/address.rs`,
`the_password_of_an_encoded_or_a_jdbc_url_in_an_address_never_comes_out`, em `crates/hydraleak/tests/navigations.rs`, e
`no_password_of_an_encoded_or_a_jdbc_url_in_the_address_of_the_data_comes_out`, em
`crates/hydraleak/tests/saved_pages.rs`, falham sem o conserto. O que nada confere: um endereço desses gravado por um
navegador numa aplicação de verdade.
