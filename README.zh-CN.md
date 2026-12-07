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
| Scoop | `scoop bucket add huanfeng https://github.com/huanfeng/scoop-bucket` 然后 `scoop install huanfeng/adc` |

## 卸载

| 平台 | 命令 |
|---|---|
| Linux / macOS | `curl -fsSL .../install.sh \| sh -s -- --uninstall`（加 `--purge` 同时删配置） |
| Windows (PowerShell) | `$env:ADC_UNINSTALL=1; irm .../install.ps1 \| iex`（设为 `purge` 同时删配置） |
| Scoop | `scoop uninstall adc`（加 `-p` 同时删配置） |

## setadb：为当前 shell 选择设备

`adc` 作为子进程无法修改父 shell 的环境变量，所以通过一个小函数 eval `adc use` 的输出来实现：

```
adc init bash --install         # 或: zsh | powershell | cmd
```

之后在新开的 shell 中：

```
setadb            # 菜单选择：方向键 / 数字，0 或 c 清除
setadb 2          # 按菜单序号
setadb <serial>   # 按序列号
setadb clear      # 清除 ANDROID_SERIAL
setadb list       # 列出设备（* 标记当前）
setadb -s         # 显示当前值
```

设置了 `ANDROID_SERIAL` 后，adc 自身不再弹设备菜单。`adc init <shell> --uninstall` 可撤销。CMD 下 `--install` 会在 `adc.exe` 旁生成 `setadb.cmd`（Scoop 包和 `install.ps1` 已自带）。它取代独立的 [setadb](https://github.com/huanfeng/setadb) 脚本，请先卸载旧版以免重名冲突。

## 自升级

`adc update` 升级到 GitHub 上的最新版本（`--check` 仅检查，`--force` 强制重装），依赖系统自带的 `curl` 和 `tar`。Scoop 安装的版本会提示改用 `scoop update adc`。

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

打 tag `vX.Y.Z` 并推送，GitHub Actions 会构建五个平台的产物，并通知 [huanfeng/scoop-bucket](https://github.com/huanfeng/scoop-bucket) 更新清单（需要仓库密钥 `SCOOP_BUCKET_GITHUB_TOKEN`；没配置时 bucket 会在约 4 小时内自动发现新版本）。
