# Peças comuns dos portões de comportamento (`tools/gate/gate.ps1` aqui e
# `scripts/frontend/gate.ps1` no Zapzap): cópia do executável, roteiros em
# paralelo com o ambiente de cada processo, a lista de roteiros, o hash do código
# e o carimbo da última aprovação. Carregue com `. tools/gate/lib.ps1`.

# Copia o executável para uma pasta própria do portão, com o hash no nome: o
# portão roda o binário copiado, e compilar de novo durante a rodada não
# troca o que está sendo testado.
function Copy-GateExe([string]$Exe, [string]$Dir) {
    New-Item -ItemType Directory -Force $Dir | Out-Null
    $hash = (Get-FileHash $Exe -Algorithm SHA256).Hash
    $name = [IO.Path]::GetFileNameWithoutExtension($Exe)
    $dst = Join-Path $Dir ('{0}-{1}.exe' -f $name, $hash.Substring(0, 12))
    if (-not (Test-Path $dst)) { Copy-Item $Exe $dst -Force }
    # Só as últimas quatro cópias ficam.
    Get-ChildItem $Dir -Filter "$name-*.exe" | Sort-Object LastWriteTime -Descending | Select-Object -Skip 4 |
        ForEach-Object { Remove-Item $_.FullName -Force -ErrorAction SilentlyContinue }
    @{ Path = $dst; Hash = $hash }
}

# Um programa em segundo plano com a saída guardada (as pistas do portão
# completo rodam juntas): `Start-GateJob` abre e `Wait-GateJob` espera e devolve
# as linhas, o código de saída e os segundos.
function Start-GateJob([string]$File, [string[]]$Arguments, $Environment = @{}, [string]$WorkDir = '') {
    $psi = [Diagnostics.ProcessStartInfo]::new($File)
    $psi.UseShellExecute = $false
    $psi.CreateNoWindow = $true
    if ($WorkDir) { $psi.WorkingDirectory = $WorkDir }
    $psi.RedirectStandardOutput = $true
    $psi.RedirectStandardError = $true
    $psi.StandardOutputEncoding = [Text.Encoding]::UTF8
    $psi.StandardErrorEncoding = [Text.Encoding]::UTF8
    foreach ($a in $Arguments) { $psi.ArgumentList.Add($a) }
    foreach ($k in $Environment.Keys) { $psi.Environment[$k] = [string]$Environment[$k] }
    $p = [Diagnostics.Process]::Start($psi)
    @{ Process = $p; Started = Get-Date; Out = $p.StandardOutput.ReadToEndAsync(); Err = $p.StandardError.ReadToEndAsync() }
}
function Wait-GateJob($Job, [int]$Minutes = 15) {
    if (-not $Job.Process.WaitForExit($Minutes * 60000)) {
        $Job.Process.Kill($true)
        throw "um programa do portão não terminou em $Minutes min"
    }
    $text = $Job.Out.Result + "`n" + $Job.Err.Result
    @{
        Lines = @($text -split "`r?`n" | Where-Object { $_ })
        Code = $Job.Process.ExitCode
        Seconds = [math]::Round(($Job.Process.ExitTime - $Job.Started).TotalSeconds, 0)
    }
}

