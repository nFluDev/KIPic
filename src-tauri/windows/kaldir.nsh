; Kaldırırken "Sistemle başlat" kaydını da sil (tauri-plugin-autostart: HKCU\...\Run\KIPic).
!macro NSIS_HOOK_POSTUNINSTALL
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "KIPic"
!macroend
