; Per-user installer. It never asks for administrator rights, starts nothing at sign-in
; and leaves Windows settings and local app data alone. Built by packaging/package.ps1.
Unicode true
ManifestDPIAware true
RequestExecutionLevel user
SetCompressor /SOLID lzma

!ifndef VERSION | SOURCE | OUTPUT
  !error "Pass VERSION, SOURCE and OUTPUT. See packaging/package.ps1."
!endif

!include MUI2.nsh
!include LogicLib.nsh
!include WinVer.nsh
!include x64.nsh
!include Win\COM.nsh

!define NAME "RustDeck Systems"
!define ENTRY "Software\Microsoft\Windows\CurrentVersion\Uninstall\RustDeckSystems"

Name "${NAME}"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\RustDeck Systems"
BrandingText "${NAME} ${VERSION}"
VIProductVersion "${VERSION}.0"
VIAddVersionKey /LANG=1033 ProductName "${NAME}"
VIAddVersionKey /LANG=1033 ProductVersion "${VERSION}"
VIAddVersionKey /LANG=1033 FileVersion "${VERSION}"
VIAddVersionKey /LANG=1033 FileDescription "${NAME} setup"
VIAddVersionKey /LANG=1033 LegalCopyright "MIT License"

!define MUI_ICON "${SOURCE}\rustdeck.ico"
!define MUI_UNICON "${SOURCE}\rustdeck.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\rustdeck.exe"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "${SOURCE}\LICENSE"
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_SHOWREADME
!define MUI_FINISHPAGE_SHOWREADME_TEXT "$(DesktopOption)"
!define MUI_FINISHPAGE_SHOWREADME_FUNCTION DesktopShortcut
!define MUI_FINISHPAGE_SHOWREADME_NOTCHECKED
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Farsi"

LangString Unsupported ${LANG_ENGLISH} "${NAME} needs Windows 11, 64-bit."
LangString Unsupported ${LANG_FARSI} "این برنامه به ویندوز ۱۱، ۶۴ بیتی نیاز دارد."
LangString InUse ${LANG_ENGLISH} "${NAME} is open. Close it, then choose Retry."
LangString InUse ${LANG_FARSI} "برنامه باز است. آن را ببندید و دوباره تلاش کنید."
LangString Kept ${LANG_ENGLISH} "Your settings, profiles and history were kept in $LOCALAPPDATA\ControlSurface\v1."
LangString Kept ${LANG_FARSI} "تنظیمات، پروفایل‌ها و تاریخچهٔ شما در $LOCALAPPDATA\ControlSurface\v1 باقی ماندند."

LangString DesktopOption ${LANG_ENGLISH} "Create a desktop shortcut (Ctrl+Alt+D)"
LangString DesktopOption ${LANG_FARSI} "ساخت میانبر دسکتاپ با کلید Ctrl+Alt+D"

; Never overwrite another shortcut or delete a link the user has retargeted.
Function DesktopShortcut
  IfFileExists "$DESKTOP\${NAME}.lnk" done
  SetOutPath "$INSTDIR"
  CreateShortcut "$DESKTOP\${NAME}.lnk" "$INSTDIR\rustdeck.exe" "" "$INSTDIR\rustdeck.exe" 0 SW_SHOWNORMAL "CTRL|ALT|D"
done:
FunctionEnd

Function un.RemoveOwnedLink
  ; $9 contains an absolute shortcut path, $0 and $1 are COM interfaces.
  IfFileExists "$9" 0 done
  !insertmacro ComHlpr_CreateInProcInstance ${CLSID_ShellLink} ${IID_IShellLink} r0 ""
  ${If} $0 P<> 0
    StrCpy $1 0
    ${IUnknown::QueryInterface} $0 '("${IID_IPersistFile}",.r1)'
    ${If} $1 P<> 0
      ${IPersistFile::Load} $1 '("$9",0).r2'
      ${If} $2 = 0
        ${IShellLink::GetPath} $0 '(.r3,${NSIS_MAX_STRLEN},0,0).r2'
        ${If} $2 = 0
        ${AndIf} $3 == "$INSTDIR\rustdeck.exe"
          Delete "$9"
        ${EndIf}
      ${EndIf}
      ${IUnknown::Release} $1 ""
    ${EndIf}
    ${IUnknown::Release} $0 ""
  ${EndIf}
done:
FunctionEnd

; The updater closes RustDeck just before this starts, so allow it a few seconds.
!macro WaitForExit PREFIX
Function ${PREFIX}WaitForExit
  StrCpy $1 0
  ${DoWhile} ${FileExists} "$INSTDIR\rustdeck.exe"
    ClearErrors
    FileOpen $0 "$INSTDIR\rustdeck.exe" a
    ${IfNot} ${Errors}
      FileClose $0
      Return
    ${EndIf}
    IntOp $1 $1 + 1
    ${If} $1 >= 20
      ${If} ${Cmd} `MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(InUse)" /SD IDCANCEL IDCANCEL`
        SetErrorLevel 2
        Quit
      ${EndIf}
      StrCpy $1 0
    ${EndIf}
    Sleep 500
  ${Loop}
