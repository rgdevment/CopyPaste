Target {{installer_target}}
Unicode {{unicode}}
ManifestDPIAware true
; Add in `dpiAwareness` `PerMonitorV2` to manifest for Windows 10 1607+ (note this should not affect lower versions since they should be able to ignore this and pick up `dpiAware` `true` set by `ManifestDPIAware true`)
; Currently undocumented on NSIS's website but is in the Docs folder of source tree, see
; https://github.com/kichik/nsis/blob/5fc0b87b819a9eec006df4967d08e522ddd651c9/Docs/src/attributes.but#L286-L300
; https://github.com/tauri-apps/tauri/pull/10106
ManifestDPIAwareness PerMonitorV2

!if "{{compression}}" == "none"
  SetCompress off
!else
  ; Set the compression algorithm. We default to LZMA.
  SetCompressor /SOLID "{{compression}}"
!endif

; Keep above !include to stay ahead of any plugin command
; see https://github.com/tauri-apps/tauri/pull/15422#discussion_r3289239624
; Add each folder only here, and only once: makensis stops at the first plugin
; command when the same plugin turns up in two folders, even the same one twice.
{{#if signed_plugins_path}}
!addplugindir "{{signed_plugins_path}}"
{{else}}
{{#each additional_plugins_paths}}
!addplugindir "{{this}}"
{{/each}}
{{/if}}

!include MUI2.nsh
!include FileFunc.nsh
!include x64.nsh
!include WordFunc.nsh
!include "FileAssociation.nsh"
!include "Win\COM.nsh"
!include "Win\Propkey.nsh"
!include "Win\RestartManager.nsh"
!include "StrFunc.nsh"
${StrCase}
${StrLoc}

; The tauri directory, i.e. the one holding `tauri.conf.json`. Defined here
; rather than with the other defines below because the installer hooks are
; included on the next line and a hook can only use what is already defined,
; and pointing at a file kept next to the config is what a hook needs it for:
;   !define MUI_UNICON "${TAURIDIR}\nsis\uninstall.ico"
{{#if tauri_dir}}
!define TAURIDIR "{{tauri_dir}}"
{{/if}}

{{#if installer_hooks}}
!include "{{installer_hooks}}"
{{/if}}

!define MANUFACTURER "{{manufacturer}}"
!define PRODUCTNAME "{{product_name}}"
; The folders, keys and startup entry keep the name they had before CoPanda
!define HOMENAME "CopyPaste"
!define VERSION "{{version}}"
!define VERSIONWITHBUILD "{{version_with_build}}"
!define HOMEPAGE "{{homepage}}"
!define INSTALLMODE "{{install_mode}}"
!define LICENSE "{{license}}"
!define INSTALLERICON "{{installer_icon}}"
!define SIDEBARIMAGE "{{sidebar_image}}"
!define HEADERIMAGE "{{header_image}}"
!define UNINSTALLERICON "{{uninstaller_icon}}"
!define UNINSTALLERHEADERIMAGE "{{uninstaller_header_image}}"
!define MAINBINARYNAME "{{main_binary_name}}"
!define MAINBINARYSRCPATH "{{main_binary_path}}"
!define BUNDLEID "{{bundle_id}}"
!define COPYRIGHT "{{copyright}}"
!define OUTFILE "{{out_file}}"
!define ARCH "{{arch}}"
!define ALLOWDOWNGRADES "{{allow_downgrades}}"
!define DISPLAYLANGUAGESELECTOR "{{display_language_selector}}"
!define INSTALLWEBVIEW2MODE "{{install_webview2_mode}}"
!define WEBVIEW2INSTALLERARGS "{{webview2_installer_args}}"
!define WEBVIEW2BOOTSTRAPPERPATH "{{webview2_bootstrapper_path}}"
!define WEBVIEW2INSTALLERPATH "{{webview2_installer_path}}"
!define MINIMUMWEBVIEW2VERSION "{{minimum_webview2_version}}"
!define WINDOWSUNINSTKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall"
!define UNINSTKEY "${WINDOWSUNINSTKEY}\${HOMENAME}"
!define MANUKEY "Software\${MANUFACTURER}"
!define MANUPRODUCTKEY "${MANUKEY}\${HOMENAME}"
!define UNINSTALLERSIGNCOMMAND "{{uninstaller_sign_cmd}}"
!define ESTIMATEDSIZE "{{estimated_size}}"
!define STARTMENUFOLDER "{{start_menu_folder}}"
!define RUNKEY "Software\Microsoft\Windows\CurrentVersion\Run"
!define APPROVEDKEY "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"

; Command line flags, set to 1 when the flag was passed to the installer
Var PassiveMode    ; /P
Var UpdateMode     ; /UPDATE
Var NoShortcutMode ; /NS

; Start menu folder picked in the start menu page,
; also used by the uninstaller to find the shortcut to delete
Var AppStartMenuFolder

; Uninstall registry key of a previous WiX installation,
; empty when we are not migrating away from WiX
Var WixUninstallKey

; Install directory of a previous installation, read from the registry
Var PreviousInstallDir

; Main binary name of a previous installation, read from the registry.
; We used to use the product name as main binary name,
; so this is not necessarily `${MAINBINARYNAME}.exe`
Var OldMainBinaryName

; Install directory passed with `/D=`, empty if there is none.
; Kept because `MULTIUSER_INIT` overwrites $INSTDIR when install mode is `both`
Var CmdLineInstallDir

; Version of a previous installation, empty if there is none
Var ExistingVersion

; How ${VERSION} compares to the version of a previous installation,
; 0 if equal, 1 if we are upgrading and -1 if we are downgrading
Var VersionCompareResult

; Uninstall command of a previous installation of this build, read before any
; page runs, empty on a first install or after the person removed the old copy
Var FormerUninstall

; Macros and variables only, with no instructions and no dependency on installer
; state, so that they stay safe to include from anywhere in a template
!include "console.nsh"
!include "context.nsh"
!include "dpi.nsh"
!include "process.nsh"
!include "shell.nsh"

; A silent or passive install, as an update is, closes CoPanda by itself instead of asking
; the restart manager, which closes nothing while a program it may not stop has our file
; open too: on ARM the service of Windows that translates it, elsewhere an antivirus.
; See https://github.com/tauri-apps/tauri/issues/16809
; CoPanda is never made to end: a copy lost is worse than an update that waits.
!define SAVES_WITHIN 10000 ; milliseconds CoPanda has to save and leave
!define ANSWERS_WITHIN 5000 ; milliseconds CoPanda has to show it is not stuck
!define LETS_GO_WITHIN 10000 ; milliseconds anything else has to let go of our files

!define PROCESS_ASK_AND_WAIT 0x101000
!define WM_ENDSESSION_ 0x16
!define ENDSESSION_CLOSEAPP_ 1
!define WM_NULL_ 0
!define SMTO_ABORTIFHUNG_ 2
!define INVALID_HANDLE_VALUE_ -1

Var OursPath
Var OursProcess ; handle of a running copy of `$OursPath`, 0 if there is none
Var OursPid
Var CloseRound
Var CoPandaStays ; 1 when it, or its panel, did not leave in time
Var CoPandaLeft ; 1 when it was open and we closed it
Var StillHeld
Var WaitedFor

; Windows names a process by its real path, whatever junction leads to it
!macro OursIs FILE
  GetFullPathName $OursPath "$INSTDIR\${FILE}"
  StrCpy $R2 $OursPath
  System::Call 'kernel32::CreateFileW(w R2, i 0, i 7, p 0, i 3, i 0, p 0) p .R1'
  ${If} $R1 <> ${INVALID_HANDLE_VALUE_}
    System::Call 'kernel32::GetFinalPathNameByHandleW(p R1, w .R2, i ${NSIS_MAX_STRLEN}, i 0) i .R0'
    System::Call 'kernel32::CloseHandle(p R1)'
    StrCpy $R3 $R2 4
    StrCpy $R4 $R2 8
    ${If} $R0 <> 0
    ${AndIf} $R0 < ${NSIS_MAX_STRLEN}
    ${AndIf} $R3 == "\\?\"
    ${AndIf} $R4 != "\\?\UNC\"
      StrCpy $OursPath $R2 "" 4
    ${EndIf}
  ${EndIf}
!macroend

!macro WaitUntilItLeaves
  System::Call 'kernel32::WaitForSingleObject(p $OursProcess, i ${SAVES_WITHIN}) i .R0'
  System::Call 'kernel32::CloseHandle(p $OursProcess)'
  ${If} $R0 <> 0
    StrCpy $CoPandaStays 1
    Return
  ${EndIf}
!macroend

!macro ClosingFunctions UN
  Function ${UN}FindOurs
    StrCpy $OursProcess 0
    System::Alloc 16384
    Pop $R1
    System::Call 'kernel32::K32EnumProcesses(p R1, i 16384, *i .R2) i .R0'
    ${If} $R0 <> 0
      IntOp $R2 $R2 / 4
      StrCpy $R3 0
      ${DoWhile} $R3 < $R2
        IntOp $R4 $R3 * 4
        IntPtrOp $R4 $R4 + $R1
        System::Call '*$R4(i .R5)'
        IntOp $R3 $R3 + 1
        System::Call 'kernel32::OpenProcess(i ${PROCESS_ASK_AND_WAIT}, i 0, i R5) p .R6'
        ${If} $R6 <> 0
          System::Call 'kernel32::QueryFullProcessImageNameW(p R6, i 0, w .R7, *i ${NSIS_MAX_STRLEN} R8) i .R0'
          ${If} $R0 <> 0
          ${AndIf} $R7 == $OursPath
            StrCpy $OursProcess $R6
            StrCpy $OursPid $R5
            ${ExitDo}
          ${EndIf}
          System::Call 'kernel32::CloseHandle(p R6)'
        ${EndIf}
      ${Loop}
    ${EndIf}
    System::Free $R1
  FunctionEnd

  Function ${UN}CloseCoPanda
    StrCpy $CoPandaStays 0
    StrCpy $CoPandaLeft 0
    !insertmacro OursIs "${MAINBINARYNAME}.exe"
    ${For} $CloseRound 1 3
      Call ${UN}FindOurs
      ${If} $OursProcess = 0
        ${ExitFor}
      ${EndIf}
      ; What Windows sends to close an app: it has the panel save, and leaves
      StrCpy $R1 0
      ${Do}
        System::Call 'user32::FindWindowExW(p 0, p R1, w "Tao Thread Event Target", p 0) p .R1'
        ${If} $R1 = 0
          ${ExitDo}
        ${EndIf}
        System::Call 'user32::GetWindowThreadProcessId(p R1, *i .R2) i .R0'
        ${If} $R2 = $OursPid
          ; Asked while stuck, it would leave after we gave up, with nobody to open it again
          System::Call 'user32::SendMessageTimeoutW(p R1, i ${WM_NULL_}, p 0, p 0, i ${SMTO_ABORTIFHUNG_}, i ${ANSWERS_WITHIN}, p 0) p .R0'
          ${If} $R0 <> 0
            System::Call 'user32::SendNotifyMessageW(p R1, i ${WM_ENDSESSION_}, p 1, p ${ENDSESSION_CLOSEAPP_})'
          ${EndIf}
        ${EndIf}
      ${Loop}
      !insertmacro WaitUntilItLeaves
      StrCpy $CoPandaLeft 1
    ${Next}

    ; The panel leaves by itself once the app is gone
    !insertmacro OursIs "cp-panel.exe"
    ${For} $CloseRound 1 3
      Call ${UN}FindOurs
      ${If} $OursProcess = 0
        ${ExitFor}
      ${EndIf}
      !insertmacro WaitUntilItLeaves
    ${Next}
  FunctionEnd
!macroend
!insertmacro ClosingFunctions ""
!insertmacro ClosingFunctions "un."

!macro AskIfHeld FILE
  ${If} ${FileExists} "$INSTDIR\${FILE}"
    SetFileAttributes "$INSTDIR\${FILE}" NORMAL
    ClearErrors
    FileOpen $R0 "$INSTDIR\${FILE}" a
    ${If} ${Errors}
      StrCpy $StillHeld 1
    ${Else}
      FileClose $R0
    ${EndIf}
  ${EndIf}
!macroend

!macro WaitForFilesBegin
  StrCpy $WaitedFor 0
  ${Do}
    StrCpy $StillHeld 0
!macroend

!macro WaitForFilesEnd UN
    ${If} $StillHeld = 0
    ${OrIf} $CoPandaStays = 1
    ${OrIf} $WaitedFor >= ${LETS_GO_WITHIN}
      ${ExitDo}
    ${EndIf}
    Sleep 250
    IntOp $WaitedFor $WaitedFor + 250
  ${Loop}
  ${If} $StillHeld = 1
  ${OrIf} $CoPandaStays = 1
    ; An update starts with CoPanda already gone, and nobody else would open it again
    !insertmacro OursIs "${MAINBINARYNAME}.exe"
    Call ${UN}FindOurs
    ${If} $OursProcess <> 0
      System::Call 'kernel32::CloseHandle(p $OursProcess)'
    ${ElseIf} $CoPandaLeft = 1
    ${OrIf} $UpdateMode = 1
      nsis_tauri_utils::RunAsUser "$INSTDIR\${MAINBINARYNAME}.exe" ""
    ${EndIf}
    ${If} $CoPandaStays = 1
      StrCpy $R0 "$(failedToKillApp)"
    ${Else}
      StrCpy $R0 "$(filesInUse)"
    ${EndIf}
    ${If} ${Silent}
      !insertmacro WriteErrorToConsole "$R0$\n"
      Abort
    ${EndIf}
    Abort $R0
  ${EndIf}
!macroend

; Functions built on top of the macros above.
;
; The shortcut functions are Tauri's `shortcuts.nsh`, kept here instead of
; included because they first rename the shortcuts the app had as CopyPaste.

; Whether an existing shortcut was migrated to the new main binary name
Var ShortcutMigrated

; Result of the `IsShortcutTarget` checks, 1 when the shortcut points at the given target
Var ShortcutTargetMatches

Function CreateOrUpdateStartMenuShortcut
  ; The shortcuts it had as CopyPaste take the name CoPanda
  !insertmacro IsShortcutTarget "$SMPROGRAMS\$AppStartMenuFolder\${HOMENAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
  Pop $ShortcutTargetMatches
  ${If} $ShortcutTargetMatches = 1
    Rename "$SMPROGRAMS\$AppStartMenuFolder\${HOMENAME}.lnk" "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME}.lnk"
  ${EndIf}
  !insertmacro IsShortcutTarget "$SMPROGRAMS\${HOMENAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
  Pop $ShortcutTargetMatches
  ${If} $ShortcutTargetMatches = 1
    Rename "$SMPROGRAMS\${HOMENAME}.lnk" "$SMPROGRAMS\${PRODUCTNAME}.lnk"
  ${EndIf}

  ; We used to use product name as MAINBINARYNAME
  ; migrate old shortcuts to target the new MAINBINARYNAME
  StrCpy $ShortcutMigrated 0

  !insertmacro IsShortcutTarget "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME}.lnk" "$INSTDIR\$OldMainBinaryName"
  Pop $ShortcutTargetMatches
  ${If} $ShortcutTargetMatches = 1
    !insertmacro SetShortcutTarget "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    StrCpy $ShortcutMigrated 1
  ${EndIf}

  !insertmacro IsShortcutTarget "$SMPROGRAMS\${PRODUCTNAME}.lnk" "$INSTDIR\$OldMainBinaryName"
  Pop $ShortcutTargetMatches
  ${If} $ShortcutTargetMatches = 1
    !insertmacro SetShortcutTarget "$SMPROGRAMS\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    StrCpy $ShortcutMigrated 1
  ${EndIf}

  ${If} $ShortcutMigrated = 1
    Return
  ${EndIf}

  ; Skip creating shortcut if in update mode or no shortcut mode
  ; but always create if migrating from wix
  ${If} $WixUninstallKey == ""
    ${If} $UpdateMode = 1
    ${OrIf} $NoShortcutMode = 1
      Return
    ${EndIf}
  ${EndIf}

  !if "${STARTMENUFOLDER}" != ""
    CreateDirectory "$SMPROGRAMS\$AppStartMenuFolder"
    CreateShortcut "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    !insertmacro SetLnkAppUserModelId "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME}.lnk"
  !else
    CreateShortcut "$SMPROGRAMS\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    !insertmacro SetLnkAppUserModelId "$SMPROGRAMS\${PRODUCTNAME}.lnk"
  !endif
FunctionEnd

Function CreateOrUpdateDesktopShortcut
  ; The shortcut it had as CopyPaste takes the name CoPanda
  !insertmacro IsShortcutTarget "$DESKTOP\${HOMENAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
  Pop $ShortcutTargetMatches
  ${If} $ShortcutTargetMatches = 1
    Rename "$DESKTOP\${HOMENAME}.lnk" "$DESKTOP\${PRODUCTNAME}.lnk"
  ${EndIf}

  ; We used to use product name as MAINBINARYNAME
  ; migrate old shortcuts to target the new MAINBINARYNAME
  !insertmacro IsShortcutTarget "$DESKTOP\${PRODUCTNAME}.lnk" "$INSTDIR\$OldMainBinaryName"
  Pop $ShortcutTargetMatches
  ${If} $ShortcutTargetMatches = 1
    !insertmacro SetShortcutTarget "$DESKTOP\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    Return
  ${EndIf}

  ; Skip creating shortcut if in update mode or no shortcut mode
  ; but always create if migrating from wix
  ${If} $WixUninstallKey == ""
    ${If} $UpdateMode = 1
    ${OrIf} $NoShortcutMode = 1
      Return
    ${EndIf}
  ${EndIf}

  CreateShortcut "$DESKTOP\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
  !insertmacro SetLnkAppUserModelId "$DESKTOP\${PRODUCTNAME}.lnk"
FunctionEnd

Name "${PRODUCTNAME}"
BrandingText "${COPYRIGHT}"
OutFile "${OUTFILE}"

; We don't actually use this value as default install path,
; it's just for nsis to append the product name folder in the directory selector
; https://nsis.sourceforge.io/Reference/InstallDir
!define PLACEHOLDER_INSTALL_DIR "placeholder\${HOMENAME}"
InstallDir "${PLACEHOLDER_INSTALL_DIR}"

VIProductVersion "${VERSIONWITHBUILD}"
VIAddVersionKey "ProductName" "${PRODUCTNAME}"
VIAddVersionKey "FileDescription" "${PRODUCTNAME}"
VIAddVersionKey "LegalCopyright" "${COPYRIGHT}"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"

; Uninstaller signing command
!if "${UNINSTALLERSIGNCOMMAND}" != ""
  !uninstfinalize '${UNINSTALLERSIGNCOMMAND}'
!endif

; Handle install mode, `perUser`, `perMachine` or `both`
!if "${INSTALLMODE}" == "perMachine"
  RequestExecutionLevel admin
!endif

!if "${INSTALLMODE}" == "currentUser"
  RequestExecutionLevel user
!endif

!if "${INSTALLMODE}" == "both"
  !define MULTIUSER_MUI
  !define MULTIUSER_INSTALLMODE_INSTDIR "${HOMENAME}"
  !define MULTIUSER_INSTALLMODE_COMMANDLINE
  !if "${ARCH}" == "x64"
    !define MULTIUSER_USE_PROGRAMFILES64
  !else if "${ARCH}" == "arm64"
    !define MULTIUSER_USE_PROGRAMFILES64
  !endif
  !define MULTIUSER_INSTALLMODE_DEFAULT_REGISTRY_KEY "${UNINSTKEY}"
  !define MULTIUSER_INSTALLMODE_DEFAULT_REGISTRY_VALUENAME "CurrentUser"
  !define MULTIUSER_INSTALLMODEPAGE_SHOWUSERNAME
  !define MULTIUSER_INSTALLMODE_FUNCTION SetMultiUserInstallLocation
  !define MULTIUSER_EXECUTIONLEVEL Highest
  !include MultiUser.nsh
!endif

; Installer icon, unless an installer hook already defined one
!if "${INSTALLERICON}" != ""
  !ifndef MUI_ICON
    !define MUI_ICON "${INSTALLERICON}"
  !endif
!endif

; Installer sidebar image
!if "${SIDEBARIMAGE}" != ""
  !define MUI_WELCOMEFINISHPAGE_BITMAP "${SIDEBARIMAGE}"
!endif

; Enable header images for installer and uninstaller pages when either image is configured.
!if "${HEADERIMAGE}" != ""
  !define MUI_HEADERIMAGE
!else if "${UNINSTALLERHEADERIMAGE}" != ""
  !define MUI_HEADERIMAGE
!endif

; Installer header image
!if "${HEADERIMAGE}" != ""
  !define MUI_HEADERIMAGE_BITMAP "${HEADERIMAGE}"
!endif

; Uninstaller header image
!if "${UNINSTALLERHEADERIMAGE}" != ""
  !define MUI_HEADERIMAGE_UNBITMAP "${UNINSTALLERHEADERIMAGE}"
!endif

; Uninstaller icon, unless an installer hook already defined one
!if "${UNINSTALLERICON}" != ""
  !ifndef MUI_UNICON
    !define MUI_UNICON "${UNINSTALLERICON}"
  !endif
!endif

; Define registry key to store installer language
!define MUI_LANGDLL_REGISTRY_ROOT "HKCU"
!define MUI_LANGDLL_REGISTRY_KEY "${MANUPRODUCTKEY}"
!define MUI_LANGDLL_REGISTRY_VALUENAME "Installer Language"

; Installer pages, must be ordered as they appear
; 1. Welcome Page
!define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassive
!insertmacro MUI_PAGE_WELCOME

; 2. License Page (if defined)
!if "${LICENSE}" != ""
  !define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassive
  !insertmacro MUI_PAGE_LICENSE "${LICENSE}"
!endif

; 3. Install mode (if it is set to `both`)
!if "${INSTALLMODE}" == "both"
  !define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassive
  !insertmacro MULTIUSER_PAGE_INSTALLMODE
!endif

; 4. Custom page to ask user if he wants to reinstall/uninstall
;    only if a previous installation was detected
;
; This is Tauri's `pages\reinstall.nsh`, kept here instead of included because
; it looks for the WiX installation under ${HOMENAME} and has an upgrade tell the
; old uninstaller it is an update, so the startup entry and shortcuts stay.
; `.onInit` also calls `FindWixInstall`, to compare against the same
; installation this page would when it is skipped.
Page custom PageReinstall PageLeaveReinstall

; Which radio button was selected the last time the page was shown,
; 1 for the first option and 2 for the second one
Var ReinstallPageCheck

; Text of the page controls
Var ReinstallMessage
Var ReinstallFirstOptionText
Var ReinstallSecondOptionText

; Window handles of the page controls
Var ReinstallDialog
Var ReinstallLabel
Var ReinstallFirstOption
Var ReinstallSecondOption

; State of the first radio button, `${BST_CHECKED}` when the user
; selected the first option and 0 when they selected the second one
Var ReinstallSelection

; Values read while looking for a previous WiX installation
Var WixSearchIndex
Var WixSearchKey
Var WixDisplayName
Var WixPublisher
Var WixUninstallString
Var WixMsiexecOffset

; Uninstall registry key of the previous WiX installation `FindWixInstall` found,
; empty if there is none
Var WixSearchResult

; Values of our own uninstall registry key, used to detect a previous
; installation and to compare its version with the one we are installing
Var ExistingUninstallKeyValue
Var ExistingUninstallString

; Whether the previous installation is an `$(older)` or an `$(unknown)` version,
; interpolated into the `olderOrUnknownVersionInstalled` language string
Var ExistingVersionKind

; Command used to uninstall the previous installation and its exit code
Var UninstallCommand
Var UninstallExitCode

; Looks for a previous WiX installation and sets `$WixSearchResult` to its
; uninstall registry key, or to an empty string if there is none.
;
; A WiX installer stores the installation info in registry
; using a UUID and so we have to loop through all keys under
; `HKLM\${WINDOWSUNINSTKEY}`
; and check if `DisplayName` and `Publisher` keys match ${HOMENAME} and ${MANUFACTURER}
;
; This has a potential issue that there maybe another installation that matches
; our ${HOMENAME} and ${MANUFACTURER} but wasn't installed by our WiX installer,
; however, this should be fine since the user will have to confirm the uninstallation
; and they can chose to abort it if doesn't make sense.
Function FindWixInstall
  StrCpy $WixSearchResult ""
  StrCpy $WixSearchIndex 0
  wix_loop:
    EnumRegKey $WixSearchKey HKLM "${WINDOWSUNINSTKEY}" $WixSearchIndex
    StrCmp $WixSearchKey "" wix_loop_done ; Exit loop if there is no more keys to loop on
    IntOp $WixSearchIndex $WixSearchIndex + 1
    ReadRegStr $WixDisplayName HKLM "${WINDOWSUNINSTKEY}\$WixSearchKey" "DisplayName"
    ReadRegStr $WixPublisher HKLM "${WINDOWSUNINSTKEY}\$WixSearchKey" "Publisher"
    StrCmp "$WixDisplayName$WixPublisher" "${HOMENAME}${MANUFACTURER}" 0 wix_loop
    ; Only installations that are uninstalled through `msiexec` were installed by WiX
    ReadRegStr $WixUninstallString HKLM "${WINDOWSUNINSTKEY}\$WixSearchKey" "UninstallString"
    ${StrCase} $WixUninstallString $WixUninstallString "L"
    ${StrLoc} $WixMsiexecOffset $WixUninstallString "msiexec" ">"
    StrCmp $WixMsiexecOffset 0 0 wix_loop_done
    StrCpy $WixSearchResult "${WINDOWSUNINSTKEY}\$WixSearchKey"
  wix_loop_done:
FunctionEnd

Function PageReinstall
  ; Uninstall previous WiX installation if exists
  Call FindWixInstall
  ${If} $WixSearchResult != ""
    StrCpy $WixUninstallKey "$WixSearchResult"
    Goto compare_version
  ${EndIf}

  ; Check if there is an existing installation, if not, abort the reinstall page
  ReadRegStr $ExistingUninstallKeyValue SHCTX "${UNINSTKEY}" ""
  ReadRegStr $ExistingUninstallString SHCTX "${UNINSTKEY}" "UninstallString"
  ${IfThen} "$ExistingUninstallKeyValue$ExistingUninstallString" == "" ${|} Abort ${|}

  ; Compare this installar version with the existing installation
  ; and modify the messages presented to the user accordingly
  compare_version:
  StrCpy $ExistingVersionKind "$(older)"
  ${If} $WixUninstallKey != ""
    ReadRegStr $ExistingVersion HKLM "$WixUninstallKey" "DisplayVersion"
  ${Else}
    ReadRegStr $ExistingVersion SHCTX "${UNINSTKEY}" "DisplayVersion"
  ${EndIf}
  ${IfThen} $ExistingVersion == "" ${|} StrCpy $ExistingVersionKind "$(unknown)" ${|}

  nsis_tauri_utils::SemverCompare "${VERSION}" $ExistingVersion
  Pop $VersionCompareResult

  ; Reinstalling the same version
  ${If} $VersionCompareResult = 0
    StrCpy $ReinstallMessage "$(alreadyInstalledLong)"
    StrCpy $ReinstallFirstOptionText "$(addOrReinstall)"
    StrCpy $ReinstallSecondOptionText "$(uninstallApp)"
    !insertmacro MUI_HEADER_TEXT "$(alreadyInstalled)" "$(chooseMaintenanceOption)"
  ; Upgrading
  ${ElseIf} $VersionCompareResult = 1
    StrCpy $ReinstallMessage "$(olderOrUnknownVersionInstalled)"
    StrCpy $ReinstallFirstOptionText "$(uninstallBeforeInstalling)"
    StrCpy $ReinstallSecondOptionText "$(dontUninstall)"
    !insertmacro MUI_HEADER_TEXT "$(alreadyInstalled)" "$(chooseHowToInstall)"
  ; Downgrading
  ${ElseIf} $VersionCompareResult = -1
    StrCpy $ReinstallMessage "$(newerVersionInstalled)"
    StrCpy $ReinstallFirstOptionText "$(uninstallBeforeInstalling)"
    !if "${ALLOWDOWNGRADES}" == "true"
      StrCpy $ReinstallSecondOptionText "$(dontUninstall)"
    !else
      StrCpy $ReinstallSecondOptionText "$(dontUninstallDowngrade)"
    !endif
    !insertmacro MUI_HEADER_TEXT "$(alreadyInstalled)" "$(chooseHowToInstall)"
  ${Else}
    Abort
  ${EndIf}

  ; Skip showing the page if passive
  ;
  ; Note that we don't call this earlier at the beginning
  ; of this function because we need to populate some variables
  ; related to current installed version if detected and whether
  ; we are downgrading or not.
  ${If} $PassiveMode = 1
    Call PageLeaveReinstall
  ${Else}
    nsDialogs::Create 1018
    Pop $ReinstallDialog
    ${IfThen} $(^RTL) = 1 ${|} nsDialogs::SetRTL $(^RTL) ${|}

    ${NSD_CreateLabel} 0 0 100% 24u $ReinstallMessage
    Pop $ReinstallLabel

    ${NSD_CreateRadioButton} 30u 50u -30u 8u $ReinstallFirstOptionText
    Pop $ReinstallFirstOption
    ${NSD_OnClick} $ReinstallFirstOption PageReinstallUpdateSelection

    ${NSD_CreateRadioButton} 30u 70u -30u 8u $ReinstallSecondOptionText
    Pop $ReinstallSecondOption
    ; Disable this radio button if downgrading and downgrades are disabled
    !if "${ALLOWDOWNGRADES}" == "false"
      ${IfThen} $VersionCompareResult = -1 ${|} EnableWindow $ReinstallSecondOption 0 ${|}
    !endif
    ${NSD_OnClick} $ReinstallSecondOption PageReinstallUpdateSelection

    ; Check the first radio button if this the first time
    ; we enter this page or if the second button wasn't
    ; selected the last time we were on this page
    ${If} $ReinstallPageCheck <> 2
      SendMessage $ReinstallFirstOption ${BM_SETCHECK} ${BST_CHECKED} 0
    ${Else}
      SendMessage $ReinstallSecondOption ${BM_SETCHECK} ${BST_CHECKED} 0
    ${EndIf}

    ${NSD_SetFocus} $ReinstallFirstOption
    nsDialogs::Show
  ${EndIf}
FunctionEnd

Function PageReinstallUpdateSelection
  ${NSD_GetState} $ReinstallFirstOption $ReinstallSelection
  ${If} $ReinstallSelection == ${BST_CHECKED}
    StrCpy $ReinstallPageCheck 1
  ${Else}
    StrCpy $ReinstallPageCheck 2
  ${EndIf}
FunctionEnd

Function PageLeaveReinstall
  ${NSD_GetState} $ReinstallFirstOption $ReinstallSelection

  ; If migrating from Wix, always uninstall
  ${If} $WixUninstallKey != ""
    Goto reinst_uninstall
  ${EndIf}

  ; In update mode, always proceeds without uninstalling
  ${If} $UpdateMode = 1
    Goto reinst_done
  ${EndIf}

  ${If} $VersionCompareResult = 0  ; Same version, proceed
    ${If} $ReinstallSelection = 1  ; User chose to add/reinstall
      Goto reinst_done
    ${Else}                        ; User chose to uninstall
      Goto reinst_uninstall
    ${EndIf}
  ${ElseIf} $VersionCompareResult = 1 ; Upgrading
    ${If} $ReinstallSelection = 1  ; User chose to uninstall
      Goto reinst_uninstall
    ${Else}
      Goto reinst_done             ; User chose NOT to uninstall
    ${EndIf}
  ${ElseIf} $VersionCompareResult = -1 ; Downgrading
    ${If} $ReinstallSelection = 1  ; User chose to uninstall
      Goto reinst_uninstall
    ${Else}
      Goto reinst_done             ; User chose NOT to uninstall
    ${EndIf}
  ${EndIf}

  reinst_uninstall:
    HideWindow
    ClearErrors

    ${If} $WixUninstallKey != ""
      ReadRegStr $UninstallCommand HKLM "$WixUninstallKey" "UninstallString"
      ExecWait '$UninstallCommand' $UninstallExitCode
    ${Else}
      ReadRegStr $PreviousInstallDir SHCTX "${MANUPRODUCTKEY}" ""
      ReadRegStr $UninstallCommand SHCTX "${UNINSTKEY}" "UninstallString"
      ; Another version going away to make room for this one is an update,
      ; so its uninstaller keeps the startup entry and the shortcuts
      ${If} $UpdateMode = 1
      ${OrIf} $VersionCompareResult <> 0
        StrCpy $UninstallCommand "$UninstallCommand /UPDATE"
      ${Else}
        ; Removed for good, so its startup entry goes with it and this one is a first install
        StrCpy $FormerUninstall ""
      ${EndIf}
      ${IfThen} $PassiveMode = 1 ${|} StrCpy $UninstallCommand "$UninstallCommand /P" ${|} ; append /P
      StrCpy $UninstallCommand "$UninstallCommand _?=$PreviousInstallDir" ; append uninstall directory
      ExecWait '$UninstallCommand' $UninstallExitCode
    ${EndIf}

    BringToFront

    ${IfThen} ${Errors} ${|} StrCpy $UninstallExitCode 2 ${|} ; ExecWait failed, set fake exit code

    ${If} $UninstallExitCode <> 0
    ${OrIf} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
      ; User cancelled wix uninstaller? return to select un/reinstall page
      ${If} $WixUninstallKey != ""
      ${AndIf} $UninstallExitCode = 1602
        Abort
      ${EndIf}

      ; User cancelled NSIS uninstaller? return to select un/reinstall page
      ${If} $UninstallExitCode = 1
        Abort
      ${EndIf}

      ; Other errors? show generic error message and return to select un/reinstall page
      MessageBox MB_ICONEXCLAMATION "$(unableToUninstall)"
      Abort
    ${EndIf}

    ; The NSIS uninstaller was run in place (`_?=`), so it cannot delete itself
    ; and the install directory, clean them up here once the uninstall succeeded
    ; https://nsis.sourceforge.io/Docs/Chapter3.html#:~:text=path%20contains%20spaces.-,3.2.3%20Examples,-installer.exe%20/NCRC
    ${If} $WixUninstallKey == ""
    ${AndIf} $PreviousInstallDir != ""
      Delete "$PreviousInstallDir\uninstall.exe"
      RMDir "$PreviousInstallDir"
    ${EndIf}
  reinst_done:
FunctionEnd

; 5. Choose install directory page
!define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassive
!insertmacro MUI_PAGE_DIRECTORY

; 6. Start menu shortcut page
!if "${STARTMENUFOLDER}" != ""
  !define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassive
  !define MUI_STARTMENUPAGE_DEFAULTFOLDER "${STARTMENUFOLDER}"
!else
  !define MUI_PAGE_CUSTOMFUNCTION_PRE Skip
!endif
!insertmacro MUI_PAGE_STARTMENU Application $AppStartMenuFolder

; 7. Installation page
!insertmacro MUI_PAGE_INSTFILES

; 8. Finish page
;
; Don't auto jump to finish page after installation page,
; because the installation page has useful info that can be used debug any issues with the installer.
!define MUI_FINISHPAGE_NOAUTOCLOSE
; Use show readme button in the finish page as a button create a desktop shortcut
!define MUI_FINISHPAGE_SHOWREADME
!define MUI_FINISHPAGE_SHOWREADME_TEXT "$(createDesktop)"
!define MUI_FINISHPAGE_SHOWREADME_FUNCTION CreateOrUpdateDesktopShortcut
; Show run app after installation.
!define MUI_FINISHPAGE_RUN
!define MUI_FINISHPAGE_RUN_FUNCTION RunMainBinary
!define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassive
; Allow hooks to `!undef` or redefine the finish page defines above
!ifmacrodef NSIS_HOOK_PREFINISHPAGE
  !insertmacro NSIS_HOOK_PREFINISHPAGE
!endif
!insertmacro MUI_PAGE_FINISH

Function RunMainBinary
  nsis_tauri_utils::RunAsUser "$INSTDIR\${MAINBINARYNAME}.exe" ""
FunctionEnd

; Uninstaller Pages
; 1. Confirm uninstall page
!include "pages\uninstall-confirm.nsh"
!define MUI_PAGE_CUSTOMFUNCTION_SHOW un.ConfirmShow
!define MUI_PAGE_CUSTOMFUNCTION_LEAVE un.ConfirmLeave
!define MUI_PAGE_CUSTOMFUNCTION_PRE un.SkipIfPassive
!insertmacro MUI_UNPAGE_CONFIRM

; 2. Uninstalling Page
!insertmacro MUI_UNPAGE_INSTFILES

;Languages
; Every text comes from locales/, which defines each string the pages read
{{#each languages}}
!insertmacro MUI_LANGUAGE "{{this}}"
{{/each}}
!insertmacro MUI_RESERVEFILE_LANGDLL
{{#each language_files}}
  !include "{{this}}"
{{/each}}
!ifndef COPANDA_LOCALES
  !error "The installer texts come from locales/: build it with pnpm run tauri, not with tauri directly."
!endif

Function .onInit
  ${GetOptions} $CMDLINE "/P" $PassiveMode
  ${IfNot} ${Errors}
    StrCpy $PassiveMode 1
  ${EndIf}

  ${GetOptions} $CMDLINE "/NS" $NoShortcutMode
  ${IfNot} ${Errors}
    StrCpy $NoShortcutMode 1
  ${EndIf}

  ${GetOptions} $CMDLINE "/UPDATE" $UpdateMode
  ${IfNot} ${Errors}
    StrCpy $UpdateMode 1
  ${EndIf}

  !if "${DISPLAYLANGUAGESELECTOR}" == "true"
    !insertmacro MUI_LANGDLL_DISPLAY
  !endif

  !insertmacro SetContext

  ${If} $INSTDIR != "${PLACEHOLDER_INSTALL_DIR}"
    ; Remember the install dir passed with `/D=`,
    ; `MULTIUSER_INIT` overwrites $INSTDIR when install mode is `both`
    StrCpy $CmdLineInstallDir $INSTDIR
  ${Else}
    ; Set default install location
    !if "${INSTALLMODE}" == "perMachine"
      ${If} ${RunningX64}
        !if "${ARCH}" == "x64"
          StrCpy $INSTDIR "$PROGRAMFILES64\${HOMENAME}"
        !else if "${ARCH}" == "arm64"
          StrCpy $INSTDIR "$PROGRAMFILES64\${HOMENAME}"
        !else
          StrCpy $INSTDIR "$PROGRAMFILES32\${HOMENAME}"
        !endif
      ${Else}
        StrCpy $INSTDIR "$PROGRAMFILES\${HOMENAME}"
      ${EndIf}
    !else if "${INSTALLMODE}" == "currentUser"
      StrCpy $INSTDIR "$LOCALAPPDATA\Programs\${HOMENAME}"
    !endif

    Call RestorePreviousInstallLocation
  ${EndIf}


  !if "${INSTALLMODE}" == "both"
    !insertmacro MULTIUSER_INIT
  !endif

  ReadRegStr $FormerUninstall SHCTX "${UNINSTKEY}" "UninstallString"

  ; Abort downgrades if they are disabled, in the modes that skip the reinstall page choice:
  ; silent, passive and update
  !if "${ALLOWDOWNGRADES}" == "false"
  ${If} ${Silent}
  ${OrIf} $PassiveMode = 1
  ${OrIf} $UpdateMode = 1
    ; Compare with the same installation the reinstall page would: a WiX one first
    Call FindWixInstall
    ${If} $WixSearchResult != ""
      ReadRegStr $ExistingVersion HKLM "$WixSearchResult" "DisplayVersion"
    ${Else}
      ReadRegStr $ExistingVersion SHCTX "${UNINSTKEY}" "DisplayVersion"
    ${EndIf}
    nsis_tauri_utils::SemverCompare "${VERSION}" $ExistingVersion
    Pop $VersionCompareResult
    ; If downgrading
    ${If} $VersionCompareResult = -1
      ${If} ${Silent}
        !insertmacro WriteErrorToConsole "$(silentDowngrades)"
      ${Else}
        MessageBox MB_ICONSTOP "$(silentDowngrades)"
      ${EndIf}
      Abort
    ${EndIf}
  ${EndIf}
  !endif
FunctionEnd

; Sections run in the order they are declared,
; so this has to stay above `Section Install`
!include "webview2.nsh"

; Size of the installation in KB and the amount of files and directories
; it contains, only the size is used but `${GetSize}` needs all three
Var InstalledSize
Var InstalledFileCount
Var InstalledDirCount

!define STOREFAMILY "rgdevment.CopyPaste-ClipboardManager_kdjgfdc2rb3gc"

!macro NSIS_HOOK_PREINSTALL
  IfSilent former_stays
  ReadRegStr $R0 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\{A1B2C3D4-E5F6-7890-ABCD-EF1234567890}_is1" "UninstallString"
  ; PowerShell takes over a minute to answer on ARM, so it is asked only when Windows does not say there is no Store copy
  StrCpy $R2 ""
  System::Call 'kernel32::GetPackagesByPackageFamily(w "${STOREFAMILY}", *i 0, p 0, *i 0, p 0) i .R3'
  ${If} $R3 != 0
    nsExec::ExecToStack `powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -Command "$$p = Get-AppxPackage -Name rgdevment.CopyPaste-ClipboardManager; if ($$p -and ([version]$$p.Version).Major -lt 3) { [Console]::Out.Write($$p.PackageFullName) }"`
    Pop $R3
    Pop $R2
    ${If} $R3 != 0
      StrCpy $R2 ""
    ${EndIf}
  ${EndIf}
  ${If} $R0 == ""
  ${AndIf} $R2 == ""
    Goto former_stays
  ${EndIf}

  StrCpy $R5 "0"
  ${If} $R2 != ""
    ReadEnvStr $R4 LOCALAPPDATA
    ${If} ${FileExists} "$R4\Packages\rgdevment.CopyPaste-ClipboardManager_kdjgfdc2rb3gc\LocalCache\Local\CopyPaste\clipboard.db"
      StrCpy $R5 "1"
    ${EndIf}
  ${EndIf}

  ${If} $R5 == "1"
  ${AndIf} $R0 == ""
    StrCpy $R1 "$(formerStoreKeeps)"
    MessageBox MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON1 "$R1" IDNO former_stays
    nsExec::Exec 'taskkill.exe /F /T /IM CopyPaste.exe'
    Goto former_stays
  ${EndIf}

  StrCpy $R1 "$(formerStillInstalled)"
  MessageBox MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON1 "$R1" IDNO former_stays

  ReadRegStr $R6 HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "CopyPaste"
  nsExec::Exec 'taskkill.exe /F /T /IM CopyPaste.exe'
  ${If} $R0 != ""
    ExecWait '$R0 /VERYSILENT /SUPPRESSMSGBOXES /NORESTART'
  ${EndIf}
  ${If} $R2 != ""
  ${AndIf} $R5 == "0"
    nsExec::ExecToStack `powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -Command "Remove-AppxPackage -Package '$R2'"`
    Pop $R3
    Pop $R7
    ${If} $R3 != 0
      StrCpy $R1 "$(formerStoreFailed)"
      MessageBox MB_OK|MB_ICONEXCLAMATION "$R1"
    ${EndIf}
  ${EndIf}

  ${StrLoc} $R8 "$R6" "cp-gui.exe" ">"
  ${If} $R8 != ""
    ReadRegStr $R7 HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "CopyPaste"
    ${If} $R7 == ""
      WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "CopyPaste" "$R6"
    ${EndIf}
  ${EndIf}
  former_stays:
!macroend

Section Install
  SetOutPath $INSTDIR

  !ifmacrodef NSIS_HOOK_PREINSTALL
    !insertmacro NSIS_HOOK_PREINSTALL
  !endif

  ${If} ${Silent}
  ${OrIf} $PassiveMode = 1
    Call CloseCoPanda
    !insertmacro WaitForFilesBegin
      !insertmacro AskIfHeld "${MAINBINARYNAME}.exe"
      {{#each resources}}
        !insertmacro AskIfHeld "{{this.[1]}}"
      {{/each}}
      {{#each binaries}}
        !insertmacro AskIfHeld "{{this}}"
      {{/each}}
    !insertmacro WaitForFilesEnd ""
  ${Else}
    !insertmacro CheckIfAppIsRunning "$INSTDIR\${MAINBINARYNAME}.exe" "${PRODUCTNAME}"
  ${EndIf}

  ; Copy main executable
  ClearErrors
  File "${MAINBINARYSRCPATH}"

  ; Copy resources
  {{#each resources_dirs}}
    CreateDirectory "$INSTDIR\\{{this}}"
  {{/each}}
  {{#each resources}}
    File /a "/oname={{this.[1]}}" "{{no-escape @key}}"
  {{/each}}

  ; Copy external binaries
  {{#each binaries}}
    File /a "/oname={{this}}" "{{no-escape @key}}"
  {{/each}}

  ; A file that cannot be written is skipped, and the new version would be written down over half of the old one
  ${If} ${Errors}
    ${If} ${Silent}
      !insertmacro WriteErrorToConsole "$(filesMissing)$\n"
      Abort
    ${ElseIf} $PassiveMode = 1
      Abort "$(filesMissing)"
    ${EndIf}
  ${EndIf}

  ; Create file associations
  {{#each file_associations as |association| ~}}
    {{#each association.ext as |ext| ~}}
       !insertmacro APP_ASSOCIATE "{{ext}}" "{{or association.name ext}}" "{{association-description association.description ext}}" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\",0" "Open with ${PRODUCTNAME}" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\" $\"%1$\""
    {{/each}}
  {{/each}}

  ; Register deep links
  {{#each deep_link_protocols as |protocol| ~}}
    WriteRegStr SHCTX "Software\Classes\\{{protocol}}" "URL Protocol" ""
    WriteRegStr SHCTX "Software\Classes\\{{protocol}}" "" "URL:${BUNDLEID} protocol"
    WriteRegStr SHCTX "Software\Classes\\{{protocol}}\DefaultIcon" "" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\",0"
    WriteRegStr SHCTX "Software\Classes\\{{protocol}}\shell\open\command" "" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\" $\"%1$\""
  {{/each}}

  ; Create uninstaller
  WriteUninstaller "$INSTDIR\uninstall.exe"

  ; Save $INSTDIR in registry for future installations
  WriteRegStr SHCTX "${MANUPRODUCTKEY}" "" $INSTDIR

  !if "${INSTALLMODE}" == "both"
    ; Save install mode to be selected by default for the next installation such as updating
    ; or when uninstalling
    WriteRegStr SHCTX "${UNINSTKEY}" $MultiUser.InstallMode 1
  !endif

  ; Remove old main binary if it doesn't match new main binary name
  ReadRegStr $OldMainBinaryName SHCTX "${UNINSTKEY}" "MainBinaryName"
  ${If} $OldMainBinaryName != ""
  ${AndIf} $OldMainBinaryName != "${MAINBINARYNAME}.exe"
    Delete "$INSTDIR\$OldMainBinaryName"
  ${EndIf}

  ; Save current MAINBINARYNAME for future updates
  WriteRegStr SHCTX "${UNINSTKEY}" "MainBinaryName" "${MAINBINARYNAME}.exe"

  ; Registry information for add/remove programs
  WriteRegStr SHCTX "${UNINSTKEY}" "DisplayName" "${PRODUCTNAME}"
  WriteRegStr SHCTX "${UNINSTKEY}" "DisplayIcon" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\""
  WriteRegStr SHCTX "${UNINSTKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr SHCTX "${UNINSTKEY}" "Publisher" "${MANUFACTURER}"
  WriteRegStr SHCTX "${UNINSTKEY}" "InstallLocation" "$\"$INSTDIR$\""
  WriteRegStr SHCTX "${UNINSTKEY}" "UninstallString" "$\"$INSTDIR\uninstall.exe$\""
  WriteRegDWORD SHCTX "${UNINSTKEY}" "NoModify" "1"
  WriteRegDWORD SHCTX "${UNINSTKEY}" "NoRepair" "1"

  ${GetSize} "$INSTDIR" "/M=uninstall.exe /S=0K /G=0" $InstalledSize $InstalledFileCount $InstalledDirCount
  IntOp $InstalledSize $InstalledSize + ${ESTIMATEDSIZE}
  IntFmt $InstalledSize "0x%08X" $InstalledSize
  WriteRegDWORD SHCTX "${UNINSTKEY}" "EstimatedSize" "$InstalledSize"

  !if "${HOMEPAGE}" != ""
    WriteRegStr SHCTX "${UNINSTKEY}" "URLInfoAbout" "${HOMEPAGE}"
    WriteRegStr SHCTX "${UNINSTKEY}" "URLUpdateInfo" "${HOMEPAGE}"
    WriteRegStr SHCTX "${UNINSTKEY}" "HelpLink" "${HOMEPAGE}"
  !endif

  ; Create start menu shortcut
  !insertmacro MUI_STARTMENU_WRITE_BEGIN Application
    Call CreateOrUpdateStartMenuShortcut
  !insertmacro MUI_STARTMENU_WRITE_END

  ; Create desktop shortcut for silent and passive installers
  ; because finish page will be skipped
  ${If} $PassiveMode = 1
  ${OrIf} ${Silent}
    Call CreateOrUpdateDesktopShortcut
  ${EndIf}

  ; Start with the session. The installer turns it on for a first install instead
  ; of the app's first run, which never comes when the Store copy is the one running
  ; or when the history was already there; an entry left by an earlier copy is
  ; pointed at this one, and an update keeps it off if the person turned it off
  ReadRegStr $R0 HKCU "${RUNKEY}" "${HOMENAME}"
  ${StrCase} $R0 $R0 "L"
  ${StrLoc} $R1 "$R0" "cp-gui.exe" ">"
  ${If} $R1 != ""
  ${OrIf} $FormerUninstall == ""
    WriteRegStr HKCU "${RUNKEY}" "${HOMENAME}" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\""
  ${EndIf}
  ${If} $FormerUninstall == ""
    DeleteRegValue HKCU "${APPROVEDKEY}" "${HOMENAME}"
  ${EndIf}

  !ifmacrodef NSIS_HOOK_POSTINSTALL
    !insertmacro NSIS_HOOK_POSTINSTALL
  !endif

  ; Auto close this page for passive mode
  ${If} $PassiveMode = 1
    SetAutoClose true
  ${EndIf}
SectionEnd

; Arguments passed with the `/ARGS` flag,
; forwarded to the app when it is started by the installer
Var LaunchArgs

Function .onInstSuccess
  ; Check for `/R` flag only in silent and passive installers because
  ; GUI installer has a toggle for the user to (re)start the app
  ${If} $PassiveMode = 1
  ${OrIf} ${Silent}
    ${GetOptions} $CMDLINE "/R" $LaunchArgs
    ${IfNot} ${Errors}
      ${GetOptions} $CMDLINE "/ARGS" $LaunchArgs
      nsis_tauri_utils::RunAsUser "$INSTDIR\${MAINBINARYNAME}.exe" "$LaunchArgs"
    ${EndIf}
  ${EndIf}
FunctionEnd

Function un.onInit
  !insertmacro SetContext

  !if "${INSTALLMODE}" == "both"
    !insertmacro MULTIUSER_UNINIT
  !endif

  !insertmacro MUI_UNGETLANGUAGE

  ${GetOptions} $CMDLINE "/P" $PassiveMode
  ${IfNot} ${Errors}
    StrCpy $PassiveMode 1
  ${EndIf}

  ${GetOptions} $CMDLINE "/UPDATE" $UpdateMode
  ${IfNot} ${Errors}
    StrCpy $UpdateMode 1
  ${EndIf}

  ; Delete app data without user interaction (e.g. in silent or passive mode),
  ; also pre-checks the `Delete app data` check box in interactive mode
  ${GetOptions} $CMDLINE "/DELETEAPPDATA" $DeleteAppDataCheckboxState
  ${IfNot} ${Errors}
    StrCpy $DeleteAppDataCheckboxState 1
  ${EndIf}
FunctionEnd

{{#if deep_link_protocols}}
; Command a deep link protocol is registered to open,
; used to check whether the protocol belongs to this app
Var DeepLinkCommand
{{/if}}

!macro ForgetFoldersLike DIR LIKE HOLDING
  FindFirst $R7 $R8 "${DIR}\${LIKE}"
  ${DoWhile} $R8 != ""
    ${If} ${FileExists} "${DIR}\$R8\${HOLDING}"
      RmDir /r "${DIR}\$R8"
    ${EndIf}
    FindNext $R7 $R8
  ${Loop}
  FindClose $R7
!macroend

; Only names of ours: the 2.x keeps its own files in one of these folders.
!macro ForgetTheRestOf DIR
  Delete "${DIR}\history.corrupt-*"
  !insertmacro ForgetFoldersLike "${DIR}" "blobs.corrupt-*" "*.*"
  !insertmacro ForgetFoldersLike "${DIR}" "thumbs.corrupt-*" "*.*"
  !insertmacro ForgetFoldersLike "${DIR}" "cp-backup-*" "in-use"
  Delete "${DIR}\config.broken-*.toml"
  Delete "${DIR}\config.toml.*.new"
  Delete "${DIR}\feed.json"
  Delete "${DIR}\feed.*.part"
  Delete "${DIR}\update.*.part"
  Delete "${DIR}\update-package"
  Delete "${DIR}\update-package.*.part"
  Delete "${DIR}\update-put-away"
  Delete "${DIR}\logs\cp-gui.*"
  Delete "${DIR}\logs\cp-panel.*"
!macroend

; A history moved elsewhere is named in lives-in.txt; that folder only ever holds ours.
; The 2.x keeps its history in the old folder too, and it is not ours to delete.
!macro ForgetChosenFrom DIR
  ClearErrors
  FileOpen $R0 "${DIR}\lives-in.txt" r
  ${IfNot} ${Errors}
    FileRead $R0 $R1
    FileClose $R0
    ${Do}
      StrCpy $R2 $R1 1 -1
      ${If} $R2 == "$\r"
      ${OrIf} $R2 == "$\n"
      ${OrIf} $R2 == " "
        StrCpy $R1 $R1 -1
      ${Else}
        ${ExitDo}
      ${EndIf}
    ${Loop}
    StrCpy $R2 $R1 2 1
    StrCpy $R3 $R1 2
    ${If} $R2 == ":\"
    ${OrIf} $R3 == "\\"
    ${AndIf} ${FileExists} "$R1\history.db"
      Delete "$R1\history.db"
      Delete "$R1\history.db-wal"
      Delete "$R1\history.db-shm"
      Delete "$R1\config.toml"
      Delete "$R1\update.json"
      Delete "$R1\logs\cp-gui.log"
      Delete "$R1\logs\cp-panel.log"
      RmDir /r "$R1\blobs"
      RmDir /r "$R1\thumbs"
      !insertmacro ForgetTheRestOf "$R1"
      RmDir "$R1\logs"
      RmDir "$R1"
    ${EndIf}
  ${EndIf}
  Delete "${DIR}\lives-in.txt"
!macroend

Section Uninstall

  !ifmacrodef NSIS_HOOK_PREUNINSTALL
    !insertmacro NSIS_HOOK_PREUNINSTALL
  !endif

  ${If} ${Silent}
  ${OrIf} $PassiveMode = 1
    Call un.CloseCoPanda
    !insertmacro WaitForFilesBegin
      !insertmacro AskIfHeld "${MAINBINARYNAME}.exe"
      {{#each resources}}
        !insertmacro AskIfHeld "{{this.[1]}}"
      {{/each}}
      {{#each binaries}}
        !insertmacro AskIfHeld "{{this}}"
      {{/each}}
    !insertmacro WaitForFilesEnd "un."
  ${Else}
    !insertmacro CheckIfAppIsRunning "$INSTDIR\${MAINBINARYNAME}.exe" "${PRODUCTNAME}"
  ${EndIf}

  ; Delete the app directory and its content from disk
  ; Copy main executable
  Delete "$INSTDIR\${MAINBINARYNAME}.exe"

  ; Delete resources
  {{#each resources}}
    Delete "$INSTDIR\\{{this.[1]}}"
  {{/each}}

  ; Delete external binaries
  {{#each binaries}}
    Delete "$INSTDIR\\{{this}}"
  {{/each}}

  ; Delete app associations
  {{#each file_associations as |association| ~}}
    {{#each association.ext as |ext| ~}}
      !insertmacro APP_UNASSOCIATE "{{ext}}" "{{or association.name ext}}"
    {{/each}}
  {{/each}}

  ; Delete deep links
  {{#each deep_link_protocols as |protocol| ~}}
    ReadRegStr $DeepLinkCommand SHCTX "Software\Classes\\{{protocol}}\shell\open\command" ""
    ${If} $DeepLinkCommand == "$\"$INSTDIR\${MAINBINARYNAME}.exe$\" $\"%1$\""
      DeleteRegKey SHCTX "Software\Classes\\{{protocol}}"
    ${EndIf}
  {{/each}}


  ; Delete uninstaller
  Delete "$INSTDIR\uninstall.exe"

  {{#each resources_ancestors}}
  RMDir /REBOOTOK "$INSTDIR\\{{this}}"
  {{/each}}
  RMDir "$INSTDIR"

  ; Remove shortcuts if not updating
  ${If} $UpdateMode <> 1
    !insertmacro DeleteAppUserModelId

    ; Remove start menu shortcut
    !insertmacro MUI_STARTMENU_GETFOLDER Application $AppStartMenuFolder
    !insertmacro IsShortcutTarget "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    Pop $ShortcutTargetMatches
    ${If} $ShortcutTargetMatches = 1
      !insertmacro UnpinShortcut "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME}.lnk"
      Delete "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME}.lnk"
      RMDir "$SMPROGRAMS\$AppStartMenuFolder"
    ${EndIf}
    !insertmacro IsShortcutTarget "$SMPROGRAMS\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    Pop $ShortcutTargetMatches
    ${If} $ShortcutTargetMatches = 1
      !insertmacro UnpinShortcut "$SMPROGRAMS\${PRODUCTNAME}.lnk"
      Delete "$SMPROGRAMS\${PRODUCTNAME}.lnk"
    ${EndIf}

    ; Remove desktop shortcuts
    !insertmacro IsShortcutTarget "$DESKTOP\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    Pop $ShortcutTargetMatches
    ${If} $ShortcutTargetMatches = 1
      !insertmacro UnpinShortcut "$DESKTOP\${PRODUCTNAME}.lnk"
      Delete "$DESKTOP\${PRODUCTNAME}.lnk"
    ${EndIf}
    !insertmacro IsShortcutTarget "$DESKTOP\${HOMENAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    Pop $ShortcutTargetMatches
    ${If} $ShortcutTargetMatches = 1
      !insertmacro UnpinShortcut "$DESKTOP\${HOMENAME}.lnk"
      Delete "$DESKTOP\${HOMENAME}.lnk"
    ${EndIf}
    !insertmacro IsShortcutTarget "$SMPROGRAMS\${HOMENAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    Pop $ShortcutTargetMatches
    ${If} $ShortcutTargetMatches = 1
      !insertmacro UnpinShortcut "$SMPROGRAMS\${HOMENAME}.lnk"
      Delete "$SMPROGRAMS\${HOMENAME}.lnk"
    ${EndIf}
  ${EndIf}

  ; Remove registry information for add/remove programs
  !if "${INSTALLMODE}" == "both"
    DeleteRegKey SHCTX "${UNINSTKEY}"
  !else if "${INSTALLMODE}" == "perMachine"
    DeleteRegKey HKLM "${UNINSTKEY}"
  !else
    DeleteRegKey HKCU "${UNINSTKEY}"
  !endif

  ; Removes the Autostart entry for ${PRODUCTNAME} from the HKCU Run key if it exists.
  ; This ensures the program does not launch automatically after uninstallation if it exists.
  ; If it doesn't exist, it does nothing.
  ; We do this when not updating (to preserve the registry value on updates)
  ${If} $UpdateMode <> 1
    DeleteRegValue HKCU "${RUNKEY}" "${HOMENAME}"
    ; and whether Task Manager had it turned off, so a later install starts clean
    DeleteRegValue HKCU "${APPROVEDKEY}" "${HOMENAME}"
  ${EndIf}

  ; Delete app data if the checkbox is selected
  ; and if not updating
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    ; Clear the install location $INSTDIR from registry
    DeleteRegKey SHCTX "${MANUPRODUCTKEY}"
    DeleteRegKey /ifempty SHCTX "${MANUKEY}"

    ; Clear the install language from registry
    DeleteRegValue HKCU "${MANUPRODUCTKEY}" "Installer Language"
    DeleteRegKey /ifempty HKCU "${MANUPRODUCTKEY}"
    DeleteRegKey /ifempty HKCU "${MANUKEY}"

    SetShellVarContext current
    ; The Store copy reads the same ~/.copanda, so its history goes only when no Store copy is left.
    StrCpy $R6 ""
    FindFirst $R5 $R6 "$LOCALAPPDATA\Packages\rgdevment.CopyPaste-ClipboardManager_*"
    FindClose $R5
    ${If} $R6 == ""
      !insertmacro ForgetChosenFrom "$PROFILE\.copanda"
      Delete "$PROFILE\.copanda\history.db"
      Delete "$PROFILE\.copanda\history.db-wal"
      Delete "$PROFILE\.copanda\history.db-shm"
      Delete "$PROFILE\.copanda\config.toml"
      Delete "$PROFILE\.copanda\update.json"
      Delete "$PROFILE\.copanda\logs\cp-gui.log"
      Delete "$PROFILE\.copanda\logs\cp-panel.log"
      RmDir /r "$PROFILE\.copanda\blobs"
      RmDir /r "$PROFILE\.copanda\thumbs"
      !insertmacro ForgetTheRestOf "$PROFILE\.copanda"
      RmDir "$PROFILE\.copanda\logs"
      Delete "$PROFILE\.copanda\.taken"
      Delete "$PROFILE\.copanda\.taken.new"
      Delete "$PROFILE\.copanda\.kept"
      RmDir "$PROFILE\.copanda"
      !insertmacro ForgetChosenFrom "$LOCALAPPDATA\${HOMENAME}"
      Delete "$LOCALAPPDATA\${HOMENAME}\history.db"
      Delete "$LOCALAPPDATA\${HOMENAME}\history.db-wal"
      Delete "$LOCALAPPDATA\${HOMENAME}\history.db-shm"
      Delete "$LOCALAPPDATA\${HOMENAME}\config.toml"
      Delete "$LOCALAPPDATA\${HOMENAME}\update.json"
      Delete "$LOCALAPPDATA\${HOMENAME}\logs\cp-gui.log"
      Delete "$LOCALAPPDATA\${HOMENAME}\logs\cp-panel.log"
      RmDir /r "$LOCALAPPDATA\${HOMENAME}\blobs"
      RmDir /r "$LOCALAPPDATA\${HOMENAME}\thumbs"
      !insertmacro ForgetTheRestOf "$LOCALAPPDATA\${HOMENAME}"
      RmDir "$LOCALAPPDATA\${HOMENAME}\logs"
      Delete "$LOCALAPPDATA\${HOMENAME}\MOVED.txt"
      RmDir "$LOCALAPPDATA\${HOMENAME}"
      !insertmacro ForgetFoldersLike "$PROFILE" ".copanda.part-*" "*.*"
      RmDir /r "$TEMP\CopyPaste"
      RmDir /r "$TEMP\cp-homing"
    ${EndIf}
    RmDir /r "$LOCALAPPDATA\${BUNDLEID}"
  ${EndIf}

  !ifmacrodef NSIS_HOOK_POSTUNINSTALL
    !insertmacro NSIS_HOOK_POSTUNINSTALL
  !endif

  ; Auto close if passive mode or updating
  ${If} $PassiveMode = 1
  ${OrIf} $UpdateMode = 1
    SetAutoClose true
  ${EndIf}
SectionEnd

!if "${INSTALLMODE}" == "both"
Function SetMultiUserInstallLocation
  ; MultiUser defaults to the installer's Program Files folder. Use the app's
  ; architecture when a native x64 installer contains a 32-bit application.
  !if "${ARCH}" == "x86"
    ${If} $MultiUser.InstallMode == "AllUsers"
      StrCpy $INSTDIR "$PROGRAMFILES32\${HOMENAME}"
    ${EndIf}
  !endif

  Call RestorePreviousInstallLocation
FunctionEnd
!endif

Function RestorePreviousInstallLocation
  ; Install dir passed with `/D=` takes precedence
  ${If} $CmdLineInstallDir != ""
    StrCpy $INSTDIR $CmdLineInstallDir
    Return
  ${EndIf}

  ReadRegStr $PreviousInstallDir SHCTX "${MANUPRODUCTKEY}" ""
  StrCmp $PreviousInstallDir "" +2 0
    StrCpy $INSTDIR $PreviousInstallDir
FunctionEnd

Function Skip
  Abort
FunctionEnd

Function SkipIfPassive
  ${IfThen} $PassiveMode = 1  ${|} Abort ${|}
FunctionEnd
Function un.SkipIfPassive
  ${IfThen} $PassiveMode = 1  ${|} Abort ${|}
FunctionEnd
