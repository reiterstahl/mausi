; Instalador de Mouser. Se instala por usuario, sin permisos de administrador.
; Lo compila tools/compilar.sh: makensis -DVERSION=x.y.z instalador/mouser.nsi
;
; Silencioso: Instalar-Mouser.exe /S. Si Mouser estaba abierto, lo cierra y lo vuelve a abrir.

Unicode true
!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "FileFunc.nsh"
!include "WinVer.nsh"
!include "x64.nsh"

Name "Mouser"
OutFile "..\dist\Instalar-Mouser-${VERSION}.exe"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\Mouser"
SetCompressor /SOLID lzma
SetDateSave off
ManifestDPIAware true
BrandingText "Mouser ${VERSION}"

VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Mouser"
VIAddVersionKey "FileDescription" "Instalador de Mouser"
VIAddVersionKey "LegalCopyright" "GPL-3.0"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"

; Hay otro programa que se llama Mouser: lo que se anota en Windows lleva «Centeran».
!define DESINSTALAR "Software\Microsoft\Windows\CurrentVersion\Uninstall\Centeran.Mouser"
!define INICIO "Software\Microsoft\Windows\CurrentVersion\Run"
!define ORDEN_DE_INICIO '"$INSTDIR\mouser.exe" --segundo-plano'

Var Abierto

!define MUI_ICON "..\recursos\mouser.ico"
!define MUI_UNICON "..\recursos\mouser.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "costado.bmp"
!define MUI_FINISHPAGE_TITLE "$(T_LISTO)"
!define MUI_FINISHPAGE_TEXT "$(T_DONDE)"
!define MUI_FINISHPAGE_RUN "$INSTDIR\mouser.exe"
!define MUI_FINISHPAGE_RUN_TEXT "$(T_ABRIR)"
!define MUI_FINISHPAGE_NOREBOOTSUPPORT

!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Spanish"

LangString T_LISTO ${LANG_SPANISH} "Mouser está listo"
LangString T_LISTO ${LANG_ENGLISH} "Mouser is ready"
LangString T_DONDE ${LANG_SPANISH} "Acomodá las pantallas como están en tu mesa y marcá «Iniciar con Windows».$\r$\n$\r$\nDespués queda junto al reloj. También está en el menú Inicio."
LangString T_DONDE ${LANG_ENGLISH} "Arrange the screens the way they sit on your desk and check $\"Start with Windows$\".$\r$\n$\r$\nAfter that it stays next to the clock. You will also find it in the Start menu."
LangString T_ABRIR ${LANG_SPANISH} "Abrir Mouser"
LangString T_ABRIR ${LANG_ENGLISH} "Open Mouser"
LangString T_SISTEMA ${LANG_SPANISH} "Mouser necesita Windows 10 o posterior, de 64 bits."
LangString T_SISTEMA ${LANG_ENGLISH} "Mouser needs 64-bit Windows 10 or later."
LangString T_NO_CIERRA ${LANG_SPANISH} "Mouser sigue abierto. Salí desde su icono junto al reloj y probá de nuevo."
LangString T_NO_CIERRA ${LANG_ENGLISH} "Mouser is still open. Exit from its icon next to the clock and try again."

Function .onInit
  ${IfNot} ${RunningX64}
  ${OrIfNot} ${AtLeastWin10}
    MessageBox MB_OK|MB_ICONSTOP "$(T_SISTEMA)" /SD IDOK
    Abort
  ${EndIf}
FunctionEnd

