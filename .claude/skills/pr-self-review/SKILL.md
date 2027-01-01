---
name: pr-self-review
description: Revisar a sua própria mudança neste repositório antes de dizer que ela está pronta, fazer o commit ou abrir um pull request. Passa pelo que o lint e os testes não veem.
---

# Revisar a sua própria mudança

Leia o diff inteiro, arquivos novos também: `git status` e `git diff $(git merge-base origin/main HEAD)`.

1. **Escopo.** Cada linha serve à issue da branch? Nada temporário ficou para trás? Algo que pertence a outra issue?
2. **Dados e clientes.** Nenhum nome, domínio, IP, rota ou termo que só exista por causa de um cliente ou de um teste
   real; nenhum dado pessoal; nenhum segredo; nenhum HTML que não venha de `labs/` e nada do que a ferramenta achou. Se
   o diff toca regras, `testdata/`, `labs/`, testes, documentação ou configuração, chame o agente `privacy-reviewer`. Se
   toca `rules/`, `testdata/` ou `labs/`, use também a skill `review-rules`.
3. **Regras e programa** (`docs/contributing/architecture.md`). A regra está numa função pura, na biblioteca, e a rede,
   o disco e as mensagens, em `src/bin/hydraleak`? O `main.rs` só despacha?
4. **Estilo** (`docs/contributing/code-style.md`). Nomes por extenso e em inglês, nenhum comentário, nenhum `unwrap`
   fora de teste (menos numa regex fixa num `LazyLock`), nenhum `unsafe`, nenhum `#[allow]` sem `reason`. Estados como
   `enum`, e todo limite, caminho, marca ou frase repetida com nome e num lugar só, menos nos testes, que os escrevem
   por extenso.
5. **Onde roda.** Windows e Linux: caminhos com `Path` e `PathBuf`, nunca com `\` escrito à mão, e com `/` só num
   caminho fixo do repositório; quebra de linha LF; nada que dependa do fuso horário ou da ordem de uma pasta.
6. **Segurança** (`docs/contributing/security.md`). Uma URL, uma página ou um arquivo de fora é dado: não escolhe
   comando, caminho nem outra requisição. Nenhum comando montado com um valor dentro. Só as URLs recebidas são
   requisitadas. Nenhum valor achado, cookie ou cabeçalho de autenticação aparece numa mensagem ou num log, e uma página
   que não pôde ser lida não passa por uma página limpa.
7. **Testes** (`docs/contributing/testing.md`). Cada um falha sem a mudança, e você o viu falhar. Nenhum usa a rede
   externa.
8. **Verificações.** Rode `just check` e `just hooks` até o fim, e `just audit` se mexeu em dependências. O
   `just hooks` roda os testes de `scripts/`, e só lê um arquivo novo depois do `git add`. Uma falha que não é sua ainda
   tem de ser contada, com a causa dela. Com tudo verde, se o diff toca `crates/hydraleak`, `scripts/`, um `Cargo.toml`,
   o `clippy.toml`, o `justfile` ou `.github/workflows/`, chame o agente `architecture-reviewer`.
9. **Registros.** Entrada em `docs/releases/unreleased.md` (`record-change`, e `just changelog-check` passando), a causa
   em `docs/bugs` se um bug foi corrigido e um ADR se algo foi decidido (`create-adr`). Ache a mudança na tabela de
   `docs/contributing/documentation.md` e atualize cada texto que ficou errado, neste mesmo pull request. Uma seção de
   `docs/reference` só diz Existe se o código está no diff ou na `main`, com um teste ou com o aviso de que falta um. O
   texto novo segue `docs/contributing/writing.md`: cada afirmação foi conferida, e o que não foi verificado está dito.
   Se a página é nova, ou se muda uma regra ou o `README.md`, chame o agente `writing-reviewer`.
10. **Commit e PR.** Cabeçalho `tipo(escopo): descrição` em português, com até 72 caracteres, e corpo de pelo menos 100,
    sem assinatura de IA; o PR começa por `Closes #N` e tem o título no mesmo padrão, com até 110. Mostre a mensagem e
    espere o ok antes de qualquer `git commit`.

Corrija o que encontrar, e então relate: o que mudou e por quê, o que você rodou e o resultado, e o que não foi
verificado.
