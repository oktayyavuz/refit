#!/usr/bin/env bash
# Refit'i yalnız bu kullanıcıya kurar. Yönetici yetkisi istemez.
#   ./kur.sh              kur
#   ./kur.sh --otomatik   kur, günde birkaç kez güncellemeye bak ve haber ver
set -euo pipefail
cd "$(dirname "$(realpath "$0")")"
KIMLIK=io.github.oktayyavuz.refit
VERI="${XDG_DATA_HOME:-$HOME/.local/share}"; AYAR="${XDG_CONFIG_HOME:-$HOME/.config}"; KOMUT="$HOME/.local/bin"
OTOMATIK=0
for a in "$@"; do
  case "$a" in
    --otomatik) OTOMATIK=1 ;;
    -h|--yardim|--help) sed -n '2,4p' "$0" | cut -c3-; exit 0 ;;
    *) echo "Bilinmeyen seçenek: $a" >&2; exit 2 ;;
  esac
done
eksik=()
[ -x hazir/refit ] || command -v cargo >/dev/null || eksik+=("cargo (Rust)")
QML="$(qtpaths6 --query QT_INSTALL_QML 2>/dev/null || echo /usr/lib/qt6/qml)"
for m in org/kde/kirigami; do [ -d "$QML/$m" ] || eksik+=("$m"); done
if [ ${#eksik[@]} -gt 0 ]; then
  echo "Kurulamadı, şunlar eksik:" >&2; printf '  - %s\n' "${eksik[@]}" >&2
  echo "Refit, KDE Plasma 6 (Wayland) için yazıldı: kirigami." >&2; exit 1
fi
for k in pacman checkupdates pkexec; do command -v $k >/dev/null || { echo "Kurulamadı: $k yok (pacman-contrib, polkit). Refit Arch tabanlı sistemler içindir." >&2; exit 1; }; done

if [ -x hazir/refit ]; then IKILI=hazir/refit; else
  # Derleme proje klasörünün dışında yapılır.
  D="${REFIT_DERLEME:-}"
  if [ -z "$D" ]; then mkdir -p "${XDG_CACHE_HOME:-$HOME/.cache}"; D="$(mktemp -d "${XDG_CACHE_HOME:-$HOME/.cache}/refit-derleme.XXXXXX")"; trap 'rm -rf "$D"' EXIT; fi
  echo "Derleniyor, bir iki dakika sürebilir..."
  CARGO_TARGET_DIR="$D" cargo build --release --locked --quiet
  IKILI="$D/release/refit"
fi

[ ! -S "${XDG_RUNTIME_DIR:-/yok}/refit.sock" ] || [ ! -x "$KOMUT/refit" ] || { "$KOMUT/refit" kapat || true; sleep .3; }
mkdir -p "$KOMUT" "$VERI/applications" "$VERI/icons/hicolor/512x512/apps" "$AYAR/systemd/user"
install -m755 "$IKILI" "$KOMUT/refit"
install -m644 simge/refit.png "$VERI/icons/hicolor/512x512/apps/refit.png"
cat > "$VERI/applications/$KIMLIK.desktop" <<D
[Desktop Entry]
Type=Application
Name=Refit
GenericName=Güncellemeler
Comment=Sistem, AUR ve Flatpak güncellemeleri tek pencerede
Exec=$KOMUT/refit
Icon=refit
Terminal=false
Categories=System;PackageManager;Qt;KDE;
Keywords=güncelleme;update;upgrade;pacman;aur;flatpak;paket;
StartupNotify=false
D
cat > "$AYAR/systemd/user/refit.service" <<D
[Unit]
Description=Refit güncelleme denetimi

[Service]
Type=oneshot
ExecStart=$KOMUT/refit yokla
Nice=10
Slice=background.slice
D
cat > "$AYAR/systemd/user/refit.timer" <<D
[Unit]
Description=Refit güncelleme denetimi

[Timer]
OnStartupSec=10min
OnUnitInactiveSec=6h

[Install]
WantedBy=timers.target
D
kbuildsycoca6 >/dev/null 2>&1 || true
dbus-send --session --type=signal /KIconLoader org.kde.KIconLoader.iconChanged int32:0 2>/dev/null || true
systemctl --user daemon-reload 2>/dev/null || true
echo "Refit kuruldu."
if [ $OTOMATIK = 1 ]; then systemctl --user enable --now --quiet refit.timer && echo "Güncelleme çıkınca günde en çok bir kez haber verecek."; fi
echo "Uygulamalar menüsünden ya da 'refit' ile açılır."
