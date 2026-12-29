; Installer of a SMOL test release: for the current user, no administrator rights.
; makensis -DVERSION=<version> -DSOURCE=<folder with the programs and texts> -DOUTPUT=<setup.exe> smol.nsi
Unicode True
!include "MUI2.nsh"

Name "SMOL ${VERSION} (test)"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\SMOL"
InstallDirRegKey HKCU "Software\SMOL" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma

!define MUI_ICON "smol.ico"
!define MUI_UNICON "smol.ico"
!define MUI_WELCOMEPAGE_TEXT "This installs the SMOL node, its command-line wallet (smolw) and a simple miner.$\r$\n$\r$\nTEST release, not audited: the coins have no value, and the main network is not open yet."
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "${SOURCE}/LICENSE.txt"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_SHOWREADME "$INSTDIR\README.txt"
!define MUI_FINISHPAGE_SHOWREADME_TEXT "Read how to start"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\SMOL"

Section
  SetOutPath "$INSTDIR"
  File "${SOURCE}/smold.exe"
  File "${SOURCE}/smol-cli.exe"
  File "${SOURCE}/smolw.exe"
  File "${SOURCE}/start-node.cmd"
  File "${SOURCE}/mine.cmd"
  File "${SOURCE}/wallet.cmd"
  File "${SOURCE}/README.txt"
  File "${SOURCE}/LICENSE.txt"
  File "${SOURCE}/THIRD-PARTY.txt"
  File "smol.ico"
  WriteUninstaller "$INSTDIR\uninstall.exe"

  CreateDirectory "$SMPROGRAMS\SMOL"
  CreateShortcut "$SMPROGRAMS\SMOL\1. SMOL node.lnk" "$INSTDIR\start-node.cmd" "" "$INSTDIR\smol.ico"
  CreateShortcut "$SMPROGRAMS\SMOL\2. SMOL mining.lnk" "$INSTDIR\mine.cmd" "" "$INSTDIR\smol.ico"
  CreateShortcut "$SMPROGRAMS\SMOL\3. SMOL wallet.lnk" "$INSTDIR\wallet.cmd" "" "$INSTDIR\smol.ico"
  CreateShortcut "$SMPROGRAMS\SMOL\Uninstall SMOL.lnk" "$INSTDIR\uninstall.exe"

  WriteRegStr HKCU "Software\SMOL" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "${KEY}" "DisplayName" "SMOL ${VERSION} (test)"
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
  Delete "$INSTDIR\README.txt"
  Delete "$INSTDIR\LICENSE.txt"
  Delete "$INSTDIR\THIRD-PARTY.txt"
  Delete "$INSTDIR\smol.ico"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\SMOL\1. SMOL node.lnk"
  Delete "$SMPROGRAMS\SMOL\2. SMOL mining.lnk"
  Delete "$SMPROGRAMS\SMOL\3. SMOL wallet.lnk"
  Delete "$SMPROGRAMS\SMOL\Uninstall SMOL.lnk"
  RMDir "$SMPROGRAMS\SMOL"
  DeleteRegKey HKCU "${KEY}"
  DeleteRegKey HKCU "Software\SMOL"
SectionEnd
