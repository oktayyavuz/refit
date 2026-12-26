#!/usr/bin/env bash
# Refit'i ve güncelleme denetimini kaldırır.
set -euo pipefail
KIMLIK=io.github.oktayyavuz.refit
VERI="${XDG_DATA_HOME:-$HOME/.local/share}"; AYAR="${XDG_CONFIG_HOME:-$HOME/.config}"; KOMUT="$HOME/.local/bin"
systemctl --user disable --now --quiet refit.timer 2>/dev/null || true
if [ -x "$KOMUT/refit" ]; then "$KOMUT/refit" kapat || true; fi
rm -f "$KOMUT/refit" "$VERI/applications/$KIMLIK.desktop" "$VERI/icons/hicolor/512x512/apps/refit.png" "$AYAR/systemd/user/refit.service" "$AYAR/systemd/user/refit.timer"
systemctl --user daemon-reload 2>/dev/null || true
kbuildsycoca6 >/dev/null 2>&1 || true
echo "Refit kaldırıldı."
