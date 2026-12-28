# Sylvanas Launcher

![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)
![Version](https://img.shields.io/badge/version-v3.1-success)

**A launcher for World of Warcraft WotLK (v3.3.5a)**.

[French version](https://github.com/doruo/sylvanas-launcher/blob/master/README_FR.md)

![Main Interface](screenshots/en/main_window.png)

## Features

### Settings

![Settings](screenshots/en/settings.png)

### Servers Management

![Servers Management](screenshots/en/servers.png)

### Notes

![Notes](screenshots/en/notes.png)

## Required configuration

- Windows 10/11 (64-bit) / Wine for Linux
- 100 MB disk space (launcher only)
- Internet connection

### Build (Windows)

Pre-required : [Rust](https://rustup.rs) (toolchain MSVC stable), and Build Tools from Visual Studio.

```bash
# Depuis la racine du dépôt
cargo build --release

# Tests unitaires
cargo test
```

The executable is created in `target/release/SylvanasLauncher.exe`.

## Downloads

- [GitHub Releases](https://github.com/doruo/sylvanas-launcher/releases) (latest : v3.1)

### Structure

- `src/core/` - logical section (notes, addons, patch HD)
- `src/ui/` - egui window (main, settings, notes, servers, addons, download)
- `src/config.rs`, `src/stats.rs`, `src/i18n.rs`, `src/theme.rs` - configuration, stats, localization EN/FR (`translations/en.json`), themes
- `assets/` - images and sounds
- `resources/addons.json` - emergency addons manifest 

## Licence

This launcher is licenced under **GNU GPL v3**.

See [LICENSE](LICENSE) for more details.

## Contribute

Contributions are welcome ! 
1. Fork this project
2. Create your branch (`git checkout -b feature/AmazingFeature`)
3. Commit your changes (`git commit -m 'Add some AmazingFeature'`)
4. Push on your branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

## Authors

© 2027 - Doruo

Fork: [Sylvania Launcher](https://github.com/BlaMacfly/SylvaniaLauncher)
