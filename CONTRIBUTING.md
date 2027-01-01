# Como contribuir

Obrigado por querer ajudar. Este guia explica o que aceitamos e como enviar.

## Antes de começar

- Leia o [Código de Conduta](CODE_OF_CONDUCT.md).
- Toda mudança começa numa issue, com o motivo dela, menos uma falha de segurança, que começa num relatório privado ([SECURITY.md](SECURITY.md)). Espere a resposta antes de fazer uma mudança grande (framework novo, formato das regras, opção nova).
- O projeto está no começo: o programa examina páginas salvas do Inertia, do Livewire 3 e 4, do Next.js com Pages Router e do Nuxt 3 e 4 e as respostas de uma navegação gravada num arquivo HAR, e aplica as regras. As partes marcadas como planejadas ainda não existem.
- Não envie o HTML de um site real, um arquivo HAR gravado nele, a saída da ferramenta contra ele, dados pessoais, dados vazados, URLs de sistemas reais, nomes de clientes ou credenciais. PR com isso é fechado. O que já foi enviado pode continuar visível no GitHub, mesmo depois de apagado.

## Dados de clientes e de testes reais

Este projeto é público. Páginas, payloads, nomes de chave, domínios, IPs e qualquer detalhe que venha de um teste de invasão, de um cliente ou de um sistema real **não entram**, nem anonimizados. O HTML de `testdata/` vem só dos apps de `labs/`, com dados inventados. Uma página que nenhum app produz, como uma cortada no meio, é inventada e fica escrita no próprio teste. Se a ferramenta errar num site real, descreva o formato em palavras ou monte uma página ou uma resposta em JSON, inventada, que repita o erro.

**Um arquivo HAR de um site real não se anexa a uma issue nem a um pull request.** Ele leva a senha digitada no login e os tokens das respostas, pode levar os cookies, e quem o recebe pode entrar na conta de quem gravou. No repositório não entra nenhum, nem o gravado num app de `labs/`: um hook recusa todo `*.har`, e os testes montam o deles no próprio código.

Quem mantém o repositório usa um hook local (`scripts/hooks/block_client_terms.py`) que lê uma lista de nomes bloqueados em `.git/blocked-clients.txt`, fora do versionamento, e recusa commits que os citem. Se você contribui em um projeto com clientes, crie esse arquivo com os nomes que não podem aparecer: veja [privacidade](docs/contributing/privacy.md).

## O que aceitamos

- O suporte a um framework que manda dados no HTML para a hidratação, ou numa resposta que o navegador busca depois, com a fonte oficial que diz onde eles ficam.
- Uma regra sobre o nome de uma chave ou sobre o formato de um valor, em português ou em inglês.
- Uma fonte oficial para um ponto marcado como "a confirmar" em [docs/framework-sources.md](docs/framework-sources.md).
- Correções no programa, nos scripts, nos testes e na documentação. Para os textos, siga a página de [escrita](docs/contributing/writing.md).

## Extratores e regras

As regras completas (como entra um framework, os testes, o formato, as fontes e as licenças) estão em [docs/contributing/extractors-and-rules.md](docs/contributing/extractors-and-rules.md). Leia essa página antes de começar. O essencial:

- **A fonte vem primeiro.** A documentação oficial do framework, ou o código dele, tem de dizer onde os dados ficam, no HTML ou na resposta. O link e a data da consulta vão em `docs/framework-sources.md`.
- **Um framework por pull request,** com um app mínimo em `labs/`, que tem uma página que vaza e uma segura e ouve só em `127.0.0.1`, e o HTML das duas em `testdata/`. Esse HTML não se edita à mão.
- **Um extrator só lê o payload.** Quem decide se um campo é sensível são as regras, em `rules/rules.yaml`, que valem para todos os frameworks.
- **Cada regra tem um caso que ela aponta e um parecido que ela deixa passar,** e nenhuma aponta algo nas páginas seguras.
- **Tudo é MIT.** Não copie uma regra, uma expressão ou um trecho de código de outra ferramenta.
- **Um pull request que mexe em `rules/`, `testdata/` ou `labs/`** só entra com o ok de quem mantém o repositório, mesmo com o CI verde.

