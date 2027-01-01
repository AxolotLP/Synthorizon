; Installer for Windows, called by build-windows.ps1. Installs for the current user, without administrator rights.
[Setup]
AppId={{2346CCD8-1C92-5DEB-8A35-A48C7225E578}
AppName=Synthorizon
AppVersion={#Version}
AppPublisher=AxolotLP
AppPublisherURL=https://github.com/AxolotLP/Synthorizon
AppSupportURL=https://github.com/AxolotLP/Synthorizon/issues
VersionInfoVersion={#Version}
DefaultDirName={autopf}\Synthorizon
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
LicenseFile=..\LICENSE
SetupIconFile=..\assets\synthorizon.ico
UninstallDisplayIcon={app}\synthorizon.exe
WizardStyle=modern
Compression=lzma2/max
SolidCompression=yes
OutputDir=..
OutputBaseFilename=Synthorizon-Windows-x86_64-Setup
CloseApplications=yes

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked

[Files]
Source: "..\build\windows\app\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs

[Icons]
Name: "{autoprograms}\Synthorizon"; Filename: "{app}\synthorizon.exe"
Name: "{autodesktop}\Synthorizon"; Filename: "{app}\synthorizon.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\synthorizon.exe"; Description: "{cm:LaunchProgram,Synthorizon}"; Flags: nowait postinstall skipifsilent
