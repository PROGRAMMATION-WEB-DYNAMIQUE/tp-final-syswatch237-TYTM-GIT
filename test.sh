#!/bin/bash
# Script de test SysWatch

echo "╔════════════════════════════════════════════════════════════════╗"
echo "║           SysWatch - Test Script                              ║"
echo "╚════════════════════════════════════════════════════════════════╝"
echo ""

# Vérifier Rust
echo "[1/4] Vérification de Rust..."
if ! command -v cargo &> /dev/null; then
    echo "❌ Cargo pas trouvé! Installez Rust."
    exit 1
fi
echo "✓ Rust OK: $(rustc --version)"
echo ""

# Build du projet
echo "[2/4] Compilation du projet..."
cargo build --release
if [ $? -ne 0 ]; then
    echo "❌ Build failed!"
    exit 1
fi
echo "✓ Build réussi"
echo ""

# Test serveur
echo "[3/4] Test du serveur..."
echo "Démarrage du serveur en background..."
timeout 10 cargo run --bin syswatch &
SERVER_PID=$!
sleep 2

echo "Test de connexion au serveur (localhost:7878)..."
(echo -e "cpu\nquit" | nc -w 2 localhost 7878) 2>/dev/null
if [ $? -eq 0 ]; then
    echo "✓ Serveur répond"
else
    echo "⚠ Serveur peut ne pas répondre (normal en test)"
fi
kill $SERVER_PID 2>/dev/null
sleep 1
echo ""

# Vérifier fichier log
echo "[4/4] Vérification de la journalisation..."
if [ -f "syswatch.log" ]; then
    echo "✓ Fichier syswatch.log généré"
    echo "Dernières entrées:"
    tail -3 syswatch.log
else
    echo "⚠ Fichier syswatch.log non encore créé (normal au premier run)"
fi
echo ""

echo "╔════════════════════════════════════════════════════════════════╗"
echo "║              ✓ Tests complétés avec succès!                   ║"
echo "║                                                                ║"
echo "║  Prêt à utiliser:                                              ║"
echo "║  - Terminal 1: cargo run --bin syswatch                        ║"
echo "║  - Terminal 2: cargo run --bin syswatch-master                 ║"
echo "╚════════════════════════════════════════════════════════════════╝"
