; Windows installer for BloxStudio. Built by .github/workflows/release.yml.
#ifndef AppVersion
  #define AppVersion "1.0.0"
#endif
[Setup]
AppId=BloxStudio.TheBothYT
AppName=BloxStudio
AppVersion={#AppVersion}
AppPublisher=TheBothYT
DefaultDirName={autopf}\BloxStudio
DefaultGroupName=BloxStudio
; Installs for the current user, so no administrator prompt.
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
LicenseFile=..\..\LICENSE
SetupIconFile=..\..\assets\icons\bloxstudio.ico
UninstallDisplayIcon={app}\BloxStudio.exe
OutputDir=..\..\out
OutputBaseFilename=BloxStudio-windows-x64-setup
Compression=lzma2
SolidCompression=yes

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; Flags: unchecked

[Files]
Source: "..\..\pkg\BloxStudio\*"; DestDir: "{app}"; Flags: recursesubdirs ignoreversion

[Icons]
Name: "{group}\BloxStudio"; Filename: "{app}\BloxStudio.exe"
Name: "{autodesktop}\BloxStudio"; Filename: "{app}\BloxStudio.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\BloxStudio.exe"; Description: "Open BloxStudio"; Flags: nowait postinstall skipifsilent
