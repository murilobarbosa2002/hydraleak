# Documentação do hydraleak

O mapa de tudo o que está em `docs`: o que cada pasta guarda, em que idioma e quando ler. **Os nomes de arquivo e de
pasta são em inglês; o texto da documentação é em português.**

**Mantenha este arquivo em dia.** Um arquivo novo, movido ou apagado em `docs` muda este mapa no mesmo commit.

## Por onde começar

- Para usar a ferramenta, ler a saída dela ou auditar o que ela faz: [documentação técnica](reference/README.md).
- Para gravar uma navegação no navegador e examiná-la: [como gravar uma
  navegação](reference/command-line.md#como-gravar-uma-navegação).
- Para montar a máquina e rodar o projeto: [setup](contributing/setup.md).
- Antes de abrir uma issue ou um pull request: [o fluxo](contributing/issues-branches-and-pull-requests.md).
- Antes de mudar código: a página da área em [convenções](contributing/README.md).
- Para saber que textos acompanham uma mudança: [documentação em dia](contributing/documentation.md).
- Antes de mexer num extrator, numa regra ou em HTML de teste: [extratores e
  regras](contributing/extractors-and-rules.md) e [privacidade](contributing/privacy.md).
- Antes de mexer no que usa a rede: [segurança](contributing/security.md#rede) e o
  [ADR-0016](adr/0016-hydraleak-only-requests-the-urls-it-receives.md).
- Para entender o CI e o que bloqueia um PR: [CI](contributing/ci.md).
- Para saber por que algo é como é, antes de mudá-lo: [decisões](adr/README.md).
- Para não repetir um erro que já aconteceu: [registro de bugs](bugs/README.md).
- Para registrar uma mudança ou saber o que mudou: [versões](releases/README.md).
- Para saber em que condições a ferramenta pode ser usada: [aspectos legais](legal.md).
- Para saber onde cada framework põe os dados, no HTML e nas respostas que o navegador busca depois: [fontes dos
  frameworks](framework-sources.md).

## Documentação técnica: `reference/`

Para quem usa a ferramenta, lê a saída dela com outro programa ou audita o que ela faz. Cada seção diz se o que descreve
existe, está decidido ou está planejado.

| Arquivo | O que é |
| --- | --- |
| [`reference/README.md`](reference/README.md) | Índice da pasta, para quem é cada página e o que cada situação quer dizer |
| [`reference/install.md`](reference/install.md) | **Instalar.** Como baixar, conferir e compilar o programa, e onde ele foi testado |
| [`reference/command-line.md`](reference/command-line.md) | **Linha de comando.** O que funciona hoje, entrada, como gravar uma navegação, opções, códigos de saída, mensagens e exemplos |
| [`reference/output.md`](reference/output.md) | **Saída.** Os três formatos, o que não deve sair e como guardar o resultado |
| [`reference/how-it-works.md`](reference/how-it-works.md) | **Como funciona.** O caminho de uma página, ou de uma resposta gravada, até o achado, o que a ferramenta não vê e o que um resultado vazio quer dizer |
| [`reference/rules.md`](reference/rules.md) | **Regras.** O que uma regra olha, como conferir um achado, severidade e o arquivo de regras |

## Convenções de código: `contributing/`

Como o código, os extratores e as regras são escritos aqui, por área. Leia a página da área antes de uma mudança que não
seja trivial. Em português. Quem muda uma convenção atualiza a página no mesmo trabalho, e página nova entra no índice
da pasta.

| Arquivo | O que é |
| --- | --- |
| [`contributing/README.md`](contributing/README.md) | Índice da pasta |
| [`contributing/setup.md`](contributing/setup.md) | **Montar a máquina.** O que instalar, como rodar, o caminho por um fork e o que não rodar |
| [`contributing/issues-branches-and-pull-requests.md`](contributing/issues-branches-and-pull-requests.md) | **Fluxo.** Issue, branch e pull request, as exceções e o que confere cada regra |
| [`contributing/commits.md`](contributing/commits.md) | **Commits.** Cabeçalho, corpo, tipos e o que recusa uma mensagem |
| [`contributing/writing.md`](contributing/writing.md) | **Escrita.** Como escrever páginas, ADRs, issues e commits, o que cortar e como revisar um texto |
| [`contributing/documentation.md`](contributing/documentation.md) | **Documentação em dia.** Que texto acompanha cada mudança, como uma seção muda de situação e quando cada texto é relido |
| [`contributing/architecture.md`](contributing/architecture.md) | **Arquitetura.** Que arquivo abrir para cada mudança, núcleo puro e efeitos, fluxo de dados |
| [`contributing/code-style.md`](contributing/code-style.md) | **Estilo de código.** Nomes, quando usar `enum` ou constante, tipos, funções, erros, sem comentários |
| [`contributing/design-principles.md`](contributing/design-principles.md) | **Princípios.** Regra da dependência, núcleo puro, SOLID, código limpo e quando não aplicar |
| [`contributing/design-patterns.md`](contributing/design-patterns.md) | **Padrões** por problema, os clássicos e o que viram em Rust, e quando não usar |
| [`contributing/testing.md`](contributing/testing.md) | **Testes.** O que testar, em que nível, como saber se um teste vale a pena e como refatorar |
| [`contributing/security.md`](contributing/security.md) | **Segurança.** Em quem confiar, comandos, caminhos, rede, segredos, dependências |
| [`contributing/extractors-and-rules.md`](contributing/extractors-and-rules.md) | **Extratores e regras.** Como entra um framework, como entra uma regra, os testes de cada um e o que nunca entra |
| [`contributing/privacy.md`](contributing/privacy.md) | **Privacidade.** O que a ferramenta acha, o HTML salvo, o arquivo HAR, dado pessoal e de cliente, e o que fazer se vazar |
| [`contributing/ci.md`](contributing/ci.md) | **CI.** O que cada job roda, o equivalente local, o que bloqueia o merge, a release imutável e as armadilhas conhecidas |

## Decisões: `adr/`

Uma página por decisão importante: o problema, o que foi decidido, o que isso custa e o que faria rever. O índice, com
todas elas, e as regras para escrever uma nova estão em [`adr/README.md`](adr/README.md).

## Bugs corrigidos: `bugs/`

Cada bug já corrigido, com a causa raiz, como foi achado e como saber que não voltou. Leia o índice antes de um trabalho
que não seja trivial. A primeira entrada de um assunto cria a página dele, e a página entra nesta tabela.

| Arquivo | O que é |
| --- | --- |
| [`bugs/README.md`](bugs/README.md) | O índice, as severidades, o modelo de entrada e como registrar |
| [`bugs/ci-and-github.md`](bugs/ci-and-github.md) | **CI e GitHub.** Os jobs do CI, as actions e o que roda no GitHub |
| [`bugs/command-line.md`](bugs/command-line.md) | **Linha de comando.** Os argumentos, as mensagens e o código de saída |
| [`bugs/extractors.md`](bugs/extractors.md) | **Extratores.** O que um extrator lê a mais, a menos ou errado numa página |
| [`bugs/hooks-and-tests.md`](bugs/hooks-and-tests.md) | **Hooks e testes.** Os hooks de commit, de mensagem e de push, e os testes do repositório |
| [`bugs/rules.md`](bugs/rules.md) | **Regras.** O que uma regra acusa à toa ou deixa passar |
| [`bugs/workflow-and-process.md`](bugs/workflow-and-process.md) | **Fluxo de trabalho.** As instruções, os guias e o fluxo |

Os hooks, os scripts e os workflows têm a mesma base do
[`wordlists-pt-br`](https://github.com/murilobarbosa2002/wordlists-pt-br), do mesmo mantenedor. Antes de mexer neles,
leia também o [registro de bugs dele](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/docs/bugs/README.md).

## O que mudou: `releases/`

O histórico técnico do projeto. O [`CHANGELOG.md`](../CHANGELOG.md) da raiz é só o índice desta pasta, gerado.

| Arquivo | O que é |
| --- | --- |
| [`releases/README.md`](releases/README.md) | Como registrar uma mudança, fechar uma versão e publicá-la |
| [`releases/unreleased.md`](releases/unreleased.md) | O que mudou e ainda não saiu numa versão |
| `releases/X.Y.Z.md` | Uma página por versão fechada, a começar pela [`0.1.0-rc.1`](releases/0.1.0-rc.1.md) |

Cada versão fechada ganha uma página `X.Y.Z.md`, com a linha dela no `CHANGELOG.md`.

## Base legal e fontes: arquivos soltos

| Arquivo | O que é |
| --- | --- |
| [`legal.md`](legal.md) | Aspectos legais e éticos: uso autorizado, a LGPD aplicada aos achados, às páginas baixadas e aos arquivos HAR, a licença do projeto e o código de terceiros no programa |
| [`framework-sources.md`](framework-sources.md) | Onde cada framework põe os dados, no HTML e nas respostas que o navegador busca depois, com a fonte oficial e a data da consulta |

## Documentação fora de `docs`

| Arquivo | O que é |
| --- | --- |
| [`README.md`](../README.md) | O que é o projeto, o que já funciona, o que está planejado, o aviso legal e a licença |
| [`CONTRIBUTING.md`](../CONTRIBUTING.md) | Como contribuir, do ambiente ao pull request |
| [`CODE_OF_CONDUCT.md`](../CODE_OF_CONDUCT.md) | O que se espera de quem participa e como denunciar |
| [`SECURITY.md`](../SECURITY.md) | Como reportar uma falha ou um dado de terceiro achado no repositório |
| [`labs/README.md`](../labs/README.md) | Os apps que geram as páginas de teste: o que cada um roda, como salvar as páginas de novo e como gravar uma navegação num deles |
