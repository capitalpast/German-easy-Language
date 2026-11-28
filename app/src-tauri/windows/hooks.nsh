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
