#ifndef AppVersion
  #define AppVersion "2.9.22"
#endif
#ifndef PackageDir
  #define PackageDir "..\package"
#endif
#ifndef OutputDir
  #define OutputDir "..\installer"
#endif
#ifndef IconPath
  #define IconPath "..\branding\venbu.ico"
#endif
[Setup]
AppId=VenbuLauncher
AppName=Venbu Launcher
AppVersion={#AppVersion}
AppPublisher=Venbu
AppPublisherURL=https://mrvengance.github.io/venbu-launcher/
AppUpdatesURL=https://github.com/MrVengance/venbu-launcher/releases
AppSupportURL=https://github.com/MrVengance/venbu-launcher/issues
DefaultDirName={localappdata}\Programs\Venbu Launcher
DefaultGroupName=Venbu Launcher
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir={#OutputDir}
OutputBaseFilename=Venbu-Setup-{#AppVersion}-x64
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
SetupIconFile={#IconPath}
UninstallDisplayIcon={app}\venbu-launcher.exe
CloseApplications=yes
RestartApplications=no
UsePreviousAppDir=yes
UsePreviousTasks=yes
UninstallDisplayName=Venbu Launcher
[Languages]
Name: "polish"; MessagesFile: "compiler:Languages\Polish.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"
[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"
[Files]
Source: "{#PackageDir}\venbu-launcher.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#PackageDir}\core-versions\*.jar"; DestDir: "{app}\core-versions"; Flags: ignoreversion
[Icons]
Name: "{autoprograms}\Venbu Launcher"; Filename: "{app}\venbu-launcher.exe"; WorkingDir: "{app}"; IconFilename: "{app}\venbu-launcher.exe"; IconIndex: 0
Name: "{autodesktop}\Venbu Launcher"; Filename: "{app}\venbu-launcher.exe"; WorkingDir: "{app}"; IconFilename: "{app}\venbu-launcher.exe"; IconIndex: 0; Tasks: desktopicon
[Run]
Filename: "{app}\venbu-launcher.exe"; Description: "Start Venbu Launcher"; Flags: nowait postinstall skipifsilent
