; Instalador de Mausi. Se instala por usuario, sin permisos de administrador.
; Lo compila tools/compilar.sh: makensis -DVERSION=x.y.z instalador/mausi.nsi
;
; Silencioso: Instalar-Mausi.exe /S. Si Mausi estaba abierto, lo cierra y lo vuelve a abrir.

Unicode true
!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "FileFunc.nsh"
!include "WinVer.nsh"
!include "x64.nsh"

Name "Mausi"
OutFile "..\dist\Instalar-Mausi-${VERSION}.exe"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\Mausi"
SetCompressor /SOLID lzma
SetDateSave off
ManifestDPIAware true
BrandingText "Mausi ${VERSION}"

VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Mausi"
VIAddVersionKey "FileDescription" "Instalador de Mausi"
VIAddVersionKey "LegalCopyright" "GPL-3.0"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"

!define DESINSTALAR "Software\Microsoft\Windows\CurrentVersion\Uninstall\Centeran.Mausi"
; Mausi se llamó Mouser hasta la 0.5.
!define DESINSTALAR_MOUSER "Software\Microsoft\Windows\CurrentVersion\Uninstall\Centeran.Mouser"
!define INICIO "Software\Microsoft\Windows\CurrentVersion\Run"
!define ORDEN_DE_INICIO '"$INSTDIR\mausi.exe" --segundo-plano'

Var Abierto

!define MUI_ICON "..\recursos\mausi.ico"
!define MUI_UNICON "..\recursos\mausi.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "costado.bmp"
!define MUI_FINISHPAGE_TITLE "$(T_LISTO)"
!define MUI_FINISHPAGE_TEXT "$(T_DONDE)"
!define MUI_FINISHPAGE_RUN "$INSTDIR\mausi.exe"
!define MUI_FINISHPAGE_RUN_TEXT "$(T_ABRIR)"
!define MUI_FINISHPAGE_NOREBOOTSUPPORT

!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Spanish"

LangString T_LISTO ${LANG_SPANISH} "Mausi está listo"
LangString T_LISTO ${LANG_ENGLISH} "Mausi is ready"
LangString T_DONDE ${LANG_SPANISH} "Acomodá las pantallas como están en tu mesa y marcá «Iniciar con Windows».$\r$\n$\r$\nDespués queda junto al reloj. También está en el menú Inicio."
LangString T_DONDE ${LANG_ENGLISH} "Arrange the screens the way they sit on your desk and check $\"Start with Windows$\".$\r$\n$\r$\nAfter that it stays next to the clock. You will also find it in the Start menu."
LangString T_ABRIR ${LANG_SPANISH} "Abrir Mausi"
LangString T_ABRIR ${LANG_ENGLISH} "Open Mausi"
LangString T_SISTEMA ${LANG_SPANISH} "Mausi necesita Windows 10 o posterior, de 64 bits."
LangString T_SISTEMA ${LANG_ENGLISH} "Mausi needs 64-bit Windows 10 or later."
LangString T_NO_CIERRA ${LANG_SPANISH} "Mausi sigue abierto. Salí desde su icono junto al reloj y probá de nuevo."
LangString T_NO_CIERRA ${LANG_ENGLISH} "Mausi is still open. Exit from its icon next to the clock and try again."

Function .onInit
  ${IfNot} ${RunningX64}
  ${OrIfNot} ${AtLeastWin10}
    MessageBox MB_OK|MB_ICONSTOP "$(T_SISTEMA)" /SD IDOK
    Abort
  ${EndIf}
FunctionEnd

!define /ifndef SYNCHRONIZE 0x00100000
!define /ifndef WM_DESTROY 0x0002
; Guarda cada cambio al hacerlo: cerrarlo no pierde nada. WM_CLOSE solo esconde la ventana; con WM_DESTROY saca el
; icono y termina, también en las versiones anteriores al instalador.
!macro CERRAR CLASE
  ${For} $1 1 10
    FindWindow $0 "${CLASE}"
    ${If} $0 P= 0
      ${Break}
    ${EndIf}
    StrCpy $Abierto 1
    ; Se espera al proceso y no a la ventana: mientras viva, el .exe no se puede reemplazar.
    System::Call 'user32::GetWindowThreadProcessId(p r0, *i .r2)'
    System::Call 'kernel32::OpenProcess(i ${SYNCHRONIZE}, i 0, i r2) p .r3'
    System::Call 'user32::PostMessage(p r0, i ${WM_DESTROY}, p 0, p 0)'
    System::Call 'kernel32::WaitForSingleObject(p r3, i 1500)'
    System::Call 'kernel32::CloseHandle(p r3)'
    Sleep 50
  ${Next}
  FindWindow $0 "${CLASE}"
  ${If} $0 P<> 0
    MessageBox MB_OK|MB_ICONEXCLAMATION "$(T_NO_CIERRA)" /SD IDOK
    SetErrorLevel 2
    Abort
  ${EndIf}
