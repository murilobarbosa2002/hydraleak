# Privacidade

O repositório é público e de segurança ofensiva. O risco que mais importa aqui é um **dado pessoal** ou um **dado de
cliente ou de teste real** chegar a ele: depois de público, não dá para desfazer. No `hydraleak`, esse risco sai da
própria ferramenta: ela existe para achar dado exposto, e tanto o que ela mostra quanto o HTML e o arquivo HAR que ela lê
são de outra pessoa. Esta página diz o que barra cada dado e o que fazer se vazar.

## A saída da ferramenta e o HTML salvo

**Nada do que o `hydraleak` achar num site real entra no repositório,** nem anonimizado, nem uma linha só
([ADR-0012](../adr/0012-client-and-real-test-data-never-enter-the-repository.md)). Vale para arquivo, teste, issue, pull
request, commit, captura de tela e gravação do terminal.

- **O achado é dado de terceiro, mesmo sem o valor.** A saída traz o arquivo (e, no plano, a URL), o framework, o
  caminho da chave, a regra e a severidade, e o valor achado só entra com `--show-values`. Com essa opção, o resultado
  pede o mesmo cuidado que a página: ele não vai para o log de um CI, nem com o repositório privado. Com `--har`, ela
  traz também o método, o endereço e a posição de cada resposta. A URL já diz de quem é o sistema e onde está a falha.
  Ela pode levar um token ou um documento. O caminho da chave também, quando o site usa um dado como nome de chave: o
  programa troca o que reconhece, como um e-mail, um CPF ou os parâmetros de uma busca, e [ainda
  mostra](../adr/0019-a-key-path-reads-like-code-and-no-two-places-share-one.md#consequências) um nome de pessoa ou um
  código curto. As rotas e os nomes de campo do formato `wlbr`, que ainda não tem código, também podem levar um dado
  ([ADR-0017](../adr/0017-hydraleak-reads-saved-pages-with-html-and-only-exits-0-if-no-read-failed.md#os-formatos)).
- **Do endereço de uma resposta gravada, só saem o host e o que parece rota,** no `text`, no `jsonl` e nas mensagens. O
  resto vira `…`, como um CPF, um e-mail, um UUID ou o token de uma troca de senha, e o que vem depois do `?` nem
  aparece. Ainda sai o dado que parece uma palavra: um nome, como em `/usuarios/ana.exemplo`, `/usuarios/ana90` ou no
  subdomínio, um assunto, como em `/exames/hiv`, um token só de letras que nenhuma regra conhece e um pedaço de uma
  senha numa forma que o programa não conhece, como `sqlserver://banco;password=` ([os
  casos](../adr/0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#consequências))
  ([ADR-0022](../adr/0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#consequências)).
- **O HTML de uma página examinada é pior que o achado:** ele traz todos os valores, inclusive os que nenhuma regra
  apontou.
- **Um arquivo HAR é pior que a página.** É a navegação que o navegador grava na aba de rede, com todos os sites que a
  aba abriu. Ele pode levar a senha digitada no login, os cookies, o endereço inteiro de cada requisição e o corpo de
  todas as respostas. Quem o recebe pode entrar na conta de quem gravou, com a senha ou com um token das respostas. A
  exportação do Chrome chamada de "sanitized" tira os cookies e o `Authorization` e basta para o `--har`, mas deixa a
  senha, os endereços e as respostas.
- **Não envie um arquivo HAR a ninguém,** nem o ponha no resultado de um CI. Grave-o com um perfil novo do navegador e
  uma conta de teste.
- **Guarde os três com os dados do teste,** fora do repositório, e apague-os no prazo combinado com o dono do sistema
  ([aspectos legais](../legal.md#as-páginas-baixadas-e-os-achados)). Dentro do repositório, o Git só ignora `data/`,
  `findings/` e os arquivos HAR, e um hook os recusa. O hook não vê um relatório gravado em outra pasta, como a raiz.
- **`testdata/` só recebe** o HTML que os apps de `labs/` geram, com dados fictícios. O `just lab` só salva uma página
  de `127.0.0.1`, mas não impede alguém de pôr outro arquivo na pasta. Nenhuma ferramenta confere de onde um HTML veio:
  quem confere é a revisão.
- **Um bug visto num site real** chega aqui como um caso novo em `labs/`, com dados inventados, ou descrito em palavras.
  O resto do que não entra está em [extratores e regras](extractors-and-rules.md#o-que-nunca-entra).

## Dado pessoal

- **`data/` e `findings/` nunca vão para o Git.** São pastas para o que é só da sua máquina: estão no `.gitignore`, e um
  hook de pre-commit recusa qualquer arquivo dentro delas.
- **Um arquivo HAR também não, em nenhuma pasta,** nem o de um app de `labs/`. O `.gitignore` e o mesmo hook o conhecem
  pelo nome: `.har`, o `.harp` e o `.har.zip` do Firefox, o `.zhar` do mitmproxy e uma cópia deles, como
  `sessao.har(1).zip`, em maiúsculas ou minúsculas. Um HAR salvo com outro nome, como `sessao.json` ou `sessao.zip`,
  passa pelos dois. Um teste que precise de um HAR o monta no próprio código.
- **Nada confere sozinho se um arquivo tem CPF, e-mail, telefone ou nome de pessoa.** O `gitleaks` procura segredo, como
  token e chave, e o hook de nomes só conhece a lista local. O resto depende da revisão.
- **Os dados de exemplo são inventados,** e a página de extratores e regras diz
  [quais usar](extractors-and-rules.md#dados-fictícios).

## Dado de cliente e de testes reais

Não existe filtro automático que reconheça o nome de um cliente. A proteção é uma regra e um hook.

- **A regra:** nada que venha de um cliente ou de um teste real entra no repositório, nem anonimizado, nem como
  exemplo, nem em issue, pull request, commit, log ou mensagem de erro. Isso inclui nome, domínio, IP, rota e termo que
  só existe por causa de um cliente, como o nome de uma chave do sistema dele. Os nomes de chave das regras vêm de fonte
  pública ou de conhecimento geral. **Não se abrem pastas de pentest para tirar HTML, nome de chave ou caso de teste.**
- **O hook** `scripts/hooks/block_client_terms.py` recusa um commit que cite um nome de uma lista local. Ele lê o nome
  de cada arquivo, cada linha acrescentada, a mensagem e o nome da branch, em UTF-8, UTF-16 ou Latin-1.
- **No envio, o hook relê** o que está sendo enviado e todo commit das branches desta máquina que ainda não está no
  GitHub, com o autor. Assim ele pega um commit feito antes de o nome entrar na lista, e um que veio de um
  `cherry-pick`, um `revert` ou um `rebase`, em que o Git não chama o hook de commit.

### A lista local de nomes bloqueados

A lista fica em `.git/blocked-clients.txt`, **dentro** do `.git`: um arquivo versionado com os nomes dos clientes
exporia os próprios clientes. Um nome por linha, `#` para comentário. A comparação ignora caixa e acento e acha o nome
também no meio de outra palavra: um nome curto demais recusa commits sem motivo.

```bash
printf 'nome-do-cliente\n' >> "$(git rev-parse --git-common-dir)/blocked-clients.txt"
```

O hook lê o `.git` comum a todas as worktrees, então a lista vale em qualquer uma. Se o arquivo não existe ou não tem
nenhum nome, o hook **avisa e não bloqueia**: quem clona o repositório não tem a lista, e quem mantém sabe que está sem
proteção. No CI a lista também não existe: o bloqueio de nomes de clientes não tem garantia no servidor. Não copie o
arquivo para a pasta da worktree: ali ele não serve para nada e pode acabar num commit.

**Cada repositório tem a lista dele.** A que você já usa em outro projeto não vale aqui: num clone novo, crie a deste.

A lista pode ser escrita também pelo PowerShell, que usa outra codificação: o hook a lê, mesmo com mais de uma no mesmo
arquivo.

O nome antigo do arquivo, `.git/bloqueio-clientes.txt`, continua valendo: o hook lê os dois, para uma lista antiga não
deixar de proteger em silêncio.

Quando recusa, o hook mostra no terminal o nome encontrado. Não cole essa saída numa issue nem num PR.

Mantenha também o nome do domínio, do produto e do apelido interno do cliente. O hook não adivinha variações.

Duas palavras em linhas vizinhas contam como um nome, porque um texto quebra a linha em qualquer lugar.

### O que o hook não vê

- O que está dentro de uma imagem, de um PDF ou de um arquivo compactado, como `.zip`, `.docx` e `.xlsx`. Abra cada um
  antes de acrescentá-lo. Um nome de até quatro letras também pode aparecer por acaso nos bytes de uma imagem, ou na
  assinatura de um commit, e recusar o commit.
- Um nome escrito com códigos, como `%C3%AD` numa URL, `&iacute;` numa página ou `\u00ed` num JSON, que é como um
  payload de hidratação pode trazê-lo, e um nome partido por um sinal, como o `>` de uma citação em duas linhas.
- Um nome com aspas curvas, travessão ou uma letra que o português não usa, num arquivo UTF-16. Em Latin-1, um que
  termina em `Ã` ou `Â` maiúsculo antes de um símbolo.
- Uma parte do nome que já estava no arquivo: o hook só lê as linhas acrescentadas.
- **Uma tag:** a mensagem dela e quem a criou nunca são lidos, e o nome só é lido quando ela leva um commit novo. Por
  isso a tag de uma versão sai do `just tag`, que escreve a mensagem sozinho. Confira tudo antes de enviá-la.
- **Uma branch nova sem nenhum commit novo:** o `pre-commit` não chama os hooks nesse envio, e o nome dela fica público.
  E, num envio de várias, ele só passa ao hook a primeira: das outras, o hook não vê o nome que vão ter no GitHub, e lê
  só os commits que estão numa branch desta máquina.
- **Um merge de três branches ou mais de uma vez:** o hook lê a mensagem, e não o que foi acrescentado no próprio merge.
- **O que já está no GitHub.** Ao cadastrar um cliente, procure o nome também no histórico.

## Se um dado vazar

**Antes do push:** não faça o commit. Se já fez e ainda não enviou, tire o dado do próprio commit: outro commit que o
apaga não o tira do anterior. Nada disso reescreve o que está no GitHub.

- **No último commit:** desfaça-o com `git reset --soft HEAD~1`, tire o dado, e faça de novo.
- **Num commit mais antigo:** o hook de envio diz qual é. Veja a branch dele com `git branch --contains <commit>` e vá à
  pasta dela, porque pode não ser a branch que você ia enviar. Lá, `git reset --soft <commit>~1` desfaz esse commit e os
  seguintes, e deixa tudo no stage. Se há um merge da `main` depois dele, crie outra branch a partir da `origin/main`,
  refaça nela as mudanças e apague a antiga: enquanto ela existir, o envio continua recusado.
- **Numa branch que não serve mais:** apague-a, com `git branch -D <branch>`. Se ela está aberta numa pasta, antes
  remova a pasta, com `git worktree remove <pasta>`.
- **No nome da branch:** troque-o, com `git branch -m <nome-novo>`.

**Depois do push:** pare e avise quem mantém, por um relato privado
([`SECURITY.md`](../../SECURITY.md#dado-real-no-repositório)). O dado já está público, mesmo sem uma versão, e pode ser
preciso [avisar alguém](#avisar-a-pessoa-a-autoridade-ou-o-cliente). Não tente consertar sozinho:

- Apagar o arquivo num commit novo **não** apaga o dado: ele continua no histórico.
- Limpar o histórico exige desligar a proteção da `main` e um force push, e o GitHub guarda referências dos PRs
  (`refs/pull/N/head`) e pode manter os commits visíveis por hash. Isso é decisão de quem mantém, e pode exigir um
  pedido ao suporte do GitHub.
- Um dado em `.github/profile-card.md` que chegou à `main` também fica público no repositório do perfil do
  mantenedor assim que o workflow de lá abre o pull request dele
  ([ADR-0021](../adr/0021-the-profile-card-is-in-english-and-changes-with-the-project.md)): o commit fica na branch
  `bot/projetos` e em `refs/pull/N/head`, mesmo depois de o pull request ser fechado. Quem mantém tira o dado da
  `main` daqui, ou desliga o workflow do perfil, antes de fechar esse pull request, porque com o dado ainda aqui a
  rodada seguinte abre outro. As cópias no perfil se tratam como as daqui.
- Um segredo (chave, token, senha) vazado se **troca**, mesmo depois de limpar o histórico: assuma que foi lido.

### Numa versão publicada

O zip do código de cada versão leva tudo o que está no repositório, e uma versão publicada não se troca. Se ela traz um
dado que identifica uma pessoa ou um cliente (documento, contato, nome, domínio, rota), ou uma credencial, ela é
apagada, com a tag. Na dúvida, apague. A exceção são os nomes e e-mails de autores nos arquivos que travam as
dependências dos `labs/` ([`SECURITY.md`](../../SECURITY.md#dado-real-no-repositório)). Os passos são de quem mantém o
projeto:

1. **Uma credencial se troca antes de tudo.** Quem troca é o dono dela: avise-o.
2. **Trate o caso em particular.** Se ninguém fez um relato privado, abra um rascunho na aba **Security** do GitHub, com
   o arquivo e a linha, sem copiar o dado. Fora dali, não escreva o dado nem que tipo de dado é: vale para issue, nome
   de branch, commit, pull request, changelog e `docs/bugs`. Um título que serve é
   `fix(testes): gera de novo as páginas de teste`. Veja no dia em que souber do dado se é preciso
   [avisar alguém](#avisar-a-pessoa-a-autoridade-ou-o-cliente).
3. **Ache as versões que o trazem.** Escreva o dado num arquivo fora do repositório, com uma grafia por linha: como está
   no arquivo, sem acento, com hífen, com `_`, com as palavras juntas e com os códigos de HTML e de JSON (`&iacute;`,
   `\u00ed`). Apague o arquivo no fim.

   ```bash
   git fetch --tags
   git grep -l -F -i -f <arquivo> origin/main $(git tag)
   ```

   Cada linha da resposta é uma versão e um arquivo dela. Sem resposta, nenhum arquivo traz essas grafias. O comando não
   lê o nome dos arquivos, as mensagens de commit, o texto da release, nem a issue e o pull request que trouxeram o
   dado: confira-os à parte.
4. **Apague cada versão, com a tag,** no GitHub e neste computador:

   ```bash
   gh release delete <tag> --cleanup-tag
   git tag -d <tag>
   ```

   O `--cleanup-tag` não foi testado numa versão imutável. Se a tag continuar em `git ls-remote --tags origin`, ou se
   ela já não tinha release, apague-a com `gh api -X DELETE "repos/{owner}/{repo}/git/refs/tags/<tag>"`. O `gh` preenche
   `{owner}` e `{repo}`, e não pede confirmação.
5. **Decida sobre o histórico antes de enviar a mudança que tira o dado,** porque ela mostra o que saiu.
   - **Sem limpar,** o dado continua ao alcance de quem procurar: o zip do código abre também pelo hash do commit, que é
     público.
   - **Limpar** troca todos os hashes e tira a assinatura de todos os commits, inclusive dos anteriores ao dado. Toda
     versão publicada depois dele tem de ser apagada, porque a tag de uma versão imutável não se move. As cópias que o
     GitHub guarda dos pull requests só saem se o suporte aceitar o pedido. Siga o [guia do
     GitHub](https://docs.github.com/en/authentication/keeping-your-account-and-data-secure/removing-sensitive-data-from-a-repository),
     sem abrir pull request com o dado. Ele não foi testado neste repositório, de hashes SHA-256.
6. **Tire o dado da origem.** Um HTML de `testdata/` sai de um app de `labs/`: se o dado está no app, mude o
   app e salve a página de novo. Se ele sair só do HTML, volta na próxima vez que alguém salvar a página. Se o dado está
   na página de uma versão, em `docs/releases`, tire-o dela, porque o texto da versão final repete linhas dos
   pré-lançamentos. Depois do merge, repita a busca do passo 3.
7. **Publique outra versão** ([como fechar e publicar](../releases/README.md#fechar-uma-versão)). O número da apagada
   não se usa de novo. O changelog diz que ela foi retirada e qual usar. Se o histórico não foi limpo, não diga o
   motivo: comparar as duas versões mostra o dado. Feche o relato sem publicá-lo.

Não dá para apagar o que alguém já baixou, um fork ou a cópia de outro site.

### Avisar a pessoa, a autoridade ou o cliente

A LGPD manda o controlador, que é quem decide sobre o uso do dado, avisar a pessoa e a autoridade de um incidente de
segurança que possa trazer risco ou dano relevante a ela. A ANPD dá três dias úteis, e a página dela não diz de quando
eles contam ([aspectos legais](../legal.md#lgpd-lei-137092018)). O projeto não concluiu quando um dado que entrou no
repositório é um incidente desses. Se o dado identifica alguém, quem mantém procura um advogado no dia em que souber.

Se o dado é de um cliente, quem o trouxe avisa o cliente, porque é quem o conhece. Esse aviso vale mesmo quando o dado
não é pessoal, como um domínio, uma rota ou um achado sem o valor.

Os avisos vão por um canal particular. Eles precisam dizer que dado é, e a regra de não escrevê-lo vale para o que é
público.

## Checklist do PR

- [ ] Nenhum nome, domínio, IP ou rota de um sistema real
- [ ] Nenhum dado pessoal, nem em exemplo ou teste
- [ ] Nenhum arquivo HAR, nem o de um app de `labs/`, com qualquer nome
- [ ] Nenhuma saída do `hydraleak` nem HTML de um site real, inteiro ou em parte, também em captura de tela
- [ ] Nenhum nome de chave, regra ou caso de teste cuja única origem seja um teste real
- [ ] Todo HTML novo em `testdata/` saiu de um app de `labs/` que está no repositório
- [ ] Fonte nova registrada em [`framework-sources.md`](../framework-sources.md)
- [ ] O texto do PR e dos commits também não cita cliente algum
