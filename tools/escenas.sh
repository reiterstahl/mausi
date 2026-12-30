# Lo que se prueba, dentro del contenedor. Cada escena usa Mausi como una persona.
export DISPLAY=:9
APP="$HOME/.wine/drive_c/users/root/AppData/Roaming/Centeran/Mausi/mausi.ini"
probar() { timeout 30 wine probar.exe "$@" >/tmp/p.txt 2>&1; local r=$?; tail -1 /tmp/p.txt; return $r; }
# Midió, y algún cruce salió mal. Si el medidor se corta sale con otro número, y eso no cuenta.
difiere() { probar; [[ $? == 1 ]]; }
espera() { # espera a que se cumpla algo, hasta 15 s: las máquinas de GitHub son lentas
  for _ in $(seq 150); do eval "$1" 2>/dev/null && return 0; sleep .1; done; return 1; }
bien() { if eval "$2"; then echo "✔ $1"; else echo "FALLA $1"; [[ -f $APP ]] && cat "$APP"; cat /tmp/p.txt 2>/dev/null | tail -5; fi; }
visible() { [[ -n $(xdotool search --onlyvisible --name "$1" 2>/dev/null) ]]; }
# Le da el teclado a una ventana. Si se lo queda el gestor de ventanas de Linux, Wine no ve las teclas.
delante() { timeout 5 xdotool search --onlyvisible --name "$1" windowfocus --sync; sleep .3; }
cerrar() { delante '^Mausi$'; xdotool key Escape; }
atajo() { delante Notepad; xdotool key ctrl+alt+shift+m; } # con otro programa al frente
foto() { import -window "${2:-$W}" "/salida/$1.png"; }
# Dos veces: Mausi corrige el salto si el cursor venía del otro monitor.
ir() { xdotool mousemove --window "$W" "$1" "$2"; sleep .1; xdotool mousemove --window "$W" $(($1 + 1)) "$2"; sleep .1; }
clic() { ir "$1" "$2"; xdotool click 1; sleep .3; }
abrir() {
  wine mausi.exe --prueba >/dev/null 2>&1 &
  for _ in $(seq 100); do visible '^Mausi$' && break; sleep .2; done
  W=$(xdotool search --onlyvisible --name '^Mausi$' | tail -1); sleep 1
}
monitores() {
  xrandr --fb 6000x3840 --output DUMMY0 --mode H --pos 2160x1230 --primary --output DUMMY1 --mode V --pos 0x0
  xrandr >/dev/null # sin esta consulta, Wine no se entera del segundo
}
preparar() {
  Xorg :9 -config /etc/mausi-xorg.conf -noreset -logfile /tmp/x.log >/dev/null 2>&1 &
  for _ in $(seq 50); do xrandr >/dev/null 2>&1 && break; sleep .1; done
  xrandr --newmode H 533.25 3840 3888 3920 4000 2160 2163 2168 2222
  xrandr --newmode V 533.25 2160 2208 2240 2320 3840 3843 3848 3900
  xrandr --addmode DUMMY0 H; xrandr --addmode DUMMY1 V; monitores
  openbox >/dev/null 2>&1 &
  # Recién ahora: Wine se acuerda de los monitores que vio al crearse.
  timeout 60 wineboot -i >/dev/null 2>&1
  cp /exe/mausi.exe /exe/probar.exe /tmp/; cd /tmp || exit; abrir
  # 27" el vertical, 31,5" el horizontal y 5 cm más arriba de como los tiene Windows.
  clic 300 200; clic 536 510; xdotool type 27; xdotool key Return; sleep .3
  clic 560 250; clic 536 510; xdotool type 31,5; xdotool key Return; sleep .3
  for _ in 1 2 3 4 5; do xdotool key shift+Up; sleep .1; done; sleep .3
}