## Preparar o ambiente

Requisitos: Git 2.36 ou mais novo, [Rust](https://rustup.rs) (o `rust-toolchain.toml` escolhe o canal estável), [`just`](https://just.systems), Python 3.12 ou mais novo, [`pre-commit`](https://pre-commit.com) e [`gh`](https://cli.github.com). O passo a passo está em [montar a máquina](docs/contributing/setup.md), e as convenções de código, por área, em [docs/contributing](docs/contributing/README.md).

```bash
pre-commit install   # hooks de commit (fmt, clippy, testes), de mensagem e de push
just check           # formatação, clippy, testes e changelog: o mesmo que o job quality do CI
just hooks           # os hooks da etapa de commit, em todos os arquivos
just audit           # cargo-deny e cargo-audit (opcional, se instalados)
```

O `hydraleak` vai requisitar só as URLs que receber, e os testes não usam a rede externa. Não teste a ferramenta contra um sistema que não é seu nem autorizou o teste.

## Licença do que você envia

O que você envia (código, regras, apps de `labs/`, HTML de `testdata/` e documentação) entra sob a [MIT](LICENSE). Um app criado por um gerador traz arquivos do modelo dele: veja o que fazer com a licença em [docs/contributing/extractors-and-rules.md](docs/contributing/extractors-and-rules.md#licenças).

## Commits e PR

A `main` não recebe push direto, nem de quem mantém o repositório. Toda mudança entra por pull request, e o merge só é feito com as conversas resolvidas e o CI verde (`just check` em Linux e Windows, hooks, `gitleaks`, `cargo-deny`, `cargo-audit`, CodeQL e a validação dos commits e do PR). O único tipo de merge é o merge commit, que preserva os commits e suas assinaturas. A proteção da `main` no GitHub garante isso ([ADR-0011](docs/adr/0011-main-is-protected-and-only-accepts-merge-commits.md)).

Cada issue tem a sua branch, numa pasta própria e a partir da `main` atualizada ([uma worktree por issue](docs/contributing/setup.md#uma-worktree-por-issue)). **Sem permissão de escrita aqui,** trabalhe num fork: o caminho muda um pouco e está em [a partir de um fork](docs/contributing/setup.md#a-partir-de-um-fork).

```bash
git fetch origin
# N é o número da issue: fix/42-caminho-da-chave-errado
git worktree add --no-track -b tipo/N-descricao ../hydraleak-N origin/main
cd ../hydraleak-N
# ... commits ...
git push -u origin tipo/N-descricao
gh pr create                          # o texto começa por "Closes #N"
```

- Commits no padrão [Conventional Commits](https://www.conventionalcommits.org/pt-br/), em português: `feat(nuxt): lê o payload do Nuxt`. As regras estão em [commits](docs/contributing/commits.md).
- Uma issue e um assunto por PR. O título segue o mesmo padrão, e o texto começa por `Closes #N` e diz o que muda e por quê. O passo a passo e as exceções estão em [issues, branches e pull requests](docs/contributing/issues-branches-and-pull-requests.md).
- A documentação muda no mesmo PR que muda o comportamento, nunca depois. Que texto acompanha cada mudança está em [documentação em dia](docs/contributing/documentation.md).
- Se o PR vem de um fork, o nome da branch fora do padrão é só um aviso.
- O porquê das regras do projeto está nos [ADRs](docs/adr/README.md).
- Mensagem de commit: cabeçalho de até 72 caracteres, corpo explicativo de pelo menos 100, sem `Co-Authored-By` e sem atribuição a ferramentas de IA. Os hooks e o CI conferem os tamanhos, o `Co-Authored-By`, o "Generated with Claude", o e-mail da Anthropic e o emoji de robô. Qualquer outra atribuição, só quem revisa vê.

## Reportar problemas e propor mudanças

Há um modelo de issue para cada caso: reportar um problema, sugerir um framework ou uma regra e propor uma mudança. Falha de segurança no próprio projeto não vai em issue pública: veja o [SECURITY.md](SECURITY.md).
