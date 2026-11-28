; Vor dem Kopieren: Programme der App beenden, die noch aus dem Installations-Ordner laufen.
; Sonst sperrt Windows Dateien wie ggml-base.dll, und der Installer meldet „Error opening file for writing“.
; Beendet werden nur llama-server und piper aus $INSTDIR, keine anderen Programme mit gleichem Namen.
!macro KD_KINDER_BEENDEN
  DetailPrint "Laufende Teile der App beenden …"
  nsExec::Exec `powershell -NoProfile -NonInteractive -ExecutionPolicy Bypass -Command "Get-Process llama-server,piper -ErrorAction SilentlyContinue | Where-Object { $$_.Path -like '$INSTDIR\*' } | Stop-Process -Force -ErrorAction SilentlyContinue"`
  Pop $0
  Sleep 800
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro KD_KINDER_BEENDEN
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
