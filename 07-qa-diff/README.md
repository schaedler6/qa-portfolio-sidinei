# qa-diff

Comparador de resultados de testes para terminal e integração contínua. Escrito em Rust com a biblioteca padrão, sem dependências externas. Funciona localmente, sem enviar os relatórios para outros serviços.

Imagine que ontem quatro testes rodaram e um falhou. Hoje também há quatro testes e uma falha. Os totais parecem iguais, mas o teste que falhou mudou, outro deixou de rodar e um terceiro sumiu da suíte. O `qa-diff` compara os identificadores para mostrar essas diferenças.

## Experimente

Com Rust estável e Cargo instalados, execute a partir desta pasta.

```sh
cargo test --locked --offline
cargo run --locked --offline -- examples/antes.tsv examples/depois.tsv
```

Os arquivos de exemplo usam dados simulados. O segundo comando encerra com código **1** de propósito. O relatório mostra o motivo.

```text
[REGRESSÃO] API-001 | PASS -> FAIL
[CORRIGIDO] API-002 | FAIL -> PASS
[IGNORADO] LOGIN-001 | PASS -> SKIP
[REMOVIDO] WEB-001 | PASS -> ausente
[NOVO] WEB-002 | ausente -> PASS
Casos: 4 -> 4 | Alertas: 3 | Falhas atuais: 1
```

## Use com a sua suíte

Exporte dois arquivos TSV em UTF-8, sem cabeçalho. Cada linha contém um identificador e um resultado, separados por uma tabulação real. Veja [antes.tsv](examples/antes.tsv) e [depois.tsv](examples/depois.tsv).

- Use o mesmo identificador nas duas execuções. Maiúsculas e minúsculas fazem diferença.
- Use `PASS`, `FAIL` ou `SKIP`. Linhas em branco são ignoradas.
- IDs vazios, repetidos, com espaços nas extremidades ou caracteres de controle são rejeitados. Arquivos vazios e colunas extras também geram erro.
- Os dois relatórios ficam em memória. A ordem das linhas pode mudar. A saída é ordenada por ID.

```sh
cargo build --release --offline --locked
./target/release/qa-diff examples/antes.tsv examples/antes.tsv
./target/release/qa-diff examples/antes.tsv examples/antes.tsv --strict
```

No PowerShell, execute `.\target\release\qa-diff.exe` com os mesmos argumentos. Consulte `$LASTEXITCODE` após cada execução.

## Critérios de aprovação

| Código | Significado |
| --- | --- |
| 0 | Nenhum alerta. Uma falha persistente é mostrada e tolerada no modo padrão. |
| 1 | Há uma falha nova, um teste removido ou um teste que passou a ser ignorado. Com `--strict`, qualquer falha atual também bloqueia a execução. |
| 2 | Argumentos inválidos, arquivo inacessível ou dados inválidos. O diagnóstico vai para a saída de erro. |

Um teste novo com `SKIP` é informado sem alerta. Um teste que continua com `SKIP` ou `PASS` não aparece individualmente. Uma troca de nome conta como remoção e inclusão. O programa não interpreta diretamente relatórios JUnit XML ou JSON.

## Estrutura

- [Biblioteca](src/lib.rs) para leitura, validação e comparação dos dados.
- [Executável](src/main.rs) para argumentos, relatório e códigos de saída.
- [Testes de integração](tests/cli.rs) para validar o comportamento do binário.
- [GitHub Actions](../.github/workflows/qa-diff.yml) para testes, Clippy e compilação em modo release.

[Portfólio de QA de Sidinei Schaedler](https://sid.dev.br/#qa)

[Como comparar execuções de testes com Rust e Julia](https://sid.dev.br/artigos/testes-de-regressao-rust-julia/)