cruces() {
  bien "activo: misma altura" probar
  clic 800 46; foto pausa
  bien "en pausa, la prueba nota la diferencia" 'grep -q "pausado = si" "$APP" && difiere'
  clic 690 46; clic 505 584
  bien "con salto" 'grep -q "saltar = si" "$APP" && probar'
  bien "con salto, la esquina frena y más abajo salta" 'probar esquina'
}

ventana() {
  bien "diagonales escritas" 'grep -q "= 27 " "$APP" && grep -q "= 31.5 " "$APP"'
  foto ventana
  local antes; antes=$(cat "$APP")
  clic 536 510; xdotool type 900; xdotool key Return; sleep .3; foto rechazo
  bien "una diagonal imposible no se guarda" '[[ $antes == "$(cat "$APP")" ]]'
  ir 560 250; xdotool mousedown 1
  for d in 5 20 40 60; do xdotool mousemove --window "$W" $((560 - d / 4)) $((250 - d)); sleep .1; done
  foto arrastre; xdotool mouseup 1; sleep .4
  bien "arrastrar lo mueve" '[[ $antes != "$(cat "$APP")" ]]'
  antes=$(cat "$APP")
  clic 140 584; bien "la guía se abre" "espera \"visible '^Mausi, '\""; sleep 1
  xdotool mousemove 2100 2000; sleep .2; xdotool mousemove 2101 2000; sleep .3
  for _ in 1 2 3; do xdotool key Up; sleep .1; done; sleep .5
  import -window root -resize 25% /salida/guia.png
  xdotool key Escape; bien "Esc la cierra" "espera \"! visible '^Mausi, '\""
  bien "Esc no cambia nada" '[[ $antes == "$(cat "$APP")" ]]'
  delante '^Mausi$' # recién cerrada la guía, el teclado puede haber quedado en el gestor de ventanas
  clic 140 584; espera "visible '^Mausi, '"; sleep 1
  for _ in 1 2 3; do xdotool key Up; sleep .1; done; xdotool key Return; espera "! visible '^Mausi, '"; sleep .3
  bien "Enter guarda" '[[ $antes != "$(cat "$APP")" ]]'
}

sistema() {
  local clave='HKCU\Software\Microsoft\Windows\CurrentVersion\Run'
  clic 300 584; foto arranque
  bien "se anota para iniciar con Windows" 'wine reg query "$clave" /v Centeran.Mausi 2>/dev/null | grep -q -- --segundo-plano'
  clic 300 584; bien "se borra" '! wine reg query "$clave" /v Centeran.Mausi >/dev/null 2>&1'
  bien "respeta el cursor encerrado por un juego" 'probar jaula'
  local antes; antes=$(cat "$APP")
  xrandr --output DUMMY1 --off; sleep 2.5; foto uno
  monitores; sleep 2.5
  bien "vuelve el monitor y vuelve su acomodo" '[[ $antes == "$(cat "$APP")" ]] && probar boton'
  W=$(xdotool search --onlyvisible --name '^Mausi$' | tail -1)
  clic 440 20; xdotool key Escape
  bien "Esc esconde la ventana" "espera \"! visible '^Mausi\\$'\""
  bien "escondido sigue trabajando" probar
  timeout 15 wine mausi.exe >/dev/null 2>&1
  bien "abrirlo otra vez muestra la misma" "espera \"visible '^Mausi\\$'\" && [[ \$(xdotool search --name '^Mausi\$' | wc -l) == 1 ]]"
}

# La ventana al 200 %, para mirarla.
aspecto() {
  xdotool key Escape; sleep .5
  wine reg add 'HKCU\Control Panel\Desktop' /v LogPixels /t REG_DWORD /d 192 /f >/dev/null 2>&1
  wineserver -k; sleep 1
  wine mausi.exe --prueba >/dev/null 2>&1 &
  for _ in $(seq 100); do visible '^Mausi$' && break; sleep .02; done
  W=$(xdotool search --onlyvisible --name '^Mausi$' | tail -1)
  sleep 1; foto doble; bien "al 200 % la ventana mide el doble" '[[ $(identify -format %w /salida/doble.png) == 1760 ]]'
}

