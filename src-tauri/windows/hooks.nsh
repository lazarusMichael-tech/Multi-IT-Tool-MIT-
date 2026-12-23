; Multi IT Tool (MIT) — NSIS Clean-Uninstall Hooks
; Ensures no WebView2 cache (EBWebView) or installer registry keys remain
; when the user genuinely uninstalls the app (preserving data during upgrades).

!macro NSIS_HOOK_POSTUNINSTALL
  ; Preserve app data and registry state during in-place updates (/UPDATE)
  ${If} $UpdateMode <> 1
    ; Clean up installer metadata registry keys even if the user left
    ; "Delete app data" unchecked (or ran a silent uninstall without /DELETEAPPDATA)
    DeleteRegKey SHCTX "${MANUPRODUCTKEY}"
    DeleteRegKey /ifempty SHCTX "${MANUKEY}"
    DeleteRegValue HKCU "${MANUPRODUCTKEY}" "Installer Language"
    DeleteRegKey /ifempty HKCU "${MANUPRODUCTKEY}"
    DeleteRegKey /ifempty HKCU "${MANUKEY}"

    ; Switch to current-user shell context for %LOCALAPPDATA% / %APPDATA%
    SetShellVarContext current

    ; Safety guard: never run RmDir /r if BUNDLEID is empty
    !if "${BUNDLEID}" != ""
      ; Remove LocalAppData\com.mit.multiittool.rust (${BUNDLEID} WebView2 EBWebView cache + localStorage)
      ${If} ${FileExists} "$LOCALAPPDATA\${BUNDLEID}\*.*"
        ; Give msedgewebview2.exe child processes a brief moment to release file locks
        Sleep 600
        RmDir /r "$LOCALAPPDATA\${BUNDLEID}"
        ${If} ${FileExists} "$LOCALAPPDATA\${BUNDLEID}\*.*"
          Sleep 1000
          RmDir /r /REBOOTOK "$LOCALAPPDATA\${BUNDLEID}"
        ${EndIf}
      ${EndIf}

      ; Remove AppData\Roaming\com.mit.multiittool.rust (${BUNDLEID}, if ever created)
      ${If} ${FileExists} "$APPDATA\${BUNDLEID}\*.*"
        RmDir /r "$APPDATA\${BUNDLEID}"
        ${If} ${FileExists} "$APPDATA\${BUNDLEID}\*.*"
          RmDir /r /REBOOTOK "$APPDATA\${BUNDLEID}"
        ${EndIf}
      ${EndIf}
    !endif

    ; Ensure $INSTDIR is not held as the current working directory,
    ; then remove it only if empty (never recursive on $INSTDIR for safety)
    SetOutPath "$TEMP"
    RMDir /REBOOTOK "$INSTDIR"
  ${EndIf}
!macroend
