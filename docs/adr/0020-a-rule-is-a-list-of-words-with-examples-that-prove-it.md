# ADR-0020: Uma regra é uma lista de palavras, com exemplos que a provam

## Status

Aceito (2026-12-28)

## Contexto

As regras dizem que chave não deveria estar numa página. O arquivo delas vai servir também a uma extensão de Burp, em
Java, e a templates Nuclei, em Go ([quem mais
usa](../contributing/extractors-and-rules.md#quem-mais-usa-o-arquivo-de-regras)). Mudar o formato depois quebra os três.

Dois erros são fáceis:

- **Procurar um pedaço do nome.** `desenha` tem `senha` no meio, e `password_reset_url` é um endereço.
- **Olhar só o nome.** `translations.login.password` vale "Senha", e `password` pode valer `null`.

### Os caminhos descartados

- **Uma expressão regular por regra.** Uma só, gerada para `password`, teve 1.013 caracteres para separar as palavras e
  as exceções, e Rust, Go e Java discordam no que `\d`, `\w` e `$` aceitam.
- **Uma lista de exceções em cada regra.** `url` e `at` se repetiriam em quase todas, e uma esquecida viraria ruído.
- **Cortar achados quando são muitos.** Quem lê teria de saber que a lista está incompleta, e uma conta à parte é fácil
  de não mostrar.
- **Um achado por lugar,** mesmo com duas regras. O resultado dependeria da ordem do arquivo, e uma regra nova
  esconderia outra.
- **Severidade em português no arquivo.** O Burp e o Nuclei usam os nomes em inglês.

## Decisão

### O arquivo

`rules/rules.yaml` vai dentro do binário. A biblioteca o lê com a `yaml_serde`.

| Campo | O que é |
| --- | --- |
| `version` | `1`. Um programa que não conhece o número recusa o arquivo |
| `interface_text` | Palavras de uma chave que guarda texto de tela, como `translations` |
| `unless_words` | Palavras que desligam qualquer regra, como `url` |
| `id` | Letras minúsculas sem acento, algarismos e hífen, a começar por uma letra. Sai em cada achado |
| `severity` | `high`, `medium` ou `low` |
| `description` | Em português: o que é o dado, e quando o achado é esperado |
| `key_words` | Palavras em qualquer posição do nome da chave |
| `whole_keys` | A chave inteira, sem acento e sem contar maiúsculas. Separa `token` de `_token` |
| `examples` | Em `found`, chaves que a regra acha. Em `ignored`, as que ela deixa passar |

- **Cada regra tem `key_words`, `whole_keys` ou os dois.** Uma palavra é escrita em letras minúsculas sem acento e
  algarismos, e duas seguidas são ligadas por `_`.
- **Um arquivo com erro é recusado inteiro:** um campo desconhecido, um `id` repetido, uma palavra que nunca seria
  comparada ou um exemplo que não bate.
- **O nome simples, como `cpf`, é da regra que olha a chave.** A que olha o valor, sobre o mesmo assunto, ganha um
  sufixo: `cpf-value`.

### Como um nome é comparado

O nome é partido em palavras em tudo que não é letra nem número, antes de uma maiúscula que vem depois de uma minúscula,
antes da última maiúscula de uma sigla seguida de minúscula (`APIToken` é `API` e `Token`) e entre letra e número.
Letra, número e maiúscula são o que o Unicode diz.

Palavras seguidas são comparadas juntas: `api_token` acha `api_token`, `apiToken`, `APIToken` e `apitoken`.

### Que valor conta

- **Não contam:** nulo, `true`, `false`, 0 e 1, também escritos como texto; um texto sem letra nem algarismo diferente
  de zero; um texto com três `*` ou `•` seguidos; e um objeto, cujas chaves são olhadas uma a uma.
- **Uma lista conta uma vez,** na chave dela, se um item, mesmo numa lista dentro dela, for um texto ou um número que
  conta.
- **Um rótulo de tela é calado com duas condições.** A chave, ou uma acima dela, tem uma palavra de `interface_text`,
  sem um item de lista no meio. E o valor tem espaço ou não tem algarismo.

### A severidade

`high` abre uma conta ou um sistema. `medium` identifica uma pessoa ou tem um efeito que o nome não diz. `low` só ajuda
outro ataque.

### Os achados

- **Duas regras no mesmo lugar dão dois achados.**
- **Nenhum achado é cortado.** O que pode faltar é o caminho: quando os nomes nele passam de 10 KiB, ou quando os
  caminhos da página, somando os payloads, já chegaram a 10 MiB. O achado sai com a regra, e com o caminho ausente.

## Consequências

- Os exemplos valem para os três projetos: quem escreve outro leitor sabe se ele compara igual.
- **O Nuclei perde precisão.** Um template não separa palavras nem olha as chaves de cima, então acusaria a mais.
- **Um nome colado só é achado se está na lista:** `novasenha` sim, `senhausuario` e `CPFcliente` não. O plural também
  não: `access_tokens` passa.
- **Uma palavra de `unless_words` cala alguns dados de verdade,** como `import_url_password` e `totp_secret_uri`.
- **Passam calados** a senha `0000`, uma senha com `***` no meio, `password: {"hash": "..."}` e, debaixo de
  `translations` ou `errors`, uma senha só de letras ou com espaço.
- **São acusados à toa** `"N/A"`, `"[REDACTED]"`, a tela de nova senha do Laravel Breeze, que manda `token`, e a de
  pagamento da Stripe, que manda `client_secret`.
- `is_admin` e `api_key` ainda não têm regra, e cada um espera uma issue. Um `is_admin: true` é o que a tela usa para
  mostrar o menu, e uma `api_key` pode ser pública, como a do Firebase.
- A `yaml_serde` e a `libyaml-rs`, que ela usa, têm código `unsafe`. Elas só leem o arquivo de regras, nunca a página.
- **Nada foi medido em páginas reais.** As palavras vêm da documentação pública do Laravel, da Stripe, do Supabase e da
  AWS, de contratos públicos de API, da lista de parâmetros do `wordlists-pt-br` e de conhecimento geral. Os dois tetos
  são uma escolha.
- **Um campo novo recusa o arquivo num programa antigo,** mesmo um opcional. Se ele sobe a `version` está em aberto, e a
  issue das regras de valor decide.
- Com letras raras do Unicode, um leitor em Go ou em Java pode comparar diferente.

## Rever quando

A extensão de Burp ou os templates Nuclei começarem e o formato não servir a um deles, ou quem usa a ferramenta relatar
que uma palavra da lista mais atrapalha que ajuda.