idiomas() {
  # Este Wine está en inglés, así que arranca en inglés.
  foto en; clic 690 46; clic 800 46; sleep .2; foto en-pausa; clic 690 46
  clic 140 584; bien "la guía, en inglés" "espera \"visible '^Mausi, guide line'\""
  # Dibujada en los dos monitores, no solo abierta.
  tinta() { [[ $(import -window root -crop "1x1+$1" -depth 8 txt:- | grep -c 16181D) == 1 ]]; }
  local t0=$EPOCHREALTIME; bien "se dibuja en las dos pantallas" "espera 'tinta 40+3700 && tinta 5900+3300'"
  echo "tardó $(python3 -c "print(round($EPOCHREALTIME - $t0, 1))") s"
  import -window root -resize 50% /salida/guia-en.png; xdotool key Escape; sleep .3
  timeout 15 wine probar.exe menu; sleep .7; import -window root /tmp/menu.png
  # Cuarto renglón, «Language»; adentro, el segundo.
  xdotool key Down Down Down Down Right; sleep .4; import -window root /salida/menu.png
  xdotool key Down Return; sleep .5; foto es
  bien "se elige español" 'grep -q "^idioma = es" "$APP"'
  clic 536 510; xdotool type 26.7; sleep .2; foto coma; xdotool key Return; sleep .3
  bien "el punto vale como coma" 'grep -q "= 26.7 " "$APP"'
  clic 140 584; bien "la guía, en español" "espera \"visible '^Mausi, l'\""; sleep .5; xdotool key Escape; sleep .3
  wineserver -k; sleep 1; abrir; foto es-otra-vez
  bien "se acuerda" 'grep -q "^idioma = es" "$APP" && probar'
}

sesion() {
  for _ in $(seq 15); do
    for x in 800 690; do xdotool mousemove --window "$W" $x 46 click 1; sleep .02; done
  done; sleep .5
  bien "tras 15 pausas rápidas queda activo" 'grep -q "pausado = no" "$APP" && probar'
  local antes; antes=$(cat "$APP")
  clic 140 584; bien "la guía se abre" "espera \"visible '^Mausi, '\""; sleep 1
  for _ in 1 2 3; do xdotool key Up; sleep .1; done
  timeout 15 wine probar.exe desbloqueo
  bien "al desbloquear se cierra" "espera \"! visible '^Mausi, '\""; sleep .5
  bien "sin guardar lo que estaba a medias" '[[ $antes == "$(cat "$APP")" ]] && probar'
  bien "no quedan temporales" '[[ $(ls "$(dirname "$APP")" | wc -l) == 1 ]]'
}

proceso() { grep -lsa '[\]mausi[.]exe' /proc/[0-9]*/cmdline | cut -d/ -f3 | sort | tr '\n' ' '; }

# Espera a que otro proceso, y uno solo, ocupe el lugar del que había. Recién entonces tiene el atajo.
relevado() {
  espera "[[ -n \$(proceso) && \$(proceso) != '$1' && \$(proceso | wc -w) == 1 ]]"; local r=$?; sleep .5; return $r
}

relevo() {
  local antes viejo nuevo; antes=$(cat "$APP")
  for v in 1 2 3; do
    viejo=$(proceso); cerrar
    espera "! visible '^Mausi\$'"; sleep 1.5; nuevo=$(proceso)
    echo "de $viejo a $nuevo"
    bien "al cerrar la ventana sigue uno nuevo ($v)" '[[ -n $nuevo && $nuevo != "$viejo" && $(wc -w <<<"$nuevo") == 1 ]]'
    timeout 15 wine mausi.exe >/dev/null 2>&1
    bien "y vuelve a abrir la ventana ($v)" "espera \"visible '^Mausi\\$'\""; sleep 1
    W=$(xdotool search --onlyvisible --name '^Mausi$' | tail -1)
  done
  foto relevo; cerrar; sleep 1.5
  bien "con el mismo acomodo y la misma altura" '[[ $antes == "$(cat "$APP")" ]] && probar'
}

