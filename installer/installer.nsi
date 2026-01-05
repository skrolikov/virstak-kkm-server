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
  Name "Open KKM Server"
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

  VIProductVersion "1.0.0.0"
  VIAddVersionKey "ProductName" "Open KKM Server"
  VIAddVersionKey "CompanyName" "OpenKKM Team"
  VIAddVersionKey "FileVersion" "1.0.0.0"
  VIAddVersionKey "ProductVersion" "1.0.0.0"
  VIAddVersionKey "FileDescription" "Windows Service for managing cash register equipment"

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

  SetOutPath "$INSTDIR"

  ;Copy application files
  DetailPrint "Copying application files..."
  File "..\target\release\open-kkm-server.exe"
  File "..\config\settings.json"
  File "..\env.example"

  ;Copy frontend files
  DetailPrint "Copying web interface files..."
  SetOutPath "$INSTDIR\wwwroot"
  File /r "..\wwwroot\*.*"

  ;Create ProgramData directory (database will be created on first run)
  DetailPrint "Creating data directory..."
  CreateDirectory "$PROGRAMDATA\OpenKKMServer"

  ;Reset output path
  SetOutPath "$INSTDIR"

  ;Create logs directory
  CreateDirectory "$INSTDIR\logs"

  ;Store installation folder
  WriteRegStr HKCU "Software\OpenKKMServer" "" $INSTDIR

  ;Create uninstaller
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  ;Registry information for add/remove programs
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenKKMServer" "DisplayName" "Open KKM Server"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenKKMServer" "UninstallString" "$INSTDIR\Uninstall.exe"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenKKMServer" "QuietUninstallString" "$INSTDIR\Uninstall.exe /S"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenKKMServer" "InstallLocation" "$INSTDIR"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenKKMServer" "DisplayIcon" "$INSTDIR\open-kkm-server.exe"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenKKMServer" "Publisher" "OpenKKM Team"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenKKMServer" "DisplayVersion" "1.0.0.0"
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenKKMServer" "NoModify" 1
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenKKMServer" "NoRepair" 1
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenKKMServer" "EstimatedSize" 50000

  ;Create desktop shortcut
  CreateShortCut "$DESKTOP\Open KKM Server.lnk" "$INSTDIR\open-kkm-server.exe" "" "$INSTDIR\open-kkm-server.exe" 0

  ;Create start menu entries
  CreateDirectory "$SMPROGRAMS\Open KKM Server"
  CreateShortCut "$SMPROGRAMS\Open KKM Server\Open KKM Server.lnk" "$INSTDIR\open-kkm-server.exe" "" "$INSTDIR\open-kkm-server.exe" 0
  CreateShortCut "$SMPROGRAMS\Open KKM Server\Uninstall.lnk" "$INSTDIR\Uninstall.exe" "" "$INSTDIR\Uninstall.exe" 0

SectionEnd

;--------------------------------
;Service Installation Section

Section "Install Windows Service" SecService

  DetailPrint "Installing Windows Service..."

  ;Install the service
  nsExec::ExecToLog '"$INSTDIR\open-kkm-server.exe" --install-service'

  ;Check if installation was successful
  Pop $0
  ${If} $0 != 0
    MessageBox MB_OK|MB_ICONSTOP "Failed to install Windows service. Error code: $0"
    Abort
  ${EndIf}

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

  ;Remove files
  Delete "$INSTDIR\open-kkm-server.exe"
  Delete "$INSTDIR\settings.json"
  Delete "$INSTDIR\env.example"
  Delete "$INSTDIR\Uninstall.exe"

  ;Remove directories
  RMDir /r "$INSTDIR\wwwroot"
  RMDir /r "$INSTDIR\logs"
  RMDir "$INSTDIR"

  ;Remove ProgramData files
  RMDir /r "$PROGRAMDATA\OpenKKMServer"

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

  ;Check if service exists and is running, stop it before reinstallation
  nsExec::ExecToLog 'sc query OpenKKMServer'
  Pop $0
  ${If} $0 == 0
    ; Service exists, check if it's running
    nsExec::ExecToLog 'sc query OpenKKMServer | find "RUNNING"'
    Pop $1
    ${If} $1 == 0
      ; Service is running, ask user if they want to stop it
      MessageBox MB_YESNO|MB_ICONQUESTION "Open KKM Server service is currently running. It will be stopped during installation. Continue?" IDNO abort_install
      nsExec::ExecToLog 'sc stop OpenKKMServer'
      Sleep 3000
      abort_install:
      Abort
    ${EndIf}
  ${EndIf}

FunctionEnd

Function .onInstSuccess

  MessageBox MB_YESNO|MB_ICONQUESTION "Installation completed successfully!$\n$\nDo you want to open the web interface now?" IDNO end
  ExecShell "open" "http://localhost:8080"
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