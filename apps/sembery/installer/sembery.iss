; Sembery invite-gated per-user installer (Inno Setup 7, compatible with 6.3+).
;
; Phase 1 distribution:
; - The installer contains NO plain app executables. It contains only the
;   small sembery-gate helper; the app itself ships as an encrypted app pack
;   asset on the latest GitHub Release.
; - A wizard page asks for an invite key. The helper verifies it against the
;   signed live keyring, then at install time downloads the encrypted pack,
;   verifies its SHA-256 and decrypts it directly into {app}.
; - PrivilegesRequired=lowest installs under %LOCALAPPDATA%\Programs\Sembery
;   with no administrator prompt/UAC.
; - Silent install automation: pass /KEYFILE=<path> or /KEY=<invite-key>.
;
; Compile from apps/sembery with:
;   ISCC.exe /DAppVersion=1.5.0 installer\sembery.iss

#ifndef AppVersion
  #define AppVersion "1.5.0"
#endif
#define AppName "Sembery"
#define AppExe "sembery-gui.exe"
#define AppPublisher "Sembery"
#define AppURL "https://github.com/berliandro/Sembery"

[Setup]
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
VersionInfoDescription={#AppName} invite-gated per-user installer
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
SetupIconFile=..\crates\pls-gui\assets\sembery-app-icon.ico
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
; Only the activation/decryption helper is bundled. No app binaries are in the installer.
Source: "..\target\release\sembery-gate.exe"; DestDir: "{tmp}"; Flags: dontcopy ignoreversion

[Icons]
Name: "{group}\Sembery"; Filename: "{app}\{#AppExe}"; WorkingDir: "{app}"
Name: "{group}\Uninstall Sembery"; Filename: "{uninstallexe}"
Name: "{autodesktop}\Sembery"; Filename: "{app}\{#AppExe}"; WorkingDir: "{app}"; Tasks: desktopicon

[UninstallDelete]
Type: filesandordirs; Name: "{app}"

[Run]
Filename: "{app}\{#AppExe}"; Description: "{cm:LaunchProgram,Sembery}"; WorkingDir: "{app}"; Flags: nowait postinstall skipifsilent

[Code]
var
  ActivationPage: TInputQueryWizardPage;
  GateExe: String;

function GetCommandLineValue(const Name: String): String;
var
  I: Integer;
  P, Prefix: String;
begin
  Result := '';
  Prefix := '/' + Uppercase(Name) + '=';
  for I := 1 to ParamCount do
  begin
    P := ParamStr(I);
    if Pos(Prefix, Uppercase(P)) = 1 then
    begin
      Result := Copy(P, Length(Prefix) + 1, Length(P));
      Exit;
    end;
  end;
end;

function KeyFromInputs: String;
var
  KeyFilePath, ParamKey: String;
  FileKey: AnsiString;
begin
  Result := Trim(ActivationPage.Values[0]);
  if Result <> '' then
    Exit;
  KeyFilePath := GetCommandLineValue('KEYFILE');
  if KeyFilePath <> '' then
  begin
    if LoadStringFromFile(KeyFilePath, FileKey) then
      Result := Trim(String(FileKey));
    if Result <> '' then
      Exit;
  end;
  ParamKey := Trim(GetCommandLineValue('KEY'));
  if ParamKey <> '' then
    Result := ParamKey;
end;

function ReadGateMessage(const MsgFile: String): String;
var
  Msg: AnsiString;
begin
  Result := '';
  if FileExists(MsgFile) then
  begin
    if LoadStringFromFile(MsgFile, Msg) then
      Result := Trim(String(Msg));
  end;
end;

procedure InitializeWizard;
begin
  GateExe := ExpandConstant('{tmp}\sembery-gate.exe');
  ExtractTemporaryFile('sembery-gate.exe');
  ActivationPage := CreateInputQueryPage(wpSelectDir,
    'Activation',
    'Enter your Sembery invite key',
    'Sembery is currently distributed to invited users only. Paste your invite key below and click Next. Setup verifies the key online and downloads the encrypted app pack. No administrator rights are needed.');
  ActivationPage.Add('Invite key:', True);
end;

function NextButtonClick(CurPageID: Integer): Boolean;
var
  Key, Msg, MsgFile, KeyFile, Params: String;
  ResultCode: Integer;
begin
  Result := True;
  if CurPageID = ActivationPage.ID then
  begin
    Key := KeyFromInputs;
    if Key = '' then
    begin
      MsgBox('Enter your invite key to continue.', mbError, MB_OK);
      Result := False;
      Exit;
    end;
    ActivationPage.Values[0] := Key;
    MsgFile := ExpandConstant('{tmp}\sembery-gate-message.txt');
    KeyFile := ExpandConstant('{tmp}\sembery-invite.key');
    if FileExists(MsgFile) then DeleteFile(MsgFile);
    SaveStringToFile(KeyFile, Key, False);
    Params := 'check --key-file "' + KeyFile + '" --message-file "' + MsgFile + '"';
    if not Exec(GateExe, Params, '', SW_HIDE, ewWaitUntilTerminated, ResultCode) then
    begin
      MsgBox('Could not start the activation helper.', mbError, MB_OK);
      Result := False;
      Exit;
    end;
    DeleteFile(KeyFile);
    if ResultCode <> 0 then
    begin
      Msg := ReadGateMessage(MsgFile);
      DeleteFile(MsgFile);
      if Msg = '' then
        Msg := 'This invite key could not be validated. Check your internet connection and try again.';
      MsgBox(Msg, mbError, MB_OK);
      Result := False;
      Exit;
    end;
    DeleteFile(MsgFile);
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Key, Msg, MsgFile, KeyFile, Params, TargetDir: String;
  ResultCode: Integer;
begin
  if CurStep = ssInstall then
  begin
    Key := KeyFromInputs;
    if Key = '' then
      RaiseException('An invite key is required to install Sembery.');
    MsgFile := ExpandConstant('{tmp}\sembery-gate-message.txt');
    KeyFile := ExpandConstant('{tmp}\sembery-invite.key');
    TargetDir := ExpandConstant('{app}');
    if FileExists(MsgFile) then DeleteFile(MsgFile);
    SaveStringToFile(KeyFile, Key, False);
    Params := 'unlock --key-file "' + KeyFile + '" --target "' + TargetDir + '" --message-file "' + MsgFile + '"';
    if not Exec(GateExe, Params, '', SW_HIDE, ewWaitUntilTerminated, ResultCode) then
    begin
      DeleteFile(KeyFile);
      RaiseException('Could not start the activation helper.');
    end;
    DeleteFile(KeyFile);
    if ResultCode <> 0 then
    begin
      Msg := ReadGateMessage(MsgFile);
      DeleteFile(MsgFile);
      if Msg = '' then
        Msg := 'The app pack could not be downloaded or decrypted. Check your internet connection and invite key.';
      RaiseException(Msg);
    end;
    DeleteFile(MsgFile);
  end;
end;
