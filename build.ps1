# Builds the plugin and puts the binary at bin\keyremapper.exe.
# Cargo's target folder lives in TEMP so the plugin folder Fenn watches doesn't
# churn with build artifacts. If the running plugin locks the old exe, it is
# renamed aside (Windows allows renaming a running exe) and replaced.
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
$target = Join-Path $env:TEMP "fenn-keyremapper-target"
$env:CARGO_TARGET_DIR = $target
# Remap the local user profile path in embedded panic-location strings, so the
# released executable does not reveal the builder's Windows username.
$env:CARGO_ENCODED_RUSTFLAGS = "--remap-path-prefix=$env:USERPROFILE=~"
Push-Location $root
try {
    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
} finally {
    Pop-Location
}

$bin = Join-Path $root "bin"
New-Item -ItemType Directory -Force -Path $bin | Out-Null
$dst = Join-Path $bin "keyremapper.exe"
$src = Join-Path $target "release\keyremapper.exe"

Get-ChildItem $bin -Filter "*.old*.exe" -ErrorAction SilentlyContinue | Remove-Item -Force -ErrorAction SilentlyContinue

$replaced = $false
if (Test-Path $dst) {
    try {
        [System.IO.File]::Copy($src, $dst, $true)
        $replaced = $true
    } catch {
        $old = Join-Path $bin "keyremapper.old.exe"
        Remove-Item $old -Force -ErrorAction SilentlyContinue
        try {
            Move-Item $dst $old -Force -ErrorAction Stop
            Copy-Item $src $dst -Force
            $replaced = $true
            Start-Sleep -Milliseconds 900   # let Fenn restart the plugin on the new exe
            Remove-Item $old -Force -ErrorAction SilentlyContinue
        } catch {
            Write-Host "Could not replace $dst while the plugin is running. Close/restart Fenn or disable the plugin, then run build.ps1 again."
            exit 1
        }
    }
} else {
    Copy-Item $src $dst -Force
    $replaced = $true
}

if ($replaced) {
    $kb = [math]::Round((Get-Item $dst).Length / 1KB)
    Write-Host "Built $dst ($kb KB)"
}
