# ADR-0019: O caminho de uma chave se lê como código, e dois lugares nunca têm o mesmo

## Status

Aceito (2026-12-27). Emendado (2026-12-28): o teto dos caminhos e o número do payload estão decididos. Emendado
(2026-12-29): no Livewire, o caminho é o do dado. No mesmo dia: no Nuxt também.

## Contexto

Um achado diz onde o dado está, e não mostra o valor. O caminho da chave é o que leva a pessoa até ele. Ele aparece em
todo achado, e mudar a forma dele depois quebra o script de quem lê o JSONL.

Quem escolhe o nome das chaves é o site testado. Uma chave pode ter um ponto, uma aspa ou um caractere que apaga linhas
do terminal. Também pode ter 1 MB, com milhões de itens dentro.

### Os caminhos descartados

- **JSON Pointer,** `/props/users/0/email` ([RFC 6901](https://www.rfc-editor.org/rfc/rfc6901)). É um padrão, e não
  distingue o item de uma lista de uma chave chamada `0`.
- **O caminho normalizado do JSONPath,** `$['props']['users'][0]['email']` ([RFC
  9535](https://www.rfc-editor.org/rfc/rfc9535#name-normalized-paths)). É um padrão e não se repete. Cada nome vai entre
  quatro símbolos, `['` e `']`, e a pessoa lê isso em todo achado.
- **Juntar os nomes com ponto, sem escapar nada.** A chave `a.b` e a chave `b` dentro de `a` teriam o mesmo caminho.
- **Escrever o caminho de todos os lugares.** Um milhão de itens dentro de uma chave de 1 MB daria 1 TB de texto.

## Decisão

- **O caminho é escrito como `props.users[0].email`.** Um item de lista é o número dele entre colchetes.
- **Um nome só fica solto se tem o que o Unicode chama de letra ou número, e `_`, e não começa por número.** Uma letra
  com acento conta, se for um caractere só. Os outros vão entre colchetes e aspas: `props.textos["pedidos.index"]`,
  `props["0"]`, `props[""]`.
- **No Livewire, o caminho é o do dado, e não o do JSON cru:** `data.user.password`, e não `data.user[0].password`. Ele
  escreve cada array como um par, e o `[0]` de cada nível não diz nada a quem lê o código do componente. O que se perde:
  quem abre o JSON com o `jq` precisa pôr o `[0]` de volta, ou o `[1]` na chave de um model.
- **No Nuxt, o caminho também é o do dado:** `data.account.user.password`. O JSON cru é uma lista de posições, e o
  caminho nela seria só um número. Os tipos em volta de um valor não aparecem, e `state.accessToken` está escrito como
  `$saccessToken`. Numa lista com muitos buracos, em que o `devalue` só grava os itens que existem, o número é a ordem
  entre eles, e não o original. Nas outras, o buraco sai nulo, e o número é o original. Num `Map`, uma chave simples
  vira nome, e um par que não pode virar, como o que tem um objeto na chave, vai para uma lista chamada `entries`. O que
  se perde: nenhum programa segue esse caminho no JSON cru.
- **Dentro das aspas, `"` e `\` levam uma barra antes.** Um caractere de controle, inclusive os de direção do texto, um
  invisível e um acento escrito à parte saem como `\u{1b}`.
- **Dois lugares do mesmo payload nunca têm o mesmo caminho.** Um teste compara todas as combinações de até três passos
  com os nomes mais difíceis.
- **`pick_from_places`, em `places.rs`, percorre o payload inteiro** e entrega cada chave e cada item de lista,
  inclusive os que são um objeto ou uma lista. O caminho só é escrito quando alguém o pede.
- **Um caminho tem no máximo 127 passos,** o máximo que a `serde_json` lê. Acima disso, a função devolve a falha
  `TooDeep`, sem nenhum resultado parcial.

## Consequências

- Quem conhece JavaScript ou `jq` lê o caminho sem explicação.
- As chaves saem na ordem dos bytes do nome, com `Zebra` antes de `abacate`, e não na ordem da página, porque é assim
  que a `serde_json` as guarda.
- **Uma chave repetida no mesmo objeto conta uma vez,** com o último valor, como no navegador. O primeiro continua no
  HTML, e a ferramenta não o examina.
- **O caminho pode ser um dado.** Uma aplicação que usa um e-mail como nome de chave o põe ali
  ([privacidade](../contributing/privacy.md)).
- **Os caminhos podem esgotar a memória.** A chave pode ser enorme, e o site também escolhe quantos achados há dentro
  dela: 200 achados numa chave de 5 MiB dão 1 GB. Por isso quem procura os achados tem um teto para os caminhos, e o
  achado que passa dele sai sem o caminho
  ([ADR-0020](0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#os-achados)).
- **Dois payloads da mesma página podem ter o mesmo caminho,** como dois componentes do Livewire. Por isso a saída
  `text` põe o número do payload ao lado do framework, como `Inertia #2`. Ele conta também os que falharam.
- Um nome em hebraico ou árabe sai como está, e um programa que reordena o texto pode mostrar os passos trocados. Um
  nome em hindi ou tailandês pode sair com escapes.
- **Quem diz o que é letra e o que é invisível é a biblioteca padrão do Rust,** e a resposta muda com a versão.
  `places.rs` tem uma lista dos brancos que ela deixa passar, e a lista pode não estar completa. Em 2026-12-27, 4.290
  caracteres de controle, de formato, de espaço ou invisíveis foram conferidos no Rust 1.85 e no 1.100, e todos saíram
  escapados.

## Rever quando

Quem lê o JSONL precisar entregar o caminho a uma ferramenta que só aceita um dos dois padrões.
