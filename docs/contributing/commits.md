# Commits

```text
fix(livewire): põe a posição do item no caminho da chave

O caminho de um campo dentro de uma lista saía sem a posição do item, e
quem lia o achado não sabia de qual usuário ele veio. Agora "users.email"
sai como "users[0].email".
```

- **Cabeçalho:** `tipo(escopo): descrição`, com até 72 caracteres. O escopo é opcional.
- **Tipos:** `feat`, `fix`, `docs`, `refactor`, `test`, `chore`, `style`, `perf`, `build`, `ci` e `revert`.
- **Português,** no cabeçalho e no corpo. Nome de arquivo, comando e código ficam como são.
- **Corpo obrigatório,** com pelo menos 100 caracteres, depois de uma linha em branco: o que estava errado ou faltava, o
  que muda e por quê. "Ajustes" não diz nada a quem procurar o motivo daqui a um ano. Como escrevê-lo está em
  [escrita](writing.md).
- **Sem atribuição de IA:** nenhum `Co-Authored-By`, de ninguém, e nenhum "Generated with". Quem faz o commit responde
  por ele.
- **Nenhum dado de cliente,** também na mensagem ([privacidade](privacy.md)).
- **Um assunto por commit,** e todo commit passa nos testes.

O porquê está no [ADR-0005](../adr/0005-commit-messages-are-in-portuguese-detailed-and-checked.md).

## O que confere

- **O hook de mensagem** recusa o commit fora do padrão: o commitizen confere o formato do cabeçalho;
  `scripts/hooks/check_commit.py`, os tamanhos e a atribuição de IA; e `scripts/hooks/block_client_terms.py`, os nomes
  de clientes.
- **O check `commits`** repete no pull request as duas primeiras conferências, commit a commit.
- **Nada confere** o idioma, uma atribuição de IA que não seja o `Co-Authored-By`, o "Generated with Claude", o e-mail
  da Anthropic ou o emoji de robô, nem se o corpo explica de fato. O commitizen também aceita o tipo `bump`, que não é
  usado aqui.

Uma mensagem que começa por `Merge`, `Revert`, `fixup!` ou `squash!` passa pelo `check_commit.py` sem conferência,
porque o `git` a escreve sozinho.

Se o hook recusar uma mensagem que está certa, corrija a regra e o teste dela numa issue. Não use `--no-verify`.
