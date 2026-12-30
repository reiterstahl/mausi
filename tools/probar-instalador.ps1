# Instala, actualiza y desinstala Mausi en un Windows real. Viene de cuando se llamaba Mouser: de la 0.4.0, un archivo
# suelto, y de la 0.6.0, con instalador. Al lado hay otro programa que también se llama Mouser, y no se puede tocar.
# Cierra el Mausi abierto y BORRA su configuración: es para una máquina de pruebas.
param([Parameter(Mandatory)][string]$Instalador, [Parameter(Mandatory)][string]$Suelto,
  [Parameter(Mandatory)][string]$Viejo, [Parameter(Mandatory)][string]$InstaladorViejo)
$ErrorActionPreference = 'Stop'
$run = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$ficha = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Centeran.Mausi'
$carpeta = "$env:LOCALAPPDATA\Programs\Mausi"; $exe = "$carpeta\mausi.exe"
$ajena = "$env:APPDATA\Mouser"; $propia = "$env:APPDATA\Centeran"; $ini = "$propia\Mausi\mausi.ini"
$enlace = "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Mausi.lnk"
$anterior = "$env:LOCALAPPDATA\Programs\Mouser"; $fichaVieja = $ficha -replace 'Mausi', 'Mouser'
$delOtro = '"C:\Otro\Mouser.exe"'
$fallas = 0
function Bien([string]$que, [bool]$si) { if ($si) { Write-Host "OK    $que" } else { Write-Host "FALLA $que"; $script:fallas++ } }
function Esperar([scriptblock]$que, [int]$segundos = 8) {
  $t = [Diagnostics.Stopwatch]::StartNew()
  while ($t.Elapsed.TotalSeconds -lt $segundos) { if (& $que) { return $true }; Start-Sleep -Milliseconds 100 }
  $false
}
function Inicio([string]$n) { (Get-ItemProperty $run -ErrorAction SilentlyContinue).$n }
function Abiertos { @(Get-Process mausi, mouser -ErrorAction SilentlyContinue) }
function Solo([string]$ruta) { $p = Abiertos; $p.Count -eq 1 -and $p[0].Path -eq $ruta }
function Cerrar { Abiertos | Stop-Process -Force; $null = Esperar { (Abiertos).Count -eq 0 } }
function Limpiar {
  Cerrar
  Remove-Item $ajena, $propia -Recurse -Force -ErrorAction SilentlyContinue
  'Mouser', 'Centeran.Mouser', 'Centeran.Mausi' | ForEach-Object { Remove-ItemProperty $run $_ -ErrorAction SilentlyContinue }
}
function Dejar04([bool]$conElOtro) {
  $null = New-Item $ajena -ItemType Directory -Force
  Set-Content "$ajena\mouser.ini" "pausado = no`nsaltar = si`nidioma = es"
  Set-ItemProperty $run Mouser "`"$Viejo`" --segundo-plano"
  if ($conElOtro) { Set-Content "$ajena\config.json" '{}' }
}
# Con -Wait esperaría también al Mausi que el instalador vuelve a abrir.
function Correr([string]$que) {
  $p = Start-Process $que '/S' -PassThru; $null = $p.Handle
  if ($p.WaitForExit(30000)) { $p.ExitCode } else { 'no termina' }
}
function Instalar { Correr $Instalador }
function Trajo { (Test-Path $ini) -and (Select-String 'saltar = si' $ini -Quiet) }
if (-not (Test-Path $run)) { $null = New-Item $run }
$Suelto = (Resolve-Path $Suelto).Path; $Viejo = (Resolve-Path $Viejo).Path
$InstaladorViejo = (Resolve-Path $InstaladorViejo).Path
$version = (Get-Item $Suelto).VersionInfo.FileVersion

Write-Host '== el archivo suelto, después de la 0.4.0'
Limpiar; Dejar04 $false
Start-Process $Suelto '--segundo-plano'
Bien 'trae el acomodo a su carpeta' (Esperar { Trajo })
Bien 'la carpeta vieja, vacía, se va' (Esperar { -not (Test-Path $ajena) })
Bien 'el inicio con Windows pasa a su nombre' (Esperar { (Inicio 'Centeran.Mausi') -eq "`"$Suelto`" --segundo-plano" -and -not (Inicio 'Mouser') })
$r = Start-Process $Viejo -PassThru
Bien 'si despues se abre Mouser, se va solo' ($r.WaitForExit(10000) -and (Solo $Suelto))

Write-Host '== el instalador, con la 0.4.0 abierta y el otro Mouser en la misma carpeta'
Limpiar; Dejar04 $true
Start-Process $Viejo '--segundo-plano'; $null = Esperar { Solo $Viejo }; Start-Sleep 1
Bien 'se instala' ((Instalar) -eq 0)
Bien 'cierra la vieja y abre la nueva' (Esperar { Solo $exe })
Bien 'es esta version' ((Get-Item $exe).VersionInfo.FileVersion -eq $version -and (Get-ItemProperty $ficha).DisplayVersion -eq $version)
Bien 'trae el acomodo' (Esperar { (Trajo) -and -not (Test-Path "$ajena\mouser.ini") })
Bien 'no toca lo del otro' (Test-Path "$ajena\config.json")
Bien 'inicia con Windows la instalada' ((Inicio 'Centeran.Mausi') -eq "`"$exe`" --segundo-plano" -and -not (Inicio 'Mouser'))
Bien 'queda en el menu Inicio' (Test-Path $enlace)

Write-Host '== actualizar'
Set-ItemProperty $run Mouser $delOtro
$antes = (Abiertos)[0].Id
Bien 'se instala encima, con Mausi abierto' ((Instalar) -eq 0)
Bien 'y lo vuelve a abrir' (Esperar { (Solo $exe) -and (Abiertos)[0].Id -ne $antes })
Start-Process $exe; Start-Sleep 2; $antes = (Abiertos)[0].Id
Bien 'tambien con la ventana a la vista' ((Instalar) -eq 0 -and (Esperar { (Solo $exe) -and (Abiertos)[0].Id -ne $antes }))
Bien 'conserva el acomodo' (Select-String 'saltar = si' $ini -Quiet)
Cerrar
$r = Instalar; Start-Sleep 2
Bien 'si estaba cerrado, no lo abre' ($r -eq 0 -and (Abiertos).Count -eq 0)
Bien 'el inicio del otro sigue igual' ((Inicio 'Mouser') -eq $delOtro)

Write-Host '== desinstalar, con Mausi abierto'
Start-Process $exe '--segundo-plano'; $null = Esperar { Solo $exe }; Start-Sleep 1
$null = Correr "$carpeta\Desinstalar.exe"
Bien 'lo cierra y borra su carpeta' (Esperar { (Abiertos).Count -eq 0 -and -not (Test-Path $carpeta) } 15)
Bien 'no queda en Windows' (-not (Test-Path $ficha) -and -not (Test-Path $enlace) -and -not (Inicio 'Centeran.Mausi'))
Bien 'ni su configuracion' (-not (Test-Path $propia))
Bien 'el otro Mouser quedo intacto' ((Inicio 'Mouser') -eq $delOtro -and (Test-Path "$ajena\config.json"))
Limpiar

Write-Host '== el instalador, con la 0.6.0 instalada y abierta'
$r = Correr $InstaladorViejo
$null = New-Item "$propia\Mouser" -ItemType Directory -Force
Set-Content "$propia\Mouser\mouser.ini" "pausado = no`nsaltar = si`nidioma = es"
Set-ItemProperty $run Centeran.Mouser "`"$anterior\mouser.exe`" --segundo-plano"
Start-Process "$anterior\mouser.exe" '--segundo-plano'
Bien 'la 0.6.0 esta instalada y abierta' ($r -eq 0 -and (Test-Path $fichaVieja) -and (Esperar { Solo "$anterior\mouser.exe" })); Start-Sleep 1
Bien 'se instala' ((Instalar) -eq 0)
Bien 'cierra Mouser y abre Mausi' (Esperar { Solo $exe })
Bien 'trae el acomodo' (Esperar { (Trajo) -and -not (Test-Path "$propia\Mouser") })
Bien 'inicia con Windows Mausi, y no Mouser' ((Inicio 'Centeran.Mausi') -eq "`"$exe`" --segundo-plano" -and -not (Inicio 'Centeran.Mouser'))
Bien 'de Mouser no queda nada' (-not (Test-Path $anterior) -and -not (Test-Path $fichaVieja) -and -not (Test-Path ($enlace -replace 'Mausi', 'Mouser')))
$null = Correr "$carpeta\Desinstalar.exe"
Bien 'y se desinstala sin dejar nada' (Esperar { (Abiertos).Count -eq 0 -and -not (Test-Path $carpeta) -and -not (Test-Path $propia) } 15)
Limpiar
exit $fallas
