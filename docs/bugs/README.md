# Registro de bugs

Todo bug real encontrado e corrigido neste repositório, com a causa e a lição, separado por categoria. O porquê deste
registro está no [ADR-0006](../adr/0006-every-fixed-bug-is-recorded-with-its-root-cause.md).

**Leia este índice antes de um trabalho que não seja trivial**, para não repetir um erro que já aconteceu.

## Como ele se relaciona com o resto

- **O changelog técnico** ([`docs/releases`](../releases/README.md)) diz o que mudou em cada versão. Este registro diz
  por que o bug existiu, como foi achado e como saber que não voltou. Um não substitui o outro.
- **A lição que vale para outros lugares** vai também para a página da área em
  [`docs/contributing`](../contributing/README.md), e uma decisão vai para um [ADR](../adr/README.md).
- **Entra aqui** o bug real que foi corrigido, venha ele de uma branch `fix` ou não, e a falha de processo que deixou
  uma lição. Uma ideia de melhoria não entra, e um defeito ainda aberto fica numa issue até ser corrigido. O limite de
  um serviço de fora que virou uma decisão fica só no ADR, como o [macOS fora do
  CI](../adr/0010-macos-stays-out-of-ci.md).
- **Uma falha de segurança** segue o [`SECURITY.md`](../../SECURITY.md) e só entra aqui depois de corrigida.
- **Nenhuma entrada cita um cliente,** nem um nome da lista de bloqueio, nem um dado de um teste real. Vale o que está
  em [privacidade](../contributing/privacy.md).

## Índice

| Data | Categoria | Título | Severidade | Commit | Arquivo |
| --- | --- | --- | --- | --- | --- |
| 2026-12-27 | Linha de comando | O erro de argumento repetia a URL digitada, com o token dela | Média | `4c11efd5` | [command-line](command-line.md) |
| 2026-12-27 | Fluxo de trabalho | As páginas mandavam rodar só o `just check`, e o CI roda mais | Média | `9db997f3` | [workflow-and-process](workflow-and-process.md) |
| 2026-12-28 | Extratores | O nome de um grupo de dados adiados saía como achado | Média | `7b0d322b` | [extractors](extractors.md) |
| 2026-12-28 | Linha de comando | Uma página cortada antes dos dados passava por limpa | Média | `a5a0418e` | [command-line](command-line.md) |
| 2026-12-28 | Regras | Uma senha que a aplicação escondeu saía como achado | Média | `95939b17` | [rules](rules.md) |
| 2026-12-28 | Extratores | Um SVG com o `<title>` sem fechar escondia os dados da página | Média | `e621f52b` | [extractors](extractors.md) |
| 2026-12-28 | Linha de comando | Uma página cortada no meio de um acento recebia o conselho errado | Baixa | `ebb34e8a` | [command-line](command-line.md) |
| 2026-12-28 | Fluxo de trabalho | A página de montar a máquina não servia para o Ubuntu | Média | `e208d629` | [workflow-and-process](workflow-and-process.md) |
| 2026-12-28 | Fluxo de trabalho | As convenções mandavam pôr o título de um pull request no log público | Média | `e208d629` | [workflow-and-process](workflow-and-process.md) |
| 2026-12-28 | Fluxo de trabalho | Duas linhas de uma tabela apareciam partidas | Baixa | `c345e345` | [workflow-and-process](workflow-and-process.md) |
| 2026-12-28 | Fluxo de trabalho | Quebrar o código de propósito deu um resultado falso | Média | não há | [workflow-and-process](workflow-and-process.md) |
| 2026-12-28 | Fluxo de trabalho | A descrição do projeto no GitHub dava frameworks planejados como lidos | Baixa | `4fdedda3` | [workflow-and-process](workflow-and-process.md) |
| 2026-12-29 | Linha de comando | Uma página cortada entre dois componentes passava por limpa | Média | `141a6d47` | [command-line](command-line.md) |
| 2026-12-29 | Regras | O número de um token saía como o próprio token | Média | `df539039` | [rules](rules.md) |
| 2026-12-29 | Regras | O identificador de uma chave saía como a própria chave | Média | `f2828b30` | [rules](rules.md) |
| 2026-12-29 | CI e GitHub | O gitleaks do commit e o do CI eram de versões diferentes | Baixa | `94ed5baf` | [ci-and-github](ci-and-github.md) |
| 2026-12-29 | Hooks e testes | O teste da página de 50 MiB falhava com a máquina ocupada | Média | `a2ac8cbb` | [hooks-and-tests](hooks-and-tests.md) |
| 2026-12-29 | Regras | O lugar de um token numa resposta saía como o próprio token | Média | `a3db6eec` | [rules](rules.md) |
| 2026-12-30 | Regras | O que um provedor de login suporta saía como um token | Média | `9e142c84` | [rules](rules.md) |
| 2026-12-30 | Regras | Uma marca posta no lugar da senha saía como a senha | Média | `eabef9f1` | [rules](rules.md) |
| 2026-12-30 | Regras | Um dado que só existia como nome de chave saía como página limpa | Média | `1929c020` | [rules](rules.md) |
| 2026-12-30 | Regras | O segredo do segundo fator saía no caminho quando o nome tinha um acento codificado | Média | `1929c020` | [rules](rules.md) |
| 2026-12-30 | Regras | O sobrenome Lang escondia a senha da pessoa | Média | `b25b262d` | [rules](rules.md) |
| 2026-12-31 | Regras | Uma senha num JSON guardado como texto saía como página limpa | Média | `813500d4` e `33bebdb7` | [rules](rules.md) |
| 2026-12-31 | Regras | O argumento de uma consulta calava a senha debaixo dela | Média | `4044cb17` | [rules](rules.md) |
| 2026-12-31 | Regras | O nome de uma pessoa saía no caminho, dentro dos parâmetros de uma busca | Média | `e2045d1e` | [rules](rules.md) |
| 2026-12-31 | Extratores | Uma resposta do Livewire com um componente pulado passava por limpa | Média | `ff017fb4` | [extractors](extractors.md) |
| 2026-12-31 | Extratores | Oito respostas de formatos conhecidos passavam por limpas | Média | `41959b6c` | [extractors](extractors.md) |
| 2026-12-31 | Linha de comando | Uma chave de provedor só com letras saía inteira no endereço | Média | `f0785634` | [command-line](command-line.md) |
| 2027-01-01 | Regras | Uma chave de provedor no meio do nome de uma chave saía inteira | Média | `7b144517` | [rules](rules.md) |
| 2027-01-01 | Linha de comando | A senha de uma URL dentro do caminho aparecia no endereço | Média | `19b2019f` | [command-line](command-line.md) |
| 2027-01-01 | Regras | Uma anotação do OData no nome de uma chave saía como um e-mail | Média | `a3957d94` | [rules](rules.md) |
| 2027-01-01 | Linha de comando | Um arquivo HAR de 1 MiB escrevia centenas de MiB de caminhos | Média | `52cf7a90` | [command-line](command-line.md) |
| 2027-01-01 | Extratores | Uma lista pequena do Nuxt prendia o programa e enchia o disco | Média | `d51e0e4f` | [extractors](extractors.md) |
| 2027-01-01 | Linha de comando | A senha de uma URL codificada ou de um `jdbc:` aparecia no endereço | Média | `94ff4aa8` | [command-line](command-line.md) |
| 2027-01-02 | Extratores | Uma lista do Nuxt que cita muitas vezes os mesmos dados enchia o disco | Média | `e77aaaa7` | [extractors](extractors.md) |
| 2027-01-02 | Regras | Uma mensagem de erro em japonês saía como uma senha | Média | `7e59211b` | [rules](rules.md) |

