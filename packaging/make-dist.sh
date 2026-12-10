# Baut Pakete (cargo-packager) und ein Archiv mit Programm, README und LICENSE.
# Läuft auf Linux und macOS. Alles landet in dist/linux/ bzw. dist/macos/.
# Aufruf im Projektordner:
#   bash packaging/make-dist.sh
 
set -euo pipefail
 
cd "$(dirname "$0")/.."
 
case "$(uname -s)" in
    Linux)
        os="linux"
        formats="deb,appimage"
        ;;
    Darwin)
        os="macos"
        formats="app,dmg"
        ;;
    *)
        echo "Unbekanntes System: $(uname -s). Unter Windows packaging/make-dist.ps1 nehmen." >&2
        exit 1
        ;;
esac
 
version=$(grep -m1 -E '^version[[:space:]]*=' Cargo.toml | cut -d '"' -f2)
if [ -z "$version" ]; then
    echo "Keine Version in Cargo.toml gefunden" >&2
    exit 1
fi
name="ferrisdesk-$version-$os"
out="dist/$os"
echo "Baue $name nach $out/"
 
rm -rf "$out"
 
if [ "$os" = "linux" ]; then
    tools="$HOME/.cache/.cargo-packager/AppImage"
    apprun="$tools/AppRun-$(uname -m)"
    mkdir -p "$tools"
    if [ ! -f "$apprun" ]; then
        curl -fsSL -o "$apprun" \
            "https://github.com/tauri-apps/binary-releases/releases/download/apprun-old/AppRun-$(uname -m)"
    fi
    chmod 755 "$apprun"
fi

echo "cargo packager --release --formats $formats --out-dir $out"
cargo packager --release --formats "$formats" --out-dir "$out"
 
bin="target/release/ferrisdesk"
if [ ! -f "$bin" ]; then
    echo "$bin nicht gefunden" >&2
    exit 1
fi
 
folder="$out/$name"
mkdir -p "$folder"
cp "$bin" README.md LICENSE "$folder/"
tar -czf "$out/$name.tar.gz" -C "$out" "$name"
rm -rf "$folder"
 
rm -rf "$out/.cargo-packager"
 
echo
echo "Fertig. Inhalt von $out/:"
ls -lh "$out"
