# ADR-0016: O hydraleak usa a rede só nas URLs recebidas, sem crawling nem varredura em massa

## Status

Aceito (2026-12-27). Emendado (2026-12-27): o
[ADR-0017](0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md) decide o que dizer da
página que não traz os dados e aceita uma página salva, sem usar a rede. Emendado (2026-12-27): o programa pede uma
página por vez, no lugar de ter concorrência configurável. A decisão do título é a mesma. Emendado (2026-12-28): a
segunda requisição de uma página do Inertia, na mesma URL, também não é feita. Emendado (2026-12-30): nenhum endereço de
um arquivo HAR vira uma requisição.

## Contexto

O payload de hidratação vem no HTML da página. Para examiná-lo, alguém precisa baixar a página, às vezes com a sessão de
um usuário de teste.

Cada requisição a um sistema de terceiros precisa de autorização, e a autorização tem escopo: estes endereços, nesta
janela. Uma ferramenta que descobre endereços sozinha pode sair desse escopo sem que ninguém perceba. Uma que só pede o
que recebeu deixa a escolha com quem tem o contrato na mão.

Ler só HTML já baixado, sem usar a rede, não basta. É a regra do `wlbr`, do
[`wordlists-pt-br`](https://github.com/murilobarbosa2002/wordlists-pt-br), que trabalha com o texto das URLs e nunca
precisa da página. Aqui, quem testa teria de baixar cada página com outra ferramenta e guardar de que URL ela veio.

Foram descartados dois caminhos:

- **Crawling:** seguir os links de cada página. Descobriria mais páginas, mas também um link de sair da conta, de apagar
  algo ou de outro domínio. Já há ferramentas que fazem isso e entregam uma lista de URLs.
- **Varredura em massa:** receber um domínio ou uma faixa de IPs e procurar o que responde. Uma faixa inclui
  endereços que ninguém autorizou, e quem tem a autorização já sabe o que vai testar.

## Decisão

- **O hydraleak só requisita as URLs que recebe.** Ele as lê da entrada padrão, uma por linha. De onde elas vêm é
  escolha de quem testa.
- **Nada do que está na página vira uma requisição:** nem link, nem script, nem imagem, nem chamada de API, nem o pedido
  do dado que uma página do Inertia deixou para depois, embora ele vá para a mesma URL. Esse pedido roda no servidor uma
  consulta que ninguém pediu ao programa. O conteúdo baixado é dado, e não escolhe para onde a ferramenta vai.
- **Nenhum endereço de um arquivo HAR vira uma requisição,** nem o de uma resposta que se perdeu. Com o `--har`, o
  programa só examina o que o navegador já recebeu
  ([ADR-0022](0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#o-arquivo)).
- **Não há opção para seguir links, enumerar endereços ou varrer um domínio.** Uma que faça isso exige um ADR novo.
- **O uso é só em sistema próprio ou com autorização por escrito.** O `README.md` traz o aviso.
- **O programa pede uma página por vez, e o limite de requisições é configurável,** para o teste não derrubar o alvo.
- **A rede fica no programa,** e a biblioteca não a alcança
  ([ADR-0014](0014-the-library-only-has-rules-and-the-program-lives-in-src-bin-hydraleak.md)).
- **Os testes automáticos não usam a rede externa.** Os extratores são testados com o HTML dos labs, e o que
  precisar de um servidor usa um em `127.0.0.1`.

A parte da rede ainda não está em código: o programa de hoje só lê páginas salvas e navegações gravadas, e não faz
nenhuma requisição.

### Em aberto: redirecionamento para outro host

Uma URL recebida pode responder com um redirecionamento para outro endereço, que ninguém pôs na lista. Seguir pode sair
do escopo do teste e, com um cabeçalho de sessão, entregar o cookie a outro servidor. Não seguir pode perder páginas
comuns, como a de um domínio que redireciona para o `www`. **Isto não está decidido.** A pergunta vai para uma issue,
que precisa de resposta antes de o cliente HTTP entrar.

### A página que não traz os dados

Numa rota pré-renderizada, `isr` ou `swr`, o padrão do Nuxt 3.21 e 4.7 grava os dados em `_payload.json`, e o HTML só
traz o endereço dele, em `data-src` ([fontes](../framework-sources.md)). Pela decisão acima, a ferramenta não busca esse
arquivo. Uma página do Inertia pode só trazer o nome de um dado, em `deferredProps`. O que ela diz nesses casos, e com
que código sai, está no ADR-0017, para [o
endereço](0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#a-página-que-só-traz-o-endereço-dos-dados)
e para [o
nome](0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#a-página-que-só-traz-o-nome-dos-dados).

## Consequências

- Quem testa precisa de outra ferramenta, ou do histórico do proxy, para obter as URLs.
- Uma página que ninguém pôs na lista não é examinada. O resultado fala das URLs recebidas, e não do site.
- Uma lista grande demora, porque cada página espera a anterior.
- Um dado que a página carrega depois fica de fora, como o de uma chamada de API, o `prop` adiado do Inertia ou o do
  `_payload.json` que o Nuxt [grava ao lado do HTML](https://nuxt.com/docs/4.x/getting-started/prerendering). É um
  limite aceito. Esses dados estão numa navegação gravada, que o `--har` lê sem usar a rede.
- O projeto passa a ter superfície de rede: uma dependência de TLS, com o que ela muda na publicação
  ([ADR-0015](0015-a-signed-tag-publishes-the-version-with-hashes-and-an-attestation.md)), e respostas hostis, como uma
  que não termina.

**O que ninguém garante:**

- **A autorização.** A ferramenta não sabe se quem a roda pode testar aquela URL.
- **O tamanho da lista.** Nada impede alguém de passar milhares de hosts. A ferramenta não os descobre, mas também não
  os recusa.
- **O efeito de uma requisição.** Baixar uma página pode mudar algo no servidor, se a rota foi feita assim, como a de
  sair da conta ou a de confirmar um pedido.
- **Que o código continue assim.** O `clippy` recusa a rede na biblioteca. No programa, nenhuma ferramenta distingue uma
  requisição a uma URL recebida de uma a um link da página. Quem revisa confere.

## Rever quando

Um framework da v0.1 passar a tirar o payload inteiro do HTML também nas páginas renderizadas a cada pedido, a falta de
descoberta de URLs fizer quem testa preferir outra ferramenta, ou uma página por vez demorar demais nas listas de quem
testa.
