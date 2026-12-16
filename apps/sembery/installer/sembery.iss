; Sembery per-user Windows installer (Inno Setup 7, compatible with 6.3+).
;
; - Installs under %LOCALAPPDATA%\Programs\Sembery with PrivilegesRequired=lowest,
;   so setup never asks for administrator rights or UAC.
; - The in-app updater replaces files in whichever folder the app is running
;   from, so an installed copy updates itself in place without elevation.
; - Compile from apps/sembery with:
;     ISCC.exe /DAppVersion=1.4.0 installer\sembery.iss
;   or simply:
;     ISCC.exe installer\sembery.iss

#ifndef AppVersion
  #define AppVersion "1.4.0"
#endif
#define AppName "Sembery"
#define AppExe "sembery-gui.exe"
#define AppPublisher "Sembery"
#define AppURL "https://github.com/berliandro/Sembery"

[Setup]
; Stable upgrade identity for this installer (do not change).
AppId={{8E4F6F0B-6D7A-4F6B-9C0E-5B6A2C8D9E41}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher={#AppPublisher}
AppPublisherURL={#AppURL}
AppSupportURL={#AppURL}/issues
AppUpdatesURL={#AppURL}/releases
VersionInfoVersion={#AppVersion}.0
VersionInfoCompany={#AppPublisher}
VersionInfoDescription={#AppName} per-user installer
VersionInfoProductName={#AppName}
VersionInfoProductVersion={#AppVersion}
DefaultDirName={localappdata}\Programs\Sembery
DefaultGroupName=Sembery
DisableProgramGroupPage=yes
DisableWelcomePage=no
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
OutputDir=..\dist
OutputBaseFilename=sembery-v{#AppVersion}-windows-x86_64-setup
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
UninstallDisplayName={#AppName}
UninstallDisplayIcon={app}\{#AppExe}
CloseApplications=yes
RestartApplications=no
SetupLogging=yes
ChangesAssociations=no
UsePreviousAppDir=yes
UsePreviousTasks=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\target\release\sembery.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\release\sembery-gui.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\CHANGELOG.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE-MIT"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE-APACHE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\crates\pls-gui\assets\sounds\CREDITS.md"; DestDir: "{app}"; DestName: "SOUND-CREDITS.md"; Flags: ignoreversion
Source: "..\examples\corporate_reputation\*"; DestDir: "{app}\examples\corporate_reputation"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\Sembery"; Filename: "{app}\{#AppExe}"; WorkingDir: "{app}"
Name: "{group}\Uninstall Sembery"; Filename: "{uninstallexe}"
Name: "{autodesktop}\Sembery"; Filename: "{app}\{#AppExe}"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#AppExe}"; Description: "{cm:LaunchProgram,Sembery}"; WorkingDir: "{app}"; Flags: nowait postinstall skipifsilent
