#!/bin/sh
# 安装:  curl -fsSL https://raw.githubusercontent.com/huanfeng/adc/main/install.sh | sh
# 卸载:  curl -fsSL https://raw.githubusercontent.com/huanfeng/adc/main/install.sh | sh -s -- --uninstall
# 选项:  --uninstall  卸载   --purge  卸载并删除配置   环境变量 ADC_INSTALL_DIR 自定义目录，ADC_VERSION 指定版本
set -eu
REPO="huanfeng/adc"
DIR="${ADC_INSTALL_DIR:-$HOME/.local/bin}"
CONF="${XDG_CONFIG_HOME:-$HOME/.config}/adc"
UNINSTALL=0; PURGE=0
for a in "$@"; do
  case "$a" in --uninstall) UNINSTALL=1 ;; --purge) UNINSTALL=1; PURGE=1 ;; esac
done

if [ "$UNINSTALL" = 1 ]; then
  rm -f "$DIR/adc" && echo "已删除 $DIR/adc"
  [ "$PURGE" = 1 ] && rm -rf "$CONF" && echo "已删除配置 $CONF"
  exit 0
fi

case "$(uname -s)-$(uname -m)" in
  Linux-x86_64)  T=x86_64-unknown-linux-gnu ;;
  Linux-aarch64|Linux-arm64) T=aarch64-unknown-linux-gnu ;;
  Darwin-x86_64) T=x86_64-apple-darwin ;;
  Darwin-arm64)  T=aarch64-apple-darwin ;;
  *) echo "不支持的平台: $(uname -s)-$(uname -m)" >&2; exit 1 ;;
esac

if [ -n "${ADC_VERSION:-}" ]; then
  URL="https://github.com/$REPO/releases/download/v${ADC_VERSION#v}/adc-$T.tar.gz"
else
  URL="https://github.com/$REPO/releases/latest/download/adc-$T.tar.gz"
fi

TMP="$(mktemp -d)"; trap 'rm -rf "$TMP"' EXIT
echo "下载 $URL"
curl -fsSL "$URL" -o "$TMP/adc.tar.gz"
mkdir -p "$DIR"
tar -xzf "$TMP/adc.tar.gz" -C "$TMP"
install -m 755 "$TMP/adc" "$DIR/adc"
echo "已安装到 $DIR/adc"
case ":$PATH:" in *":$DIR:"*) ;; *) echo "提示: $DIR 不在 PATH 中，请把 export PATH=\"$DIR:\$PATH\" 加入 shell 配置" ;; esac
