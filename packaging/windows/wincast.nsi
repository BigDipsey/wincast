Unicode true
ManifestDPIAware true
RequestExecutionLevel user
SetCompressor /SOLID lzma

!include FileFunc.nsh
!include LogicLib.nsh
!include MUI2.nsh
!include x64.nsh

!ifndef VERSION
  !define VERSION "0.0.0"
!endif
!ifndef PROGRAM
  !define PROGRAM "..\..\target\release\wincast.exe"
!endif
!ifndef OUTPUT
  !define OUTPUT "..\..\target\wincast-windows-setup.exe"
!endif

!define NAME "WinCast"
!define EXE "wincast.exe"
!define PAGE "https://github.com/BigDipsey/wincast"
!define UNINSTALL "Software\Microsoft\Windows\CurrentVersion\Uninstall\${NAME}"
!define AUTOSTART "Software\Microsoft\Windows\CurrentVersion\Run"

Name "${NAME}"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\${NAME}"
InstallDirRegKey HKCU "${UNINSTALL}" "InstallLocation"
AutoCloseWindow true
BrandingText "${NAME} ${VERSION}"

VIProductVersion "${VERSION}.0"
VIAddVersionKey ProductName "${NAME}"
VIAddVersionKey ProductVersion "${VERSION}"
VIAddVersionKey FileVersion "${VERSION}"
VIAddVersionKey FileDescription "${NAME} Setup"
VIAddVersionKey LegalCopyright "AGPL-3.0"

!define MUI_ICON "..\wincast.ico"
!define MUI_UNICON "..\wincast.ico"
!define MUI_COMPONENTSPAGE_NODESC

!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "German"

LangString NEEDS_64_BIT ${LANG_ENGLISH} "WinCast needs a 64-bit version of Windows."
LangString NEEDS_64_BIT ${LANG_GERMAN} "WinCast braucht ein 64-Bit-Windows."
LangString DESKTOP_ICON ${LANG_ENGLISH} "Desktop shortcut"
LangString DESKTOP_ICON ${LANG_GERMAN} "Verknüpfung auf dem Desktop"
LangString DELETE_SETTINGS ${LANG_ENGLISH} "Delete your settings, quicklinks and snippets too?"
LangString DELETE_SETTINGS ${LANG_GERMAN} "Auch deine Einstellungen, Quicklinks und Snippets löschen?"

!macro CLOSE_WINCAST
  nsExec::Exec 'taskkill /F /IM ${EXE}'
  Pop $0
  Sleep 500
!macroend

Var Options

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP "$(NEEDS_64_BIT)" /SD IDOK
    Abort
  ${EndIf}
  ReadRegStr $0 HKCU "${UNINSTALL}" "DisplayVersion"
  ${If} $0 == ""
    StrCpy $Options "--setup"
  ${EndIf}
FunctionEnd

Function .onInstSuccess
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/UPDATE" $1
  ${IfNot} ${Errors}
    Exec '"$INSTDIR\${EXE}" --hidden'
  ${ElseIfNot} ${Silent}
    Exec '"$INSTDIR\${EXE}" $Options'
  ${EndIf}
FunctionEnd

Section "${NAME}"
  SectionIn RO
  !insertmacro CLOSE_WINCAST
  SetOutPath "$INSTDIR"
  File "/oname=${EXE}" "${PROGRAM}"
  File "..\wincast.ico"
  File "..\..\LICENSE"
  File "..\..\NOTICE.md"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\${NAME}.lnk" "$INSTDIR\${EXE}" "" "$INSTDIR\wincast.ico"

  ReadRegStr $0 HKCU "${AUTOSTART}" "${NAME}"
  ${If} $0 != ""
    WriteRegStr HKCU "${AUTOSTART}" "${NAME}" '"$INSTDIR\${EXE}" --hidden'
  ${EndIf}

  SectionGetSize 0 $1
  WriteRegStr HKCU "${UNINSTALL}" "DisplayName" "${NAME}"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayIcon" "$INSTDIR\wincast.ico"
  WriteRegStr HKCU "${UNINSTALL}" "Publisher" "BigDipsey"
  WriteRegStr HKCU "${UNINSTALL}" "URLInfoAbout" "${PAGE}"
  WriteRegStr HKCU "${UNINSTALL}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${UNINSTALL}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINSTALL}" "EstimatedSize" $1
  WriteRegDWORD HKCU "${UNINSTALL}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL}" "NoRepair" 1
SectionEnd

Section /o "$(DESKTOP_ICON)"
  CreateShortcut "$DESKTOP\${NAME}.lnk" "$INSTDIR\${EXE}" "" "$INSTDIR\wincast.ico"
SectionEnd

Section "Uninstall"
  !insertmacro CLOSE_WINCAST
  Delete "$INSTDIR\${EXE}"
  Delete "$INSTDIR\wincast.ico"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\NOTICE.md"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${NAME}.lnk"
  Delete "$DESKTOP\${NAME}.lnk"
  RMDir /r "$TEMP\wincast-icons"
  DeleteRegValue HKCU "${AUTOSTART}" "${NAME}"
  DeleteRegKey HKCU "${UNINSTALL}"

  MessageBox MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2 "$(DELETE_SETTINGS)" /SD IDNO IDNO keep
  RMDir /r "$APPDATA\wincast"
  keep:
SectionEnd
