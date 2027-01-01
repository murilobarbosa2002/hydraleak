---
name: add-extractor
description: Acrescentar ao hydraleak o suporte a um framework, da fonte oficial ao lab, ao testdata, ao extrator, aos testes e às páginas. Use quando a issue pede um framework novo, outra versão de um que já existe ou um payload que o extrator dele não lê.
---

# Acrescentar um extrator ao `hydraleak`

Leia antes `docs/contributing/extractors-and-rules.md`, `docs/contributing/architecture.md`,
`docs/contributing/security.md` e `docs/contributing/testing.md`. A primeira traz a regra de cada passo abaixo. Um pull
request traz um framework só.

1. **Antes do código, responda e combine com o mantenedor:**
   - O framework manda os dados dentro do HTML da página? Uma SPA sem renderização no servidor não tem payload de
     hidratação e não precisa de extrator: os dados vêm de chamadas de API, e o `--har` já examina essas respostas com as
     regras.
   - Um extrator que já existe serve? O Inertia, por exemplo, usa o mesmo page object com servidores em linguagens
     diferentes.
   - A página pede uma parte dos dados depois, num segundo arquivo, como o `_payload.json` do Nuxt, ou numa segunda
     requisição, como o `deferredProps` do Inertia? O programa nunca a busca (ADR-0016): o extrator devolve o endereço ou
     o nome em `left_out`, junto com o que veio no HTML, e a página sai como examinada em parte (ADR-0017). Se essa
     resposta tem um formato próprio, o extrator também a reconhece e lê, como o do Nuxt faz com o `_payload.json`: veja
     o passo 5 de `extractors-and-rules.md`.
   - Que versões do framework entram, e em que versão do `hydraleak`?
   - Ele cabe na interface do ADR-0018? Se precisa de mais, como os cabeçalhos da resposta, mostre a mudança antes de
     implementar.
2. **Ache a fonte oficial.** A documentação do framework ou o código dele, na versão que entra, diz em que marca ou
   atributo do HTML os dados ficam, em que formato e desde que versão. Registre em `docs/framework-sources.md`, com o
   link e a data da consulta. Se a documentação não diz, cite o arquivo do código-fonte, num link que não muda. Se
   nenhum dos dois diz, escreva "a confirmar" e pare. Um site real não é fonte.
3. **Monte o lab** em `labs/<framework>/`: um app mínimo, com a versão do framework fixada e Docker Compose ouvindo só
   em `127.0.0.1`. Ele tem uma página que vaza, com um objeto de usuário inteiro, e uma segura, que mostra a mesma tela
   só com os campos usados e nenhum dado que uma regra aponta, como o e-mail. Todo dado é inventado: nenhum nome, e-mail, documento ou chave de verdade.
4. **Salve o HTML** de cada página em `testdata/<framework>/`, com `just lab <framework>`, que usa o `curl`, e não pelo "salvar como" do navegador. Não o edite à mão: mude o app e salve de novo. Leia cada arquivo antes do commit: um
   servidor de desenvolvimento pode escrever nele o caminho da sua pasta ou o nome da sua máquina. Se duas versões do
   framework escrevem o payload de formas diferentes, guarde o HTML das duas, com a versão no nome.
5. **Escreva o extrator,** um arquivo na biblioteca (`crates/hydraleak/src/`), com a interface comum:
   - Separa as tags com `read_pieces`, de `html_pieces.rs`, e o framework sai da lista de `unread_framework.rs`.
   - Recebe o texto da página e devolve uma `Extraction`, com cada payload como dado. Percorrer as chaves e guardar
     o caminho de cada uma é um passo comum da biblioteca, fora do extrator. Não baixa, não lê arquivo, não imprime e não
     usa outro extrator. O `clippy` recusa a maior parte disso na biblioteca.
   - Separa três respostas: não é deste framework, é e o payload saiu, mesmo vazio, ou é e não consegui ler. Uma falha de
     leitura que vira payload vazio faz uma página parecer limpa.
   - Trata o HTML como hostil: tem limite de tamanho e de profundidade, não usa `unwrap` e não cita na mensagem de erro
     o trecho que falhou, porque ele é o dado da página. Um payload escrito em JavaScript é lido como texto e nunca
     executado.
   - O limite, a marca e o nome do atributo ganham nome: veja "Literais", em `docs/contributing/code-style.md`.
   - Não decide o que é sensível. Isso é das regras, que valem para todos os frameworks.
6. **Teste,** e veja cada teste falhar sem o código que ele cobre:
   - reconhece as páginas do framework dele e não reconhece as dos outros em `testdata/`;
   - depois do passo comum, cada campo da página que vaza aparece com o caminho exato, inclusive os aninhados e os de
     dentro de uma lista;
   - a página segura termina com zero achados;
   - um HTML vazio não é reconhecido, e um payload cortado, malformado ou aninhado demais dá um erro dito, e não um
     `panic!`;
   - a página cortada em cada posição não derruba a ferramenta (o fuzzing é planejado: `docs/contributing/testing.md`);
   - o comando inteiro, com `--html` e as páginas de `testdata/`, em `tests/saved_pages.rs`, e, se o framework busca dados
     depois, com `--har`, em `tests/navigations.rs`. Nenhum teste usa a rede externa.
7. **Atualize as páginas:** `docs/framework-sources.md`, a tabela de frameworks do `README.md`, com a situação e como o
   desenvolvedor evita o vazamento, a tabela de `architecture.md`, `extractors-and-rules.md` (a tabela de versões e, se
   mudou, a regra), as seções de `docs/reference` que passam a Existe e o card do perfil, `.github/profile-card.md`, em
   que o framework passa de "Next" para "Works today" e ganha a sua tag. No GitHub, o framework ganha o seu tópico, e a
   descrição passa a citá-lo entre os que o programa lê: escreva os dois no pull request e troque-os depois do merge. A
   lista completa está em `docs/contributing/documentation.md`.
8. **Feche** com o agente `privacy-reviewer` sobre o `testdata/` e o lab, e com `review-rules`, `record-change` e
   `pr-self-review`. O PR espera o ok do mantenedor.

A interface comum é a única abstração que um extrator pede. Não crie camada que só repassa a chamada nem arquivo
`utils`. Um código que dois extratores repetem vai para um módulo próprio, com o nome do assunto.