!define /ifndef SYNCHRONIZE 0x00100000
!define /ifndef WM_DESTROY 0x0002
; Mouser guarda cada cambio al hacerlo: cerrarlo no pierde nada. WM_CLOSE solo esconde la ventana; con WM_DESTROY
; saca el icono y termina, también en las versiones anteriores al instalador.
!macro CERRAR_MOUSER
  StrCpy $Abierto 0
  ${For} $1 1 10
    FindWindow $0 "MouserVentana"
    ${If} $0 P= 0
      ${Break}
    ${EndIf}
    StrCpy $Abierto 1
    ; Se espera al proceso y no a la ventana: mientras viva, mouser.exe no se puede reemplazar.
    System::Call 'user32::GetWindowThreadProcessId(p r0, *i .r2)'
    System::Call 'kernel32::OpenProcess(i ${SYNCHRONIZE}, i 0, i r2) p .r3'
    System::Call 'user32::PostMessage(p r0, i ${WM_DESTROY}, p 0, p 0)'
    System::Call 'kernel32::WaitForSingleObject(p r3, i 1500)'
    System::Call 'kernel32::CloseHandle(p r3)'
    Sleep 50
  ${Next}
  FindWindow $0 "MouserVentana"
  ${If} $0 P<> 0
    MessageBox MB_OK|MB_ICONEXCLAMATION "$(T_NO_CIERRA)" /SD IDOK
    SetErrorLevel 2
    Abort
  ${EndIf}
!macroend

Section "Mouser"
  !insertmacro CERRAR_MOUSER
  SetOutPath "$INSTDIR"
  File "..\dist\mouser.exe"
  File "..\dist\LICENCIAS.txt"
  File "..\LICENSE"
  WriteUninstaller "$INSTDIR\Desinstalar.exe"
  CreateShortcut "$SMPROGRAMS\Mouser.lnk" "$INSTDIR\mouser.exe"

  ; Si ya iniciaba con Windows desde otra carpeta, ahora inicia este. Hasta la 0.4 se anotaba como «Mouser», igual que
  ; el otro programa, que no usa el parámetro.
  ReadRegStr $0 HKCU "${INICIO}" "Centeran.Mouser"
  ReadRegStr $1 HKCU "${INICIO}" "Mouser"
  StrCpy $2 $1 "" -16
  ${If} $2 == " --segundo-plano"
    DeleteRegValue HKCU "${INICIO}" "Mouser"
    StrCpy $0 $1
  ${EndIf}
  ${If} $0 != ""
    WriteRegStr HKCU "${INICIO}" "Centeran.Mouser" '${ORDEN_DE_INICIO}'
  ${EndIf}

  WriteRegStr HKCU "${DESINSTALAR}" "DisplayName" "Mouser"
  WriteRegStr HKCU "${DESINSTALAR}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${DESINSTALAR}" "Publisher" "Centeran"
  WriteRegStr HKCU "${DESINSTALAR}" "URLInfoAbout" "https://github.com/reiterstahl/mouser"
  WriteRegStr HKCU "${DESINSTALAR}" "DisplayIcon" "$INSTDIR\mouser.exe,0"
  WriteRegStr HKCU "${DESINSTALAR}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${DESINSTALAR}" "UninstallString" '"$INSTDIR\Desinstalar.exe"'
  WriteRegStr HKCU "${DESINSTALAR}" "QuietUninstallString" '"$INSTDIR\Desinstalar.exe" /S'
  WriteRegDWORD HKCU "${DESINSTALAR}" "NoModify" 1
  WriteRegDWORD HKCU "${DESINSTALAR}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKCU "${DESINSTALAR}" "EstimatedSize" $0

  ${If} $Abierto == 1
    Exec '"$INSTDIR\mouser.exe" --segundo-plano'
  ${EndIf}
SectionEnd

Section "Uninstall"
  !insertmacro CERRAR_MOUSER
  ReadRegStr $0 HKCU "${INICIO}" "Centeran.Mouser"
  ${If} $0 == '${ORDEN_DE_INICIO}'
    DeleteRegValue HKCU "${INICIO}" "Centeran.Mouser"
  ${EndIf}
  DeleteRegKey HKCU "${DESINSTALAR}"
  Delete "$SMPROGRAMS\Mouser.lnk"
  ; Archivo por archivo: nunca se borra una carpeta con cosas ajenas adentro.
  Delete "$INSTDIR\mouser.exe"
  Delete "$INSTDIR\LICENCIAS.txt"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\Desinstalar.exe"
  RMDir "$INSTDIR"
  Delete "$APPDATA\Centeran\Mouser\mouser.ini"
  RMDir "$APPDATA\Centeran\Mouser"
  RMDir "$APPDATA\Centeran"
SectionEnd
