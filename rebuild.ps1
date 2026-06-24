# Reconstruit l'app en release et la relance.
#
# Le raccourci bureau pointe sur target\release\wallpaper-rotator.exe. Ce binaire
# ne change QUE si on fait "cargo build --release", et ce build echoue tant que
# l'app tourne (exe verrouille). Ce script arrete l'instance en cours, recompile,
# puis relance le bon binaire. A lancer apres chaque modification a tester.

$ErrorActionPreference = 'Stop'
$exe = Join-Path $PSScriptRoot 'target\release\wallpaper-rotator.exe'

# 1. Arreter toute instance en cours (sinon l'exe est verrouille -> erreur 5).
$procs = Get-CimInstance Win32_Process -Filter "Name='wallpaper-rotator.exe'"
foreach ($p in $procs) {
    Write-Host "Arret de l'instance PID $($p.ProcessId)..."
    Stop-Process -Id $p.ProcessId -Force
}
if ($procs) { Start-Sleep -Milliseconds 800 }

# 2. Compiler en release.
Write-Host 'Compilation release...'
cargo build --release
if ($LASTEXITCODE -ne 0) { throw 'Echec de la compilation.' }

# 3. Relancer le binaire fraichement compile.
Write-Host "Relance de $exe"
Start-Process $exe
Write-Host 'Termine. Le raccourci bureau pointe maintenant sur ce binaire a jour.'
