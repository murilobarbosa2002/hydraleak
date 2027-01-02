# Bugs: extratores

O índice, as severidades e o modelo de entrada estão no [README](README.md).

## O nome de um grupo de dados adiados saía como achado

- **Data:** 2026-12-28
- **Severidade:** média
- **Commit:** `7b0d322b`
- **Versão:** `0.1.0-rc.1`

### O que aconteceu

Uma página do Inertia sem vazamento saía com um achado `high` e com o código 1:

```text
$ hydraleak --html a.html
high    password             Inertia  a.html  deferredProps.password
1 página: 1 lida, 0 não lidas, 0 sem framework conhecido. 1 achado: 1 high
```

A página só dizia que o dado `orders`, do grupo `password`, seria buscado depois.

### Causa raiz

O extrator devolvia o objeto inteiro da página, e as regras percorriam tudo, para nada ficar de fora. O `deferredProps`
não é dado: é a lista dos nomes que o navegador busca depois, separada em grupos. O nome do grupo, escolhido pela
aplicação, é a chave dessa lista, e a regra o leu como o nome de um campo com valor.

### Como foi encontrado

Na leitura do código do adaptador Laravel, para planejar o aviso de página examinada em parte. Depois foi reproduzido
com uma página inventada.

### Impacto

Nenhum conhecido: nenhuma versão tinha sido publicada. Num CI, a página limpa ficaria vermelha.

### Correção

O extrator tira o `deferredProps` do conteúdo antes de devolvê-lo. Só o do topo: um `props.deferredProps` é dado da
aplicação, e fica.

**O que se perde:** um dado que esteja no nome adiado, como um e-mail que dá nome a um `prop`, não é achado.

### Verificação

`the_names_of_what_the_page_asks_for_later_are_not_content`, em `crates/hydraleak/src/inertia.rs`, e
`the_name_of_a_group_of_deferred_data_is_not_a_finding`, em `crates/hydraleak/tests/saved_pages.rs`, falham sem o
conserto. Os outros nove campos desse tipo do Laravel 3.8.0 foram conferidos à mão, com páginas inventadas, e nenhum dá
achado falso. O que nada confere: um campo novo que o Inertia crie, ou o de outro adaptador.

## Um SVG com o `<title>` sem fechar escondia os dados da página

- **Data:** 2026-12-28
- **Severidade:** média
- **Commit:** `e621f52b`
- **Versão:** `0.1.0-rc.1`

### O que aconteceu

Uma página com um desenho malformado antes dos dados, como `<svg><title>Loja</svg>`, saía como "sem framework
conhecido". Ao lado de uma página limpa, a execução terminava com 0:

```text
$ hydraleak --html svg.html limpa.html
sem framework conhecido: svg.html
2 páginas: 1 lida, 0 em parte, 0 não lidas, 1 sem framework conhecido. 0 achados
```

No navegador, a página funciona, e a senha está nela.

### Causa raiz

Fora de um desenho, o conteúdo de um `<title>` é só texto até o `</title>`. Dentro de um SVG, o navegador o lê como uma
tag comum, e o `</svg>` fecha tudo. A `html5gum` separa as tags sem saber onde está, e aplicava a regra de fora: sem o
`</title>`, o resto da página virava texto. O mesmo valia para `<style>`, `<textarea>`, `<iframe>` e `<script>`.

Um `<![CDATA[ a>b '<i d="' ]]>` fora de um `<style>` fazia o mesmo até num desenho correto: a `html5gum` o tomava por um
comentário até o primeiro `>`, e lia o resto como tags.

O caso já era conhecido pela metade. O extrator cuidava do `<title/>`, que fecha em si mesmo, e ninguém testou a tag que
não fecha.

### Como foi encontrado

Na revisão do extrator do Next.js, como um limite anterior a ele, sem virar issue. Voltou na conferência do registro de
bugs, e foi confirmado no Edge.

### Impacto

Nenhum conhecido: nenhuma versão tinha sido publicada. Num script, um vazamento passaria por página limpa.

### Correção

