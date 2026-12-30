# ADR-0012: Dados de clientes e de testes reais nunca entram no repositório

## Status

Aceito (2026-12-27). Emendado (2026-12-27): a pasta `testdata/` passou a existir. A decisão é a mesma. Emendado
(2026-12-30): um arquivo HAR não entra em nenhuma pasta.

## Contexto

O hydraleak é feito para achar dado sensível em páginas de verdade. O resultado de um teste tem o endereço do cliente, o
nome do campo que vaza e, na página baixada, o próprio hash, token, CPF ou e-mail. Quem corrige um extrator tem esse
material aberto ao lado, e o caminho mais curto para um teste novo seria salvar a página que quebrou a ferramenta.

Mas o repositório é público, e um nome, uma rota ou uma chave que só existe num cliente pode identificá-lo, mesmo sem o
nome da empresa ao lado. O sigilo de um teste não termina quando ele acaba, e o que chega ao GitHub não se apaga de
verdade: fica no histórico, nas referências dos pull requests e nas cópias.

Anonimizar a página não resolve. Um payload pode ter centenas de chaves aninhadas, e basta uma esquecida.

## Decisão

- Nada que venha de um cliente ou de um teste real entra em arquivo, issue, pull request, commit ou mensagem de erro,
  **nem anonimizado**. Isso inclui nome, domínio, IP, rota, chave, valor, a página baixada e a saída da ferramenta.
- **O HTML de teste só vem dos labs.** `testdata/` recebe páginas geradas pelos apps de `labs/`, com dados
  fictícios. O HTML de um site real nunca entra, nem o de um site público.
- Uma página real que quebra um extrator é reproduzida num lab, com o mesmo formato e outros dados.
- Pastas de trabalho de clientes não são abertas para tirar exemplo, chave ou regra. Uma regra vem da documentação do
  framework, de código público ou de conhecimento geral.
- `data/` e `findings/` são para o que é só da máquina de quem testa. O `.gitignore` as ignora, e um hook recusa um
  commit com um arquivo delas.
- **Um arquivo HAR não entra em nenhuma pasta,** nem o de um lab. Ele pode levar a senha digitada no login, os cookies e
  as respostas de todos os sites que a aba abriu. O `.gitignore` e o mesmo hook só olham o nome, e não separam o de um
  lab do de um site real.
- O hook `scripts/hooks/block_client_terms.py` recusa um commit que cite um nome da lista local
  `.git/blocked-clients.txt`, que nunca é versionada.
- Se um dado desses aparecer, o trabalho para e quem mantém o repositório é avisado.

O que fazer em cada caso está em [privacidade](../contributing/privacy.md).

## Consequências

- Um formato que só aparece num sistema fechado pode ficar sem teste até alguém conseguir repeti-lo num lab.
- Reproduzir um defeito num lab demora mais que salvar a página.
- **Nenhuma ferramenta reconhece uma página real.** Um arquivo em `testdata/` que não saiu de um lab passa por todos os
  hooks, se não cita um nome da lista nem traz um segredo que o gitleaks conhece. Só a revisão pega.
- **O HAR é reconhecido só pelo nome.** Um salvo como `sessao.json` passa.
- O hook só conhece os nomes que alguém escreveu na lista, e ela só existe na máquina de quem a criou.
- O teste da regra de CPF, planejada, precisa de um número com dígito verificador válido, e nada confere se um número
  assim é o de alguém. Os que se usam estão em
  [extratores e regras](../contributing/extractors-and-rules.md#dados-fictícios).

## Rever quando

A regra não tem condição de revisão. O que pode mudar são as ferramentas que a garantem.
