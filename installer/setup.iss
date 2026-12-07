; Inno Setup script for Windows Memory Cleaner Enhanced (Rust + GPUI)
#ifndef MyAppVersion
  #define MyAppVersion "4.0.0"
#endif

[Setup]
AppId={{C7F29A45-8B3E-4D2F-9A1C-5E7B2D4F8C6A}
AppName=Windows Memory Cleaner Enhanced
AppVersion={#MyAppVersion}
AppPublisher=Pulok Akibuzzaman
AppPublisherURL=https://github.com/Pulok-Akibuzzaman/WinMemoryCleanerEnhanced
DefaultDirName={autopf}\WinMemoryCleanerEnhanced
DefaultGroupName=Windows Memory Cleaner Enhanced
AllowNoIcons=yes
LicenseFile=..\LICENSE
OutputDir=..\
OutputBaseFilename=WinMemoryCleanerEnhanced-Setup
SetupIconFile=..\resources\Images\win-memory-cleaner.ico
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=admin
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\WinMemoryCleanerEnhanced.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\CHANGELOG.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Windows Memory Cleaner Enhanced"; Filename: "{app}\WinMemoryCleanerEnhanced.exe"
Name: "{group}\{cm:UninstallProgram,Windows Memory Cleaner Enhanced}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\Windows Memory Cleaner Enhanced"; Filename: "{app}\WinMemoryCleanerEnhanced.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\WinMemoryCleanerEnhanced.exe"; Description: "{cm:LaunchProgram,Windows Memory Cleaner Enhanced}"; Flags: nowait postinstall skipifsilent runascurrentuser
