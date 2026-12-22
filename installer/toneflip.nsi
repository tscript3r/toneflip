; Toneflip's installer. It works without administrator rights. Build it with: npm run installer
Unicode true
SetCompressor /SOLID lzma
RequestExecutionLevel user
ManifestDPIAware true
ManifestSupportedOS Win10

!include MUI2.nsh
!include LogicLib.nsh
!include FileFunc.nsh

!define RUN "Software\Microsoft\Windows\CurrentVersion\Run"
!define APPROVED "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"
!define UNINSTALL "Software\Microsoft\Windows\CurrentVersion\Uninstall\Toneflip"

Name "Toneflip"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\Toneflip"
InstallDirRegKey HKCU "${UNINSTALL}" "InstallLocation"
BrandingText " "

VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Toneflip"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "FileDescription" "Toneflip setup"
VIAddVersionKey "LegalCopyright" "MIT licence"

!define MUI_ICON "..\assets\icons\app\icon.ico"
!define MUI_UNICON "..\assets\icons\app\icon.ico"
; The logo from assets/icons/app/icon-256.png, at the size that this page has room for.
!define MUI_WELCOMEFINISHPAGE_BITMAP "side.bmp"
!define MUI_WELCOMEPAGE_TITLE "Toneflip ${VERSION}"
!define MUI_WELCOMEPAGE_TEXT "Each program or game gets its own monitor picture. When it is gone, your normal picture comes back.$\r$\n$\r$\nToneflip is installed only for you and needs no administrator rights. It starts with Windows and waits in the tray. You can turn that off in its settings."
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_TITLE "Toneflip is installed"
!define MUI_FINISHPAGE_TEXT "You find it in the Start menu and next to the clock."
!define MUI_FINISHPAGE_RUN "$INSTDIR\toneflip.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Start Toneflip"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

; Sets the error flag if a program file is still in use.
!macro CheckFree file
  ${If} ${FileExists} "$INSTDIR\${file}"
    FileOpen $1 "$INSTDIR\${file}" a
    FileClose $1
  ${EndIf}
!macroend

; Asks a running Toneflip to end. It then brings the Desktop profile back and closes its window.
!macro CloseToneflip un
  Function ${un}CloseToneflip
    ${Do}
      FindWindow $0 "Toneflip"
      ${If} $0 <> 0
        System::Call 'user32::PostMessageW(p r0, i ${WM_CLOSE}, p 0, p 0)'
      ${EndIf}
      ${For} $2 1 80
        ClearErrors
        !insertmacro CheckFree "toneflip.exe"
        !insertmacro CheckFree "toneflip-window.exe"
        ${IfNot} ${Errors}
          Return
        ${EndIf}
        Sleep 100
      ${Next}
      MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "Toneflip is still running. Quit it from its icon next to the clock, then try again." /SD IDCANCEL IDRETRY +2
      Abort
    ${Loop}
  FunctionEnd
!macroend
!insertmacro CloseToneflip ""
!insertmacro CloseToneflip "un."

Section
  Call CloseToneflip
  SetOutPath "$INSTDIR"
  File "..\target\release\toneflip.exe"
  File "..\target\release\toneflip-window.exe"
  File "..\target\installer\licences.html"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Toneflip.lnk" "$INSTDIR\toneflip.exe"

  ; A new installation starts with Windows, even if an earlier one has left its profiles. An update changes nothing.
  ReadRegStr $0 HKCU "${UNINSTALL}" "InstallLocation"
  ${If} $0 == ""
    WriteRegStr HKCU "${RUN}" "Toneflip" '"$INSTDIR\toneflip.exe" --background'
    DeleteRegValue HKCU "${APPROVED}" "Toneflip"
  ${EndIf}

  WriteRegStr HKCU "${UNINSTALL}" "DisplayName" "Toneflip"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayIcon" "$INSTDIR\toneflip.exe"
  WriteRegStr HKCU "${UNINSTALL}" "Publisher" "Toneflip contributors"
  WriteRegStr HKCU "${UNINSTALL}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${UNINSTALL}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINSTALL}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKCU "${UNINSTALL}" "EstimatedSize" $0
SectionEnd

Section "Uninstall"
  Call un.CloseToneflip
  MessageBox MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2 "Also delete your profiles?$\r$\n$\r$\nKeep them if you may install Toneflip again." /SD IDNO IDNO +2
  RMDir /r "$APPDATA\Toneflip"

  Delete "$INSTDIR\toneflip.exe"
  Delete "$INSTDIR\toneflip-window.exe"
  Delete "$INSTDIR\licences.html"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Toneflip.lnk"
  ; The window's browser data. WebView2 may need a moment to let go of it.
  ${For} $0 1 50
    RMDir /r "$LOCALAPPDATA\toneflip"
    ${IfNot} ${FileExists} "$LOCALAPPDATA\toneflip\*.*"
      ${Break}
    ${EndIf}
    Sleep 100
  ${Next}

  DeleteRegValue HKCU "${RUN}" "Toneflip"
  DeleteRegValue HKCU "${APPROVED}" "Toneflip"
  DeleteRegKey HKCU "${UNINSTALL}"
SectionEnd
