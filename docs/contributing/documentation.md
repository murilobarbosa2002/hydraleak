# Documentação em dia

**A documentação muda no mesmo pull request que muda o comportamento, nunca depois.** Vale para o repositório inteiro. A
[descrição e os tópicos no GitHub](#a-descrição-no-github), que nenhum arquivo guarda, são revisados no pull request e
trocados logo depois do merge. Esta página diz que texto acompanha cada mudança, como a situação de uma seção muda e
quando cada texto é relido. Como escrever o texto está em [escrita](writing.md).

Quem confia num código de saída que a página descreve errado deixa passar um vazamento, e nada avisa.

## Mudou isto, atualize aquilo

**No seu pull request:**

1. Ache a mudança na tabela abaixo e corrija cada página citada que ficou errada ou incompleta. Uma mudança pode cair em
   mais de uma linha.
2. Rode `git grep` com o nome da opção, do arquivo ou do código que mudou: a tabela não prevê tudo.
3. Se entrou código, troque a [situação](#a-situação-de-uma-seção) das seções de `docs/reference` que o descrevem.
4. Registre a mudança em [`unreleased.md`](../releases/README.md#registrar-uma-mudança).

**Num pull request do Dependabot,** quem faz o merge confere na tabela a linha das dependências, e abre uma issue
se um texto precisa mudar.

| Mudou | Confira e atualize |
| --- | --- |
| Uma opção, a entrada, uma mensagem ou um código de saída | [`command-line.md`](../reference/command-line.md), o [`README.md`](../../README.md), o [card do perfil](#o-card-do-perfil), os códigos de hoje em [estilo](code-style.md#erros) e [arquitetura](architecture.md#quero-mudar-isto-abro-aquilo), que cita os códigos de hoje e o arquivo onde se mexe. Se mudou o que `tests/cli.rs` confere, [testes](testing.md#qual-nível) |
| Um formato de saída, um campo, ou o que aparece de uma página | [`output.md`](../reference/output.md), o `README.md`, o [card do perfil](#o-card-do-perfil), e o que [privacidade](privacy.md#a-saída-da-ferramenta-e-o-html-salvo) e [aspectos legais](../legal.md#as-páginas-baixadas-e-os-achados) dizem da saída |
| Um passo entre a página e o achado, ou o que a ferramenta deixa de ver | [`how-it-works.md`](../reference/how-it-works.md), o fluxo em [arquitetura](architecture.md#o-fluxo-de-dados) e o `README.md` |
| Um framework: um novo, outra versão ou outro lugar no HTML. | As duas listas de frameworks, no [`README.md`](../../README.md#frameworks) e em [extratores e regras](extractors-and-rules.md#o-que-está-planejado-e-em-que-ordem), [`framework-sources.md`](../framework-sources.md), a [descrição e os tópicos no GitHub](#a-descrição-no-github), o [card do perfil](#o-card-do-perfil) e as seções de [docs/reference](../reference/README.md) que passam a Existe. Um teste confere que `framework-sources.md` e o código têm os mesmos nomes |
| Uma regra, uma severidade ou o formato do arquivo de regras | [`rules.md`](../reference/rules.md), [extratores e regras](extractors-and-rules.md#como-entra-uma-regra), os exemplos do `README.md` e o [card do perfil](#o-card-do-perfil) |
| O que o programa requisita, um cabeçalho, um redirecionamento ou um limite | [Segurança](security.md#rede), [`command-line.md`](../reference/command-line.md), o [card do perfil](#o-card-do-perfil), [aspectos legais](../legal.md#uso-permitido) e os exemplos de falha do [`SECURITY.md`](../../SECURITY.md) |
| Uma dependência ou uma licença aceita | [Aspectos legais](../legal.md#código-de-terceiros-no-programa), que cita as licenças do `deny.toml`, e [segurança](security.md#dependências) |
| Uma ferramenta, a versão mínima dela ou um comando do `justfile` | [Montar a máquina](setup.md), o [`CONTRIBUTING.md`](../../CONTRIBUTING.md), "Instalar", no `README.md`, e [`install.md`](../reference/install.md) |
| Uma convenção de código | A página dela em `docs/contributing` e quem a resume: o `CONTRIBUTING.md`, o [`CLAUDE.md`](../../CLAUDE.md) e `.claude/` |
| Um arquivo de código, criado, movido ou renomeado, como o de um extrator | [Quero mudar isto, abro aquilo](architecture.md#quero-mudar-isto-abro-aquilo) e quem cita o arquivo em `.claude/` |
| Um script de `scripts/` | A página que o explica: `changelog/`, [versões](../releases/README.md); `release/`, [CI](ci.md) e, se o nome ou o conteúdo do pacote muda, [instalar](../reference/install.md); `writing/`, [escrita](writing.md); `refactoring/`, [testes](testing.md); `labs/`, [extratores e regras](extractors-and-rules.md#como-entra-um-framework); `bugs/`, o [registro de bugs](../bugs/README.md); `hooks/`, [privacidade](privacy.md), [commits](commits.md) ou [fluxo](issues-branches-and-pull-requests.md) |
| O caminho de uma issue, de uma branch, de um commit ou de um pull request | [Fluxo](issues-branches-and-pull-requests.md) ou [commits](commits.md), o `CONTRIBUTING.md`, o `CLAUDE.md` e os modelos em `.github/` |
| Um hook, um job ou uma configuração do GitHub | [CI](ci.md), a tabela do que confere cada regra no [fluxo](issues-branches-and-pull-requests.md#o-que-confere-cada-regra) e o ADR que a cita, como o [0011](../adr/0011-main-is-protected-and-only-accepts-merge-commits.md) |
| Uma skill, uma regra, um agente ou uma permissão de `.claude/` | O `CLAUDE.md`, que lista cada um |
| Que dado pode entrar no repositório, ou o que fazer se um vazar | [Privacidade](privacy.md), `SECURITY.md`, `CONTRIBUTING.md`, `CLAUDE.md` e o aviso dos modelos de issue |
| O que o projeto é, ou a situação dele, como a primeira versão publicada | O começo e "Instalar", no `README.md`, a página de [instalar](../reference/install.md), o `CLAUDE.md`, o `CONTRIBUTING.md`, "Versões com suporte" no `SECURITY.md`, o índice da [documentação técnica](../reference/README.md), o começo de [arquitetura](architecture.md), o [exemplo no CI](../reference/command-line.md#exemplo-no-ci), [aspectos legais](../legal.md), no começo e em "Código de terceiros no programa", a `description` em `crates/hydraleak/Cargo.toml`, o `about` em `cli.rs`, a [descrição e os tópicos no GitHub](#a-descrição-no-github) e o [card do perfil](#o-card-do-perfil) |
| Uma decisão, nova ou diferente | O [ADR](../adr/README.md) e toda página que dizia "em aberto" ou o contrário |
| Um arquivo de `docs/`, criado, movido ou apagado | O mapa em [`docs/README.md`](../README.md), o índice da pasta e os links para ele |
| Um bug corrigido | O [registro de bugs](../bugs/README.md) e a página que descrevia o comportamento errado |

### A descrição no GitHub

A descrição é a frase que aparece na página do repositório e na busca do GitHub. Nenhum arquivo daqui a guarda. Ela diz
o que o projeto é, que frameworks ele já lê e quais vêm depois, e a situação dele. Para ler e para trocar:

```bash
gh repo view murilobarbosa2002/hydraleak --json description --jq .description
gh repo edit murilobarbosa2002/hydraleak --description "<texto novo>"
```

Os tópicos do repositório seguem a regra das tags do [card do perfil](#o-card-do-perfil): um framework ganha o seu
quando o programa passa a lê-lo. Para ler e para trocar:

```bash
gh repo view murilobarbosa2002/hydraleak --json repositoryTopics --jq '[.repositoryTopics[].name]'
gh repo edit murilobarbosa2002/hydraleak --add-topic <tópico> --remove-topic <tópico>
```

Os comandos de troca mudam a página pública na hora, e só quem mantém o projeto os roda. Ponha a descrição nova e os
tópicos no pull request, para serem revisados junto, e troque-os logo depois do merge. São os únicos textos que mudam
fora do pull request.

### O card do perfil

`.github/profile-card.md` é o texto do projeto no README do perfil do mantenedor no GitHub, em inglês
([ADR-0021](../adr/0021-the-profile-card-is-in-english-and-changes-with-the-project.md)). Um workflow do perfil o lê na
`main` todo dia. O card conta o que o programa faz hoje e o que vem depois, e diz o mesmo que o `README.md`: nada
planejado aparece como pronto. As tags da última linha citam só o que já existe: um framework, uma ferramenta ou uma
técnica ganha a sua quando o projeto passa a fazer o que ela diz.

Confira o card quando muda uma opção, um formato de saída, o que o programa requisita, um framework, uma regra ou a
situação do projeto, como a primeira versão publicada: são as linhas da tabela acima que o citam. Ele também entra na
[leitura do mês](#a-leitura-do-mês).

Os marcadores aceitos:

- `{{release}}` vira o nome da tag da última versão publicada, inclusive de um pré-lançamento, como `v0.1.0`.
- `{{#release}}...{{/release}}` mostra o trecho só quando há uma versão publicada, e `{{^release}}...{{/release}}`, só
  quando não há.
- `{{count:padrão}}` vira o número de arquivos da `main` que batem com o padrão, um glob com `*` e `**` a partir da
  raiz, como `docs/adr/0*.md`.

Qualquer outro marcador, ou um padrão que não acha nenhum arquivo, faz o workflow do perfil falhar, e o perfil inteiro
fica como estava, com o card dos outros projetos. Se o arquivo some ou muda de nome, o workflow não falha, e nada avisa.

O perfil só muda depois que o workflow de lá roda e o pull request que ele abre no perfil é aceito.

## A situação de uma seção

Cada seção da documentação técnica diz se está em Existe, Decidido ou Planejado. O sentido das três está no
[índice dela](../reference/README.md#o-que-cada-situação-quer-dizer). A linha abre a seção, sempre com a mesma forma:

```markdown
**Situação:** Decidido, sem código ([ADR-NNNN](../adr/NNNN-the-decision.md#a-parte-que-decide)).
```

Este comando mostra todas, com as linhas de tabela que têm a coluna "Situação":

```bash
git grep -n -E "Situação:|\| (Existe|Decidido|Planejado)" docs/reference
```

**De Planejado para Decidido:** no pull request do ADR. A seção passa a dizer só o que foi decidido, com o link. O que
ficou sem resposta é marcado como "em aberto", e uma opção descartada sai da página e fica no ADR.

**Para Existe:** no pull request que traz o código, e nunca num anterior. Antes de trocar a palavra:

1. Um teste confere o comportamento que a seção descreve. O que ficou sem teste é dito na própria seção, com a data e o
   sistema em que foi rodado.
2. Você rodou cada comando da seção, e a saída do exemplo é a que o programa deu. A página de entrada vem de
   `testdata/` ou é inventada. Um comando com URL roda contra um app de `labs/` ou um servidor em `127.0.0.1`, nunca
   contra um site real. A saída não pode trazer um caminho da sua máquina.
3. O texto está no presente. "Vai", "planejado", "proposta" e "hoje falha" saíram.
4. O que ainda não funciona está numa seção própria ou, numa tabela, na coluna "Situação". Uma seção que Existe não tem
   uma parte planejada escondida no meio.
5. As outras páginas dizem o mesmo: ache-as com `git grep` e o nome da opção, do arquivo ou do código.

**Quando algo é removido ou desistimos dele,** a seção sai no mesmo pull request. O motivo fica no changelog ou no ADR.

## Quando conferir

| Quando | O que ler | Quem | Onde fica registrado |
| --- | --- | --- | --- |
| Em todo pull request | As páginas que a tabela liga à mudança | Quem abre, e quem revisa confere | O item do modelo de pull request |
| Uma vez por mês | O que fala do programa: `README.md`, `SECURITY.md`, `docs/reference`, `docs/legal.md`, `docs/framework-sources.md`, `.github/profile-card.md` e a descrição e os tópicos no GitHub | Quem mantém | Uma issue |
| Antes de [fechar um pré-lançamento](../releases/README.md#fechar-uma-versão), como a `0.1.0-rc.1` | O mesmo da leitura do mês | Quem mantém | A issue da versão |
| Antes de fechar uma versão final, como a `0.1.0` | A documentação inteira, menos o corpo dos ADRs | Quem mantém | Uma issue |

A leitura feita antes de uma versão conta como a do mês. A de um pré-lançamento tem a data da página dele, no
[`CHANGELOG.md`](../../CHANGELOG.md). Para saber quando foi a última das outras duas:

```bash
gh issue list --state all --search "confere a documentação in:title sort:created-desc" --limit 1
```

### A leitura inteira

1. **Abra a issue** com o título `docs: confere a documentação inteira antes da X.Y.Z`, e anote nela o commit da `main`
   que você vai ler.
2. **Leia todos os arquivos** desta lista. Ela deixa de fora as versões fechadas e os ADRs, menos o índice deles:

   ```bash
   git ls-files '*.md' .github/ISSUE_TEMPLATE ':!docs/releases/[0-9]*' ':!docs/adr/0*'
   ```

3. **Rode os comandos** que só leem ou conferem, e compare com o que a página diz. A resposta de `--help` tem de ser a
   de [`command-line.md`](../reference/command-line.md#o-que-funciona-hoje).
4. **Compare a situação de cada seção com o código:** o que Existe tem teste, ou diz que não tem, e o que já tem código
   não está como Planejado. Este comando acha quem ainda fala no futuro:

   ```bash
   git grep -n -i -E "planejad|em aberto|ainda não|sem código" -- '*.md' .claude .github
   ```

   O comando não acha o [card do perfil](#o-card-do-perfil), que é em inglês: leia-o à mão.

5. **Leia o que está no GitHub:** a descrição e os tópicos, com os comandos acima, a proteção da `main`, a [release
   imutável](ci.md#a-release-imutável) e o [secret scanning](ci.md#armadilhas-conhecidas), com os de
   [CI](ci.md#o-que-bloqueia-o-merge).
6. **Veja as datas** de [`framework-sources.md`](../framework-sources.md). Se um framework lançou uma versão maior que
   as lidas, abra uma issue para ele.
7. **Corrija os textos** na branch dessa issue. Um erro do programa ou uma decisão que falta vira outra issue.
8. **Feche com o resultado:** o que estava errado, o que você não conferiu e por quê. Um
   [dado real](#quando-a-página-já-estava-errada) nunca entra nesse texto. Se nada mudou, não há pull request: escreva
   isso num comentário e feche a issue.

No Claude Code, o agente `writing-reviewer` faz a segunda leitura, uma página por vez.

### A leitura do mês

Os passos são os mesmos, com outro título, `docs: confere a documentação do programa de AAAA-MM`, e a lista abaixo.
Antes de um pré-lançamento, ela vai na issue da versão, sem uma issue própria.

```bash
git ls-files README.md SECURITY.md docs/reference docs/legal.md docs/framework-sources.md .github/profile-card.md
```

No GitHub, leia só a descrição e os tópicos: o resto fica para a leitura inteira.

## O que nenhuma ferramenta confere

O hook `check-writing` recusa frases e símbolos, o `check-bug-register`, uma entrada do registro de bugs fora do modelo
ou do índice, e o `just changelog-check`, o formato do changelog. O resto depende de quem abre e de quem revisa:

- se a página diz o que o programa faz, e se a situação da seção é a verdadeira;
- se o pull request mudou as páginas que devia: o check `flow` não lê a lista de itens do modelo;
- se um link ou uma âncora ainda existe;
- se um arquivo novo entrou no mapa e no índice da pasta;
- se a descrição, os tópicos, a proteção da `main`, a release imutável e o secret scanning no GitHub são os que os textos dizem;
- se o card do perfil diz o mesmo que o `README.md`;
- se as duas leituras foram feitas no prazo: nenhum job avisa.

## Quando a página já estava errada

**Se o trecho traz um dado real, pare.** Não abra issue nem pull request, e siga
[se um dado vazar](privacy.md#se-um-dado-vazar).

**Descubra primeiro quem está errado.** Compare com o ADR, o teste e o changelog. Se a página diz o combinado e o
programa faz outra coisa, o defeito é do programa: abra uma issue `fix`, e não ajuste o texto ao erro.

Se o erro é da página:

- **A sua mudança passa pelo trecho ou depende dele:** corrija no mesmo pull request e diga isso no texto dele.
- **O erro não tem a ver com a sua mudança:** abra uma issue `docs`, com a página, o trecho e o que é verdade. Não o
  conserte escondido na branch aberta.
- **Quem seguir a página causa um dano,** como apagar trabalho, publicar um dado ou requisitar um sistema sem
  autorização: conserte antes do que você estava fazendo, na issue dele. Se o erro abre uma falha de segurança, ele
  começa por um relato privado ([`SECURITY.md`](../../SECURITY.md)).
- **Você não sabe o que é verdade:** abra a issue com a pergunta. Não troque uma afirmação errada por outra sem
  conferir.

Três textos contam o que valia na data deles, e não se corrigem para dizer o que vale hoje: um [ADR](../adr/README.md),
que é emendado ou substituído, uma entrada do registro de bugs e a página de uma versão fechada.
