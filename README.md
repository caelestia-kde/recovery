# CAELESTIA RECOVERY

Recovery application for [caelestia](https://github.com/caelestia-kde/caelestia), the KDE Plasma 6 desktop shell.

The Rust Cargo workspace is split into two crates:

- [**recovery-core**](/crates/recovery-core): core services, log parsing & caelestia doctor routing.
- [**recovery-ui**](/crates/recovery-ui): iced based, material 3 components & visual parity with the shell.

Tests are split in two ways:

- **Unit Tests**: live inside source files (`*.rs`) directly.
- **Integration Tests**: for whole crates and compiled binaries.

App & min. Shell version is tracked in [Cargo.toml](/Cargo.toml).

## Contributing

See [CONTRIBUTING.md](/.github/CONTRIBUTING.md).

## Maintainers

- [ladybug-me](https://github.com/ladybug-me)
- [0xSolanaceae](https://github.com/0xSolanaceae)

## License

This repo is GPL-3.0 licensed. See [LICENSE](/LICENSE).
