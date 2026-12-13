; Closure installer (Inno Setup 6). release.ps1 stages the files and compiles this script:
;
;   iscc /DAppVersion=0.2.0 /DSourceDir=<staged folder> /DOutputDir=<out> closure.iss
;
; It installs for the current user only (no administrator rights) into
; %LOCALAPPDATA%\Programs\Closure, and puts its bin folder on the user's PATH so `closure`,
; `closure-server`, `uv` and the extensions' commands are found from any terminal. One AppId,
; so a newer installer upgrades in place; `closure update` runs it silently.
;
; Optional task: install the finance extension (dcat-ap-plus-finance, MIT) from the wheel in
; the installer, as a uv tool whose command goes into the same bin folder. uv fetches Python
; and the extension's dependencies from the internet the first time.

#ifndef AppVersion
  #error AppVersion is required (release.ps1 passes it)
#endif
#ifndef SourceDir
  #error SourceDir is required: the staged release folder
#endif
#ifndef OutputDir
  #define OutputDir "."
#endif
#define AppName "Closure"

[Setup]
AppId={{6F2C3D1E-8B7A-4E52-9C1F-3A0D5B7E9C41}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher=Kundai Farai Sachikonye
AppPublisherURL=https://groupbench.com/story/products/14-closure.html
AppSupportURL=https://github.com/fullscreen-triangle/closure
VersionInfoVersion={#AppVersion}
VersionInfoProductName={#AppName}
VersionInfoDescription=Closure: a city on your machine, and agents tested in it
DefaultDirName={localappdata}\Programs\{#AppName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
; The guard keeps an elevated setup from following junctions planted by other users. This one
; runs as the user and is never elevated, and uv, which installs the finance extension, has to
; follow the junctions of the Python it manages (os error 448 otherwise).
RedirectionGuard=no
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir={#OutputDir}
OutputBaseFilename=closure-{#AppVersion}-windows-x64-setup
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ChangesEnvironment=yes
UninstallDisplayIcon={app}\bin\closure.exe
UninstallDisplayName={#AppName}
CloseApplications=yes
RestartApplications=no
SetupLogging=yes
LicenseFile={#SourceDir}\LICENSE.txt

[Tasks]
Name: "finance"; Description: "Install the finance extension (dcat-ap-plus-finance; needs internet the first time)"; GroupDescription: "Extensions:"
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#SourceDir}\bin\*"; DestDir: "{app}\bin"; Flags: ignoreversion recursesubdirs
Source: "{#SourceDir}\web\*"; DestDir: "{app}\bin\web"; Flags: ignoreversion recursesubdirs
Source: "{#SourceDir}\examples\*"; DestDir: "{app}\examples"; Flags: ignoreversion recursesubdirs
Source: "{#SourceDir}\wheels\*"; DestDir: "{app}\wheels"; Flags: ignoreversion recursesubdirs
Source: "{#SourceDir}\README.txt"; DestDir: "{app}"; Flags: ignoreversion isreadme
Source: "{#SourceDir}\LICENSE.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\CHANGELOG.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#AppName}\Start a city"; Filename: "{app}\bin\closure.exe"; Parameters: "up"; WorkingDir: "{app}"
Name: "{autoprograms}\{#AppName}\Closure terminal"; Filename: "{cmd}"; Parameters: "/K ""{app}\bin\welcome.cmd"""; WorkingDir: "{app}"
Name: "{autoprograms}\{#AppName}\Check for updates"; Filename: "{cmd}"; Parameters: "/K ""{app}\bin\closure.exe"" update"; WorkingDir: "{app}"
Name: "{autoprograms}\{#AppName}\Examples"; Filename: "{app}\examples"
Name: "{autodesktop}\Closure city"; Filename: "{app}\bin\closure.exe"; Parameters: "up"; WorkingDir: "{app}"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Environment"; ValueType: expandsz; ValueName: "Path"; ValueData: "{olddata};{app}\bin"; Check: NeedsAddPath(ExpandConstant('{app}\bin'))

[Run]
Filename: "{app}\bin\install-finance.cmd"; StatusMsg: "Installing the finance extension…"; Flags: runhidden waituntilterminated; Tasks: finance
Filename: "{app}\bin\closure.exe"; Parameters: "up"; Description: "Start a city now"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "{app}\bin\uninstall-finance.cmd"; Flags: runhidden waituntilterminated; RunOnceId: "finance"

[UninstallDelete]
; What the finance step made after installation: the tool's environment, its Python, its command.
Type: filesandordirs; Name: "{app}\tools"
Type: filesandordirs; Name: "{app}\python"
Type: files; Name: "{app}\bin\dcat-ap-plus-finance.exe"
Type: files; Name: "{app}\finance-install.log"

[Code]
function NeedsAddPath(Dir: string): Boolean;
var
  Path: string;
begin
  if not RegQueryStringValue(HKEY_CURRENT_USER, 'Environment', 'Path', Path) then
  begin
    Result := True;
    exit;
  end;
  Result := Pos(';' + Uppercase(Dir) + ';', ';' + Uppercase(Path) + ';') = 0;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Path, Dir: string;
  P: Integer;
begin
  if CurUninstallStep = usPostUninstall then
  begin
    Dir := ExpandConstant('{app}\bin');
    if RegQueryStringValue(HKEY_CURRENT_USER, 'Environment', 'Path', Path) then
    begin
      P := Pos(';' + Uppercase(Dir), Uppercase(Path));
      if P > 0 then
      begin
        Delete(Path, P, Length(Dir) + 1);
        RegWriteExpandStringValue(HKEY_CURRENT_USER, 'Environment', 'Path', Path);
      end;
    end;
  end;
end;
