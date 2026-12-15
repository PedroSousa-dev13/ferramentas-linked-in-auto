; Instalador Windows (Inno Setup 6) do LinkedIn Auto Apply.
;
; Instalação por-utilizador (sem admin) em
; {localappdata}\Programs\LinkedInAutoApply. Os dados do utilizador ficam em
; {localappdata}\LinkedInAutoApply e NÃO são apagados na desinstalação.
;
; Compilar (a partir de app/linkedin-auto-apply):
;   iscc /DMyAppVersion=0.1.4 installer\linkedin-auto-apply.iss

#ifndef MyAppVersion
  #define MyAppVersion "0.1.4"
#endif

#define MyAppName "LinkedIn Auto Apply"
#define MyAppPublisher "Pedro Sousa"
#define MyAppExeName "linkedin-auto-apply.exe"

[Setup]
AppId={{2AECBA2E-88E3-4C43-9EEF-73B4BE6E039A}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={localappdata}\Programs\LinkedInAutoApply
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
SetupIconFile=..\assets\icon.ico
OutputDir=..\dist
OutputBaseFilename=LinkedInAutoApply-Setup-{#MyAppVersion}
UninstallDisplayIcon={app}\{#MyAppExeName}
UninstallDisplayName={#MyAppName}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\target\release\linkedin-auto-apply.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\config.example.json"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\profile.example.json"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{group}\{cm:UninstallProgram,{#MyAppName}}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent

; Nota: não existe [UninstallDelete] para {localappdata}\LinkedInAutoApply —
; a desinstalação remove apenas o que instalou e preserva os dados do utilizador.
