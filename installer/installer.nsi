; NSIS Script for Open KKM Server
; This script creates an installer for the Open KKM Server application

;--------------------------------
;Include Modern UI

  !include "MUI2.nsh"
  !include "FileFunc.nsh"
  !include "LogicLib.nsh"
  !include "WinVer.nsh"
  !include "WinMessages.nsh"

;--------------------------------
;General

  ;Name and file
  Name "VIRSTAK KKM Server"
  OutFile "OpenKKMServer-Setup.exe"

  ;Default installation folder
  InstallDir "$PROGRAMFILES\OpenKKMServer"

  ;Get installation folder from registry if available
  InstallDirRegKey HKCU "Software\OpenKKMServer" ""

  ;Request application privileges for Windows Vista
  RequestExecutionLevel admin

  ;Compress with LZMA
  SetCompressor lzma

;--------------------------------
;Version Information

  VIProductVersion "0.1.12.0"
  VIAddVersionKey "ProductName" "VIRSTAK KKM Server"
  VIAddVersionKey "CompanyName" "VIRSTAK"
  VIAddVersionKey "FileVersion" "0.1.12.0"
  VIAddVersionKey "ProductVersion" "0.1.12.0"
  VIAddVersionKey "FileDescription" "VIRSTAK KKM Server"
  VIAddVersionKey "LegalCopyright" "VIRSTAK"

;--------------------------------
;Interface Settings

  !define MUI_ABORTWARNING
  !define MUI_ICON "icon.ico"
  !define MUI_UNICON "icon.ico"

;--------------------------------
;Pages

  !insertmacro MUI_PAGE_WELCOME
  !insertmacro MUI_PAGE_LICENSE "..\LICENSE"
  !insertmacro MUI_PAGE_DIRECTORY
  !insertmacro MUI_PAGE_INSTFILES
  !insertmacro MUI_PAGE_FINISH

  !insertmacro MUI_UNPAGE_WELCOME
  !insertmacro MUI_UNPAGE_CONFIRM
  !insertmacro MUI_UNPAGE_INSTFILES
  !insertmacro MUI_UNPAGE_FINISH

;--------------------------------
;Languages

  !insertmacro MUI_LANGUAGE "English"
  !insertmacro MUI_LANGUAGE "Russian"

;--------------------------------
;Installer Sections

