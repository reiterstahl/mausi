# Usa Mausi en un Windows real y mide cuánta memoria ocupa después de cada cosa. Con un solo monitor alcanza.
# Cierra el Mausi que esté abierto y BORRA su configuración: es para una máquina de pruebas.
# Con el paquete de la Store, -Exe es el instalado y -Ini, el que queda dentro del paquete.
param([Parameter(Mandatory)][string]$Exe, [int]$TopeMB = 6, [string]$Ini = "$env:APPDATA\Centeran\Mausi\mausi.ini")
$ErrorActionPreference = 'Stop'
Add-Type -ReferencedAssemblies System.Drawing @'
using System; using System.Drawing; using System.Runtime.InteropServices;
public static class V {
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindowW(string c, string t);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint p);
  [DllImport("user32.dll")] static extern bool PostMessageW(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] static extern void keybd_event(byte v, byte s, uint f, IntPtr e);
  struct R { public int a, b, c, d; }
  static IntPtr H { get { return FindWindowW("MausiVentana", null); } }
  public static uint Proceso() { uint p; GetWindowThreadProcessId(H, out p); return p; }
  public static bool Visible() { return H != IntPtr.Zero && IsWindowVisible(H); }
  public static void Mandar(uint m, int l) { PostMessageW(H, m, IntPtr.Zero, (IntPtr)l); }
  public static void Teclas(params byte[] t) {
    foreach (var v in t) keybd_event(v, 0, 0, IntPtr.Zero);
    for (int i = t.Length - 1; i >= 0; i--) keybd_event(t[i], 0, 2, IntPtr.Zero);
  }
  public static void Foto(string f) {
    R r; GetWindowRect(H, out r);
    using (var b = new Bitmap(r.c - r.a, r.d - r.b)) { using (var g = Graphics.FromImage(b)) g.CopyFromScreen(r.a, r.b, 0, 0, b.Size); b.Save(f); }
  }
}
'@
$fallas = 0
function Esperar([scriptblock]$que, [int]$segundos = 8) {
  $t = [Diagnostics.Stopwatch]::StartNew()
  while ($t.Elapsed.TotalSeconds -lt $segundos) { if (& $que) { return $true }; Start-Sleep -Milliseconds 50 }
  $false
}
function Bien([string]$que, [bool]$si) {
  if ($si) { Write-Host "OK    $que" } else { Write-Host "FALLA $que"; $script:fallas++ }
}
function Memoria([string]$cuando) {
  Start-Sleep -Milliseconds 1500
  $p = Get-Process -Id ([V]::Proceso())
  $mb = $p.PrivateMemorySize64 / 1MB
  Write-Host ("      {0,-34} {1,5:n1} MB, {2} hilos, {3} modulos" -f $cuando, $mb, $p.Threads.Count, $p.Modules.Count)
  $mb
}
$MOSTRAR = 0x8002; $BANDEJA = 0x8001; $CERRAR = 0x10; $CLIC_DERECHO = 0x205
$ATAJO = [byte[]](0x11, 0x12, 0x10, 0x4D)

Get-Process mausi -ErrorAction SilentlyContinue | Stop-Process -Force
Remove-Item $ini -ErrorAction SilentlyContinue
$Exe = (Resolve-Path $Exe).Path
Write-Host "== $Exe, $((Get-Item $Exe).VersionInfo.FileVersion)"
Start-Process $Exe '--segundo-plano'
Bien 'arranca en segundo plano, sin ventana' ((Esperar { [V]::Proceso() -ne 0 }) -and -not [V]::Visible())
$m = Memoria 'recien iniciado'; Bien "ocupa menos de $TopeMB MB" ($m -lt $TopeMB)

[V]::Teclas($ATAJO)
Bien 'el atajo pausa' (Esperar { (Test-Path $ini) -and (Select-String 'pausado = si' $ini -Quiet) } 4)
$null = Memoria 'despues del atajo'
[V]::Teclas($ATAJO)
Bien 'y reactiva' (Esperar { (Test-Path $ini) -and (Select-String 'pausado = no' $ini -Quiet) } 4)
[V]::Mandar($BANDEJA, $CLIC_DERECHO); Start-Sleep 1; [V]::Teclas([byte[]](0x1B))
$null = Memoria 'despues del menu del icono'

foreach ($i in 1..3) {
  $antes = [V]::Proceso()
  Start-Process $Exe
  Bien "abrirlo otra vez muestra la ventana del mismo ($i)" ((Esperar { [V]::Visible() }) -and [V]::Proceso() -eq $antes)
  $null = Memoria "ventana abierta ($i)"
  if ($i -eq 1) { [V]::Foto("$PWD\ventana.png") }
  [V]::Mandar($CERRAR, 0)
  Bien "al cerrarla lo releva otro ($i)" (Esperar { $p = [V]::Proceso(); $p -ne 0 -and $p -ne $antes -and @(Get-Process mausi).Count -eq 1 })
  # El viejo lo suelta y el nuevo lo toma.
  [V]::Teclas($ATAJO); Bien "el nuevo tiene el atajo: pausa ($i)" (Esperar { Select-String 'pausado = si' $ini -Quiet } 4)
  [V]::Teclas($ATAJO); Bien "y reactiva ($i)" (Esperar { Select-String 'pausado = no' $ini -Quiet } 4)
  $m = Memoria "ventana cerrada ($i)"; Bien "ocupa menos de $TopeMB MB" ($m -lt $TopeMB)
}
[V]::Mandar($BANDEJA, $CLIC_DERECHO); Start-Sleep 1
[V]::Teclas([byte[]](0x26)); [V]::Teclas([byte[]](0x0D))
Bien 'se sale desde el menu' (Esperar { @(Get-Process mausi -ErrorAction SilentlyContinue).Count -eq 0 })
Get-Process mausi -ErrorAction SilentlyContinue | Stop-Process -Force
exit $fallas
