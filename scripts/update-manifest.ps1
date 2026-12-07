# 用法: update-manifest.ps1 -Version 0.1.0 -Zip path\to\adc-x86_64-pc-windows-msvc.zip
param([Parameter(Mandatory)][string]$Version, [Parameter(Mandatory)][string]$Zip)
$ErrorActionPreference = 'Stop'
$path = Join-Path $PSScriptRoot '..\bucket\adc.json'
$hash = (Get-FileHash -Algorithm SHA256 $Zip).Hash.ToLower()
$m = Get-Content $path -Raw | ConvertFrom-Json
$m.version = $Version
$m.bin = @('adc.exe', 'setadb.cmd')
$m.architecture.'64bit'.url = "https://github.com/huanfeng/adc/releases/download/v$Version/adc-x86_64-pc-windows-msvc.zip"
$m.architecture.'64bit'.hash = $hash
$m | ConvertTo-Json -Depth 10 | Set-Content $path -Encoding utf8
Write-Host "manifest -> $Version  $hash"
