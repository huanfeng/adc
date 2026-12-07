[English](README.md) | **简体中文**

# adc

adb 的增强包装器（Rust，跨平台），完全透传 adb 原生参数：

- `adc connect 57` → 自动补全为本机局域网网段的 `x.x.x.57`
- 命令简写：`adc d`、`adc s`、`adc con`（唯一前缀或配置别名）
- 多设备且未指定目标时，交互菜单选择（方向键 / 数字）；非交互终端直接报错，不会卡住
- `adc --adc-info` 查看配置路径与别名

## 安装

| 平台 | 命令 |
|---|---|
| Linux / macOS | `curl -fsSL https://raw.githubusercontent.com/huanfeng/adc/main/install.sh \| sh` |
| Windows (PowerShell) | `irm https://raw.githubusercontent.com/huanfeng/adc/main/install.ps1 \| iex` |
| Scoop | `scoop bucket add adc https://github.com/huanfeng/adc` 然后 `scoop install adc` |

## 卸载

| 平台 | 命令 |
|---|---|
| Linux / macOS | `curl -fsSL .../install.sh \| sh -s -- --uninstall`（加 `--purge` 同时删配置） |
| Windows (PowerShell) | `$env:ADC_UNINSTALL=1; irm .../install.ps1 \| iex`（设为 `purge` 同时删配置） |
| Scoop | `scoop uninstall adc`（加 `-p` 同时删配置） |

## 配置

界面语言默认跟随系统，可用环境变量 `ADC_LANG=en|zh` 或配置项 `lang` 覆盖。

默认路径：Windows `%APPDATA%\adc\config.toml`，Linux `~/.config/adc/config.toml`，macOS `~/Library/Application Support/adc/config.toml`。
通过 Scoop 安装时，配置存放在 `scoop\persist\adc\config.toml`（由 `ADC_CONFIG` 指定，升级不丢失）。

```toml
adb_path = "/path/to/adb"      # 可选，默认在 PATH 中查找
ip_prefer = ["192.168.5."]     # 可选，补全 IP 时偏好的网段
lang = "zh"                    # 可选，en / zh，默认跟随系统
[aliases]
de = "devices"
```

## 发布

打 tag `vX.Y.Z` 并推送，GitHub Actions 会构建五个平台的产物，并自动更新 `bucket/adc.json` 的版本与哈希。