Section "Open KKM Server" SecApp

  SectionIn RO

  ; Stop service before updating files to avoid file lock errors
  Call StopServiceIfInstalled

  SetOutPath "$INSTDIR"

  ;Copy application files
  DetailPrint "Copying application files..."
  File "..\target\release\open-kkm-server.exe"
  File "..\target\release\open-kkm-server-tray.exe"
  File "icon.ico"
  File "..\config\settings.json"
  File "..\env.example"

  ;Copy frontend files
  DetailPrint "Copying web interface files..."
  SetOutPath "$INSTDIR\wwwroot"
  File /r "..\wwwroot\*.*"

  ;Create ProgramData directory (database will be created on first run)
  DetailPrint "Creating data directory..."
  ReadEnvStr $R0 "ProgramData"
  CreateDirectory "$R0\OpenKKMServer"

  ;Seed default settings (production core_url) for the service.
  ;The Windows service runs with CWD=System32, so it only reads
  ;$ProgramData\OpenKKMServer\settings.json - not the bundled one in the install dir.
  ;Do not overwrite an existing config (preserve user's location/token on re-install).
  IfFileExists "$R0\OpenKKMServer\settings.json" settings_exist
  DetailPrint "Writing default settings.json (VIRSTAK core: https://core.virstak.ru)..."
  File /oname=OpenKKMServer-settings.json "..\config\settings.json"
  Rename "$INSTDIR\OpenKKMServer-settings.json" "$R0\OpenKKMServer\settings.json"
settings_exist:
  DetailPrint "Default settings in place."

  ;Reset output path
  SetOutPath "$INSTDIR"

  ;Create logs directory
  CreateDirectory "$INSTDIR\logs"

  ;Store installation folder
  WriteRegStr HKCU "Software\OpenKKMServer" "" $INSTDIR

  ; Tray helper: start with Windows (current user)
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "OpenKKMServerTray" '"$INSTDIR\open-kkm-server-tray.exe"'

  ;Create uninstaller
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  ;Registry information for add/remove programs
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenKKMServer" "DisplayName" "Open KKM Server"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenKKMServer" "UninstallString" "$INSTDIR\Uninstall.exe"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenKKMServer" "QuietUninstallString" "$INSTDIR\Uninstall.exe /S"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenKKMServer" "InstallLocation" "$INSTDIR"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenKKMServer" "DisplayIcon" "$INSTDIR\open-kkm-server.exe"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenKKMServer" "Publisher" "OpenKKM Team"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenKKMServer" "DisplayVersion" "0.1.12"
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenKKMServer" "NoModify" 1
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenKKMServer" "NoRepair" 1
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenKKMServer" "EstimatedSize" 50000

  ;Create desktop shortcut
  CreateShortCut "$DESKTOP\Open KKM Server.lnk" "$INSTDIR\open-kkm-server.exe" "" "$INSTDIR\open-kkm-server.exe" 0

  ;Create start menu entries
  CreateDirectory "$SMPROGRAMS\Open KKM Server"
  CreateShortCut "$SMPROGRAMS\Open KKM Server\Open KKM Server.lnk" "$INSTDIR\open-kkm-server.exe" "" "$INSTDIR\open-kkm-server.exe" 0
  CreateShortCut "$SMPROGRAMS\Open KKM Server\Open KKM Server Tray.lnk" "$INSTDIR\open-kkm-server-tray.exe" "" "$INSTDIR\open-kkm-server-tray.exe" 0
  CreateShortCut "$SMPROGRAMS\Open KKM Server\Uninstall.lnk" "$INSTDIR\Uninstall.exe" "" "$INSTDIR\Uninstall.exe" 0

SectionEnd

;--------------------------------
;Service Installation Section

Section "Install Windows Service" SecService

  ; Install/reinstall service with retry logic
  Call InstallOrReinstallService

  DetailPrint "Starting Windows Service..."

  ;Start the service
  nsExec::ExecToLog 'sc start OpenKKMServer'

  ;Check if start was successful
  Pop $0
  ${If} $0 != 0
    MessageBox MB_OK|MB_ICONEXCLAMATION "Service installed but failed to start automatically. You can start it manually from Services.msc"
  ${EndIf}

SectionEnd

;--------------------------------
;Uninstaller Section

Section "Uninstall"

  ;Stop and uninstall the service first
  DetailPrint "Stopping and uninstalling Windows Service..."
  nsExec::ExecToLog '"$INSTDIR\open-kkm-server.exe" --uninstall-service'

  ;Remove registry keys
  DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenKKMServer"
  DeleteRegKey HKCU "Software\OpenKKMServer"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "OpenKKMServerTray"

  ;Remove files
  Delete "$INSTDIR\open-kkm-server.exe"
  Delete "$INSTDIR\open-kkm-server-tray.exe"
  Delete "$INSTDIR\icon.ico"
  Delete "$INSTDIR\settings.json"
  Delete "$INSTDIR\env.example"
  Delete "$INSTDIR\Uninstall.exe"

  ;Remove directories
  RMDir /r "$INSTDIR\wwwroot"
  RMDir /r "$INSTDIR\logs"
  RMDir "$INSTDIR"

  ;Remove ProgramData files
  ReadEnvStr $R0 "ProgramData"
  RMDir /r "$R0\OpenKKMServer"

  ;Remove shortcuts
  Delete "$DESKTOP\Open KKM Server.lnk"
  RMDir /r "$SMPROGRAMS\Open KKM Server"

SectionEnd

;--------------------------------
;Installer Functions

Function .onInit

  ;Check Windows version (minimum Windows 7)
  ${IfNot} ${AtLeastWin7}
    MessageBox MB_OK|MB_ICONSTOP "This application requires Windows 7 or later."
    Abort
  ${EndIf}

FunctionEnd

Function StopServiceIfInstalled
  DetailPrint "Stopping OpenKKMServer service (if running)..."

  ; Check service existence first
  nsExec::ExecToLog 'cmd /C sc query OpenKKMServer >nul 2>&1'
  Pop $0

  ${If} $0 == 0
    ; Service exists - try stopping it (safe if already stopped)
    nsExec::ExecToLog 'cmd /C sc stop OpenKKMServer >nul 2>&1'
    Pop $1

    ; Give Service Control Manager time to release file handles
    Sleep 5000
  ${EndIf}
FunctionEnd

Function InstallOrReinstallService
  DetailPrint "Preparing Windows Service..."

  ; Best-effort removal of previous service registration (ignore error if absent)
  nsExec::ExecToLog '"$INSTDIR\open-kkm-server.exe" --uninstall-service'
  Pop $0
  Sleep 3000

  StrCpy $2 0
retry_install:
  DetailPrint "Installing Windows Service..."
  nsExec::ExecToLog '"$INSTDIR\open-kkm-server.exe" --install-service'
  Pop $0
  ${If} $0 == 0
    Goto install_ok
  ${EndIf}

  IntOp $2 $2 + 1
  ${If} $2 < 4
    DetailPrint "Service install attempt failed (code: $0). Retrying..."
    Sleep 2000
    Goto retry_install
  ${EndIf}

  MessageBox MB_OK|MB_ICONSTOP "Failed to install Windows service. Error code: $0"
  Abort

install_ok:
FunctionEnd

Function .onInstSuccess

  Exec '"$INSTDIR\open-kkm-server-tray.exe"'
  MessageBox MB_YESNO|MB_ICONQUESTION "Installation completed successfully!$\n$\nDo you want to open the web interface now?" IDNO end
  ExecShell "open" "http://localhost:8080/ui#/login"
  end:

FunctionEnd

;--------------------------------
;Uninstaller Functions

Function un.onInit

  ;Check if service is running and ask to stop it
  nsExec::ExecToLog 'sc query OpenKKMServer'
  Pop $0
  ${If} $0 == 0
    MessageBox MB_YESNO|MB_ICONQUESTION "The Open KKM Server service is currently running. Do you want to stop it before uninstalling?" IDNO skip
    nsExec::ExecToLog 'sc stop OpenKKMServer'
    Sleep 3000
    skip:
  ${EndIf}

FunctionEnd

Function un.onUninstSuccess

  MessageBox MB_OK|MB_ICONINFORMATION "Open KKM Server has been successfully uninstalled."

FunctionEnd
