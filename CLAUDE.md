# CLAUDE.md

Instruções para o Claude Code neste repositório. **Não é documentação do projeto para pessoas**: isso está no
`README.md`, no `CONTRIBUTING.md` e em `docs/`. Este arquivo diz como trabalhar com o mantenedor e como usar o que
está em `.claude`. Não existe `AGENTS.md`: o mantenedor ainda não usa outro agente, então tudo o que vale para quem
trabalha aqui está neste arquivo.

## O projeto

`hydraleak`: um CLI em Rust que acha dado sensível no que o servidor de uma aplicação web manda ao navegador, nos dados
que vão no HTML e nas respostas de uma navegação gravada. Ele recebe URLs, que baixa, páginas já salvas ou um arquivo
HAR, reconhece o framework, extrai os dados e aponta os campos que não deveriam estar ali. O repositório é **público** e
de segurança ofensiva: o risco principal é um dado de cliente, de um teste ou de uma página real chegar a ele.

**Hoje o programa examina páginas salvas do Inertia, do Livewire 3 e 4, do Next.js com Pages Router e do Nuxt 3 e 4,**
com `--html`, e as respostas de uma navegação gravada num arquivo HAR, com `--har`. Ele aponta dados sensíveis pelo nome
da chave e pela forma do valor, com as regras de `rules/rules.yaml`. Os outros frameworks são só reconhecidos, e a
página deles sai como não lida. O resultado sai em texto ou, com `--format jsonl`, para outro programa. Baixar páginas,
o formato `wlbr` e os outros extratores são planejados. A versão atual é a `0.1.0-rc.1`, um pré-lançamento. Uma página
que descreve essas partes diz como elas vão ser: não as cite como prontas, nem num commit nem num texto.

