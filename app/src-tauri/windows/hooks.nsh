; Vor dem Kopieren: Programme der App beenden, die noch aus dem Installations-Ordner laufen.
; Sonst sperrt Windows Dateien wie ggml-base.dll, und der Installer meldet „Error opening file for writing“.
; Beendet werden nur llama-server und piper aus $INSTDIR, keine anderen Programme mit gleichem Namen.
!macro KD_KINDER_BEENDEN
  DetailPrint "Laufende Teile der App beenden …"
  nsExec::Exec `powershell -NoProfile -NonInteractive -ExecutionPolicy Bypass -Command "Get-Process llama-server,piper -ErrorAction SilentlyContinue | Where-Object { $$_.Path -like '$INSTDIR\*' } | Stop-Process -Force -ErrorAction SilentlyContinue"`
  Pop $0
  Sleep 800
!macroend

; Ist eine Datei danach noch gesperrt (zum Beispiel durch einen Virenscanner), wird sie umbenannt.
; Windows erlaubt das auch bei geladenen DLLs. Die alte Datei löscht Windows beim nächsten Neustart.
!macro KD_FREIMACHEN ORDNER MUSTER
  FindFirst $R8 $R9 "${ORDNER}\${MUSTER}"
  ${DoWhile} $R9 != ""
    Delete "${ORDNER}\$R9"
    ${If} ${FileExists} "${ORDNER}\$R9"
      Delete "${ORDNER}\$R9.alt"
      Rename "${ORDNER}\$R9" "${ORDNER}\$R9.alt"
      Delete /REBOOTOK "${ORDNER}\$R9.alt"
    ${EndIf}
    FindNext $R8 $R9
  ${Loop}
  FindClose $R8
!macroend

; Die App hieß früher „Klassik Direkt“ und danach „Deutsch.Klassik.Direkt“. Windows kennt jeden Namen
; als eigenes Programm. Ist eine alte Fassung noch installiert, wird sie still entfernt. /UPDATE: Sprach-Modell,
; Stimmen, eigene Texte und Lizenz bleiben (sie liegen im Daten-Ordner der App, der Name dort ändert sich nicht).
!macro KD_ALTE_APP_ENTFERNEN ALTER_NAME
  ReadRegStr $R7 SHCTX "Software\Microsoft\Windows\CurrentVersion\Uninstall\${ALTER_NAME}" "UninstallString"
  ReadRegStr $R6 SHCTX "Software\${MANUFACTURER}\${ALTER_NAME}" ""
  ${If} $R7 != ""
  ${AndIf} $R6 != ""
    DetailPrint "Alte Fassung „${ALTER_NAME}“ entfernen …"
    nsExec::Exec `powershell -NoProfile -NonInteractive -ExecutionPolicy Bypass -Command "Get-Process -ErrorAction SilentlyContinue | Where-Object { $$_.Path -like '$R6\*' } | Stop-Process -Force -ErrorAction SilentlyContinue"`
    Pop $0
    Sleep 800
    ExecWait `$R7 /S /UPDATE _?=$R6` $0
    Delete "$R6\uninstall.exe"
    RMDir "$R6"
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro KD_ALTE_APP_ENTFERNEN "Klassik Direkt"
  !insertmacro KD_ALTE_APP_ENTFERNEN "Deutsch.Klassik.Direkt"
  !insertmacro KD_KINDER_BEENDEN
  !insertmacro KD_FREIMACHEN "$INSTDIR\ressourcen\bin" "*.dll"
  !insertmacro KD_FREIMACHEN "$INSTDIR\ressourcen\bin" "*.exe"
  !insertmacro KD_FREIMACHEN "$INSTDIR\ressourcen\bin\piper" "*.dll"
  !insertmacro KD_FREIMACHEN "$INSTDIR\ressourcen\bin\piper" "*.exe"
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro KD_KINDER_BEENDEN
!macroend

; Nach dem Deinstallieren: Sprach-Modell (etwa 2,7 GB) und Stimmen löschen. Bei einem Update nicht.
; Eigene Texte, Einstellungen und Lizenz bleiben. Sie löscht nur das Kästchen „Delete the application data“.
!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    SetShellVarContext current
    DetailPrint "Sprach-Modell und Stimmen löschen …"
    RMDir /r "$APPDATA\${BUNDLEID}\modelle"
    RMDir /r "$APPDATA\${BUNDLEID}\stimmen"
  ${EndIf}
!macroend
