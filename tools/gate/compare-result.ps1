# Exige uma confirmação por tema da página, inclusive quando o processo saiu com zero.
function Test-NumberOutput([int]$ExitCode, [string[]]$Lines, [string]$Page) {
    if ($ExitCode -ne 0) { return $false }
    foreach ($theme in 'dark', 'light') {
        $pattern = '^ok\s+números ' + [regex]::Escape($Page) + ' \(' + $theme + '\):'
        if (@($Lines | Where-Object { $_ -match $pattern }).Count -ne 1) { return $false }
    }
    return $true
}