## Antes de mexer em hooks, no CI ou no fluxo

Leia também o [registro do
`wordlists-pt-br`](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/docs/bugs/README.md). Os hooks, o CI e
o fluxo daqui são os mesmos de lá, e o que já deu errado lá pode acontecer aqui:

- [hooks e testes](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/docs/bugs/hooks-and-tests.md): os
  hooks de commit, de mensagem e de push, e os testes que rodam `git`;
- [CI e GitHub](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/docs/bugs/ci-and-github.md): jobs,
  actions, pull requests e modelos;
- [fluxo de trabalho](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/docs/bugs/workflow-and-process.md):
  worktrees, branches, commits, envio e versões.

Um bug desses corrigido aqui entra neste índice.

## Categorias

- [`ci-and-github.md`](ci-and-github.md): os jobs do CI, as actions e o que roda no GitHub.
- [`command-line.md`](command-line.md): os argumentos, as mensagens e o código de saída do programa.
- [`extractors.md`](extractors.md): o que um extrator lê a mais, a menos ou errado numa página.
- [`hooks-and-tests.md`](hooks-and-tests.md): os hooks de commit, de mensagem e de push, e os testes do repositório.
- [`rules.md`](rules.md): o que uma regra acusa à toa ou deixa passar.
- [`workflow-and-process.md`](workflow-and-process.md): as instruções, os guias e o fluxo de trabalho.

Cada categoria é um arquivo nesta pasta, com o nome em inglês, e uma linha nesta lista no mesmo commit. Um bug de hooks,
do CI ou do fluxo usa o mesmo nome de arquivo do `wordlists-pt-br`.

## Severidade

| Severidade | Quando |
| --- | --- |
| Crítica | Um dado de cliente, um dado pessoal ou um segredo chega ao repositório, ou trabalho é perdido |
| Alta | Uma proteção fica desligada sem ninguém perceber, algo age onde não devia, ou o trabalho de todos para |
| Média | Um resultado sai errado, uma instrução leva ao erro, ou um caminho quebra e há contorno |
| Baixa | Texto, aviso ou incômodo |

## Registrar um bug

1. A entrada vai no mesmo pull request do conserto, num commit depois dele: assim ela pode citar o commit que corrigiu.
2. Escreva a seção no arquivo da categoria, no fim, com o modelo abaixo.
3. Acrescente a linha ao índice, em ordem de data.
4. Se a lição vale para outros lugares, atualize a página de [`docs/contributing`](../contributing/README.md).

O hook `check-bug-register` recusa uma entrada fora do modelo ou sem a linha dela, uma linha que não bate com a entrada
e uma categoria fora da lista.

```markdown
## Título curto, que diz o que a pessoa via

- **Data:** AAAA-MM-DD, a do conserto
- **Severidade:** baixa | média | alta | crítica
- **Commit:** `abcdef12`, o do conserto, ou "não há", se a correção não foi um arquivo
- **Versão:** `X.Y.Z`, a primeira com o conserto, "ainda não lançada" ou "não há", se não há commit

### O que aconteceu

### Causa raiz

### Como foi encontrado

### Impacto

### Correção

### Verificação
```

- **Versão:** é a primeira linha de `git tag --sort=creatordate --contains <commit>`, sem o `v`. Sem nenhuma tag,
  escreva "ainda não lançada": quem fecha a versão troca pelo número
  ([como](../releases/README.md#fechar-uma-versão)).
- **Causa raiz:** se ela não foi encontrada, a entrada diz isso, sem inventar uma.
- **Como foi encontrado:** se o registro da época não diz, a entrada também diz isso.
- **Verificação:** o teste que falha sem o conserto, o que foi conferido à mão e o que nada confere.