# Roda os roteiros: até $Jobs ao mesmo tempo, os que medem animação
# (`Serial`) sozinhos, depois dos outros. Cada um é um processo com o próprio
# ambiente (`Env`) e a saída guardada em $Logs. Devolve, por nome, as linhas
# da saída, se estourou o prazo e quantos segundos levou.
function Invoke-GateRuns($Runs, [string]$Exe, [string]$WorkDir, [string]$Logs, [int]$Jobs = 4, [int]$TimeoutSeconds = 120) {
    New-Item -ItemType Directory -Force $Logs | Out-Null
    $queue = [Collections.Generic.List[object]]::new()
    $Runs | Where-Object { -not $_.Serial } | ForEach-Object { $queue.Add($_) }
    $Runs | Where-Object { $_.Serial } | ForEach-Object { $queue.Add($_) }
    $active = [Collections.Generic.List[object]]::new()
    $results = @{}
    while ($queue.Count -gt 0 -or $active.Count -gt 0) {
        while ($queue.Count -gt 0) {
            $next = $queue[0]
            $serialRunning = @($active | Where-Object { $_.Run.Serial }).Count -gt 0
            $canStart = if ($next.Serial) { $active.Count -eq 0 } else { -not $serialRunning -and $active.Count -lt $Jobs }
            if (-not $canStart) { break }
            $queue.RemoveAt(0)
            $psi = [Diagnostics.ProcessStartInfo]::new($Exe)
            $psi.UseShellExecute = $false
            $psi.CreateNoWindow = $true
            $psi.WorkingDirectory = $WorkDir
            $psi.RedirectStandardOutput = $true
            $psi.RedirectStandardError = $true
            $psi.StandardOutputEncoding = [Text.Encoding]::UTF8
            $psi.StandardErrorEncoding = [Text.Encoding]::UTF8
            foreach ($k in $next.Env.Keys) { $psi.Environment[$k] = [string]$next.Env[$k] }
            $p = [Diagnostics.Process]::Start($psi)
            # A animação medida em tempo real não espera pelas comparações.
            if ($next.Priority) { try { $p.PriorityClass = $next.Priority } catch {} }
            $active.Add(@{
                Run = $next; Process = $p; Started = Get-Date
                Out = $p.StandardOutput.ReadToEndAsync(); Err = $p.StandardError.ReadToEndAsync()
            })
        }
        Start-Sleep -Milliseconds 50
        foreach ($a in @($active)) {
            $timedOut = ((Get-Date) - $a.Started).TotalSeconds -gt $TimeoutSeconds
            if (-not $a.Process.HasExited -and -not $timedOut) { continue }
            if (-not $a.Process.HasExited) { $a.Process.Kill(); $a.Process.WaitForExit(5000) | Out-Null }
            $out = $a.Out.Result; $err = $a.Err.Result
            if ($a.Process.ExitCode -ne 0) { $err += "`nFALHOU processo terminou com código $($a.Process.ExitCode)" }
            Set-Content -Path (Join-Path $Logs "$($a.Run.Name).out.txt") -Value $out -Encoding utf8
            Set-Content -Path (Join-Path $Logs "$($a.Run.Name).err.txt") -Value $err -Encoding utf8
            $results[$a.Run.Name] = @{
                Lines = @(($out + "`n" + $err) -split "`r?`n" | Where-Object { $_ })
                TimedOut = $timedOut
                Seconds = [math]::Round(((Get-Date) - $a.Started).TotalSeconds, 1)
            }
            [void]$active.Remove($a)
        }
    }
    $results
}

# O hash do código que o portão testa: o conteúdo de cada arquivo do Git
# (rastreado ou novo, fora do .gitignore) sob $Root, menos os que não mudam o
# que o portão vê (`$Exclude`, expressões regulares sobre o caminho). Os
# `$Normalize` (caminho → bloco) tiram do conteúdo o que não conta (a
# dependência do coss-gpui no Zapzap, contada pelo hash dele).
function Get-GateInputsHash([string]$Root, [string[]]$Include = @('.'), [string[]]$Exclude = @(), $Normalize = @{}) {
    $files = @(git -C $Root ls-files -co --exclude-standard -- @Include) | Sort-Object -Unique
    $files = @($files | Where-Object { $f = $_; -not ($Exclude | Where-Object { $f -match $_ }) })
    $h = [Security.Cryptography.IncrementalHash]::CreateHash([Security.Cryptography.HashAlgorithmName]::SHA256)
    foreach ($f in $files) {
        $path = Join-Path $Root $f
        if (-not (Test-Path $path -PathType Leaf)) { continue }
        $h.AppendData([Text.Encoding]::UTF8.GetBytes("$f`0"))
        if ($Normalize.ContainsKey($f)) {
            $text = (Get-Content $path -Raw -Encoding utf8) -replace "`r`n", "`n"
            $h.AppendData([Text.Encoding]::UTF8.GetBytes((& $Normalize[$f] $text)))
        } else {
            $bytes = [IO.File]::ReadAllBytes($path)
            # Fim de linha não conta (o Git troca LF por CRLF ao tirar do repositório).
            if ($f -match '\.(rs|toml|lock|ps1|mjs|js|json|md|txt)$') {
                $text = [Text.Encoding]::UTF8.GetString($bytes) -replace "`r`n", "`n"
                $bytes = [Text.Encoding]::UTF8.GetBytes($text)
            }
            $h.AppendData($bytes)
        }
    }
    [Convert]::ToHexString($h.GetHashAndReset())
}

