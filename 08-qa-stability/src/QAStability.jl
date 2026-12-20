module QAStability

export readrun, summarize, report, main

"""Read one headerless TSV run, rejecting ambiguous or duplicate rows."""
function readrun(io::IO)
    run = Dict{String,Symbol}()
    for (n, raw) in enumerate(eachline(io))
        line = n == 1 && startswith(raw, "\ufeff") ? chop(raw; head=1, tail=0) : raw
        isempty(strip(line)) && continue
        fields = split(line, '\t'; keepempty=true)
        length(fields) == 2 || throw(ArgumentError("linha $n: use ID<TAB>resultado"))
        id, value = fields
        if isempty(id) || strip(id) != id || any(iscntrl, id)
            throw(ArgumentError("linha $n: identificador inválido"))
        end
        haskey(run, id) && throw(ArgumentError("linha $n: ID repetido ($id)"))
        value in ("PASS", "FAIL", "SKIP") ||
            throw(ArgumentError("linha $n: resultado inválido para $id"))
        run[id] = Symbol(value)
    end
    isempty(run) && throw(ArgumentError("arquivo sem testes"))
    return run
end

"""Compare observed outcomes in chronological order, keeping coverage gaps separate."""
function summarize(runs)
    length(runs) >= 2 || throw(ArgumentError("informe pelo menos duas execuções"))
    ids = Set{String}()
    for run in runs
        union!(ids, keys(run))
    end
    rows = map(sort!(collect(ids))) do id
        history = [get(run, id, :ABSENT) for run in runs]
        observed = filter(x -> x in (:PASS, :FAIL), history)
        n = length(observed)
        failures = count(==(:FAIL), observed)
        flips = count(i -> observed[i] != observed[i-1], 2:n)
        category = if n < 2
            "INSUFICIENTE"
        elseif failures == 0
            "APROVADO"
        elseif failures == n
            "FALHA CONSTANTE"
        elseif flips == 1
            last(observed) == :FAIL ? "REGRESSÃO" : "RECUPERAÇÃO"
        else
            "OSCILANTE"
        end
        (; id, category, n, failures, flips, skipped=count(==(:SKIP), history),
           absent=count(==(:ABSENT), history), latest=last(history))
    end
    return sort!(rows; by=r -> (-r.flips, -r.failures, r.id))
end

function report(io::IO, rows)
    println(io, "ID\tCLASSIFICAÇÃO\tFALHAS/EXECUTADOS\tTAXA\tTROCAS\tSKIP\tAUSÊNCIAS\tÚLTIMO")
    for r in rows
        rate = r.n == 0 ? "N/D" : string(round(100 * r.failures / r.n; digits=1), "%")
        println(io, join((r.id, r.category, "$(r.failures)/$(r.n)", rate,
                          r.flips, r.skipped, r.absent, r.latest), '\t'))
    end
end

function main(args, out=stdout, err=stderr)
    usage = "Uso: julia --project=. bin/qa-stability.jl [--check] antes.tsv depois.tsv [outras.tsv ...]"
    if args == ["--help"]
        println(out, usage)
        return 0
    end
    check = !isempty(args) && first(args) == "--check"
    files = check ? args[2:end] : args
    if length(files) < 2 || any(f -> startswith(f, "--"), files)
        println(err, usage)
        return 2
    end
    runs = Dict{String,Symbol}[]
    for path in files
        try
            push!(runs, open(readrun, path))
        catch e
            e isa InterruptException && rethrow()
            println(err, path, ": ", sprint(showerror, e))
            return 2
        end
    end
    rows = summarize(runs)
    report(out, rows)
    risk = any(r -> r.flips >= 2 || r.latest != :PASS, rows)
    return check && risk ? 1 : 0
end

end
