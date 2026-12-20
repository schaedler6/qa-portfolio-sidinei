# QA Portfolio — Sidinei Schaedler

Portfólio de estudos e práticas em **Quality Assurance**, testes de software, automação e segurança defensiva.

## Posicionamento profissional

**QA Júnior em formação | Testes Manuais e de API | Automação com Python e PowerShell | ADS Feevale**

## Objetivo

Este repositório reúne projetos acadêmicos, autorais e de estudo voltados à prática de qualidade de software. O conteúdo foi organizado para demonstrar raciocínio de teste, documentação, evidências e capacidade de análise.

## Estrutura do portfólio

- [`01-testes-manuais`](./01-testes-manuais) — cenários, casos de teste, checklists, regressão e evidências.
- [`02-bug-reports`](./02-bug-reports) — documentação de defeitos com ambiente, reprodução, resultado esperado, resultado obtido e severidade.
- [`03-testes-api`](./03-testes-api) — validação de endpoints, status codes, JSON, autenticação e tratamento de erros.
- [`04-automacao-qa`](./04-automacao-qa) — scripts em Python e PowerShell para apoio à execução, organização e validação de testes.
- [`05-visual-qa`](./05-visual-qa) — responsividade, usabilidade, acessibilidade, interface e padronização visual.
- [`06-qa-seguranca-defensiva`](./06-qa-seguranca-defensiva) — HTTPS, autenticação, permissões, logs, exposição de dados e boas práticas defensivas.
- [`07-qa-diff`](./07-qa-diff) — ferramenta de linha de comando em Rust puro para comparar execuções de testes, identificar regressões e sinalizar perda de cobertura.
- [`08-qa-stability`](./08-qa-stability) — análise de séries de resultados em Julia para identificar oscilações, regressões e lacunas de cobertura nos mesmos arquivos TSV do QA Diff.

## Como combinar Rust e Julia

O QA Diff compara duas execuções. O QA Stability acompanha o histórico e identifica oscilações. Para reproduzir o exemplo, execute os comandos abaixo na raiz deste repositório com Rust e Julia instalados.

```sh
cargo run --offline --locked --manifest-path 07-qa-diff/Cargo.toml -- 08-qa-stability/examples/01.tsv 08-qa-stability/examples/02.tsv
julia --project=08-qa-stability 08-qa-stability/bin/qa-stability.jl 08-qa-stability/examples/01.tsv 08-qa-stability/examples/02.tsv 08-qa-stability/examples/03.tsv
```

O primeiro comando retorna `1` de propósito. O caso `API-001` passou a falhar. O segundo comando inclui a terceira execução e mostra que o mesmo teste voltou a passar.

[Como comparar execuções de testes com Rust e Julia](https://sid.dev.br/artigos/testes-de-regressao-rust-julia/)

## Competências demonstradas

- Planejamento e execução de testes manuais
- Elaboração de cenários e casos de teste
- Registro de bugs com evidências
- Testes funcionais e de regressão
- Testes de API e validação de respostas
- Automação de rotinas de apoio ao QA
- Visual QA e acessibilidade
- Análise de regressões em Rust e estabilidade de testes em Julia
- Organização de documentação técnica com Git e GitHub

## Sobre mim

Sou estudante de **Análise e Desenvolvimento de Sistemas na Universidade Feevale** e estou direcionando minha carreira para Quality Assurance. Busco oportunidade como **QA Júnior**, estágio em tecnologia ou suporte técnico com foco em qualidade.

## Links

- Portfólio: https://sid.dev.br
- Perfil GitHub: https://github.com/schaedler6
- LinkedIn: https://www.linkedin.com/in/sidschaedler/
- E-mail: schaedler6@msn.com
