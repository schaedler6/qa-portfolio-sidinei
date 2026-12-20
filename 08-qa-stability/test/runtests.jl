using Test
using QAStability

runof(s) = readrun(IOBuffer(s))
rowof(xs...) = only(summarize([runof("a\t$x") for x in xs]))

@testset "QA Stability" begin
    @testset "Leitura e validação" begin
        @test runof("\ufeffação\tPASS\r\n\r\n")["ação"] == :PASS
        for s in ("", "\n", "a PASS", "a\tOK", "\tFAIL", " a\tPASS",
                  "a\tPASS\textra", "a\tPASS\na\tFAIL")
            @test_throws ArgumentError runof(s)
        end
        @test_throws ArgumentError summarize([runof("a\tPASS")])
    end

    @testset "Histórico e cobertura" begin
        @test rowof("PASS", "PASS").category == "APROVADO"
        @test rowof("FAIL", "FAIL").category == "FALHA CONSTANTE"
        @test rowof("FAIL", "PASS").category == "RECUPERAÇÃO"
        @test rowof("PASS", "FAIL").category == "REGRESSÃO"
        @test rowof("SKIP", "SKIP").category == "INSUFICIENTE"
        r = rowof("PASS", "SKIP", "FAIL", "PASS")
        @test r.category == "OSCILANTE"
        @test (r.n, r.failures, r.flips, r.skipped) == (3, 1, 2, 1)
        rows = summarize([runof("b\tPASS\na\tPASS"), runof("b\tSKIP")])
        @test first(rows).id == "a"
        @test first(rows).latest == :ABSENT
        @test first(rows).absent == 1
        @test last(rows).skipped == 1
    end

    @testset "Linha de comando" begin
        paths = [joinpath(@__DIR__, "..", "examples", "0$i.tsv") for i in 1:3]
        out = IOBuffer()
        @test QAStability.main(paths, out) == 0
        result = String(take!(out))
        @test occursin("API-001\tOSCILANTE\t1/3\t33.3%", result)
        @test occursin("PAGAMENTO\tINSUFICIENTE\t0/0\tN/D", result)
        @test QAStability.main(["--check"; paths], devnull) == 1
        @test QAStability.main(["--help"], devnull) == 0
        @test QAStability.main(String[], devnull, devnull) == 2
        @test QAStability.main([paths[1], "missing.tsv"], devnull, devnull) == 2
        mktempdir() do dir
            p = joinpath(dir, "clean.tsv")
            write(p, "a\tPASS\n")
            @test QAStability.main(["--check", p, p], devnull) == 0
            write(p, "bad")
            @test QAStability.main([paths[1], p], devnull, devnull) == 2
        end
    end
end
