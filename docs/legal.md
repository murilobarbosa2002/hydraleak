# Aspectos legais e éticos

Este documento diz em que condições o `hydraleak` pode ser usado, o que a lei diz sobre os dados que ele mostra e o que o projeto distribui. É a leitura do projeto, e não um parecer jurídico. Nenhum advogado foi consultado.

O programa examina páginas salvas e navegações gravadas pelo navegador num arquivo HAR, e ainda não baixa nenhuma página. O que está abaixo sobre requisições e páginas baixadas descreve o que está planejado.

## Uso permitido

**Só em sistema próprio ou com autorização por escrito.** Uma página pública não é uma autorização: o fato de qualquer navegador abrir a URL não diz que o dono aceita um teste nela.

- **A autorização é de quem roda.** O programa não confere se ela existe nem o que ela cobre. Antes de começar, confira se a autorização inclui cada endereço da entrada, as contas usadas e o que fazer com um dado pessoal que aparecer.
- **Numa navegação gravada, a autorização precisa cobrir cada site do arquivo.** Um arquivo HAR traz as respostas de todos os que a aba abriu, como o de um pagamento, e o `--har` examina as de todos: nenhuma opção escolhe um site só. Grave só o que a autorização cobre.
- **O `hydraleak` só requisita as URLs que recebe,** sem crawling e sem varredura em massa ([ADR-0016](adr/0016-hydraleak-only-requests-the-urls-it-receives.md)). Isso limita o alcance e não substitui a autorização. Com `--html` e com `--har`, ele não requisita nada: nenhum endereço do arquivo vira requisição ([ADR-0022](adr/0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#o-arquivo)).
- **Achar não autoriza a usar.** Uma senha, um token ou uma conta que apareça na página ou numa resposta gravada não é usado para entrar no sistema, a não ser que a autorização diga isso.
- **O achado é contado a quem é dono do sistema,** pelo canal combinado, e não em público. As issues deste repositório são públicas e não servem para isso ([privacidade](contributing/privacy.md#a-saída-da-ferramenta-e-o-html-salvo)).

O aviso para quem usa está no [README](../README.md).

## O que o projeto não faz

- Não guarda, não recebe e não envia nada do que a ferramenta acha: ela roda na máquina de quem testa, e o plano não tem telemetria nem serviço próprio.
- Não distribui dado de site real. O HTML de teste sai dos apps de `labs/`, com dados fictícios ([extratores e regras](contributing/extractors-and-rules.md#o-que-nunca-entra)).
- Não usa dado vazado (senhas, e-mails, listas de usuários) para escrever nem para testar uma regra.

## LGPD (Lei 13.709/2018)

Fonte: a [versão compilada do Planalto](https://www.planalto.gov.br/ccivil_03/_ato2015-2018/2018/lei/L13709compilado.htm) e o [texto atualizado da Câmara](https://www2.camara.leg.br/legin/fed/lei/2018/lei-13709-14-agosto-2018-787077-normaatualizada-pl.html), lidos em 2026-12-27. A lei mais recente que o texto da Câmara cita é a 15.352/2026. As conclusões são do projeto, não de um parecer jurídico.

- **Dado pessoal** é a informação relacionada a pessoa natural identificada ou identificável (art. 5º, I). **Dado anonimizado** é o relativo a titular que não pode ser identificado com meios técnicos razoáveis disponíveis no momento do tratamento (art. 5º, III e XI).
- **Tratamento** é toda operação realizada com dados pessoais. A lista da lei inclui coleta, acesso, reprodução, transmissão, armazenamento e extração (art. 5º, X).
- O art. 12 diz que dado anonimizado não é considerado dado pessoal para os fins da lei, salvo se a anonimização for revertida só com meios próprios ou puder ser revertida com esforços razoáveis. O §1º manda avaliar a razoabilidade por fatores objetivos, como custo e tempo.
- O art. 7º lista as hipóteses em que o tratamento é permitido. Três parágrafos importam aqui. O §3º exige considerar a finalidade, a boa-fé e o interesse público que justificaram a disponibilização de dados de acesso público. O §4º dispensa o consentimento para dados manifestamente tornados públicos pelo titular, resguardados os direitos e os princípios da lei. O §7º, incluído em 2019, aceita outra finalidade para os dados dos §§3º e 4º, com propósitos legítimos e específicos, se forem preservados os direitos do titular e os fundamentos e princípios da lei.
- O art. 48 manda o controlador comunicar à autoridade nacional e ao titular um incidente de segurança que possa trazer risco ou dano relevante a ele, num prazo razoável, definido pela autoridade. A [ANPD](https://www.gov.br/anpd/pt-br/canais_atendimento/agente-de-tratamento/comunicado-de-incidente-de-seguranca-cis) dá três dias úteis, pela Resolução CD/ANPD nº 15/2024, salvo prazo de lei específica, e só exige o aviso quando o incidente foi confirmado, envolve dado pessoal sujeito à lei e pode causar esse risco ou dano. A página foi lida em 2026-12-27. O texto da resolução não foi lido.

### As páginas baixadas e os achados

1. **Quem roda o `hydraleak` contra uma página ou uma navegação gravada com dado de pessoas trata esses dados,** na própria máquina: a ferramenta baixa a página, ou lê o arquivo que já foi salvo, examina os dados e aponta onde está um CPF ou um e-mail. A finalidade, a autorização e a guarda são de quem testa.
2. **Um dado exposto por engano num payload ou numa resposta não foi tornado público pelo titular.** Quem o pôs ali foi o site. Por isso o projeto não conta com a dispensa do art. 7º, §4º, para esse dado, e não concluiu qual hipótese do art. 7º vale para cada teste: isso depende do contrato e do caso.
3. **O achado sem o valor ainda pede cuidado.** A saída diz o arquivo (e, no plano, a URL), o framework, o caminho da chave, a regra e a severidade, e só traz o valor achado com a opção `--show-values`. Com ela, o resultado é uma cópia do dado, e vale para ele o que o item 4 diz da página inteira. Com `--har`, ela diz também o método, o endereço e a posição de cada resposta. Do endereço, só saem o host e o que parece rota, e um nome que parece palavra, como `ana.exemplo`, ainda passa. O formato `wlbr`, que ainda não tem código, vai trazer só rotas e nomes de campo. O programa troca o nome de chave que reconhece como um dado, e não reconhece todos. A URL, a rota e o caminho da chave podem conter, eles mesmos, um dado de uma pessoa, e apontam onde ler o resto.
4. **A página inteira traz mais que o achado.** Quem a guarda fica com todos os dados dela, inclusive os que nenhuma regra apontou. Guarde só o que o relatório do teste precisa, e apague o resto no prazo combinado com o dono do sistema.
5. **Um arquivo HAR traz mais que a página.** Ele leva todas as respostas da navegação, de todos os sites que a aba abriu, e pode levar os cookies e a senha digitada no login. Quem o recebe pode entrar na conta de quem gravou: não o envie a ninguém, e apague-o no mesmo prazo.
6. **Tirar o nome não basta para publicar.** O projeto trata um achado, um HTML ou um HAR de site real como dado de terceiro mesmo depois de anonimizado, porque a estrutura da página ou da resposta e os nomes das chaves podem dizer de que sistema ele veio, e a anonimização pode ser revertida. Essa regra é do projeto, mais dura que o art. 12.
7. **O aviso do art. 48 sobre o site testado** é do controlador dos dados, que é quem decide sobre eles (art. 5º, VI). Quem testa conta o achado ao dono do sistema, para ele avaliar. O projeto não concluiu se um dado exposto num payload ou numa resposta é sempre um incidente do art. 48.
8. **Um dado real que entre neste repositório** segue outro caminho, que está em [privacidade](contributing/privacy.md#avisar-a-pessoa-a-autoridade-ou-o-cliente). O projeto não concluiu se quem o mantém é o controlador desse dado.

## Licença do projeto

Tudo neste repositório está sob a licença MIT: o código, as regras, os apps de `labs/` e a documentação. O texto está em [`LICENSE`](../LICENSE). Não há arquivo de terceiros no repositório.

**As fontes consultadas** para saber onde cada framework põe os dados estão em [`framework-sources.md`](framework-sources.md). Delas saem fatos, como o nome de uma tag ou de um campo, e nenhum trecho de texto ou de código.

**Antes de guardar um HTML em `testdata/`,** veja se a página que o framework gera leva dentro algum código dele. Se levar, é preciso ver a licença desse código e o aviso que ela pede. As páginas do Inertia, do Livewire e do Next.js não levam: só trazem o HTML do lab, os atributos e as marcas de cada framework, o endereço dos scripts e o JSON com os dados dele. As do Nuxt trazem também a linha que atribui a configuração pública a `window.__NUXT__` e, na 4, o mapa de importação, com o endereço de um script: nenhuma biblioteca vai junto. O lab do Livewire desliga o `inject_assets` por isso: por padrão, ele põe o CSS dele no HTML. O lab do Next.js usa `next build --webpack` por isso: o compilador padrão da 16 põe código do framework no HTML. Os pacotes que um lab usa são baixados na máquina de quem o roda, e não estão no repositório. O arquivo que trava as versões de cada um está. O do Composer, `composer-*.lock`, traz os dados públicos dos pacotes, inclusive o nome e o e-mail que os autores publicaram no Packagist. O do npm, `package-lock*.json`, não traz o nome nem o e-mail dos autores, mas o link de patrocínio de alguns pacotes leva à página de uma pessoa, no GitHub, no Patreon, no PayPal ou num site próprio.

## Código de terceiros no programa

Nenhuma versão foi publicada, e por isso nenhum pacote foi distribuído. O que está abaixo vale a partir do primeiro.

O programa vai levar dentro o código das bibliotecas que usa, sob as licenças que o `deny.toml` aceita (hoje MIT, Apache-2.0 e Unicode-3.0), a biblioteca padrão do Rust e, no Linux, a biblioteca de C musl. No Windows, ele vai levar partes do MinGW-w64 e do GCC. As licenças permissivas, a da musl e as do MinGW-w64 pedem que o aviso acompanhe a cópia: os textos vão na pasta `licenses/` de cada pacote. A publicação para se uma biblioteca não traz nenhum arquivo de licença, ou se falta o aviso do Rust, da musl, do MinGW-w64 ou do GCC. Se uma biblioteca pede dois textos e só traz um, o script não percebe. A parte do GCC é GPL-3.0 com uma [exceção](https://www.gnu.org/licenses/gcc-exception-3.1.html) que permite distribuir o programa sob outra licença, se todo o código dele foi compilado com o GCC, sozinho ou com programas compatíveis com a GPL, ou sem nada baseado no GCC. Pela leitura que o `wordlists-pt-br` fez para o mesmo workflow, é o caso: o `rustc` compila o código Rust com o LLVM, nenhuma dependência de hoje compila código em C, e as partes do MinGW-w64 e do GCC vêm do [`mingw-builds`](https://github.com/niXman/mingw-builds), que as compila com o GCC. Os dois textos também vão na pasta.

**O pacote de Windows não vai levar a biblioteca de C da Microsoft.** Os [termos do Visual Studio 2026 Enterprise e Professional](https://visualstudio.microsoft.com/vs2026-ga-pro-enterprise/), a versão que o GitHub usa, permitem distribuir o que está numa lista, e exigem que quem distribui e quem recebe aceitem termos que protejam esse código tanto quanto o contrato da Microsoft. A [lista](https://learn.microsoft.com/en-us/visualstudio/releases/2026/redistribution) não cita a biblioteca embutida num programa. Por isso o `wordlists-pt-br` deixou de usá-la, depois de ler os dois textos em 2026-12-27, e o `hydraleak` já nasce com o MinGW-w64, num alvo que o Rust descreve como [livre das implicações de licença](https://doc.rust-lang.org/rustc/platform-support/windows-gnu.html) do compilador da Microsoft. O porquê de cada escolha está no [ADR-0015](adr/0015-a-signed-tag-publishes-the-version-with-hashes-and-an-attestation.md). Esta é uma leitura das licenças, não um parecer jurídico.
