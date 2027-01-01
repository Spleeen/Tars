# Tars - Ressources natives à la taille physique - 29/12/2026 - Nicolas Richard
$ErrorActionPreference='Stop'
$assets=Join-Path $PSScriptRoot '..\assets'
$images=@(16,20,24,32,40,48,64,80,96,128,256)
$streams=foreach($size in $images){
    $svg=if($size -le 40){'Tars-small.svg'}else{'Tars.svg'}
    $info=New-Object Diagnostics.ProcessStartInfo
    $info.FileName=(Get-Command rsvg-convert.exe).Source
    $info.Arguments='-w '+$size+' -h '+$size+' "' + (Join-Path $assets $svg) + '"'
    $info.RedirectStandardOutput=$true
    $info.UseShellExecute=$false
    $info.CreateNoWindow=$true
    $proc=[Diagnostics.Process]::Start($info)
    $memory=New-Object IO.MemoryStream
    try {
        $proc.StandardOutput.BaseStream.CopyTo($memory)
        $proc.WaitForExit()
        if($proc.ExitCode -or $memory.Length -lt 100){throw "SVG $size"}
        ,$memory.ToArray()
    }finally{$memory.Dispose();$proc.Dispose()}
}
$out=New-Object IO.MemoryStream
$writer=[IO.BinaryWriter]::new($out)
try {
    $writer.Write([uint16]0);$writer.Write([uint16]1);$writer.Write([uint16]$images.Count)
    $pos=6+16*$images.Count
    for($i=0;$i -lt $images.Count;$i++){
        $dim=[byte]($images[$i]%256)
        $writer.Write($dim);$writer.Write($dim);$writer.Write([uint16]0)
        $writer.Write([uint16]1);$writer.Write([uint16]32)
        $writer.Write([uint32]$streams[$i].Length);$writer.Write([uint32]$pos)
        $pos+=$streams[$i].Length
    }
    foreach($bytes in $streams){$writer.Write([byte[]]$bytes)}
    [IO.File]::WriteAllBytes((Join-Path $assets 'app.ico'),$out.ToArray())
} finally {$writer.Dispose();$out.Dispose()}
