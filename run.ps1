$ErrorActionPreference = 'Stop'

$Repo = if ($env:AGOO_RIG_REPO) { $env:AGOO_RIG_REPO } else { 'agradra/agoo-rig' }
$DownloadUrl = "https://github.com/$Repo/releases/latest/download/agoo-rig.exe"
$TempExe = Join-Path $env:TEMP ("agoo-rig-" + [guid]::NewGuid().ToString('N') + ".exe")

try {
    Write-Host "Downloading agoo-rig from $DownloadUrl ..." -ForegroundColor Cyan
    Invoke-WebRequest -Uri $DownloadUrl -OutFile $TempExe -UseBasicParsing

    & $TempExe @args
    if ($LASTEXITCODE -ne 0) {
        exit $LASTEXITCODE
    }
}
finally {
    if (Test-Path -LiteralPath $TempExe) {
        Remove-Item -LiteralPath $TempExe -Force -ErrorAction SilentlyContinue
    }
}
