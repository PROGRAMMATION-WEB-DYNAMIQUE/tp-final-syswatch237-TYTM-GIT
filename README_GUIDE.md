# SysWatch - Moniteur Système en Réseau

## Vue d'ensemble

**SysWatch** est un système complet de monitoring distribué permettant à un administrateur de superviser l'état du système (CPU, RAM, processus) de plusieurs machines à travers le réseau via TCP.

### Architecture
- **Serveur (`syswatch`)** : S'exécute sur chaque machine à monitorer, écoute sur le port 7878
- **Client Admin (`syswatch-master`)** : Interface interactive pour l'admin - se connecte à plusieurs serveurs et les contrôle

---

## Installation & configuration

### Prérequis
```bash
rustc --version  # Rust 1.56+
cargo --version
```

### Build du projet
```bash
# À la racine du projet
cargo build --release

# Vérifier les binaires générés
ls target/release/
```

---

## Utilisation

### Démarrer le serveur sur une machine à monitorer

```bash
# Terminal 1 - Machine A
cargo run --bin syswatch

# Sortie attendue:
# SysWatch server listening on 127.0.0.1:7878
```

Le serveur démarre sur le port **7878** et :
- Rafraîchit les métriques toutes les 5 secondes
- Accepte les connexions de clients
- Enregistre tous les événements dans `syswatch.log`

### Lancer le client admin (votre machine)

```bash
# Terminal 2 - Votre machine admin
cargo run --bin syswatch-master

# Sortie:
# ╔════════════════════════════════════════════════════════════════╗
# ║           SYSWATCH - ADMIN CONTROL PANEL (MASTER)             ║
# ╚════════════════════════════════════════════════════════════════╝
```

### Commandes availables dans le client admin

#### Mode principal (Admin Panel)

```
connect <name> <host:port>     # Se connecter à une machine
list                            # Lister les machines connectées
select <name>                   # Entre en mode interactif pour une machine
send <name> <cmd>              # Envoyer une commande à une machine
quit                            # Quitter
```

#### Mode interactif (dans une machine)

Une fois connecté avec `select <name>`, vous pouvez envoyer les commandes suivantes :

```
cpu                 # Afficher l'utilisation CPU
mem                 # Afficher les infos RAM
ps                  # Afficher les 5 premiers processus
all                 # Afficher le rapport complet
help                # Afficher l'aide
exit                # Revenir au menu admin
```

---

## Exemple d'utilisation complet

### Scenario: Monitorer 2 machines distantes

**Étape 1 : Démarrer les serveurs**

```bash
# Sur Machine A (172.16.0.5)
ssh user@172.16.0.5
cargo run --bin syswatch

# Sur Machine B (172.16.0.6)  
ssh user@172.16.0.6
cargo run --bin syswatch
```

**Étape 2 : Admin se connecte aux 2 machines**

```bash
# Sur votre machine admin
cargo run --bin syswatch-master

> connect server-a 172.16.0.5:7878
✓ Connected to server-a at 172.16.0.5:7878

> connect server-b 172.16.0.6:7878
✓ Connected to server-b at 172.16.0.6:7878

> list
Connected machines:
  • server-a
  • server-b
```

**Étape 3 : Interroger les serveurs**

```bash
# Vérifier CPU sur server-a
> select server-a
[server-a]> cpu

=== CPU INFO ===
Global CPU
Usage: 34.56%

[server-a]> exit

# Vérifier mémoire sur server-b
> select server-b
[server-b]> mem

=== MEMORY INFO ===
Total: 16.00GB
Used: 8.32GB
Available: 7.68GB
Usage: 52.0%

[server-b]> ps

=== TOP 5 PROCESSES ===
PID: 1234 | Name: firefox | CPU: 15.20% | Mem: 1024.50MB
PID: 5678 | Name: chrome | CPU: 12.80% | Mem: 2048.30MB
...

[server-b]> all
# Affiche le rapport complet formaté

[server-b]> exit
```

---

## Architecture technique

### Concepts Rust couverts

#### Étape 1: Structures & Traits
- Dérivation (`#[derive(Debug, Clone)]`)
- Trait `Display` pour formatage personnalisé
- Vecteurs `Vec<T>`

#### Étape 2: Gestion d'erreurs
- Type `Result<T, E>`
- Enums personnalisées (`SysWatchError`)
- Pattern matching

#### Étape 3: Formatage réseau
- Pattern matching exhaustif
- Itérateurs et `.map()`
- Construction de chaînes

#### Étape 4: Concurrence réseau
- `TcpListener` / `TcpStream`
- `Arc<Mutex<T>>` pour le partage de données
- `thread::spawn()` pour la concurrence

#### Étape 5: I/O fichier
- `OpenOptions` pour gestion fichier
- Mode `append` pour journalisation
- Buffer `Write`

---

## Journalisation

Tous les événements sont enregistrés dans **`syswatch.log`** :

```log
[2025-01-15 14:30:45] CLIENT_CONNECTED: 127.0.0.1:52134
[2025-01-15 14:30:47] COMMAND from 127.0.0.1:52134: cpu
[2025-01-15 14:30:52] COMMAND from 127.0.0.1:52134: mem
[2025-01-15 14:31:00] CLIENT_DISCONNECTED: 127.0.0.1:52134
```

---

## Améliorations possibles

1. **Authentification** : Ajouter des credentials pour sécuriser les connexions
2. **TLS/SSL** : Chiffrer les communications réseau
3. **Alerts** : Notifier l'admin si CPU > 80% ou RAM > 90%
4. **Dashboard persistant** : Sauvegarder l'historique des métriques
5. **Base de données** : Utiliser PostgreSQL pour les données historiques
6. **Multithreading côté client** : Faire des requêtes parallèles aux serveurs

---

## Troubleshooting

### Erreur: "Address already in use"
Port 7878 déjà utilisé. Changer le port dans `src/main.rs` ligne 115:
```rust
let addr = "127.0.0.1:7879";  // Utiliser un autre port
```

### Erreur: "Connection refused"
- Vérifier que le serveur est lancé
- Vérifier les adresses IP (localhost vs IP réseau)
- Vérifier les pare-feu

### Log incomplet après crash
Le log utilise l'append, donc les données sont sauvegardes immédiatement.

---

## License

Université | Génie Logiciel L4 | TP 2025-2026
