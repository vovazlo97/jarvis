#define MyAppName "JARVIS"
#ifndef MyAppVersion
  #define MyAppVersion "0.5.3"
#endif
#define MyAppPublisher "vovazlo97"
#define MyAppURL "https://github.com/vovazlo97/jarvis"
#define MyAppExeName "jarvis-gui.exe"
#define MyAppBackendExeName "jarvis-app.exe"
#define SourceDir "target\release"
#define IconFile "resources\icons\icon.ico"

[Setup]
AppId={{A3F8C2D1-7E4B-4F9A-8C3D-2B1E5F6A7890}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}/issues
AppUpdatesURL={#MyAppURL}/releases
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
AllowNoIcons=yes
LicenseFile=LICENSE.txt
OutputDir=dist
OutputBaseFilename=jarvis-setup
SetupIconFile={#IconFile}
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
UninstallDisplayIcon={app}\{#MyAppExeName}
UninstallDisplayName={#MyAppName}

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "russian"; MessagesFile: "compiler:Languages\Russian.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "startupicon"; Description: "Launch JARVIS on Windows startup"; GroupDescription: "Startup:"; Flags: unchecked

[Files]
; GUI launcher (Tauri settings window — this is what users open)
Source: "{#SourceDir}\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
; Voice engine backend (tray + audio pipeline — launched by GUI)
Source: "{#SourceDir}\{#MyAppBackendExeName}"; DestDir: "{app}"; Flags: ignoreversion

; Runtime DLLs
Source: "{#SourceDir}\libvosk.dll";          DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\libgcc_s_seh-1.dll";   DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\libstdc++-6.dll";      DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\libwinpthread-1.dll";  DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\libpv_recorder.dll";   DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\libpv_porcupine.dll";  DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "{#SourceDir}\DirectML.dll";         DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist

; Command packs (TOML)
Source: "{#SourceDir}\resources\commands\*"; DestDir: "{app}\resources\commands"; Flags: ignoreversion recursesubdirs createallsubdirs

; Sound files
Source: "{#SourceDir}\resources\sound\*"; DestDir: "{app}\resources\sound"; Flags: ignoreversion recursesubdirs createallsubdirs

; Wakeword hotword models
Source: "{#SourceDir}\resources\keywords\*";   DestDir: "{app}\resources\keywords"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "{#SourceDir}\resources\rustpotter\*"; DestDir: "{app}\resources\rustpotter"; Flags: ignoreversion recursesubdirs createallsubdirs

; Fastembed ML models (intent classification)
Source: "{#SourceDir}\resources\models\*"; DestDir: "{app}\resources\models"; Flags: ignoreversion recursesubdirs createallsubdirs

; Vosk STT model (bundled — Russian small, zero-setup)
Source: "{#SourceDir}\resources\vosk\*"; DestDir: "{app}\resources\vosk"; Flags: ignoreversion recursesubdirs createallsubdirs

; Setup script for downloading additional Vosk models (English, Ukrainian)
Source: "setup.ps1"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\{#MyAppExeName}"
Name: "{group}\{cm:UninstallProgram,{#MyAppName}}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "SOFTWARE\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "{#MyAppName}"; ValueData: """{app}\{#MyAppExeName}"""; Flags: uninsdeletevalue; Tasks: startupicon

[Run]
Filename: "powershell.exe"; Parameters: "-NoProfile -ExecutionPolicy Bypass -File ""{app}\setup.ps1"""; Description: "Install Vosk speech recognition model (required for Jarvis to work)"; Flags: postinstall shellexec skipifsilent; StatusMsg: "Downloading Vosk speech models..."
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent unchecked

[UninstallDelete]
Type: filesandordirs; Name: "{app}\resources\vosk"
Type: filesandordirs; Name: "{app}\resources\scripts"

[Code]
function InitializeSetup(): Boolean;
begin
  Result := True;
end;
