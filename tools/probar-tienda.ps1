# Usa Mausi instalado desde su paquete de la Microsoft Store: lo que ahi cambia. Lo demas lo prueba probar-windows.ps1.
# Cierra el Mausi abierto y BORRA su configuracion: es para una maquina de pruebas.
# Uso: probar-tienda.ps1 -Viejo mouser-0.4.0.exe
param([Parameter(Mandatory)][string]$Viejo)
$ErrorActionPreference = 'Stop'
Add-Type -ReferencedAssemblies System.Drawing @'
using System; using System.Drawing; using System.Runtime.InteropServices; using System.Text;
public static class T {
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindowW(string c, string t);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint p);
  [DllImport("user32.dll")] static extern bool PostMessageW(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] static extern uint GetDpiForWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("kernel32.dll")] static extern IntPtr OpenProcess(uint a, bool h, uint p);
  [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] static extern int GetPackageFamilyName(IntPtr p, ref uint n, StringBuilder s);
  struct R { public int a, b, c, d; }
  static IntPtr H { get { return FindWindowW("MausiVentana", null); } }
  public static uint Proceso() { uint p; GetWindowThreadProcessId(H, out p); return p; }
  public static bool Visible() { return H != IntPtr.Zero && IsWindowVisible(H); }
  public static void Cerrar() { PostMessageW(H, 0x10, IntPtr.Zero, IntPtr.Zero); }
  public static string Familia() {
    uint n = 100; var s = new StringBuilder(100);
    return GetPackageFamilyName(OpenProcess(0x1000, false, Proceso()), ref n, s) == 0 ? s.ToString() : "";
  }
  public static void Clic(int x, int y) {
    var k = GetDpiForWindow(H) / 96.0; var l = (IntPtr)(((int)(y * k) << 16) | (int)(x * k));
    PostMessageW(H, 0x200, IntPtr.Zero, l); PostMessageW(H, 0x201, (IntPtr)1, l); PostMessageW(H, 0x202, IntPtr.Zero, l);
  }
  public static void Foto(string f) {
    R r; GetWindowRect(H, out r);
    using (var b = new Bitmap(r.c - r.a, r.d - r.b)) { using (var g = Graphics.FromImage(b)) g.CopyFromScreen(r.a, r.b, 0, 0, b.Size); b.Save(f); }
  }
}
'@
$null = [T]::SetProcessDPIAware()  # si no, con la pantalla a mas de 100 % los clics caen en otro lado
$fallas = 0
function Bien([string]$que, [bool]$si) { if ($si) { Write-Host "OK    $que" } else { Write-Host "FALLA $que"; $script:fallas++ } }
function Esperar([scriptblock]$que, [int]$segundos = 10) {
  $t = [Diagnostics.Stopwatch]::StartNew()
  while ($t.Elapsed.TotalSeconds -lt $segundos) { if (& $que) { return $true }; Start-Sleep -Milliseconds 100 }
  $false
}
$nombre = (Get-Content "$PSScriptRoot\..\tienda\identidad.json" -Raw -Encoding utf8 | ConvertFrom-Json).nombre
$paquete = Get-AppxPackage $nombre; $familia = $paquete.PackageFamilyName; $datos = "$env:LOCALAPPDATA\Packages\$familia"
$ini = "$datos\LocalCache\Roaming\Centeran\Mausi\mausi.ini"; $afuera = "$env:APPDATA\Centeran"
$tarea = "HKCU:\Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\SystemAppData\$familia\Inicio"
$run = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
function Estado { (Get-ItemProperty $tarea -ErrorAction Ignore).State }  # 0 apagada, 1 apagada por la persona, 2 encendida
function Abrir { Start-Process "shell:AppsFolder\$familia!Mausi"; Esperar { [T]::Visible() }; Start-Sleep 2 }
function CerrarTodo { Get-Process mausi, mouser -ErrorAction Ignore | Stop-Process -Force; $null = Esperar { -not (Get-Process mausi, mouser -ErrorAction Ignore) } }

Write-Host '== viniendo de Mouser, que quedo abierto'
CerrarTodo; Remove-Item $afuera, $ini -Recurse -Force -ErrorAction Ignore
$null = New-Item "$afuera\Mouser" -ItemType Directory -Force
Set-Content "$afuera\Mouser\mouser.ini" "pausado = no`nsaltar = si`nidioma = es"
Start-Process (Resolve-Path $Viejo).Path '--segundo-plano'; $null = Esperar { Get-Process mouser -ErrorAction Ignore }; Start-Sleep 1
Bien 'se abre desde el menu Inicio' (Abrir)
Bien 'corre dentro del paquete' ([T]::Familia() -eq $familia)
Bien 'cierra a Mouser' (-not (Get-Process mouser -ErrorAction Ignore))
$r = Start-Process (Resolve-Path $Viejo).Path '--segundo-plano' -PassThru
Bien 'si Mouser arranca despues, se va solo' ($r.WaitForExit(10000) -and [T]::Familia() -eq $familia)
[T]::Foto("$PWD\tienda-1-abierto.png")
[T]::Clic(700, 584)
Bien 'habia traido el acomodo de Mouser, y lo cambia' (Esperar { (Test-Path $ini) -and (Select-String 'saltar = no' $ini -Quiet) -and (Select-String 'idioma = es' $ini -Quiet) })
Bien 'lo guarda dentro del paquete' ((Test-Path "$afuera\Mouser\mouser.ini") -and -not (Test-Path "$afuera\Mausi"))

Write-Host '== iniciar con Windows'
Bien 'viene apagado' ((Estado) -ne 2)
[T]::Clic(300, 584); Bien 'se enciende' (Esperar { (Estado) -eq 2 }); Start-Sleep 1; [T]::Foto("$PWD\tienda-2-encendido.png")
[T]::Clic(300, 584); Bien 'se apaga' (Esperar { (Estado) -eq 0 }); Start-Sleep 1
Set-ItemProperty $tarea State 1 -Type DWord
[T]::Clic(300, 584); Start-Sleep 1; [T]::Foto("$PWD\tienda-3-apagado-en-windows.png")
Bien 'si la persona lo apago en Windows, no insiste' ((Estado) -eq 1)
Set-ItemProperty $tarea State 0 -Type DWord
[T]::Clic(300, 584); Bien 'y despues se puede volver a encender' (Esperar { (Estado) -eq 2 })
Bien 'no se anota en el registro de todos' (-not (Get-ItemProperty $run -ErrorAction Ignore).'Centeran.Mausi')
$antes = [T]::Proceso(); [T]::Cerrar()
Bien 'al cerrar la ventana sigue otro, tambien del paquete' ((Esperar { $p = [T]::Proceso(); $p -ne 0 -and $p -ne $antes }) -and [T]::Familia() -eq $familia)

Write-Host '== desinstalarlo, con Mausi abierto'
$paquete | Remove-AppxPackage
Bien 'lo cierra y no queda nada suyo' (Esperar { -not (Get-Process mausi -ErrorAction Ignore) -and -not (Test-Path $datos) -and -not (Test-Path $tarea) } 20)
CerrarTodo; Remove-Item $afuera -Recurse -Force -ErrorAction Ignore
exit $fallas
