# ADR-0002: A documentação é em português, e os nomes de arquivo, em inglês

## Status

Aceito (2026-12-27). Emendado (2026-12-28): o card do perfil, `.github/profile-card.md`, com o texto do projeto no
perfil do mantenedor, é em inglês
([ADR-0021](0021-the-profile-card-is-in-english-and-changes-with-the-project.md)). A regra para o resto é a mesma.

## Contexto

Quem mantém o projeto escreve em português, e o
[`wordlists-pt-br`](https://github.com/murilobarbosa2002/wordlists-pt-br), do mesmo mantenedor, já é documentado assim.
Com a mesma regra nos dois, quem trabalha num sabe trabalhar no outro.

O argumento contrário pesa mais aqui do que lá. Aquele projeto é sobre vocabulário brasileiro. Este serve a qualquer
app web, de qualquer país, e muita gente que o usaria não lê português.

Já os nomes de arquivo aparecem em comandos, links e scripts: em português eles trariam acentos, que alguns sistemas e
ferramentas tratam mal, e conviveriam com nomes que as ferramentas exigem em inglês, como `README.md` e
`CONTRIBUTING.md`.

## Decisão

- **Em português:** a documentação, os ADRs, o que está em `.claude`, as issues, os pull requests, os commits
  ([ADR-0005](0005-commit-messages-are-in-portuguese-detailed-and-checked.md)) e as mensagens que o CLI mostra.
- **Em inglês:** todo nome de arquivo e de pasta. O texto do código segue o
  [ADR-0003](0003-code-is-in-english-and-has-no-comments.md).
- **Exceções:** os textos de licença ficam no idioma original, porque uma tradução pode mudar o sentido. O card do
  perfil, `.github/profile-card.md`, com o texto do projeto no perfil do mantenedor, é em inglês
  ([ADR-0021](0021-the-profile-card-is-in-english-and-changes-with-the-project.md)).
- Termos de uso corrente em inglês, como worktree, branch, commit, payload e hook, não são traduzidos.

## Consequências

- Quem não lê português não entende as mensagens do programa e não consegue contribuir com facilidade.
- Traduzir depois custa mais a cada página e a cada mensagem nova.
- Nenhuma ferramenta confere o idioma de uma página ou de um nome. Quem revisa confere.

## Rever quando

O projeto ganhar contribuidores ou usuários que não leem português, ou alguém pedir a documentação em inglês.
