# ADR-0013: O gitleaks fica fora do job hooks do CI

## Status

Aceito (2026-12-27). Emendado (2026-12-27): o `gitleaks` aceitou os dados fictícios do primeiro lab. Emendado
(2026-12-29): o commit e o CI usam a mesma versão. A decisão é a mesma.

## Contexto

O job `hooks` roda o `pre-commit` em todos os arquivos, e o workflow é o mesmo do `wordlists-pt-br`. Lá, em 2026-12-23,
o hook do gitleaks terminou com `panic` do runtime WASM ao carregar a configuração, antes de ler qualquer arquivo. Não
era um segredo encontrado, e a causa raiz não foi determinada. A falha não era constante: dois pull requests falharam
nas duas tentativas de cada um, e outros dois passaram no mesmo dia. Como o `hooks` é obrigatório, os afetados não
podiam ser mergeados
([registro](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/docs/bugs/ci-and-github.md#o-gitleaks-travava-o-job-hooks-em-alguns-pull-requests)).

A versão do hook aqui era a mesma de lá, a v8.22.1. O gitleaks também roda em outros dois lugares: no commit local e no
job `secrets`, pela action própria dele.

## Decisão

- O job `hooks` pula o gitleaks, pela variável `SKIP` em `.github/workflows/ci.yml`.
- O job `secrets` é quem procura segredos no CI, e é obrigatório para o merge.
- O hook do gitleaks continua em todo commit local.
- O commit e o CI usam a mesma versão, a 8.24.3, fixada em `.pre-commit-config.yaml` e em `GITLEAKS_VERSION`, no
  `ci.yml`. Um teste em `scripts/hooks/test_gitleaks_version.py` falha se elas se separam.

## Consequências

- O job `secrets` lê só os commits de cada pull request. No push do merge para a `main`, ele não lê nenhum, porque pula
  merges.
- **Nada varre o histórico inteiro nem todos os arquivos.** Um segredo que uma regra nova do gitleaks passaria a
  reconhecer não é procurado no que já entrou. Isso pede uma varredura completa e periódica, em outra issue.
- **Uma versão nova do gitleaks não chega sozinha.** O Dependabot daqui só olha o `cargo` e as actions, e subir a versão
  mexe nos dois arquivos. A v8.30.1, a mais nova em 2026-12-29, ficou de fora: ela também decodifica base64, e toma por
  uma chave os exemplos inventados da regra `private-key-value`, em `rules/rules.yaml`.
- Se a v8.24.3 trava no job `hooks`, não foi testado: ele continua pulando o gitleaks.
- Um segredo encontrado é tratado como exposto e trocado, mesmo que o merge tenha sido barrado.
- Os labs geram tokens e hashes fictícios, e o `gitleaks` pode tomá-los por verdadeiros. Ele aceitou os do lab do
  Inertia. O que fazer com um que ele recuse está em
  [extratores e regras](../contributing/extractors-and-rules.md#dados-fictícios).

## Rever quando

Uma versão nova do hook rodar no CI sem travar, ou a varredura completa passar a existir.