# O carimbo da última rodada completa aprovada: o hash do código, quando e o
# executável. `Test-GatePass` devolve o carimbo se o código é o mesmo.
function Save-GatePass([string]$File, [string]$InputsHash, [string]$ExeHash, [int]$Count, [double]$Seconds) {
    @{ inputs = $InputsHash; exe = $ExeHash; scenarios = $Count; seconds = $Seconds; at = (Get-Date).ToString('o') } |
        ConvertTo-Json | Set-Content -Path $File -Encoding utf8
}
function Test-GatePass([string]$File, [string]$InputsHash) {
    if (-not (Test-Path $File)) { return $null }
    $stamp = Get-Content $File -Raw | ConvertFrom-Json
    if ($stamp.inputs -eq $InputsHash) { $stamp } else { $null }
}

# Os roteiros da área mexida: `select.mjs` com os arquivos mudados e o
# mapa de dependências (`map.json`). Devolve os nomes escolhidos ou
# `$null` para "todos".
function Select-GateScenarios([string]$CossRoot, [string[]]$Changed, $Scenarios) {
    $payload = @{ changed = $Changed; scenarios = $Scenarios } | ConvertTo-Json -Depth 6 -Compress
    $out = $payload | node (Join-Path $CossRoot 'tools/gate/select.mjs') $CossRoot
    if ($LASTEXITCODE -ne 0) { throw "select.mjs falhou: $out" }
    $lines = @($out | Where-Object { $_ })
    if ($lines -contains '*ALL*') { return $null }
    $lines
}

# Arquivos mudados num repositório (em relação ao último commit, mais os
# novos), com caminhos relativos à raiz dele.
function Get-GateChanged([string]$Root) {
    $tracked = @(git -C $Root diff --name-only HEAD)
    $new = @(git -C $Root ls-files -o --exclude-standard)
    @($tracked + $new | Where-Object { $_ } | Sort-Object -Unique)
}

# A lista de roteiros de um app (`VAR=1 exe`): uma linha por roteiro com os
# campos separados por tabulação, nomeados por `$Fields`.
function Get-GateScenarioList([string]$Exe, [string]$ListVar, [string[]]$Fields) {
    $psi = [Diagnostics.ProcessStartInfo]::new($Exe)
    $psi.UseShellExecute = $false
    $psi.CreateNoWindow = $true
    $psi.RedirectStandardOutput = $true
    $psi.StandardOutputEncoding = [Text.Encoding]::UTF8
    $psi.Environment[$ListVar] = '1'
    $p = [Diagnostics.Process]::Start($psi)
    $text = $p.StandardOutput.ReadToEnd()
    $p.WaitForExit()
    if ($p.ExitCode -ne 0) { throw "Listagem de roteiros terminou com código $($p.ExitCode)" }
    $list = foreach ($line in ($text -split "`r?`n" | Where-Object { $_ })) {
        $parts = $line -split "`t"
        $item = [ordered]@{}
        for ($i = 0; $i -lt $Fields.Count; $i++) { $item[$Fields[$i]] = $parts[$i] }
        [pscustomobject]$item
    }
    if (@($list).Count -eq 0) { throw "a lista de roteiros veio vazia ($ListVar)" }
    @($list)
}

