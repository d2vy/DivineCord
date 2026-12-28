# DivineCord

**A third-party Discord client built with Rust.**

Created by **DivineLegendary**.

DivineCord is a desktop Discord client based on [RustCord](https://github.com/VRonGitHub/RustCord), with additional features, a native plugin system, and a customized user experience.

## Features

- **Native Plugin System** — Extend the client with built-in plugins.
- **Customizable Experience** — Additional interface options and visual customization.
- **Themes and Translations** — Customize the appearance and language experience.
- **Voice Features** — Voice communication and additional voice-related functionality.
- **Desktop Application** — Built with Rust and egui/eframe.

## Plugins

DivineCord includes plugins inspired by functionality found in projects such as:

- [Vencord](https://github.com/Vendicated/Vencord)
- [Equicord](https://github.com/Equicord/Equicord)

Some plugins are independent native Rust implementations based on the behavior and descriptions of the original plugins.

See `NOTICE.md` and `THIRD_PARTY_NOTICES.md` for attribution and third-party notices.

## Screenshots

*Screenshots coming soon.*

## Installation

1. Visit the [DivineCord GitHub repository](https://github.com/d2vy/DivineCord).
2. Open the **Releases** section.
3. Download the installer for your platform, if a release is available.
4. Run the installer and follow the instructions.

## Development

DivineCord is a Rust workspace project.

To work on the source code, install the Rust toolchain and clone the repository:

```bash
git clone https://github.com/d2vy/DivineCord.git
cd DivineCord
```

Build instructions and additional development requirements may vary by version.

## Project Structure

```text
DivineCord/
├── apps/
│   ├── rustcord/       # Desktop application
│   └── setup/          # Installer
├── crates/
│   ├── discord/        # Discord client functionality
│   ├── nowplaying/     # Now-playing integration
│   ├── rencord/        # Native plugin system
│   └── voice/          # Voice functionality
├── LICENSE
├── NOTICE.md
└── THIRD_PARTY_NOTICES.md
```

## License

**License: PolyForm-Noncommercial-1.0.0.**

DivineCord is based on RustCord by VRonGitHub, which is licensed under the **PolyForm Noncommercial License 1.0.0**.

Different components and dependencies may have their own licenses and conditions.

Please read the following files before using, modifying, or redistributing the project:

- `LICENSE`
- `NOTICE.md`
- `THIRD_PARTY_NOTICES.md`

The license of an individual component does not necessarily apply to the entire project.

## Disclaimer

DivineCord is an independent third-party Discord client and is not affiliated with, endorsed by, or officially supported by Discord Inc.

Discord is a trademark of Discord Inc.

---

**Made with Rust by DivineLegendary.**

**Built With Love ❤️.**
