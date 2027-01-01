# Tars - Livraison directe de l’installateur sans archive - 29/12/2026 - Nicolas Richard
[CmdletBinding()]
param([switch]$Compiler,[switch]$HorsLigne)
$ErrorActionPreference='Stop'
$root=(Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..\..')).Path
if($Compiler){& "$PSScriptRoot\compiler.ps1" -HorsLigne:$HorsLigne}
& "$root\Sources\tests\verifier.ps1"
$version=[regex]::Match((Get-Content -Raw -LiteralPath "$root\Sources\assets\version.rc"),'VALUE "ProductVersion","([\d.]+)"').Groups[1].Value
Get-Item -LiteralPath "$root\Build\Tars $version.exe" | Select-Object -ExpandProperty FullName