Dentro de um desenho, `read_pieces`, em `html_pieces.rs`, só lê uma tag como texto se o fechamento dela vem antes do
`</svg>`, e pula o CDATA. Se a tag dos dados está dentro de um desenho e o JSON dela tem um `</svg>` escrito, o payload
sai como cortado. O que ainda escapa, e o que se perde, está nas consequências do
[ADR-0018](../adr/0018-an-extractor-returns-every-payload-and-a-failed-read-is-never-silent.md#consequências).

### Verificação

`a_drawing_before_the_payload_does_not_hide_it`, em `inertia.rs`, e
`a_drawing_without_a_closing_tag_does_not_hide_a_leak`, em `tests/saved_pages.rs`, falham sem o conserto, e há um teste
no Next.js e um nos frameworks ainda não lidos. À mão, a saída foi comparada com a da `parse5` em 140 mil páginas
inventadas e em 10.157 ícones públicos. O que nada confere: essa comparação não está no CI.

## Uma resposta do Livewire com um componente pulado passava por limpa

- **Data:** 2026-12-31
- **Severidade:** média
- **Commit:** `ff017fb4`
- **Versão:** `0.1.0-rc.1`

### O que aconteceu

Numa navegação gravada, a resposta do `update` do Livewire 4 contava como lida, sem achado, com uma senha dentro dela:

```text
$ hydraleak --har sessao.har
1 resposta: 1 lida, 0 em parte, 0 não lidas, 0 sem framework conhecido. 0 achados
```

O código era 0. Sem o componente pulado, a mesma resposta saía como não lida, com o código 2.

### Causa raiz

O programa só reconhecia o `update` se todos os componentes tinham um `snapshot` em texto. Desde a 4.3.0, um filho que
não mudou vem só com `skip` e `id`. Bastava um deles para a resposta passar por um JSON comum, em que o HTML de
`effects.html` é um texto qualquer. A página de fontes dizia "Livewire 3 e 4", e só o código da 3.8.15 tinha sido lido.

### Como foi encontrado

Na leitura da documentação antes da `0.1.0-rc.1`, ao comparar a página de fontes com o código do Livewire 4.4.13.

### Impacto

Nenhum conhecido: nenhuma versão tinha sido publicada. Quem usasse o `--har` num site com o Livewire 4 poderia tomar a
resposta por limpa.

### Correção

A resposta é reconhecida se cada componente tem o `snapshot` ou é um pulado, e pelo menos um tem o `snapshot`. A linha
da página de fontes cita o código das duas versões.

**O que se perde:** uma senha no `snapshot` de um componente, que saía como achado de um JSON comum quando havia um
pulado, agora só leva a "não lida", como nas outras respostas do Livewire.

### Verificação

`an_update_of_livewire_is_not_a_common_json`, em `crates/hydraleak/src/response.rs`, e
`a_livewire_answer_with_a_skipped_component_is_not_a_clean_one`, em `crates/hydraleak/tests/navigations.rs`, falham sem
o conserto. O código do Livewire foi lido na 3.8.15, 4.0.0, 4.2.4, 4.3.0, 4.4.13 e 4.4.14, e só há essas duas formas
de componente. O que nada confere: uma forma nova que uma versão futura crie, e uma navegação de um app de verdade.

## Oito respostas de formatos conhecidos passavam por limpas

- **Data:** 2026-12-31
- **Severidade:** média
- **Commit:** `41959b6c`
- **Versão:** `0.1.0-rc.1`

### O que aconteceu

Numa navegação gravada, oito respostas de frameworks que o programa conhece e não lê contavam como lidas ou como não
examinadas, com uma senha dentro. Ao lado de uma resposta limpa, o código era 0:

- o `.data` de uma página pré-gerada do React Router, com o tipo `application/octet-stream`;
- o `.data` do Remix da 2.9 à 2.11, com o tipo `text/x-turbo`;
- a atualização do Livewire 1 e a do 2, com a senha num componente filho, dentro do HTML;
- o `.txt` de um site exportado do Next.js, com o tipo `text/plain`;
- o RSC com o tipo `application/octet-stream`, do Next.js 13.0 e 13.1 e do `.rsc` pré-gerado do React Router;
- o `payload.js` e o `state.js` do Nuxt 2 gerado como site estático;
- a resposta de uma server function do SolidStart.

### Causa raiz

Só o `update` do Livewire 3 e 4 e as respostas do SvelteKit eram reconhecidos pela forma do corpo. Os outros formatos
dependiam do tipo ou do endereço, lidos em poucas versões de cada framework, sem as mais antigas. O arquivo de uma
página pré-gerada é servido por outro programa, que escolhe o tipo pela extensão, e as versões antigas usam outro tipo.
A resposta do Livewire 1 e 2 e a do SolidStart não estavam na página de fontes.

### Como foi encontrado

Na revisão do conserto do [componente pulado do
Livewire](#uma-resposta-do-livewire-com-um-componente-pulado-passava-por-limpa), ao procurar o mesmo erro nos outros
formatos, com apps inventados do React Router, do Next.js e do Livewire. A do Livewire 1 e a do SolidStart apareceram na
revisão deste conserto.

### Impacto

Nenhum conhecido: nenhuma versão tinha sido publicada. Quem usasse o `--har` num site desses poderia tomar a resposta por
limpa. Se a primeira página estava no arquivo, ela já saía como não lida, com o código 2.

### Correção

A forma do corpo também decide, em `unread_answers.rs`. De um JavaScript, só o começo é olhado.

**O que se perde:** o que era achado por acaso nesses corpos agora só leva a "não lida", como um CPF, um e-mail ou um JWT
no `.data` do React Router e uma senha nos dados da própria resposta do Livewire 1 e 2. Um JSON ou um texto de outra
origem com a mesma forma também sai como não lido.

### Verificação

`a_known_format_is_named_by_its_body_when_the_type_says_something_else`, em `crates/hydraleak/src/response.rs`, e
`a_known_format_with_another_type_is_not_a_clean_answer`, em `crates/hydraleak/tests/navigations.rs`, falham sem o
conserto. Os testes de `unread_answers.rs` cobrem as formas parecidas que não são desses formatos. Fora do repositório,
8 mil respostas sorteadas e gravadas pelo `turbo-stream` 2.0.0 e 2.4.1 foram reconhecidas, e também as que o React de
dez versões do Next.js escreveu em modo de produção, menos as que começam por bytes, as que são só um texto e as que não
têm dado. O que nada confere: o tipo que cada hospedagem declara, e uma forma nova que uma versão futura crie.

## Uma lista pequena do Nuxt prendia o programa e enchia o disco

- **Data:** 2027-01-01
- **Severidade:** média
- **Commit:** `d51e0e4f`
- **Versão:** `0.1.0`

### O que aconteceu

Uma página do Nuxt de 3 KB, feita para isso, levava 2 segundos. Com o `--har`, 20 respostas iguais a ela, num arquivo de
65 KB, levavam de 48 a 61. Se o texto citado na lista era um JSON com dados, um arquivo de 6 KB com quatro respostas
fazia o `--format jsonl` escrever 3,1 GiB.

### Causa raiz

Na lista do Nuxt, um valor é escrito uma vez e citado pela posição. Uma lista que cita 760 vezes outra, que cita 760
vezes o mesmo texto, vira 577 mil valores. A montagem parava em 10 MiB, um limite feito para a memória, que não olhava o
tamanho do que chegou: 3 KB podiam gastar o mesmo que 10 MiB. Num arquivo HAR, cada resposta tinha o seu.

### Como foi encontrado

O tempo, na medição do `--har` com arquivos feitos para gastar, antes da `0.1.0-rc.1`. Ficou escrito como ponto fraco
conhecido e virou a issue #92. O volume do resultado apareceu na revisão do conserto do [teto dos
caminhos](command-line.md#um-arquivo-har-de-1-mib-escrevia-centenas-de-mib-de-caminhos).

### Impacto

A `0.1.0-rc.1`, publicada, tem o defeito: um site hostil pode prender o programa por horas ou encher o disco de quem
guarda o resultado. Não se sabe de ninguém que tenha passado por isso.

### Correção

`Unfolder::unfold`, em `devalue.rs`, recebe o tamanho da lista e monta até 100 vezes isso, com os 10 MiB por página como
máximo. O porquê do número está no
[ADR-0018](../adr/0018-an-extractor-returns-every-payload-and-a-failed-read-is-never-silent.md#o-payload-do-nuxt).

**O que ainda acontece:** o custo cresce com o arquivo, e uma lista feita para gastar custa muito mais que um JSON
comum, o que é um [ponto fraco conhecido](../contributing/security.md#pontos-fracos-conhecidos). A pior montada, num
arquivo de 11 KB, ainda escrevia 156 MiB, até o [conserto
seguinte](#uma-lista-do-nuxt-que-cita-muitas-vezes-os-mesmos-dados-enchia-o-disco).

### Verificação

`a_list_grows_up_to_a_hundred_times`, em `crates/hydraleak/src/devalue.rs`,
`a_small_list_in_a_page_does_not_become_a_huge_payload`, em `nuxt.rs`,
`a_small_file_of_nuxt_does_not_become_a_huge_payload`, em `response.rs`, e
`a_small_file_of_nuxt_that_cites_a_json_many_times_does_not_write_a_huge_result`, em
`crates/hydraleak/tests/navigations.rs`, falham sem o conserto. O que nada confere: quanto as páginas de verdade do Nuxt
repetem o mesmo texto.

## Uma lista do Nuxt que cita muitas vezes os mesmos dados enchia o disco

- **Data:** 2027-01-02
- **Severidade:** média
- **Commit:** `e77aaaa7`
- **Versão:** ainda não lançada

### O que aconteceu

Um arquivo HAR de 14 KB, com uma lista do Nuxt feita para isso, fazia o `--format jsonl` escrever 141 MiB. Três arquivos
de 1 MiB escreviam de 1,4 a mais de 2 GiB. O `text`, que junta as linhas iguais, escrevia menos de 2 MiB com o de 14 KB
e com um dos de 1 MiB.

### Causa raiz

Na lista do Nuxt, um texto é escrito uma vez e citado quantas vezes o site quiser, como valor ou como nome de chave em
muitos `Map`, e cada citação pode dar os mesmos achados de novo. A lista montada tinha um teto, e os caminhos e os
valores, outros. Nada limitava quantos achados saíam, e cada um é uma linha completa, com o endereço da resposta. O
[ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#os-achados) dizia que nenhum achado era
cortado.

### Como foi encontrado

Na revisão do conserto da [lista pequena do Nuxt](#uma-lista-pequena-do-nuxt-prendia-o-programa-e-enchia-o-disco). Ficou
escrito como ponto fraco conhecido e virou a issue #131.

### Impacto

A `0.1.0` e a `0.1.0-rc.1`, publicadas, têm o defeito: um site hostil pode encher o disco de quem guarda o resultado de
uma navegação por ele. Não se sabe de ninguém que tenha passado por isso.

### Correção

`PageSearch::keep_up_to_the_limit`, em `findings.rs`, deixa sair até um achado para cada 2 bytes da página ou da
resposta. O que passa disso não sai, e ela conta como examinada em parte, com o motivo `too-many-findings`.

**O que não funcionou antes:** um limite menor para os textos abertos, proporcional à página. Ele deixaria sem ler itens
comuns que repetem um JSON de 1 KB, o que já tinha sido recusado no conserto anterior, e não pegava os nomes que muitos
`Map` citam. Depois, a primeira versão do teto de achados o gastava também com um payload recusado por ser fundo demais,
e os achados do payload seguinte sumiam. A revisão pegou isso antes do merge.

**O que ainda acontece:** o pior arquivo montado, de 1 MiB, escreve 571 MiB, e 604 com `--show-values`.

### Verificação

`a_page_gives_up_to_one_finding_for_every_two_bytes`, `the_findings_of_all_the_payloads_of_a_page_have_only_one_limit` e
`a_payload_that_was_refused_does_not_spend_the_limit_of_the_others`, em `crates/hydraleak/src/findings.rs`, e
`a_small_file_of_nuxt_that_cites_a_json_many_times_does_not_write_a_huge_result`,
`many_maps_of_nuxt_with_the_same_names_do_not_write_a_huge_result` e
`a_page_that_repeats_its_data_says_that_only_the_first_findings_came_out`, em `crates/hydraleak/tests/navigations.rs`,
falham sem o conserto. O que nada confere: com que frequência uma página de verdade do Nuxt passa do teto.
