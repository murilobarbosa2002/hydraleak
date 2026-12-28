# Regras

O que uma regra olha, como conferir um achado e o arquivo de regras. **As regras de nome de chave estão no código,** e o
programa ainda não as usa. As de valor são planejadas. O que cada situação quer dizer está no
[índice](README.md#o-que-cada-situação-quer-dizer).

Quem vai escrever uma regra para o projeto lê
[extratores e regras](../contributing/extractors-and-rules.md#como-entra-uma-regra).

## O que é uma regra

**Situação:** As de nome de chave estão decididas, com código só na biblioteca
([ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md)). As de valor são planejadas.

Uma regra diz que nome de chave, ou que forma de valor, não deveria estar numa página. As mesmas regras valem para todos
os frameworks. Na página de [como funciona](how-it-works.md#um-exemplo):

| A regra olha | O que ela acha no exemplo | O que ela não sabe |
| --- | --- | --- |
| O nome da chave | `"password": "$2b$10$exemplo"` | Se o valor é mesmo uma senha. Fora de uma chave como `translations`, um rótulo que vale "Senha" também é achado |
| O valor | `"document": "529.982.247-25"` | Se o número é o CPF de alguém. Um em cada cem números de 11 dígitos passa na conta do CPF |

## As regras de hoje

**Situação:** Decidido, com código só na biblioteca
([ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md)).

| Regra | Severidade | O que ela acha | Quando é esperado |
| --- | --- | --- | --- |
| `password` | `high` | Senha, ou o hash dela: `password`, `senhaAntiga`, `passwordHash` | Nunca |
| `access-token` | `high` | Um token que entra no lugar da pessoa: `remember_token`, `accessToken`, `reset_token` | Quando o próprio JavaScript da página usa o token para chamar a API |
| `token` | `medium` | Uma chave chamada só `token` ou `jwt` | Num formulário, como o de nova senha do Laravel Breeze |
| `secret` | `high` | Segredo de servidor ou chave privada: `client_secret`, `private_key` | O `client_secret` de um pagamento da Stripe |
| `two-factor` | `high` | Segredo ou código de recuperação do segundo fator | Na tela em que a pessoa ativa o segundo fator |
| `cpf` | `medium` | Uma chave com `cpf` no nome | O da própria conta, na página de perfil |

- **O nome é comparado por palavras inteiras.** `desenha` e `passwordless` não são achados, nem `password_reset_url`.
- **Um valor que não entrega nada não é achado:** nulo, vazio, `true`, `false`, 0, 1 ou mascarado, como
  `***.982.247-**`.
- **Um rótulo de tradução é calado** quando está debaixo de uma chave como `translations` ou `errors` e parece texto de
  tela. Uma senha só de letras ali dentro também passa calada.
- **Uma chave que casa com duas regras** dá dois achados.

O que elas deixam passar está nas [consequências do
ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#consequências).

## Como conferir um achado

**Situação:** Planejado.

Um achado é um ponto para conferir, e não uma falha confirmada. Abra o código-fonte da página, procure pelo último nome
do caminho, como `document`, e responda:

1. **O valor é o que a regra diz?** Um número de pedido pode ter a forma de um CPF.
2. **De quem é o dado?** O e-mail da própria conta, na página de perfil, é esperado. O de outra pessoa é um vazamento.
   Entre com uma segunda conta de teste e compare.
3. **A tela usa esse campo?** Se não usa, ele não precisa estar na página, seja de quem for.

Onde o payload está num atributo, como no Livewire, as aspas aparecem como `&quot;`. No Nuxt, o número ao lado da chave
não é o valor, e sim a posição dele na lista ([fontes](../framework-sources.md#nuxt)).

Se o achado se confirma, o conserto é no servidor, e uma senha, uma chave ou um token que já foi numa página precisa ser
trocado. Não use uma credencial achada para entrar no sistema ([aspectos legais](../legal.md#uso-permitido)). O que
fazer em cada framework está no [`README.md`](../../README.md#frameworks).

**Se a regra errou,** abra uma issue com uma página inventada que repita o caso, nunca com o achado.

## Severidade

**Situação:** Decidido, com código só na biblioteca
([ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#a-severidade)). Como cada formato da
saída escreve a severidade está em aberto.

| No arquivo | O que alguém faz com o dado |
| --- | --- |
| `high` | Abre uma conta ou um sistema |
| `medium` | Identifica uma pessoa, ou tem um efeito que o nome não diz |
| `low` | Só ajuda outro ataque. Nenhuma regra usa ainda |

**A severidade não muda o código de saída.** Um achado de qualquer severidade sai com
[1](command-line.md#códigos-de-saída), menos com `--format wlbr`. O código 1 vale para todo achado, sem falar em
severidade
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-códigos-de-saída)).

## O arquivo de regras

**Situação:** O formato está decidido, com código só na biblioteca
([ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#o-arquivo)). O arquivo de quem usa é
planejado.

- **As regras do projeto** ficam em [`rules/rules.yaml`](../../rules/rules.yaml) e vão dentro do programa. Para usá-las,
  não é preciso baixar nada.
- **As suas regras** vão num arquivo seu, passado por uma opção que ainda não tem nome. Se elas se somam às do projeto
  ou as substituem está em aberto.
- **Cada regra** tem um identificador, a severidade, uma descrição, as palavras que procura e exemplos do que acha e do
  que ignora. Um arquivo com erro, ou com um exemplo que não bate, é recusado inteiro.
- **O identificador sai em cada achado.** Se você filtra a saída por ele, veja no
  [changelog](../releases/README.md) se uma regra foi renomeada antes de trocar de versão.

O mesmo arquivo vai servir a [outros
projetos](../contributing/extractors-and-rules.md#quem-mais-usa-o-arquivo-de-regras).