# Todo lo que puede salir mal, a propósito.
fallas() {
  wine notepad >/dev/null 2>&1 & espera 'visible Notepad'
  local viejo; viejo=$(proceso)
  atajo; bien "el atajo pausa" "espera 'grep -q \"pausado = si\" \"\$APP\"'"
  timeout 15 wine probar.exe reabrir
  bien "abrirla en medio del relevo la abre en el nuevo" "relevado '$viejo' && espera \"visible '^Mausi\\$'\""; sleep 1
  viejo=$(proceso); cerrar; relevado "$viejo"; atajo
  bien "el atajo reactiva con la ventana cerrada" "espera 'grep -q \"pausado = no\" \"\$APP\"' && probar"

  # El que releva no llega a trabajar: sigue el de antes.
  timeout 15 wine mausi.exe; sleep 1; viejo=$(proceso)
  mv mausi.exe bueno.exe; cp "$HOME/.wine/drive_c/windows/system32/hostname.exe" mausi.exe
  cerrar; local desde=$SECONDS; sleep 1
  bien "mientras espera al nuevo, sigue corrigiendo" probar
  # Se rinde a los 5 s, y ahí vuelve a tomar el atajo.
  while (( SECONDS - desde < 7 )); do sleep .2; done
  bien "si el nuevo no arranca, sigue el de antes" "[[ \$(proceso) == '$viejo' ]] && probar"
  mv bueno.exe mausi.exe; atajo
  bien "y recupera el atajo" "espera 'grep -q \"pausado = si\" \"\$APP\"'"; atajo; sleep .5
}

rechazo() {
  cerrar; sleep 1.5; wineserver -k; sleep .5
  MAUSI_FALLA=3 abrir; foto rechazado
  bien "rechazado, no corrige" 'difiere'; sleep 5
  bien "insiste hasta que Windows lo acepta" probar; foto aceptado
  # El nuevo hereda la falla: Windows lo rechaza, se va solo y sigue el de antes.
  W=$(xdotool search --onlyvisible --name '^Mausi$' | tail -1); clic 440 20
  local viejo; viejo=$(proceso); cerrar; sleep 6
  bien "si Windows rechaza al nuevo, sigue el de antes" "[[ \$(proceso) == '$viejo' ]] && probar"
}

sordo() {
  cerrar; sleep 1.5; wineserver -k; sleep .5
  MAUSI_FALLA=sordo abrir
  bien "sin el gancho, la prueba nota la diferencia" 'difiere'
  xdotool mousemove 3000 2000; sleep 11; xdotool mousemove 3010 2000; sleep 11
  bien "se da cuenta solo y se vuelve a enganchar" probar
}

disco() {
  local viejo d; viejo=$(proceso); d=$(dirname "$APP")
  mv "$d" "$d.antes"; touch "$d"
  clic 560 250; xdotool key Up; sleep .3; foto sin-guardar; cerrar; sleep 1.5
  bien "sin poder guardar, no se releva y no pierde el cambio" "[[ \$(proceso) == '$viejo' ]]"
  rm "$d"; mv "$d.antes" "$d"
  timeout 15 wine mausi.exe; sleep 1; W=$(xdotool search --onlyvisible --name '^Mausi$' | tail -1)
  clic 560 250; local antes; antes=$(cat "$APP"); xdotool key Up; sleep .5
  bien "cuando puede, guarda todo" '[[ $antes != "$(cat "$APP")" ]]'
  cerrar; sleep 1.5; bien "y se releva" "[[ \$(proceso) != '$viejo' ]] && probar"
}
