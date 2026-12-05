#ifndef AppVersion
#define AppVersion "0.1.0"
#endif

[Setup]
AppId={{CA7F117D-8D36-4887-B6A5-D597EDC43A16}
AppName=JR Mouse
AppVersion={#AppVersion}
VersionInfoVersion={#AppVersion}.0
DefaultDirName={localappdata}\Programs\JR Mouse
DefaultGroupName=JR Mouse
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
OutputDir=..\builds
OutputBaseFilename=JRMouse-Setup
Compression=lzma2
SolidCompression=yes
UninstallDisplayIcon={app}\jrmouse.exe
CloseApplications=yes

[Languages]
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "startup"; Description: "{cm:StartupTask}"; Check: IsFirstInstall

[CustomMessages]
es.StartupTask=Iniciar JR Mouse en la bandeja al iniciar sesión
en.StartupTask=Start JR Mouse in the notification area at sign-in

[Files]
Source: "..\builds\jrmouse.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\builds\portable\LICENSE*"; DestDir: "{app}"
Source: "..\builds\portable\THIRD-PARTY.md"; DestDir: "{app}"
Source: "..\builds\portable\third-party\*"; DestDir: "{app}\third-party"; Flags: recursesubdirs createallsubdirs

[Icons]
Name: "{group}\JR Mouse"; Filename: "{app}\jrmouse.exe"; WorkingDir: "{app}"

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "JRMouse"; ValueData: """{app}\jrmouse.exe"" --startup"; Flags: uninsdeletevalue; Tasks: startup
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "JRMouse"; Flags: uninsdeletevalue

[Code]
function IsFirstInstall: Boolean;
begin
  Result := not RegKeyExists(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{CA7F117D-8D36-4887-B6A5-D597EDC43A16}_is1');
end;
