# Install:  irm https://raw.githubusercontent.com/huanfeng/adc/main/install.ps1 | iex
# Uninstall:  $env:ADC_UNINSTALL=1; irm https://raw.githubusercontent.com/huanfeng/adc/main/install.ps1 | iex
# Full uninstall (incl. config): $env:ADC_UNINSTALL='purge'
# Env: ADC_INSTALL_DIR, ADC_VERSION, ADC_LANG=en|zh
$ErrorActionPreference = 'Stop'
$repo = 'huanfeng/adc'
$dir  = if ($env:ADC_INSTALL_DIR) { $env:ADC_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA 'Programs\adc' }
$conf = Join-Path $env:APPDATA 'adc'
$zh = if ($env:ADC_LANG) { $env:ADC_LANG -like 'zh*' } else { (Get-UICulture).Name -like 'zh*' }
function T([string]$en, [string]$cn) { if ($zh) { $cn } else { $en } }

function Set-UserPath([string]$Dir, [bool]$Add) {
    $cur = [Environment]::GetEnvironmentVariable('Path', 'User')
    $parts = @($cur -split ';' | Where-Object { $_ -and ($_.TrimEnd('\') -ne $Dir.TrimEnd('\')) })
    if ($Add) { $parts += $Dir }
    [Environment]::SetEnvironmentVariable('Path', ($parts -join ';'), 'User')
}

if ($env:ADC_UNINSTALL) {
    if (Test-Path $dir) { Remove-Item $dir -Recurse -Force; Write-Host (T "removed $dir" "已删除 $dir") }
    Set-UserPath $dir $false
    if ($env:ADC_UNINSTALL -eq 'purge' -and (Test-Path $conf)) { Remove-Item $conf -Recurse -Force; Write-Host (T "removed config $conf" "已删除配置 $conf") }
    return
}

if ([Environment]::Is64BitOperatingSystem -eq $false) { throw (T '64-bit Windows only' '仅支持 64 位 Windows') }
$base = if ($env:ADC_VERSION) { "https://github.com/$repo/releases/download/v$($env:ADC_VERSION.TrimStart('v'))" } else { "https://github.com/$repo/releases/latest/download" }
$url = "$base/adc-x86_64-pc-windows-msvc.zip"
$tmp = Join-Path ([IO.Path]::GetTempPath()) ("adc-" + [guid]::NewGuid())
New-Item -ItemType Directory $tmp | Out-Null
try {
    Write-Host (T "downloading $url" "下载 $url")
    Invoke-WebRequest $url -OutFile "$tmp\adc.zip" -UseBasicParsing
    Expand-Archive "$tmp\adc.zip" -DestinationPath $tmp -Force
    New-Item -ItemType Directory $dir -Force | Out-Null
    Copy-Item "$tmp\adc.exe" "$dir\adc.exe" -Force
    if (Test-Path "$tmp\setadb.cmd") { Copy-Item "$tmp\setadb.cmd" "$dir\setadb.cmd" -Force }
} finally { Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue }
Set-UserPath $dir $true
Write-Host (T "installed to $dir\adc.exe (open a new terminal)" "已安装到 $dir\adc.exe（新开终端后生效）")
