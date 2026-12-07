#!/bin/sh
# Install:  curl -fsSL https://raw.githubusercontent.com/huanfeng/adc/main/install.sh | sh
# Uninstall:  curl -fsSL https://raw.githubusercontent.com/huanfeng/adc/main/install.sh | sh -s -- --uninstall
# Options: --uninstall, --purge (also delete config); env ADC_INSTALL_DIR, ADC_VERSION, ADC_LANG=en|zh
set -eu
REPO="huanfeng/adc"
DIR="${ADC_INSTALL_DIR:-$HOME/.local/bin}"
CONF="${XDG_CONFIG_HOME:-$HOME/.config}/adc"
case "${ADC_LANG:-${LC_ALL:-${LANG:-}}}" in zh*|ZH*) ZH=1 ;; *) ZH=0 ;; esac
say() { if [ "$ZH" = 1 ]; then printf '%s
' "$2"; else printf '%s
' "$1"; fi; }
UNINSTALL=0; PURGE=0
for a in "$@"; do
  case "$a" in --uninstall) UNINSTALL=1 ;; --purge) UNINSTALL=1; PURGE=1 ;; esac
done

if [ "$UNINSTALL" = 1 ]; then
  rm -f "$DIR/adc" && say "removed $DIR/adc" "已删除 $DIR/adc"
  [ "$PURGE" = 1 ] && rm -rf "$CONF" && say "removed config $CONF" "已删除配置 $CONF"
  exit 0
fi

case "$(uname -s)-$(uname -m)" in
  Linux-x86_64)  T=x86_64-unknown-linux-gnu ;;
  Linux-aarch64|Linux-arm64) T=aarch64-unknown-linux-gnu ;;
  Darwin-x86_64) T=x86_64-apple-darwin ;;
  Darwin-arm64)  T=aarch64-apple-darwin ;;
  *) say "unsupported platform: $(uname -s)-$(uname -m)" "不支持的平台: $(uname -s)-$(uname -m)" >&2; exit 1 ;;
esac

if [ -n "${ADC_VERSION:-}" ]; then
  URL="https://github.com/$REPO/releases/download/v${ADC_VERSION#v}/adc-$T.tar.gz"
else
  URL="https://github.com/$REPO/releases/latest/download/adc-$T.tar.gz"
fi

TMP="$(mktemp -d)"; trap 'rm -rf "$TMP"' EXIT
say "downloading $URL" "下载 $URL"
curl -fsSL "$URL" -o "$TMP/adc.tar.gz"
mkdir -p "$DIR"
tar -xzf "$TMP/adc.tar.gz" -C "$TMP"
install -m 755 "$TMP/adc" "$DIR/adc"
say "installed to $DIR/adc" "已安装到 $DIR/adc"
case ":$PATH:" in *":$DIR:"*) ;; *) say "note: $DIR is not in PATH; add: export PATH=\"$DIR:\$PATH\"" "提示: $DIR 不在 PATH 中，请把 export PATH=\"$DIR:\$PATH\" 加入 shell 配置" ;; esac
