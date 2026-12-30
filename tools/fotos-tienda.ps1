# Las capturas del README y de la ficha de la Microsoft Store, en español y en inglés. Las ventanas las dibuja
# examples/fotos.rs con el código de Mausi, y Edge las acomoda con un título. Necesita una pantalla de 1920 x 1080.
# Uso: fotos-tienda.ps1 -Fotos fotos.exe -Carpeta f
param([Parameter(Mandatory)][string]$Fotos, [Parameter(Mandatory)][string]$Carpeta)
$ErrorActionPreference = 'Stop'
$null = New-Item $Carpeta -ItemType Directory -Force; $Carpeta = (Resolve-Path $Carpeta).Path; $raiz = Split-Path $PSScriptRoot
$p = Start-Process $Fotos "`"$Carpeta`"" -PassThru -Wait; if ($p.ExitCode) { throw "fotos: $($p.ExitCode)" }
Add-Type -AssemblyName System.Drawing
Get-ChildItem $Carpeta -Filter *.bmp | ForEach-Object {
  $b = New-Object Drawing.Bitmap $_.FullName; $b.Save(($_.FullName -replace 'bmp$', 'png'), [Drawing.Imaging.ImageFormat]::Png); $b.Dispose(); Remove-Item $_.FullName }
Copy-Item "$raiz\docs\img\cruce.svg" $Carpeta
$edge = 'C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe'
$textos = Get-Content "$raiz\tienda\ficha\titulos.json" -Raw -Encoding utf8 | ConvertFrom-Json
foreach ($i in 'es', 'en') {
  foreach ($n in 1..4) {
    $titulo, $renglon = $textos.$i[$n - 1]
    $dibujo = switch ($n) {
      1 { '<img src="cruce.svg" style="width:1640px">' }
      2 { "<img class=v src=`"$i-ventana.png`">" }
      3 { "<div class=g><img src=`"$i-guia-1.png`"><img src=`"$i-guia-2.png`"></div>" }
      4 { "<img class=v src=`"$i-tres.png`">" }
    }
    $html = "$Carpeta\pagina.html"
    [IO.File]::WriteAllText($html, @"
<!DOCTYPE html><meta charset=utf-8><style>
body{margin:0;width:1920px;height:1080px;overflow:hidden;background:#0C0E11;color:#fff;font-family:'Segoe UI';display:flex;flex-direction:column;align-items:center}
h1{font-size:54px;font-weight:600;margin:44px 0 0;letter-spacing:-.5px}p{font-size:27px;color:#A9AEB8;margin:8px 0 0}
main{flex:1;display:flex;align-items:center;justify-content:center}.v{width:1140px;border-radius:14px;box-shadow:0 0 0 1px #343840,0 24px 80px #000}
/* A escala: el de la izquierda mide 332 x 591 mm y el otro, 699 x 393. */
.g{position:relative;width:1424px;height:816px}.g img{position:absolute;border-radius:8px;box-shadow:0 0 0 2px #5A606B}
.g img:first-child{left:0;top:0;width:457px;height:812px}.g img:last-child{left:461px;top:205px;width:961px;height:541px}
</style><h1>$titulo</h1><p>$renglon</p><main>$dibujo</main>
"@)
    $foto = "$Carpeta\$i-$n.png"
    $e = Start-Process $edge "--headless=new --disable-gpu --hide-scrollbars --no-first-run --user-data-dir=`"$Carpeta\perfil`" --window-size=1920,1080 --screenshot=`"$foto`" `"file:///$($html.Replace('\', '/'))`"" -PassThru
    if (-not $e.WaitForExit(40000)) { $e.Kill(); throw "Edge no termina con $i-$n" }
    if (-not (Test-Path $foto)) { throw "falta $i-$n" }
  }
}
Remove-Item "$Carpeta\pagina.html", "$Carpeta\cruce.svg", "$Carpeta\perfil" -Recurse -Force -ErrorAction Ignore
Get-ChildItem $Carpeta | Format-Table Name, Length
