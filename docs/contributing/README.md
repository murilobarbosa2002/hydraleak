# Convenções de código

Leia a página da área que você vai mudar, antes de mudá-la. O [`CONTRIBUTING.md`](../../CONTRIBUTING.md) traz o resumo
para quem chega, e o registro de cada mudança fica em [`docs/releases`](../releases/README.md).

| Página | O que ela define |
| --- | --- |
| [Montar a máquina](setup.md) | O que instalar, como rodar os mesmos comandos do CI e o que não rodar |
| [Issues, branches e pull requests](issues-branches-and-pull-requests.md) | O caminho de uma mudança, os nomes, as exceções e o que confere cada regra |
| [Commits](commits.md) | Cabeçalho, corpo, tipos e o que recusa uma mensagem |
| [Escrita](writing.md) | Como escrever páginas, ADRs, issues e commits, o que cortar e como revisar um texto |
| [Documentação em dia](documentation.md) | Que texto acompanha cada mudança, como uma seção muda de situação e quando cada texto é relido |
| [Arquitetura](architecture.md) | Que arquivo abrir para cada mudança, o que é regra e o que é programa, onde entra o código novo |
| [Estilo de código](code-style.md) | Nomes, quando usar `enum` ou constante, tipos, funções, erros e a regra de não ter comentários |
| [Princípios de desenho](design-principles.md) | Regra da dependência, núcleo puro, SOLID e código limpo, com exemplos daqui e quando não aplicar |
| [Design patterns](design-patterns.md) | Padrões por problema, os clássicos e o que viram em Rust, e quando não usar |
| [Testes](testing.md) | O que testar, em que nível, como saber se um teste vale a pena e como refatorar com segurança |
| [Segurança](security.md) | Em quem confiar, comandos, caminhos, rede, segredos e dependências |
| [Extratores e regras](extractors-and-rules.md) | Como entra um framework, como entra uma regra, os testes de cada um e o que nunca entra |
| [Privacidade](privacy.md) | O que a ferramenta acha, o HTML salvo, o arquivo HAR, dado pessoal e de cliente, e o que fazer se vazar |
| [CI](ci.md) | O que cada job roda, o equivalente local e as armadilhas conhecidas |

O porquê das escolhas maiores está nos [ADRs](../adr/README.md).

Estas páginas são para código novo e para o código que uma mudança toca. Não são motivo para reescrever o que ninguém
pediu para mudar. O que fazer quando a sua mudança deixa uma delas errada, ou quando ela já estava, está em
[documentação em dia](documentation.md).

Uma regra que muda aqui pode estar repetida no `CONTRIBUTING.md`, no `CLAUDE.md`, num ADR, em `.claude` ou em `.github`.
Procure-a com `git grep` e corrija tudo no mesmo trabalho: nada confere isso sozinho.
