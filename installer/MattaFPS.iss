[Setup]
AppId={{C9B28D77-79A8-4D5A-8C63-4C9A4D7A1F02}
AppName=MattaFPS
AppVersion=0.2.0
AppPublisher=SrMatta
DefaultDirName={autopf}\MattaFPS
DefaultGroupName=MattaFPS
OutputDir=..\dist
OutputBaseFilename=MattaFPS-Setup-x64
ArchitecturesInstallIn64BitMode=x64
ArchitecturesAllowed=x64
PrivilegesRequired=admin
CloseApplications=yes
RestartApplications=no
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
UninstallDisplayIcon={app}\matta-fps-overlay.exe
LicenseFile=..\dist\PresentMon-LICENSE.txt

[Files]
Source: "..\target\x86_64-pc-windows-msvc\release\matta-fps-overlay.exe"; DestDir: "{app}"; DestName: "MattaFPS.exe"; Flags: ignoreversion
Source: "..\dist\PresentMon.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\PresentMon-LICENSE.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion

[Icons]
Name: "{group}\MattaFPS"; Filename: "{app}\MattaFPS.exe"
Name: "{autodesktop}\MattaFPS"; Filename: "{app}\MattaFPS.exe"; Tasks: desktopicon

[Tasks]
Name: "desktopicon"; Description: "Criar atalho na área de trabalho"; GroupDescription: "Atalhos:"

[Run]
Filename: "{app}\MattaFPS.exe"; Description: "Abrir MattaFPS"; Flags: postinstall nowait skipifsilent
