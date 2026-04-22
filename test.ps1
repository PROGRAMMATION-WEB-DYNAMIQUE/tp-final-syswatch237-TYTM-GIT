# Script de test SysWatch pour Windows PowerShell

Write-Host "╔════════════════════════════════════════════════════════════════╗" -ForegroundColor Cyan
Write-Host "║           SysWatch - Windows Test Script                       ║" -ForegroundColor Cyan
Write-Host "╚════════════════════════════════════════════════════════════════╝" -ForegroundColor Cyan
Write-Host ""

# Vérifier Rust
Write-Host "[1/3] Vérification de Rust..." -ForegroundColor Yellow
$rustVersion = cargo --version 2>$null
if ($LASTEXITCODE -ne 0) {
    Write-Host "❌ Cargo pas trouvé! Installez Rust." -ForegroundColor Red
    exit 1
}
Write-Host "✓ Rust OK: $rustVersion" -ForegroundColor Green
Write-Host ""

# Build du projet
Write-Host "[2/3] Compilation du projet..." -ForegroundColor Yellow
cargo build --release
if ($LASTEXITCODE -ne 0) {
    Write-Host "❌ Build failed!" -ForegroundColor Red
    exit 1
}
Write-Host "✓ Build réussi" -ForegroundColor Green
Write-Host ""

# Options de lancement
Write-Host "[3/3] Prêt à lancer!" -ForegroundColor Green
Write-Host ""
Write-Host "Pour démarrer le monitoring système:" -ForegroundColor Cyan
Write-Host "  Terminal 1: cargo run --bin syswatch" -ForegroundColor White
Write-Host ""
Write-Host "Pour lancer le panneau admin:" -ForegroundColor Cyan
Write-Host "  Terminal 2: cargo run --bin syswatch-master" -ForegroundColor White
Write-Host ""

Write-Host "Exemple de session admin:" -ForegroundColor Yellow
Write-Host "  > connect my-pc 127.0.0.1:7878" -ForegroundColor Gray
Write-Host "  > select my-pc" -ForegroundColor Gray
Write-Host "  [my-pc]> cpu" -ForegroundColor Gray
Write-Host "  [my-pc]> mem" -ForegroundColor Gray
Write-Host "  [my-pc]> all" -ForegroundColor Gray
Write-Host "  [my-pc]> quit" -ForegroundColor Gray
Write-Host ""

Write-Host "╔════════════════════════════════════════════════════════════════╗" -ForegroundColor Green
Write-Host "║              ✓ Configuration complète!                        ║" -ForegroundColor Green
Write-Host "║                                                                ║" -ForegroundColor Green
Write-Host "║  Vous pouvez maintenant:                                       ║" -ForegroundColor Green
Write-Host "║  1. Lancer le serveur                                           ║" -ForegroundColor Green
Write-Host "║  2. Lancer le client admin                                      ║" -ForegroundColor Green
Write-Host "║  3. Se connecter aux serveurs pour les monitorer                ║" -ForegroundColor Green
Write-Host "╚════════════════════════════════════════════════════════════════╝" -ForegroundColor Green
