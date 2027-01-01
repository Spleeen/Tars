# Tars - Mesure du processus actif sans journal ni capture - 29/12/2026 - Nicolas Richard
[CmdletBinding()]
param([ValidateRange(10,3600)][int]$Secondes=60,[int]$Processus=0)
$ErrorActionPreference='Stop'
function Read-TarsPackageEnergy {
    try{Get-CimInstance -ClassName Win32_PerfRawData_PowerMeterCounter_EnergyMeter -Filter "Name='RAPL_Package0_PKG'" -ErrorAction Stop}catch{$null}
}
function Read-TarsGraphicsTime([int]$IdProcessus){
    try{
        $engines=@(Get-CimInstance -ClassName Win32_PerfRawData_GPUPerformanceCounters_GPUEngine -Filter ("Name LIKE 'pid_"+$IdProcessus+"[_]%'") -ErrorAction Stop)
        if($engines.Count){return ($engines|Measure-Object -Property RunningTime -Sum).Sum}
    }catch{}
    return $null
}
$p=if($Processus){Get-Process -Id $Processus}else{
    Get-Process -Name Tars|Where-Object Path -eq "$env:LOCALAPPDATA\Programs\Tars\Tars.exe"|Select-Object -First 1
}
if(!$p -or $p.MainModule.FileVersionInfo.ProductName -ne 'Tars'){throw "Tars doit être en cours d’exécution."}
$gpu0=Read-TarsGraphicsTime $p.Id
$power0=Read-TarsPackageEnergy
$cpu0=$p.TotalProcessorTime.TotalSeconds
$watch=[Diagnostics.Stopwatch]::StartNew()
$private=0;$resident=0;$n=0;$peak=0
while($watch.Elapsed.TotalSeconds -lt $Secondes){
    Start-Sleep -Milliseconds 1000
    $p.Refresh()
    if($p.HasExited){throw "Tars s’est fermé pendant la mesure."}
    $resident+=$p.WorkingSet64
    $private+=$p.PrivateMemorySize64
    $peak=[Math]::Max([long]$peak,$p.PrivateMemorySize64)
    $n++
    Write-Progress -Activity 'Tars' -Status "Mesure du processus $($p.Id)" -PercentComplete ([Math]::Min(100,[int](100*$watch.Elapsed.TotalSeconds/$Secondes)))
}
$cpu1=$p.TotalProcessorTime.TotalSeconds
$elapsed=$watch.Elapsed.TotalSeconds
$watch.Stop()
Write-Progress -Activity 'Tars' -Completed
$power1=Read-TarsPackageEnergy
$gpu1=Read-TarsGraphicsTime $p.Id
$result=[ordered]@{
    Version=$p.MainModule.FileVersionInfo.ProductVersion
    PID=$p.Id
    Secondes=[math]::Round($elapsed,2)
    CPU_pct=[math]::Round(100*($cpu1-$cpu0)/$elapsed/[Environment]::ProcessorCount,4)
    CPU_ms=[math]::Round(1000*($cpu1-$cpu0),2)
    Resident_Mio=[math]::Round($resident/$n/1MB,2)
    Prive_Mio=[math]::Round($private/$n/1MB,2)
    Pic_prive_Mio=[math]::Round($peak/1MB,2)
    Moteurs_GPU_ms=$null
    Energie_processeur_entier_Wh=$null
    Puissance_processeur_entier_W=$null
}
if($null -ne $gpu0 -and $null -ne $gpu1 -and $gpu1 -ge $gpu0){$result.Moteurs_GPU_ms=[math]::Round(($gpu1-$gpu0)/10000,4)}
if($power0 -and $power1 -and $power1.Energy -ge $power0.Energy){
    $dt=([long]$power1.Timestamp_Sys100NS-[long]$power0.Timestamp_Sys100NS)/1e7
    if($dt -gt 0){
        $wh=([double]$power1.Energy-[double]$power0.Energy)/1e12
        $result.Energie_processeur_entier_Wh=[math]::Round($wh,5)
        $result.Puissance_processeur_entier_W=[math]::Round($wh*3600/$dt,2)
    }
}
[pscustomobject]$result