!macroend

Section "Mausi"
  StrCpy $Abierto 0
  !insertmacro CERRAR "MouserVentana"
  !insertmacro CERRAR "MausiVentana"
  SetOutPath "$INSTDIR"
  File "..\dist\mausi.exe"
  File "..\dist\LICENCIAS.txt"
  File "..\LICENSE"
  WriteUninstaller "$INSTDIR\Desinstalar.exe"
  CreateShortcut "$SMPROGRAMS\Mausi.lnk" "$INSTDIR\mausi.exe"

  ; Si ya iniciaba con Windows desde otra carpeta, o como Mouser, ahora inicia este. Hasta la 0.4 se anotaba como
  ; «Mouser», igual que otro programa, que no usa el parámetro.
  ReadRegStr $0 HKCU "${INICIO}" "Centeran.Mausi"
  ReadRegStr $1 HKCU "${INICIO}" "Centeran.Mouser"
  ${If} $1 != ""
    DeleteRegValue HKCU "${INICIO}" "Centeran.Mouser"
    StrCpy $0 $1
  ${EndIf}
  ReadRegStr $1 HKCU "${INICIO}" "Mouser"
  StrCpy $2 $1 "" -16
  ${If} $2 == " --segundo-plano"
    DeleteRegValue HKCU "${INICIO}" "Mouser"
    StrCpy $0 $1
  ${EndIf}
  ${If} $0 != ""
    WriteRegStr HKCU "${INICIO}" "Centeran.Mausi" '${ORDEN_DE_INICIO}'
  ${EndIf}

  ; El acomodo se muda antes de desinstalar a Mouser, que lo borraría.
  ${IfNot} ${FileExists} "$APPDATA\Centeran\Mausi\mausi.ini"
  ${AndIf} ${FileExists} "$APPDATA\Centeran\Mouser\mouser.ini"
    CreateDirectory "$APPDATA\Centeran\Mausi"
    Rename "$APPDATA\Centeran\Mouser\mouser.ini" "$APPDATA\Centeran\Mausi\mausi.ini"
  ${EndIf}
  ReadRegStr $0 HKCU "${DESINSTALAR_MOUSER}" "InstallLocation"
  ${If} $0 != ""
  ${AndIf} ${FileExists} "$0\Desinstalar.exe"
    ; Con _?= se espera a que termine. Así no puede borrarse a sí mismo.
    ExecWait '"$0\Desinstalar.exe" /S _?=$0'
    Delete "$0\Desinstalar.exe"
    RMDir "$0"
  ${EndIf}

  WriteRegStr HKCU "${DESINSTALAR}" "DisplayName" "Mausi"
  WriteRegStr HKCU "${DESINSTALAR}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${DESINSTALAR}" "Publisher" "Centeran"
  WriteRegStr HKCU "${DESINSTALAR}" "URLInfoAbout" "https://github.com/reiterstahl/mausi"
  WriteRegStr HKCU "${DESINSTALAR}" "DisplayIcon" "$INSTDIR\mausi.exe,0"
  WriteRegStr HKCU "${DESINSTALAR}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${DESINSTALAR}" "UninstallString" '"$INSTDIR\Desinstalar.exe"'
  WriteRegStr HKCU "${DESINSTALAR}" "QuietUninstallString" '"$INSTDIR\Desinstalar.exe" /S'
  WriteRegDWORD HKCU "${DESINSTALAR}" "NoModify" 1
  WriteRegDWORD HKCU "${DESINSTALAR}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKCU "${DESINSTALAR}" "EstimatedSize" $0

  ${If} $Abierto == 1
    Exec '"$INSTDIR\mausi.exe" --segundo-plano'
  ${EndIf}
SectionEnd

Section "Uninstall"
  !insertmacro CERRAR "MausiVentana"
  ReadRegStr $0 HKCU "${INICIO}" "Centeran.Mausi"
  ${If} $0 == '${ORDEN_DE_INICIO}'
    DeleteRegValue HKCU "${INICIO}" "Centeran.Mausi"
  ${EndIf}
  DeleteRegKey HKCU "${DESINSTALAR}"
  Delete "$SMPROGRAMS\Mausi.lnk"
  ; Archivo por archivo: nunca se borra una carpeta con cosas ajenas adentro.
  Delete "$INSTDIR\mausi.exe"
  Delete "$INSTDIR\LICENCIAS.txt"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\Desinstalar.exe"
  RMDir "$INSTDIR"
  Delete "$APPDATA\Centeran\Mausi\mausi.ini"
  RMDir "$APPDATA\Centeran\Mausi"
  RMDir "$APPDATA\Centeran"
SectionEnd
