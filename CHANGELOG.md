# Changelog

Histórico técnico do `hydraleak`, para quem desenvolve e mantém o projeto. Cada versão tem a própria página em
[`docs/releases`](docs/releases), e esta tabela é só o índice.

| Versão | Data | Situação | Resumo | Mudanças |
| --- | --- | --- | --- | --- |
| [Não lançado](docs/releases/unreleased.md) | — | Em desenvolvimento | Uma chave secreta da Stripe, um token do GitHub e o identificador de uma chave da AWS são achados pela forma, com qualquer nome de chave, e também uma URL com a senha dentro. Um CPF só com dígitos é achado numa chave de documento. Com o `--har`, uma chave de provedor só com letras não sai mais no endereço. Ela também não sai mais no meio do nome de uma chave do JSON. No endereço de uma resposta e no dos dados que faltam numa página, a senha de uma URL dentro do caminho de outra some também quando tem uma barra. Uma anotação do OData no nome de uma chave, como nas respostas do Microsoft Graph, não é mais tomada por um e-mail. Os caminhos dos achados de uma página ou de uma resposta somam até 10 vezes o tamanho dela. O limite do que é montado de uma lista do Nuxt acompanha o tamanho dela, e uma página pequena não prende mais o programa. A página de instalação diz o que foi testado com a `0.1.0-rc.1` publicada. | Adicionado: 3<br>Corrigido: 6<br>Testes: 1<br>Documentação: 1 |
| [0.1.0-rc.1](docs/releases/0.1.0-rc.1.md) | 31/12/2026 | Pré-lançamento | O primeiro pré-lançamento do `hydraleak`, que acha dado sensível no que o servidor manda ao navegador, pelo nome da chave e pela forma do valor. Ele examina páginas salvas do Inertia, do Livewire 3 e 4, do Next.js com Pages Router e do Nuxt 3 e 4, e as respostas de uma navegação gravada num arquivo HAR. Ele ainda não baixa páginas, e o formato `jsonl` ainda pode mudar até a `0.1.0`. | Adicionado: 16<br>Build e publicação: 1<br>Testes: 4<br>Documentação: 6 |

Este arquivo é gerado por `just changelog-index`; não o edite à mão. Como registrar uma mudança e fechar uma versão
está no [guia das páginas](docs/releases/README.md). O texto para quem usa o projeto está nas linhas `Para quem usa`
de cada página e na GitHub Release.