# O portão sem janela: o teste `headless_gate` do pacote (todos os roteiros,
# ou só `$Names`), que grava um registro por roteiro em `$Dir` e o resumo
# `summary.tsv`. Devolve, por nome, as linhas, se estourou o prazo e os
# segundos de verdade, como `Invoke-GateRuns`.
# Com `-TestExe` pode rodar em segundo plano: `Start-GateHeadless` abre e
# `Invoke-GateHeadless -Job` espera e lê o resultado.
function Start-GateHeadless([string]$Manifest, [string]$Dir, [int]$Jobs, [string]$TestExe) {
    if (Test-Path $Dir) { Remove-Item (Join-Path $Dir '*') -Force -ErrorAction SilentlyContinue }
    Start-GateJob $TestExe @('headless::headless_gate', '--exact', '--ignored', '--nocapture') @{ GATE_SCENARIOS = ''; GATE_JOBS = "$Jobs" } (Join-Path (Split-Path $Manifest) 'docs')
}
function Invoke-GateHeadless([string]$Manifest, [string]$Package, [string]$Dir, [string[]]$Names = @(), [int]$Jobs = 6, [string]$TestExe = '', $Job = $null) {
    if (-not $Job -and (Test-Path $Dir)) { Remove-Item (Join-Path $Dir '*') -Force -ErrorAction SilentlyContinue }
    $env:GATE_SCENARIOS = ($Names -join ',')
    $env:GATE_JOBS = "$Jobs"
    try {
        if ($Job) {
            $done = Wait-GateJob $Job
            $out = $done.Lines
            $global:LASTEXITCODE = $done.Code
        } elseif ($TestExe) {
            Push-Location (Join-Path (Split-Path $Manifest) 'docs')
            try { $out = & $TestExe headless::headless_gate --exact --ignored --nocapture 2>&1 | ForEach-Object { "$_" } }
            finally { Pop-Location }
        } else {
            $args2 = @('test', '--manifest-path', $Manifest)
            if ($Package) { $args2 += @('-p', $Package) }
            $args2 += @('headless_gate', '--', '--ignored', '--nocapture')
            $out = & cargo @args2 2>&1 | ForEach-Object { "$_" }
        }
        $code = $LASTEXITCODE
    } finally {
        Remove-Item Env:GATE_SCENARIOS, Env:GATE_JOBS -ErrorAction SilentlyContinue
    }
    $results = @{}
    $summary = Join-Path $Dir 'summary.tsv'
    # O teste reprova (código diferente de 0) quando um roteiro falha; o
    # resumo gravado é o que conta. Sem resumo, ele não rodou (compilação).
    if (-not (Test-Path $summary)) {
        $out | Where-Object { $_ -match '^error|panicked|could not compile' } | Select-Object -First 20 | ForEach-Object { Write-Output "      $_" }
        throw 'o portão sem janela não rodou (veja a compilação acima)'
    }
    foreach ($row in (Get-Content $summary | Where-Object { $_ })) {
        $f = $row -split "`t"
        if ($f.Count -ne 5 -or $results.ContainsKey($f[0])) { throw "Registro inválido ou duplicado no resumo: $row" }
        $log = Join-Path $Dir "$($f[0]).out.txt"
        $results[$f[0]] = @{
            Lines = @(Get-Content $log -Encoding utf8 -ErrorAction SilentlyContinue | Where-Object { $_ })
            TimedOut = ($f[4] -eq 'true')
            Seconds = [double]::Parse($f[1], [Globalization.CultureInfo]::InvariantCulture)
            Simulated = [double]::Parse($f[2], [Globalization.CultureInfo]::InvariantCulture)
        }
    }
    # O teste sai com erro quando um roteiro falha, e a falha está no registro
    # dele. Erro sem nenhuma falha registrada é o próprio teste que caiu.
    $explained = @($results.Values | Where-Object { $_.TimedOut -or @($_.Lines | Where-Object { $_ -match 'FALHOU|panicked' }).Count }).Count
    if ($code -ne 0 -and -not $explained) {
        $out | Select-Object -Last 15 | ForEach-Object { Write-Host "      $_" }
        throw "o portão sem janela terminou com código $code sem nenhuma falha registrada"
    }
    $results
}
