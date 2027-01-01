# Tars - Compilation Rust optimisée et tests locaux - 01/01/2027 - Nicolas Richard
[CmdletBinding()]
param([string]$Destination,[switch]$HorsLigne,[switch]$Icone)
$ErrorActionPreference='Stop'
$root=(Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
if(!$Destination){$Destination=Join-Path (Split-Path -Parent $root) 'Build'}
$msys=if($env:MSYS2_UCRT64){$env:MSYS2_UCRT64}else{'C:\msys64\ucrt64\bin'}
$version=[regex]::Match((Get-Content -Raw -LiteralPath "$root\assets\version.rc"),'VALUE "ProductVersion","([\d.]+)"').Groups[1].Value
if($version -notmatch '^\d+\.\d+\.\d+\.\d+$'){throw 'Version invalide dans assets\version.rc'}
$process=[Diagnostics.Process]::GetCurrentProcess()
$oldPriority=$process.PriorityClass
$oldPath=$env:Path
$oldFlags=$env:CARGO_ENCODED_RUSTFLAGS
$base=[IO.Path]::GetFullPath([IO.Path]::GetTempPath())
$cache=Join-Path $base ('Tars-'+[guid]::NewGuid().ToString('N'))
if(Test-Path -LiteralPath $cache){throw 'Le dossier de compilation existe déjà.'}
$flags=@('--locked','--quiet','--target-dir',$cache)
if($HorsLigne){$flags+='--offline'}
Push-Location -LiteralPath $root
try {
    $process.PriorityClass=[Diagnostics.ProcessPriorityClass]::Idle
    $flagsToUse=if($null -ne $oldFlags){$oldFlags}elseif($env:RUSTFLAGS){($env:RUSTFLAGS -split '\s+') -join [char]31}
    $env:CARGO_ENCODED_RUSTFLAGS=(@($flagsToUse,"--remap-path-prefix=$HOME=profile")|Where-Object {$_}) -join [char]31
    if(Test-Path -LiteralPath $msys){$env:Path="$msys;$oldPath"}
    foreach($name in 'cargo.exe','rustc.exe','gcc.exe','windres.exe'){
        if(!(Get-Command $name -ErrorAction SilentlyContinue)){throw "Outil de compilation manquant — $name"}
    }
    if($Icone){& "$PSScriptRoot\icone.ps1"}
    Write-Progress -Activity 'Tars' -Status "Tests du moteur et de l’interface" -PercentComplete 5
    cargo.exe test @flags --jobs 1
    if($LASTEXITCODE){throw 'Échec des tests Rust.'}
    Write-Progress -Activity 'Tars' -Status 'Compilation optimisée' -PercentComplete 40
    cargo.exe build --release @flags --jobs 1
    if($LASTEXITCODE){throw 'Échec de la compilation Rust.'}
    $exe=Join-Path $cache 'release\Tars.exe'
    Write-Progress -Activity 'Tars' -Status 'Vérification des ressources et des fenêtres' -PercentComplete 90
    & "$root\tests\verifier.ps1" -Programme $exe
    $null=[IO.Directory]::CreateDirectory($Destination)
    $fichier=Join-Path $Destination "Tars $version.exe"
    if((Test-Path -LiteralPath $fichier) -and (Get-Item -LiteralPath $fichier).VersionInfo.ProductName -ne 'Tars'){throw 'Fichier de destination inattendu.'}
    Copy-Item -LiteralPath $exe -Destination $fichier -Force
    if((Get-FileHash -LiteralPath $fichier).Hash -ne (Get-FileHash -LiteralPath $exe).Hash){throw 'Copie incomplète.'}
    $fichier
} finally {
    $process.PriorityClass=$oldPriority
    $env:CARGO_ENCODED_RUSTFLAGS=$oldFlags
    $env:Path=$oldPath
    Pop-Location
    Write-Progress -Activity 'Tars' -Completed
    if(Test-Path -LiteralPath $cache){
        $dir=Get-Item -LiteralPath $cache -Force
        if($dir.FullName -ne $cache -or [IO.Path]::GetFullPath($dir.Parent.FullName).TrimEnd('\') -ne $base.TrimEnd('\') -or
           $dir.Name -notmatch '^Tars-[a-f0-9]{32}$' -or ($dir.Attributes -band [IO.FileAttributes]::ReparsePoint)){
            throw 'Dossier de compilation inattendu.'
        }
        Remove-Item -LiteralPath $dir.FullName -Recurse -Force
        if(Test-Path -LiteralPath $dir.FullName){throw 'Dossier de compilation encore présent.'}
    }
}
