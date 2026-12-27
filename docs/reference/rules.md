# Regras

O que uma regra olha, como conferir um achado e o arquivo de regras. **Nenhuma regra existe hoje,** nem o arquivo delas.
O que cada situação quer dizer está no [índice](README.md#o-que-cada-situação-quer-dizer).

Quem vai escrever uma regra para o projeto lê
[extratores e regras](../contributing/extractors-and-rules.md#como-entra-uma-regra).

## O que é uma regra

**Situação:** Planejado.

Uma regra diz que nome de chave, ou que forma de valor, não deveria estar numa página. As mesmas regras valem para todos
os frameworks. Na página de [como funciona](how-it-works.md#um-exemplo):

| A regra olha | O que ela acha no exemplo | O que ela não sabe |
| --- | --- | --- |
| O nome da chave | `"password": "$2b$10$exemplo"` | Se o valor é mesmo uma senha. Num arquivo de tradução, `password` pode valer "Senha" |
| O valor | `"document": "529.982.247-25"` | Se o número é o CPF de alguém. Um em cada cem números de 11 dígitos passa na conta do CPF |

**Em aberto:** o que a regra faz com um valor nulo, vazio ou `false`.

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

**Situação:** Planejado. Os níveis e os nomes deles estão em aberto.

Cada regra tem uma severidade, dada pelo que alguém consegue fazer com aquele dado.

**A severidade não muda o código de saída.** Um achado de qualquer severidade sai com
[1](command-line.md#códigos-de-saída), menos com `--format wlbr`. O código 1 vale para todo achado, sem falar em
severidade
([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-códigos-de-saída)).

## O arquivo de regras

**Situação:** Planejado. O nome dos campos está em aberto.

- **As regras do projeto** ficam em `rules/rules.yaml` e vão dentro do programa. Para usá-las, não é preciso baixar
  nada.
- **As suas regras** vão num arquivo seu, passado por uma opção que ainda não tem nome. Se elas se somam às do projeto
  ou as substituem está em aberto.
- **Cada regra** tem, na proposta, um identificador, o alvo (a chave ou o valor), o padrão, a severidade e uma
  descrição.
- **O identificador sai em cada achado.** Se você filtra a saída por ele, veja no
  [changelog](../releases/README.md) se uma regra foi renomeada antes de trocar de versão.

O mesmo arquivo vai servir a [outros
projetos](../contributing/extractors-and-rules.md#quem-mais-usa-o-arquivo-de-regras).