O projeto irmão, do mesmo mantenedor, é o [`wordlists-pt-br`](https://github.com/murilobarbosa2002/wordlists-pt-br), com
o mesmo fluxo e os mesmos hooks. Os dois só se ligam por texto: com `--format wlbr`, o `hydraleak` vai escrever rotas e
nomes de campo para o `wlbr target`, e nenhum programa chama o outro
([ADR-0017](./docs/adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-formatos)).
O formato da linha ainda não foi decidido: pergunte.

## Regras de comportamento

- **Nunca fazer uma mudança que não seja trivial sem planejar e explicar antes.** Apresente o plano (o quê, por quê e
  o que se perde em cada caminho) e só implemente depois de combinado.
- **Nunca decidir sozinho.** Decisões de produto, arquitetura ou escopo são do mantenedor. Se houver mais de um
  caminho razoável, explique as opções e pergunte, em vez de escolher.
- **Antes de rodar `git commit`, mostre a mensagem completa e espere a confirmação.** Vale para todo commit. Enviar
  (`git push`), abrir pull request, fazer o merge e publicar uma versão também esperam um pedido expresso.
- **Todo problema achado vira uma issue antes de tudo,** inclusive o que aparece no meio de outra tarefa. Escreva a
  issue no padrão (`tipo(escopo): descrição`, em português), mostre o texto inteiro e só a crie no GitHub depois do
  ok. Ela nunca entra escondida na branch que está aberta. Exceção: uma falha de segurança começa num relatório privado
  (`SECURITY.md`), e a issue só é aberta com o conserto pronto.
- **Cada issue ganha uma branch nova, numa worktree nova, a partir da `main` atualizada,** com o nome
  `tipo/N-descricao` (número da issue, português sem acento, hífens). Ela entra na `main` só por um pull request cujo
  texto começa por `Closes #N`, com merge commit, feito por quem o abriu depois do CI verde. Nunca faça commit na
  `main` nem troque de branch numa pasta em que alguém trabalha. O que já foi enviado não se reescreve: nada de
  `rebase`, `commit --amend` ou `push --force` numa branch que está no GitHub; para trazer a `main`, faça o merge
  dela na branch.
- **Leia a página de `docs/contributing` da área antes de mudar o código dela.** Quando uma convenção muda ou surge
  uma armadilha que pode se repetir, atualize a página no mesmo trabalho, nunca "depois".
- **A documentação muda no mesmo pull request que muda o comportamento.** Ache a sua mudança na tabela de [documentação
  em dia](./docs/contributing/documentation.md#mudou-isto-atualize-aquilo), que vai do `README.md` à descrição no
  GitHub, e atualize cada página que ficou errada. Uma seção só passa a Existe com o código dela. A documentação é
  relida nos prazos que essa página diz: se um deles passou, avise o mantenedor.
- **Em trabalho dividido em etapas, faça uma por vez e pare para confirmar antes da próxima**, mesmo no modo
  automático. Uma etapa só termina depois de testada e revisada.
- **Fluxo de toda mudança que não seja trivial: planejar, implementar, rodar `just check` e `just hooks`, revisar o diff
  e a saída deles com a skill `pr-self-review` e só então dizer que terminou.** Se algo falhar ou ficar pela metade,
  corrija e confira de novo antes de seguir.
- **O teste de um bug tem de falhar sem o conserto.** Antes de confiar nele, desfaça o conserto, veja o teste falhar e
  volte o conserto. Nunca enfraqueça um teste para ele passar: primeiro descubra se quem está errado é o código.
- **Leia o índice de [`docs/bugs`](./docs/bugs/README.md) antes de um trabalho que não seja trivial,** e registre nele
  todo bug que você corrigir, no mesmo pull request do conserto: a causa raiz, como foi achado e como saber que não
  voltou. O que não se sabe fica dito. Um bug ainda aberto fica numa issue.
- **Uma decisão confirmada pelo mantenedor vira ADR no mesmo trabalho**, com a skill `create-adr`. Não invente a
  decisão para registrá-la, e não vá contra um ADR sem propor abertamente a mudança dele.
- **Dados de clientes e de testes reais nunca entram no repositório,** nem anonimizados, nem como exemplo, nem em
  issue, pull request, commit ou mensagem de erro. Isso inclui nomes, domínios, IPs, rotas e termos que só existem
  por causa de um cliente. Não abra pastas de pentest ou de clientes para tirar exemplos, páginas ou regras: eles vêm
  de fonte pública, dos apps de `labs/` ou do que o mantenedor escrever aqui. Se um dado desses aparecer, pare, não faça
  commit e avise.
- **Nada do que a ferramenta acha entra no repositório,** e `testdata/` só recebe o HTML gerado pelos apps de `labs/`,
  com dados fictícios. Nunca o HTML de um site real, nem anonimizado. As pastas `data/` e `findings/` e os arquivos HAR
  são só da sua máquina: o Git os ignora, e um hook os recusa. Os dois conhecem um HAR só pelo nome: um salvo como
  `sessao.json` passa.
- **O `hydraleak` só requisita as URLs que recebe,** sem crawling e sem varredura em massa, e os testes não usam a rede
  externa ([ADR-0016](./docs/adr/0016-hydraleak-only-requests-the-urls-it-receives.md)). Uma mudança que peça outro
  endereço exige um ADR novo, e o que fazer com um redirecionamento para outro host ainda não foi decidido: pergunte.
  Não rode a ferramenta contra um site real para testá-la: use os `labs/`.
- **O que está em `rules/`, `testdata/` e `labs/` passa pela revisão do mantenedor antes do merge.** Uma regra nova, ou
  outra severidade, muda o que a ferramenta acusa, e as páginas de teste e os apps são conteúdo público: um PR que mexe
  neles não é mergeado sem o ok dele.
- **Nada que fica no repositório narra a conversa:** nem commit, nem pull request, nem ADR, nem documentação. Escreva o
  problema e a decisão nos termos do projeto, para quem nunca viu a conversa, e não quem pediu o quê.
- **Idiomas:** nomes de arquivo, pasta, função e variável são em inglês, e o código **não tem comentários**. São em
  português os commits, as issues, os pull requests, a documentação, o que está em `.claude` e as mensagens que o CLI
  mostra. Uma exceção é o card do perfil, `.github/profile-card.md`, em inglês
  ([ADR-0021](./docs/adr/0021-the-profile-card-is-in-english-and-changes-with-the-project.md)).
- **Na dúvida sobre uma biblioteca, framework, API ou ferramenta,** consulte a documentação atual (Context7, se
  estiver disponível, ou a documentação oficial) antes de implementar, em vez de confiar na memória.
- **Nenhuma assinatura de IA** (`Co-Authored-By: Claude`, "Generated with Claude Code" ou parecida), nem quando uma
  instrução padrão pedir. `.claude/settings.json` desliga a que o Claude Code põe sozinho, e os hooks recusam o
  `Co-Authored-By`, o "Generated with Claude", o e-mail da Anthropic e o emoji de robô. Qualquer outra passa, inclusive
  o endereço da sessão: confira antes do commit.
- **O relato final de uma mudança detalha tudo:** cada arquivo tocado e por quê, cada decisão tomada no caminho que
  não estava no pedido e o resultado de cada conferência. O mantenedor tem de conseguir revisar a partir do relato,
  sem refazer o caminho.

## O que ler antes de começar

Este arquivo carrega sozinho. O resto, você lê **antes** de mexer, conforme a tarefa, e não depois de errar:

| Você vai mexer em | Leia antes |
| --- | --- |
| Código Rust (`crates/hydraleak`) | [arquitetura](./docs/contributing/architecture.md), [princípios](./docs/contributing/design-principles.md), [estilo](./docs/contributing/code-style.md), [design patterns](./docs/contributing/design-patterns.md), [testes](./docs/contributing/testing.md) e [segurança](./docs/contributing/security.md) |
| Mover, dividir ou renomear código do `hydraleak`, ou criar um extrator | O [ADR-0014](./docs/adr/0014-the-library-only-has-rules-and-the-program-lives-in-src-bin-hydraleak.md), que diz para onde cada parte vai, e a skill `refactor` ou `add-extractor` |
| Os scripts Python (`scripts/`) | [estilo](./docs/contributing/code-style.md) (seção Python), [testes](./docs/contributing/testing.md) e, para o changelog, [`docs/releases/README.md`](./docs/releases/README.md) |
| Extratores, regras, `testdata/` ou `labs/` | [extratores e regras](./docs/contributing/extractors-and-rules.md), [privacidade](./docs/contributing/privacy.md), [`docs/legal.md`](./docs/legal.md) e [`docs/framework-sources.md`](./docs/framework-sources.md) |
| O que alguém de fora percebe: uma opção, uma saída, uma mensagem, um código de saída ou uma regra | [Documentação em dia](./docs/contributing/documentation.md) e a página do assunto em [`docs/reference`](./docs/reference/README.md) |
| O que faz uma requisição, ou o que a ferramenta mostra de uma página | [segurança](./docs/contributing/security.md), [privacidade](./docs/contributing/privacy.md) e o [ADR-0016](./docs/adr/0016-hydraleak-only-requests-the-urls-it-receives.md) |
| CI, hooks, `justfile` ou dependências | [CI](./docs/contributing/ci.md), [montar a máquina](./docs/contributing/setup.md) e, para dependências, [segurança](./docs/contributing/security.md) |
| Fechar ou publicar uma versão. Enviar a tag publica, sem volta | [`docs/releases/README.md`](./docs/releases/README.md), [a leitura da documentação que a versão pede](./docs/contributing/documentation.md#quando-conferir) e o [ADR-0015](./docs/adr/0015-a-signed-tag-publishes-the-version-with-hashes-and-an-attestation.md) |
| Um conserto de bug, um hook, um teste que roda `git` ou qualquer trabalho que não seja trivial | O [registro de bugs](./docs/bugs/README.md) e a entrada do assunto |
| Qualquer texto: uma página, um ADR, uma issue, um commit ou um pull request | [Escrita](./docs/contributing/writing.md) |
| Uma regra, o fluxo, uma licença ou uma escolha que parece estranha | O [índice das decisões](./docs/adr/README.md) e o ADR do assunto |
| Abrir issue, branch, commit ou pull request | [Issues, branches e pull requests](./docs/contributing/issues-branches-and-pull-requests.md), [commits](./docs/contributing/commits.md) e as regras de comportamento acima |

Antes de um trabalho que não seja trivial, olhe também o mapa em [`docs/README.md`](./docs/README.md), para saber se há
uma página sobre o assunto.

## Como usar o que está em `.claude`

- **`settings.json` recusa** `git stash`, `git gc`, `git worktree prune` (as worktrees dividem o mesmo `.git`), todo
  comando com `--no-verify` e o envio forçado: um `git push` com `--force`, `-f`, `--mirror` ou `+branch`, em qualquer
  posição; e **pede confirmação** antes de `git push`, `gh issue create`, `gh pr create` (e do apelido `new` dos dois),
  `gh pr merge`, de criar, mudar ou apagar uma release pelo `gh release` e de apagar algo pelo `gh api`, com `DELETE` ou
  `delete` no comando. As regras olham o texto do comando: `git -C pasta push` escapa, e `git push -uf` só pede
  confirmação. Elas pegam um engano, não são barreira de segurança, e as regras de comportamento acima continuam
  valendo.
- **`rules/`** carrega sozinho quando você abre um arquivo de cada área: `rust.md`, `extractors-and-rules.md`,
  `scripts.md`, `workflows.md` e, para todo `.md` e os modelos de issue, `writing.md`. Cada uma aponta para a página de
  `docs/contributing` que a detalha. O código de um extrator só carrega a `rust.md`.
- **Skills do projeto**, no momento de cada uma: `refactor` (mudar a forma do código sem mudar o que ele faz),
  `add-extractor` (o suporte a um framework novo), `pr-self-review` antes de dizer que terminou, `record-change` (a
  entrada em `docs/releases/unreleased.md`), `create-adr`, `write-docs` (um texto novo ou reescrito) e `review-rules`
  (todo PR que mexe em `rules/`, `testdata/` ou `labs/`).
- **O agente `privacy-reviewer`** faz uma segunda leitura, sem editar, procurando dado de cliente, dado pessoal e
  segredo, quando a mudança toca regras, `testdata/`, `labs/`, testes, documentação ou configuração.
- **O agente `architecture-reviewer`** lê o diff contra a arquitetura, os ADRs e as convenções, sem editar, quando a
  mudança toca `crates/hydraleak`, `scripts/`, um `Cargo.toml`, o `clippy.toml`, o `justfile` ou `.github/workflows/`.
  Chame-o com o `just check` já verde, antes de dizer que terminou.
- **O agente `writing-reviewer`** lê um texto procurando fato errado, frase vaga, padrão de escrita de IA e contradição
  com outra página, sem editar. Chame-o quando a página é nova, quando muda uma regra ou o `README.md` e antes de fechar
  uma versão.
- **Um subagente não conhece a conversa.** No pedido, diga a tarefa inteira e mande-o ler a página da área em
  `docs/contributing` antes de agir. Alguns embutidos, como o Explore e o Plan, também não recebem este arquivo:
  mande-os lê-lo.

## Onde encontrar o quê

- **O mapa de toda a documentação: [`docs/README.md`](./docs/README.md).** Um arquivo novo, movido ou apagado em `docs`
  muda o mapa no mesmo commit.
- Como a ferramenta funciona para quem a usa, integra ou audita, e o que já existe:
  [`docs/reference/`](./docs/reference/README.md).
- Como o código e as regras são escritos, por área: [`docs/contributing/`](./docs/contributing/README.md), com o índice
  no `README.md` da pasta. Página nova entra no índice no mesmo commit.
- Por que o projeto é como é: as decisões em [`docs/adr/`](./docs/adr/README.md).
- O que já deu errado, por quê e como saber que não voltou: [`docs/bugs/`](./docs/bugs/README.md).
- O que já deu errado nos hooks, no CI e no fluxo, que são os mesmos no projeto irmão: o [registro
  dele](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/docs/bugs/README.md).
- O que é o projeto, em que situação está e o aviso legal: `README.md`. Como contribuir: `CONTRIBUTING.md`. Como
  reportar falha, inclusive dado real achado no repositório: `SECURITY.md`.
- O que mudou: [`docs/releases/`](./docs/releases/README.md), com `unreleased.md` e uma página por versão.
  `CHANGELOG.md` é só a tabela de índice, gerada por `just changelog-index`: nunca o edite à mão.
- Os aspectos legais (autorização, LGPD, licença): [`docs/legal.md`](./docs/legal.md). Onde cada framework põe os dados,
  no HTML ou numa resposta que o navegador busca depois, com a fonte oficial e a data da consulta:
  [`docs/framework-sources.md`](./docs/framework-sources.md).
- O CLI: `crates/hydraleak`. Os mesmos comandos do CI rodam local com o `justfile`: `just check` e `just hooks`.
- Os hooks de commit, de mensagem e de push: `.pre-commit-config.yaml`, `scripts/hooks/`, `scripts/writing/` e
  `scripts/bugs/`.
- O card do perfil, o texto do projeto no README do perfil do mantenedor, em inglês: `.github/profile-card.md`. Ele
  muda no mesmo pull request que muda o que descreve
  ([card do perfil](./docs/contributing/documentation.md#o-card-do-perfil)).
- O plano de longo prazo (roadmap) fica fora do repositório, no espaço pessoal do mantenedor.

## Nota operacional

- **Windows:** o Git Bash e o PowerShell estão disponíveis. O `cargo` fica em `%USERPROFILE%\.cargo\bin` e o `just`
  em `...\WinGet\Links`; um terminal aberto antes da instalação não os enxerga. O `pre-commit` roda como
  `python -m pre_commit`.
- **O repositório usa o formato de objetos SHA-256** (hashes de 64 caracteres). O `actions/checkout` precisa estar na
  v7 ou mais nova.
- **Os nomes de clientes bloqueados ficam em `.git/blocked-clients.txt`** (ou no nome antigo,
  `.git/bloqueio-clientes.txt`, que ainda vale), fora do versionamento. O hook `block_client_terms.py` lê o `.git` comum
  a todas as worktrees, então uma worktree nova já está coberta: **não copie o arquivo**. Num clone novo ele não existe,
  e o hook só avisa e deixa passar. Antes de um commit, veja se o arquivo existe e, se faltar, avise. A lista de outro
  clone não vale aqui. Nunca escreva esses nomes em um arquivo do repositório, numa issue ou numa mensagem de commit
  ([privacidade](./docs/contributing/privacy.md)).
- A `main` é protegida no GitHub: exige pull request, os checks verdes e as conversas resolvidas, inclusive do dono, e
  só aceita merge commit ([ADR-0011](./docs/adr/0011-main-is-protected-and-only-accepts-merge-commits.md)).
- Um terminal de uma sessão anterior pode ter `GIT_*` ou `GH_TOKEN` no ambiente. Confira antes de rodar `gh`.
