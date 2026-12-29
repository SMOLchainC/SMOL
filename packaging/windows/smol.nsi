; Installer of a SMOL test release: for the current user, no administrator rights.
; makensis -DVERSION=<version> -DSOURCE=<folder with the programs and texts> -DOUTPUT=<setup.exe> smol.nsi
Unicode True
!include "MUI2.nsh"

; Another name makes a separate installation beside the real one (used by the tests).
!ifndef PRODUCT
  !define PRODUCT "SMOL"
!endif

Name "${PRODUCT} ${VERSION} (test)"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\${PRODUCT}"
InstallDirRegKey HKCU "Software\${PRODUCT}" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma

!define MUI_ICON "smol.ico"
!define MUI_UNICON "smol.ico"
!define MUI_WELCOMEPAGE_TEXT "This installs the SMOL node, its command-line wallet (smolw) and a simple miner.$\r$\n$\r$\nTEST release, not audited: the coins have no value, and the main network is not open yet."
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "${SOURCE}/LICENSE.txt"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN
!define MUI_FINISHPAGE_RUN_TEXT "Open SMOL now"
!define MUI_FINISHPAGE_RUN_FUNCTION OpenMenu
!define MUI_FINISHPAGE_SHOWREADME "$INSTDIR\README.txt"
!define MUI_FINISHPAGE_SHOWREADME_TEXT "Read how to start"
!define MUI_FINISHPAGE_SHOWREADME_NOTCHECKED
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT}"

Function OpenMenu
  ExecShell "open" "$INSTDIR\smol.cmd"
FunctionEnd

; Over an earlier version: a running node or wallet locks its program, and the installation would
; stop half-way.
!macro CloseFirst Program
  IfFileExists "$INSTDIR\${Program}" 0 +7
    ClearErrors
    FileOpen $0 "$INSTDIR\${Program}" a
    IfErrors 0 +3
      MessageBox MB_OK|MB_ICONEXCLAMATION "Close the SMOL node, mining and wallet windows, then run the installer again." /SD IDOK
      Abort
    FileClose $0
!macroend

Section
  !insertmacro CloseFirst "smold.exe"
  !insertmacro CloseFirst "smolw.exe"
  SetOutPath "$INSTDIR"
  File "${SOURCE}/smold.exe"
  File "${SOURCE}/smol-cli.exe"
  File "${SOURCE}/smolw.exe"
  File "${SOURCE}/start-node.cmd"
  File "${SOURCE}/mine.cmd"
  File "${SOURCE}/wallet.cmd"
  File "${SOURCE}/smol.cmd"
  File "${SOURCE}/README.txt"
  File "${SOURCE}/LICENSE.txt"
  File "${SOURCE}/THIRD-PARTY.txt"
  File "smol.ico"
  WriteUninstaller "$INSTDIR\uninstall.exe"

  CreateDirectory "$SMPROGRAMS\${PRODUCT}"
  CreateShortcut "$SMPROGRAMS\${PRODUCT}\${PRODUCT}.lnk" "$INSTDIR\smol.cmd" "" "$INSTDIR\smol.ico"
  CreateShortcut "$DESKTOP\${PRODUCT}.lnk" "$INSTDIR\smol.cmd" "" "$INSTDIR\smol.ico"
  CreateShortcut "$SMPROGRAMS\${PRODUCT}\1. SMOL node.lnk" "$INSTDIR\start-node.cmd" "" "$INSTDIR\smol.ico"
  CreateShortcut "$SMPROGRAMS\${PRODUCT}\2. SMOL mining.lnk" "$INSTDIR\mine.cmd" "" "$INSTDIR\smol.ico"
  CreateShortcut "$SMPROGRAMS\${PRODUCT}\3. SMOL wallet.lnk" "$INSTDIR\wallet.cmd" "" "$INSTDIR\smol.ico"
  CreateShortcut "$SMPROGRAMS\${PRODUCT}\Uninstall SMOL.lnk" "$INSTDIR\uninstall.exe"

  WriteRegStr HKCU "Software\${PRODUCT}" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "${KEY}" "DisplayName" "${PRODUCT} ${VERSION} (test)"
  WriteRegStr HKCU "${KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${KEY}" "DisplayIcon" "$INSTDIR\smol.ico"
  WriteRegStr HKCU "${KEY}" "Publisher" "SMOL project"
  WriteRegStr HKCU "${KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegDWORD HKCU "${KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${KEY}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  ; A running node locks its program: without this it would stay behind silently.
  ClearErrors
  Delete "$INSTDIR\smold.exe"
  IfErrors 0 +3
    MessageBox MB_OK|MB_ICONEXCLAMATION "Close the SMOL node and mining windows, then uninstall again." /SD IDOK
    Abort
  ; Only what the installer put there: the node's data and the wallets stay.
  Delete "$INSTDIR\smol-cli.exe"
  Delete "$INSTDIR\smolw.exe"
  Delete "$INSTDIR\start-node.cmd"
  Delete "$INSTDIR\mine.cmd"
  Delete "$INSTDIR\wallet.cmd"
  Delete "$INSTDIR\smol.cmd"
  Delete "$DESKTOP\${PRODUCT}.lnk"
  Delete "$INSTDIR\README.txt"
  Delete "$INSTDIR\LICENSE.txt"
  Delete "$INSTDIR\THIRD-PARTY.txt"
  Delete "$INSTDIR\smol.ico"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${PRODUCT}\1. SMOL node.lnk"
  Delete "$SMPROGRAMS\${PRODUCT}\2. SMOL mining.lnk"
  Delete "$SMPROGRAMS\${PRODUCT}\3. SMOL wallet.lnk"
  Delete "$SMPROGRAMS\${PRODUCT}\Uninstall SMOL.lnk"
  Delete "$SMPROGRAMS\${PRODUCT}\${PRODUCT}.lnk"
  RMDir "$SMPROGRAMS\${PRODUCT}"
  DeleteRegKey HKCU "${KEY}"
  DeleteRegKey HKCU "Software\${PRODUCT}"
SectionEnd
