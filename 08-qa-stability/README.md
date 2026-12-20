# QA Stability · Julia

Um teste passou na primeira e na última execução. Entre elas, falhou. Se você comparar apenas as pontas, a falha desaparece do relatório. O QA Stability lê a sequência inteira, conta as trocas entre aprovação e falha e destaca os casos que merecem investigação.

O projeto usa Julia a partir da versão 1.10 e somente a biblioteca padrão. Lê os mesmos arquivos TSV do [QA Diff em Rust](../07-qa-diff). Os dados dos exemplos são simulados.

## Primeira execução

Abra o terminal na pasta `08-qa-stability`. Com Julia instalada, rode o comando abaixo.

```sh
julia --project=. bin/qa-stability.jl examples/01.tsv examples/02.tsv examples/03.tsv
```

O resultado é uma tabela TSV. Para guardar o relatório, acrescente `> relatorio.tsv` ao comando. Veja como interpretar os exemplos.

| Caso | Histórico | Classificação | Taxa de falha |
|---|---|---|---:|
| API-001 | PASS → FAIL → PASS | OSCILANTE | 33,3% |
| BUSCA | FAIL → FAIL → PASS | RECUPERAÇÃO | 66,7% |
| LOGIN | PASS → PASS → FAIL | REGRESSÃO | 33,3% |
| PAGAMENTO | SKIP → SKIP → SKIP | INSUFICIENTE | N/D |
| PERFIL | PASS → SKIP → ausente | INSUFICIENTE | 0,0% |

API-001 e LOGIN têm a mesma taxa de falha. No primeiro caso, investigue por que o teste voltou a passar. No segundo, comece pelas mudanças que precederam a última execução. Uma oscilação isolada não comprova que o teste seja instável. Confira se a revisão do código, o ambiente e os dados de entrada eram equivalentes.

## Formato e cálculo

- Passe pelo menos dois arquivos em ordem cronológica, do mais antigo para o mais recente. O programa respeita a ordem dos argumentos.
- Use UTF-8 sem cabeçalho, com um identificador e um resultado por linha separados por tabulação. Veja [um arquivo de exemplo](examples/01.tsv). IDs diferenciam maiúsculas e minúsculas.
- `PASS` e `FAIL` entram no denominador da taxa. `SKIP` indica um teste explicitamente ignorado. `ABSENT` na saída indica que aquele ID não apareceu no arquivo. Ambos ficam fora da taxa e da contagem de trocas.
- Só uma execução válida ou nenhuma produz a classificação INSUFICIENTE. Se houver pelo menos duas, uma sequência uniforme recebe APROVADO ou FALHA CONSTANTE. Uma troca indica regressão ou recuperação. Duas ou mais indicam oscilação.
- O relatório prioriza mais trocas, depois mais falhas e por último a ordem alfabética do ID. Arquivos vazios, IDs repetidos e resultados inesperados geram erro.
- O histórico fica em memória. Use uma janela de execuções comparáveis. Um caso retirado de propósito também aparece como ausente.

## Validação no pipeline

```sh
julia --project=. bin/qa-stability.jl --check examples/01.tsv examples/02.tsv examples/03.tsv
```

| Código de saída | Significado |
|---|---|
| 0 | Relatório gerado. Com `--check`, todos os testes passaram na última execução e nenhum oscilou. |
| 1 | Com `--check`, houve oscilação no histórico ou algum teste falhou, foi ignorado ou ficou ausente na última execução. O exemplo acima retorna esse código de propósito. |
| 2 | Argumentos inválidos, erro de leitura ou problema no formato de entrada. |

O modo de relatório não bloqueia o pipeline por falhas dos testes analisados. O modo de validação aceita um caso novo que passou mesmo que ainda não haja histórico suficiente.

## Testes e integração

```sh
julia --project=. test/runtests.jl
julia --project=. bin/qa-stability.jl ../07-qa-diff/examples/antes.tsv ../07-qa-diff/examples/depois.tsv
```

O [fluxo do GitHub Actions](../.github/workflows/qa-stability.yml) executa os testes, lê os exemplos do projeto Rust e verifica o código de saída e a taxa do caso API-001. O processamento é local. A instalação inicial de Julia no executor do GitHub requer conexão.

[Código da análise](src/QAStability.jl) · [Testes](test/runtests.jl) · [Portfólio de Sidinei Schaedler](https://sid.dev.br/#qa)

[Como comparar execuções de testes com Rust e Julia](https://sid.dev.br/artigos/testes-de-regressao-rust-julia/)
