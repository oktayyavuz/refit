# Refit

An update screen for Arch-based systems. Shows pacman, AUR and Flatpak updates in one window.

[Türkçe](README.tr.md)

- Updates are sorted into groups that make sense: your apps, the system, background parts.
- **Update everything** asks for your password once and shows progress. It keeps going if you close the window.
- Shows Arch news published since your last update that may need manual work, before you start.
- If an update needs a decision, it stops, says why and offers to continue in a terminal. It never guesses for you.
- AUR packages are updated in a terminal, so you see what changed before installing.
- Tells you when a restart is needed. Clears old packages and keeps the last two versions of each.

It always does a full upgrade. Partial upgrades can break Arch, so there is no per-package picker. The interface is in Turkish.

## Install

```bash
sudo pacman -S pacman-contrib
```

```bash
./kur.sh --otomatik
```

`--otomatik` checks every six hours and notifies you at most once a day. Nothing stays running in the background. Needs Plasma 6 and Rust to build. `./kaldir.sh` removes it.

## Tests

`cargo test -p refit-cekirdek` covers the core. `testler/oturum.sh` uses the window in an invisible KWin session with a fake package manager; it needs the `dene` helper from [Stash](https://github.com/oktayyavuz/stash).

## License

[GPL-3.0](LICENSE)
