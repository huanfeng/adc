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
| Scoop | `scoop bucket add huanfeng https://github.com/huanfeng/scoop-bucket` then `scoop install huanfeng/adc` |

## Uninstall

| Platform | Command |
|---|---|
| Linux / macOS | `curl -fsSL .../install.sh \| sh -s -- --uninstall` (`--purge` also removes config) |
| Windows (PowerShell) | `$env:ADC_UNINSTALL=1; irm .../install.ps1 \| iex` (`purge` also removes config) |
| Scoop | `scoop uninstall adc` (`-p` also removes config) |

## setadb: pick the device for the current shell

`adc` can't change its parent shell's environment, so this works through a tiny shell function that evals the output of `adc use`:

```
adc init bash --install         # or: zsh | powershell | cmd
```

Then, in a new shell:

```
setadb            # menu: arrows / digits, 0 or c clears
setadb 2          # by menu index
setadb <serial>   # by serial
setadb clear      # unset ANDROID_SERIAL
setadb list       # list devices (* marks the current one)
setadb -s         # show the current value
```

Once `ANDROID_SERIAL` is set, adc skips its own device menu. `adc init <shell> --uninstall` reverts. In CMD, `--install` writes `setadb.cmd` next to `adc.exe` (the Scoop and `install.ps1` packages already ship it). This replaces the standalone [setadb](https://github.com/huanfeng/setadb) scripts; uninstall them first to avoid name clashes.

## Self-update

`adc update` upgrades to the latest GitHub release (`--check` only checks, `--force` reinstalls). It relies on the system `curl` and `tar`. For Scoop installs it tells you to run `scoop update adc` instead.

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

Push a tag `vX.Y.Z`; GitHub Actions builds five platforms and notifies [huanfeng/scoop-bucket](https://github.com/huanfeng/scoop-bucket) to update its manifest (needs the `SCOOP_BUCKET_GITHUB_TOKEN` secret; otherwise the bucket picks it up automatically within ~4h).
