# Changelog

Histórico técnico do `hydraleak`, para quem desenvolve e mantém o projeto. Cada versão tem a própria página em
[`docs/releases`](docs/releases), e esta tabela é só o índice.

| Versão | Data | Situação | Resumo | Mudanças |
| --- | --- | --- | --- | --- |
| [Não lançado](docs/releases/unreleased.md) | — | Em desenvolvimento | Uma conexão com a senha num parâmetro, como `Pwd=`, é achada. A senha de uma URL codificada ou de um endereço `jdbc:` some do endereço de uma resposta e do dos dados que faltam numa página. Uma página do Nuxt que repete demais os mesmos dados sai em parte, só com os primeiros achados: um arquivo de 14 KB feito para encher o disco escrevia 141 MiB no `jsonl`, e escreve 6. Uma mensagem de erro em japonês ou em chinês não é mais tomada por uma senha. A página de instalação diz o que foi testado com a `0.1.0` publicada. | Adicionado: 1<br>Corrigido: 3<br>Documentação: 1 |
| [0.1.0](docs/releases/0.1.0.md) | 01/01/2027 | Lançada | A primeira versão final do `hydraleak`, que acha dado sensível no que o servidor manda ao navegador, pelo nome da chave e pela forma do valor. Ele examina páginas salvas do Inertia, do Livewire 3 e 4, do Next.js com Pages Router e do Nuxt 3 e 4, e as respostas de uma navegação gravada num arquivo HAR, e ainda não baixa páginas. Em relação à `0.1.0-rc.1`, acha também uma chave secreta de produção da Stripe, um token do GitHub, o identificador de uma chave da AWS, uma URL com senha e um CPF só com dígitos numa chave de documento, e esconde melhor uma chave de provedor ou uma senha que está num endereço ou num nome de chave. A partir desta versão, tirar ou renomear um campo do `jsonl` muda o número em `format`. | Adicionado: 3<br>Corrigido: 6<br>Testes: 2<br>Documentação: 2 |
| [0.1.0-rc.1](docs/releases/0.1.0-rc.1.md) | 31/12/2026 | Pré-lançamento | O primeiro pré-lançamento do `hydraleak`, que acha dado sensível no que o servidor manda ao navegador, pelo nome da chave e pela forma do valor. Ele examina páginas salvas do Inertia, do Livewire 3 e 4, do Next.js com Pages Router e do Nuxt 3 e 4, e as respostas de uma navegação gravada num arquivo HAR. Ele ainda não baixa páginas, e o formato `jsonl` ainda pode mudar até a `0.1.0`. | Adicionado: 16<br>Build e publicação: 1<br>Testes: 4<br>Documentação: 6 |

Este arquivo é gerado por `just changelog-index`; não o edite à mão. Como registrar uma mudança e fechar uma versão
está no [guia das páginas](docs/releases/README.md). O texto para quem usa o projeto está nas linhas `Para quem usa`
de cada página e na GitHub Release.
