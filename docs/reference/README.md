# Documentação técnica

Para quem usa o `hydraleak`, lê a saída dele com outro programa ou audita o que ele faz. Quem vai mudar o código lê as
[convenções](../contributing/README.md).

**Hoje o programa só responde a `--help` e `--version`.** Ele não examina páginas, e nenhuma versão foi publicada. O
extrator do Inertia, o passo que percorre as chaves e as regras de nome de chave estão no código, e o programa ainda não
chama nada disso. O resto do que está aqui já foi decidido ou está planejado, e cada seção diz em que situação está.

## As páginas

| Página | Para quem | O que responde |
| --- | --- | --- |
| [Linha de comando](command-line.md) | Quem roda a ferramenta, num terminal ou no CI | O que funciona hoje, a entrada, as opções, os códigos de saída e as mensagens |
| [Saída](output.md) | Quem lê o resultado com outro programa ou precisa guardá-lo | O que cada formato entrega, o que não deve sair e como guardar o resultado |
| [Como funciona](how-it-works.md) | Quem audita a ferramenta ou precisa explicar um resultado | O caminho da página até o achado, com um exemplo, o que ela não vê e o que um resultado vazio quer dizer |
| [Regras](rules.md) | Quem recebeu um achado ou quer escrever uma regra própria | O que uma regra olha, como conferir um achado, a severidade e o arquivo de regras |

Outros assuntos têm a página deles:

- os frameworks, como evitar o vazamento em cada um e a versão planejada: [`README.md`](../../README.md#frameworks);
- onde cada framework põe os dados no HTML: [fontes dos frameworks](../framework-sources.md);
- quando a ferramenta pode ser usada e o que a lei diz sobre os achados: [aspectos legais](../legal.md);
- como instalar: [`README.md`](../../README.md#instalar).

## O que cada situação quer dizer

A linha "Situação" abre cada seção das outras páginas. Uma tabela que mistura situações tem uma coluna para ela.

| Situação | O que quer dizer | O que dá para fazer |
| --- | --- | --- |
| **Existe** | O programa da `main` já faz isso | Rodar o exemplo como ele está escrito |
| **Decidido** | Um [ADR](../adr/README.md) aceito diz como vai ser, e o programa ainda não faz isso, mesmo que a biblioteca já tenha o código | Planejar o uso. O comando do exemplo falha hoje |
| **Planejado** | É uma intenção ou uma proposta, e pode mudar ou não sair | Opinar numa issue. Não escreva um script com base nela |

- **"Em aberto"** marca um ponto sem resposta, numa seção decidida ou planejada. Não conte com nenhuma resposta para
  ele.
- **"Proposta"** marca um exemplo que mostra uma ideia, e não um formato definido.
- **Estas páginas falam da `main`.** Quando houver versões publicadas, leia as páginas na tag da versão que você usa.

Como uma seção muda de situação está em [documentação em dia](../contributing/documentation.md#a-situação-de-uma-seção).
