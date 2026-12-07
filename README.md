**English** | [简体中文](README.zh-CN.md)

# adc

A cross-platform (Rust) wrapper around `adb`. All native adb arguments pass through unchanged.

- `adc connect 57` → expands to `x.x.x.57` on your LAN subnet
- Command abbreviations: `adc d`, `adc s`, `adc con` (unique prefix or configured alias)
- With several devices and no target given, an interactive menu (arrows / digits) appears; in a non-interactive terminal it fails fast instead of hanging
- `adc --adc-info` shows the config path and aliases

## Install

| Platform | Command |
|---|---|
| Linux / macOS | `curl -fsSL https://raw.githubusercontent.com/huanfeng/adc/main/install.sh \| sh` |
| Windows (PowerShell) | `irm https://raw.githubusercontent.com/huanfeng/adc/main/install.ps1 \| iex` |
| Scoop | `scoop bucket add adc https://github.com/huanfeng/adc` then `scoop install adc` |

## Uninstall

| Platform | Command |
|---|---|
| Linux / macOS | `curl -fsSL .../install.sh \| sh -s -- --uninstall` (`--purge` also removes config) |
| Windows (PowerShell) | `$env:ADC_UNINSTALL=1; irm .../install.ps1 \| iex` (`purge` also removes config) |
| Scoop | `scoop uninstall adc` (`-p` also removes config) |

## Configuration

The UI language follows the system by default; override with env `ADC_LANG=en|zh` or the `lang` option.

Default path: Windows `%APPDATA%\adc\config.toml`, Linux `~/.config/adc/config.toml`, macOS `~/Library/Application Support/adc/config.toml`.
With Scoop the config lives in `scoop\persist\adc\config.toml` (via `ADC_CONFIG`, survives upgrades).

```toml
adb_path = "/path/to/adb"      # optional; default: search PATH
ip_prefer = ["192.168.5."]     # optional; preferred subnet when expanding IPs
lang = "en"                    # optional; en / zh, default: follow system
[aliases]
de = "devices"
```

## Release

Push a tag `vX.Y.Z`; GitHub Actions builds five platforms and updates `bucket/adc.json` (version and hash).
