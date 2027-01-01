#!/bin/sh
# Installs Aymur for this person: the `aymur` command in any folder, and the entry in the menu of applications.
#   scripts/install.sh            installs, or updates. In the repository it builds first; in a release it does not
#   scripts/install.sh --remove   takes it away; the backups stay
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
bin="$HOME/.local/bin"
share="${XDG_DATA_HOME:-$HOME/.local/share}"
entry="$share/applications/dev.hades.aymur.desktop"
icon="$share/icons/hicolor/scalable/apps/dev.hades.aymur.svg"
small="$share/icons/hicolor/16x16/apps/dev.hades.aymur.svg"

# English, or Portuguese where the system speaks it.
say() {
  case "${LC_ALL:-${LC_MESSAGES:-${LANG:-}}}" in pt*) echo "$2" ;; *) echo "$1" ;; esac
}

[ "$(id -u)" -ne 0 ] || {
  say "Run without sudo: it installs only for your user." "Rode sem sudo: a instalação é só para o seu usuário." >&2
  exit 1
}

if [ "${1:-}" = --remove ]; then
  rm -f "$bin/aymur" "$entry" "$icon" "$small"
  say "Aymur removed. The backups are still in ~/m602-dpi-backups." \
    "Aymur removido. Os backups continuam em ~/m602-dpi-backups."
  exit
fi

if [ -x "$root/aymur" ]; then
  built="$root/aymur"
else
  (cd "$root/nsh" && cargo build --release --locked)
  built="${CARGO_TARGET_DIR:-$root/nsh/target}/release/aymur"
fi
install -Dm755 "$built" "$bin/aymur"
install -Dm644 "$root/assets/icon.svg" "$icon"
install -Dm644 "$root/assets/icon-16.svg" "$small"
mkdir -p "$(dirname "$entry")"
# The menu may not know the PATH of the terminal, so it gets the whole path.
cat > "$entry" <<END
[Desktop Entry]
Type=Application
Name=Aymur
Comment=Set up the Redragon Griffin mouse (unofficial)
Comment[pt_BR]=Ajusta o mouse Redragon Griffin (não oficial)
Exec="$bin/aymur"
Icon=dev.hades.aymur
Categories=Settings;HardwareSettings;
Keywords=mouse;redragon;griffin;m602;dpi;rgb;light;
Keywords[pt_BR]=mouse;redragon;griffin;m602;dpi;rgb;luz;
StartupWMClass=dev.hades.aymur
END

# A command works in any folder when its own is on the PATH.
case ":$PATH:" in
  *":$bin:"*) say "Done: run aymur in any folder." "Pronto: rode aymur em qualquer pasta." ;;
  *)
    line='export PATH="$HOME/.local/bin:$PATH"'
    case "${SHELL##*/}" in
      fish) file="$HOME/.config/fish/conf.d/aymur.fish" line='fish_add_path ~/.local/bin' ;;
      zsh) file="${ZDOTDIR:-$HOME}/.zshrc" ;;
      bash) file="$HOME/.bashrc" ;;
      *) file="$HOME/.profile" ;;
    esac
    mkdir -p "$(dirname "$file")"
    grep -qxF "$line" "$file" 2>/dev/null || printf '\n# Aymur\n%s\n' "$line" >> "$file"
    say "Done: open another terminal and run aymur in any folder ($file puts ~/.local/bin on the PATH)." \
      "Pronto: abra outro terminal e rode aymur em qualquer pasta (~/.local/bin entrou no PATH por $file)."
    ;;
esac
[ -e /etc/udev/rules.d/70-m602.rules ] || say "Once, to open the mouse without sudo: sudo $root/scripts/install-access.sh" \
  "Falta liberar o mouse, uma vez: sudo $root/scripts/install-access.sh"
