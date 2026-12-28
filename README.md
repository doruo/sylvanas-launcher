# Sylvanas Launcher

![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)
![Version](https://img.shields.io/badge/version-v3.1-success)

**World of Warcraft 3.3.5a (WotLK) Launcher**

## Aperçu

### Interface Principale
![Interface Principale](screenshots/main_window.png)

### Gestion des Serveurs
![Gestion des Serveurs](screenshots/servers.png)

### Réglages
![Réglages](screenshots/settings.png)

### Notes (Style Post-it)
![Notes](screenshots/notes.png)

## Fonctionnalités

- **Lancement du jeu** avec configuration automatique du realmlist
- **Bouton unique Installer / Jouer** : détecte le client et enchaîne automatiquement Installer → Téléchargement → Jouer
- **Patch HD Sylvania** : installation automatique du patch haute définition (Data, Interface)
- **ARAC** (All Races All Classes) : activable/désactivable
- **Fond d'écran aléatoire** : option ON/OFF
- **Auto-Configuration** : génération automatique du `Config.wtf`
- **Statistiques de jeu** : temps de jeu, nombre de lancements
- **Notes personnelles** style post-it avec couleurs, **calendrier** et **rappels** (notifications Windows natives + son)
- **Gestionnaire d'AddOns** : addons recommandés en un clic, catalogue, suppression des addons installés
- **Réglages** : chemin WoW (sélection libre), cache, AddOns, sons, taille de fenêtre
- **Gestion des serveurs** : ajouter, modifier, supprimer

## Téléchargement

- [Releases GitHub](https://github.com/doruo/sylvanas-launcher/releases) (dernière version : v3.1)

## Configuration requise

- Windows 10/11 (64-bit)
- 100 MB d'espace disque (launcher uniquement)
- Connexion Internet

### Build (Windows)
Prérequis : [Rust](https://rustup.rs) (toolchain MSVC stable) et les Build Tools de Visual Studio.
```bash
# Depuis la racine du dépôt
cargo build --release

# Tests unitaires
cargo test
```

L'exécutable est produit dans `target/release/SylvanasLauncher.exe`. Il est autonome : il suffit de le distribuer seul (assets et traductions sont intégrés).

### Organisation du code
- `src/core/` - logique métier sans interface (notes, rappels, addons, patch HD, téléchargement du client)
- `src/ui/` - fenêtres egui (principale, réglages, notes, serveurs, addons, téléchargement)
- `src/config.rs`, `src/stats.rs`, `src/i18n.rs`, `src/theme.rs` - configuration, statistiques, traductions FR/EN (`translations/en.json`), thèmes
- `assets/` - images et sons intégrés à la compilation ; `resources/addons.json` - manifeste d'addons de secours

## Licence

Ce projet est sous licence **GNU GPL v3**. Vous êtes libre de copier, modifier et redistribuer ce logiciel tant que vous conservez cette même licence.

Voir le fichier [LICENSE](LICENSE) pour plus de détails.

## Contribuer

Les contributions sont les bienvenues ! 
1. Forkez le projet
2. Créez votre branche (`git checkout -b feature/AmazingFeature`)
3. Committez vos changements (`git commit -m 'Add some AmazingFeature'`)
4. Pushez vers la branche (`git push origin feature/AmazingFeature`)
5. Ouvrez une Pull Request

## Auteur

© 2027 Doruo
Fork of Sylvania Community Launcher
