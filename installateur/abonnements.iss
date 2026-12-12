; Installateur Windows de l'application Abonnements.
; Compilation : scripts/construire-installateur.sh
; Résultat : dist/Abonnements-4.0.1-Installateur.exe

#define NomApp "Abonnements"
#define Version "4.0.1"
#define Editeur "Warfare01"

[Setup]
AppId={{6F2C1B4E-8D3A-4F17-9A55-2E7C0B6D91F3}
AppName={#NomApp}
AppVersion={#Version}
AppVerName={#NomApp} {#Version}
AppPublisher={#Editeur}
DefaultDirName={localappdata}\Programs\Abonnements
DefaultGroupName={#NomApp}
DisableProgramGroupPage=yes
; Installation pour l'utilisateur courant : aucun droit administrateur.
PrivilegesRequired=lowest
OutputDir=..\dist
OutputBaseFilename=Abonnements-4.0.1-Installateur
SetupIconFile=..\assets\icone.ico
UninstallDisplayIcon={app}\Abonnements.exe
UninstallDisplayName={#NomApp}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
WizardImageFile=..\assets\assistant-grand.bmp
WizardSmallImageFile=..\assets\assistant-petit.bmp
WizardImageStretch=no
ShowLanguageDialog=no
ArchitecturesAllowed=x64
ArchitecturesInstallIn64BitMode=x64

[Languages]
Name: "french"; MessagesFile: "compiler:Languages\French.isl"

[Tasks]
Name: "bureau"; Description: "Créer un raccourci sur le Bureau"; GroupDescription: "Raccourcis :"

[Files]
Source: "..\dist\Abonnements-PC.exe"; DestDir: "{app}"; DestName: "Abonnements.exe"; Flags: ignoreversion

[Icons]
Name: "{group}\{#NomApp}"; Filename: "{app}\Abonnements.exe"; IconFilename: "{app}\Abonnements.exe"
Name: "{group}\Désinstaller {#NomApp}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#NomApp}"; Filename: "{app}\Abonnements.exe"; IconFilename: "{app}\Abonnements.exe"; Tasks: bureau

[Run]
Filename: "{app}\Abonnements.exe"; Description: "Lancer {#NomApp}"; Flags: nowait postinstall skipifsilent
