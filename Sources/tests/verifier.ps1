# Tars - Vérification isolée de la version, des fenêtres et des capteurs - 01/01/2027 - Nicolas Richard
[CmdletBinding()]
param([string]$Programme,[switch]$Capteurs,[switch]$Installe)
$ErrorActionPreference='Stop'
$root=(Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$version=[regex]::Match((Get-Content -Raw -LiteralPath "$root\assets\version.rc"),'VALUE "ProductVersion","([\d.]+)"').Groups[1].Value
if($Installe){$Programme=Join-Path $env:LOCALAPPDATA 'Programs\Tars\Tars.exe'}
if(!$Programme){$Programme=Join-Path (Split-Path $root -Parent) "Build\Tars $version.exe"}
$info=(Get-Item -LiteralPath $Programme).VersionInfo
if($info.ProductName -ne 'Tars' -or $info.CompanyName -ne 'Nicolas Richard' -or $info.ProductVersion -ne $version -or $info.FileVersion -ne $version){throw 'Version ou éditeur incohérent.'}
$ico=[IO.File]::ReadAllBytes("$root\assets\app.ico")
$sizes=for($i=0;$i -lt [BitConverter]::ToUInt16($ico,4);$i++){if($ico[6+16*$i]){[int]$ico[6+16*$i]}else{256}}
foreach($size in 16,20,24,32,40,48,64,256){if($size -notin $sizes){throw "Icône manquante — $size px"}}
$tests=@('--test-open','--test-tiles','--selftest')
if($Capteurs){$tests+='--probe'}
if($Installe){$tests+='--status'}
foreach($test in $tests){
    $start=[Diagnostics.ProcessStartInfo]::new($Programme)
    $start.Arguments=$test
    if($test -eq '--test-open'){$start.WindowStyle='Hidden'}
    $start.UseShellExecute=$false
    $start.CreateNoWindow=$true
    $start.RedirectStandardOutput=$true
    $start.RedirectStandardError=$true
    $start.EnvironmentVariables['PATH']="$env:windir\System32;$env:windir"
    $process=[Diagnostics.Process]::Start($start)
    try{
        $data=$process.StandardOutput.ReadToEndAsync()
        $errors=$process.StandardError.ReadToEndAsync()
        if(!$process.WaitForExit(90000)){$process.Kill();$process.WaitForExit();throw "Délai dépassé — $test"}
        if($process.ExitCode -ne 0){throw "Échec $test ($($process.ExitCode)) — $($data.Result) $($errors.Result)"}
        $data.Result.Trim()
    }finally{$process.Dispose()}
}
