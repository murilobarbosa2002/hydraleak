# ADR-0013: O gitleaks fica fora do job hooks do CI

## Status

Aceito (2026-12-27)

## Contexto

O job `hooks` roda o `pre-commit` em todos os arquivos, e o workflow é o mesmo do `wordlists-pt-br`. Lá, em 2026-12-23,
o hook do gitleaks terminou com `panic` do runtime WASM ao carregar a configuração, antes de ler qualquer arquivo. Não
era um segredo encontrado, e a causa raiz não foi determinada. A falha não era constante: dois pull requests falharam
nas duas tentativas de cada um, e outros dois passaram no mesmo dia. Como o `hooks` é obrigatório, os afetados não
podiam ser mergeados
([registro](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/docs/bugs/ci-and-github.md#o-gitleaks-travava-o-job-hooks-em-alguns-pull-requests)).

A versão do hook aqui é a mesma de lá, a v8.22.1. O gitleaks também roda em outros dois lugares: no commit local e no
job `secrets`, pela action própria dele.

## Decisão

- O job `hooks` pula o gitleaks, pela variável `SKIP` em `.github/workflows/ci.yml`.
- O job `secrets` é quem procura segredos no CI, e é obrigatório para o merge.
- O hook do gitleaks continua em todo commit local.

## Consequências

- O job `secrets` lê só os commits de cada pull request. No push do merge para a `main`, ele não lê nenhum, porque pula
  merges.
- **Nada varre o histórico inteiro nem todos os arquivos.** Um segredo que uma regra nova do gitleaks passaria a
  reconhecer não é procurado no que já entrou. Isso pede uma varredura completa e periódica, em outra issue.
- Um segredo encontrado é tratado como exposto e trocado, mesmo que o merge tenha sido barrado.
- **As páginas de teste vão parecer vazamentos.** Os labs planejados mostram tokens e hashes fictícios de propósito, e o
  gitleaks pode recusá-los no commit e no job `secrets`. Isso não foi testado, e o que fazer fica para a issue do
  primeiro lab.

## Rever quando

Uma versão nova do hook rodar no CI sem travar, ou a varredura completa passar a existir.
