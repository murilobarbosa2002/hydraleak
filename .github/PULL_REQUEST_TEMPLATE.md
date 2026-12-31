Closes #

<!-- Escreva o número da issue na linha de cima, que tem de continuar a primeira. O título é tipo(escopo): descrição. -->

## O que muda

<!-- Descreva a mudança e o motivo. -->

## Checklist

- [ ] `just check` e `just hooks` passam
- [ ] Para um extrator: a fonte oficial está em `docs/framework-sources.md`, o HTML de `testdata/` veio de um app de `labs/`, sem edição à mão, e a página segura termina sem achado
- [ ] Para uma regra: há um caso que ela aponta e um parecido que ela deixa passar, e o texto acima diz a severidade e o motivo
- [ ] Nenhum arquivo HAR, nem o de um app de `labs/`, e nenhum HTML nem achado de um site real, dado pessoal, dado vazado, URL de sistema real, nome de cliente ou credencial
- [ ] Procurei a mudança na tabela de `docs/contributing/documentation.md` e atualizei aqui mesmo cada texto que ficou errado, com a situação da seção em `docs/reference`
- [ ] Se corrigi um bug, registrei a causa raiz em `docs/bugs`, com a linha no índice
- [ ] Registrei a mudança em `docs/releases/unreleased.md` e rodei `just changelog-index` (o `CHANGELOG.md` é gerado: não o edite à mão)