FunctionEnd
!macroend
!insertmacro WaitForExit ""
!insertmacro WaitForExit "un."

Function .onInit
  StrCpy $INSTDIR "$LOCALAPPDATA\Programs\RustDeck Systems"
  ${IfNot} ${RunningX64}
  ${OrIfNot} ${AtLeastBuild} 22000
    MessageBox MB_OK|MB_ICONSTOP "$(Unsupported)" /SD IDOK
    SetErrorLevel 3
    Quit
  ${EndIf}
FunctionEnd

!macro InstalledFiles op
  !insertmacro ${op} "fonts\OFL.txt"
  !insertmacro ${op} "fonts\Vazirmatn-Regular.ttf"
  !insertmacro ${op} "fonts\Vazirmatn-SemiBold.ttf"
  !insertmacro ${op} "rustdeck.exe"
  !insertmacro ${op} "rustdeck.com"
  !insertmacro ${op} "RustDeck.View.dll"
  !insertmacro ${op} "LICENSE"
  !insertmacro ${op} "NOTICE.md"
  !insertmacro ${op} "README.md"
  !insertmacro ${op} "rf-glass-LICENSE.txt"
  !insertmacro ${op} "uninstall.exe"
!macroend

!macro Backup member
  IfFileExists "$INSTDIR\${member}" 0 +3
  CopyFiles /SILENT /FILESONLY "$INSTDIR\${member}" "$PLUGINSDIR\previous\${member}"
  IfErrors backup_failed
!macroend
!macro Restore member
  IfFileExists "$PLUGINSDIR\previous\${member}" 0 +2
  CopyFiles /SILENT /FILESONLY "$PLUGINSDIR\previous\${member}" "$INSTDIR\${member}"
!macroend

Var BackedUp
Function .onInstFailed
  ${If} $BackedUp == 1
    !insertmacro InstalledFiles Restore
  ${EndIf}
  SetErrorLevel 1
FunctionEnd

Section
  Call WaitForExit
  InitPluginsDir
  ClearErrors
  CreateDirectory "$PLUGINSDIR\previous\fonts"
  IfErrors backup_failed
  !insertmacro InstalledFiles Backup
  StrCpy $BackedUp 1
  Goto install
backup_failed:
  SetErrorLevel 1
  Abort
install:
  ClearErrors
  SetOverwrite on
  SetOutPath "$INSTDIR\fonts"
  File "${SOURCE}\fonts\OFL.txt"
  File "${SOURCE}\fonts\Vazirmatn-Regular.ttf"
  File "${SOURCE}\fonts\Vazirmatn-SemiBold.ttf"
  SetOutPath "$INSTDIR"
  File "${SOURCE}\rustdeck.exe"
  File "${SOURCE}\rustdeck.com"
  File "${SOURCE}\RustDeck.View.dll"
  File "${SOURCE}\LICENSE"
  File "${SOURCE}\NOTICE.md"
  File "${SOURCE}\README.md"
  File "${SOURCE}\rf-glass-LICENSE.txt"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  IfErrors 0 +2
  Abort
  IfFileExists "$SMPROGRAMS\${NAME}.lnk" +2
  CreateShortcut "$SMPROGRAMS\${NAME}.lnk" "$INSTDIR\rustdeck.exe"
  WriteRegStr HKCU "${ENTRY}" "DisplayName" "${NAME}"
  WriteRegStr HKCU "${ENTRY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${ENTRY}" "DisplayIcon" "$INSTDIR\rustdeck.exe"
  WriteRegStr HKCU "${ENTRY}" "Publisher" "RustDeck Systems contributors"
  WriteRegStr HKCU "${ENTRY}" "URLInfoAbout" "https://github.com/justbehrad/rustdeck-systems"
  WriteRegStr HKCU "${ENTRY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${ENTRY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${ENTRY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${ENTRY}" "NoModify" 1
  WriteRegDWORD HKCU "${ENTRY}" "NoRepair" 1
SectionEnd

Section Uninstall
  Call un.WaitForExit
  ; Name every file. A folder with anything else in it stays.
  Delete "$INSTDIR\fonts\OFL.txt"
  Delete "$INSTDIR\fonts\Vazirmatn-Regular.ttf"
  Delete "$INSTDIR\fonts\Vazirmatn-SemiBold.ttf"
  RMDir "$INSTDIR\fonts"
  Delete "$INSTDIR\rustdeck.exe"
  Delete "$INSTDIR\rustdeck.com"
  Delete "$INSTDIR\RustDeck.View.dll"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\NOTICE.md"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\rf-glass-LICENSE.txt"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  StrCpy $9 "$SMPROGRAMS\${NAME}.lnk"
  Call un.RemoveOwnedLink
  StrCpy $9 "$DESKTOP\${NAME}.lnk"
  Call un.RemoveOwnedLink
  DeleteRegKey HKCU "${ENTRY}"
  DetailPrint "$(Kept)"
SectionEnd
