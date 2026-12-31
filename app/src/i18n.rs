//! English, German and Spanish texts. Every text is a variant of `K`, so a missing translation does not
//! compile. The language follows the system setting and can be switched in the window.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    De,
    Es,
}

impl Lang {
    /// Picks German or Spanish when the system language (or $LANG) starts with "de" or "es".
    pub fn detect() -> Lang {
        let from_system = std::process::Command::new("defaults")
            .args(["read", "-g", "AppleLanguages"])
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).to_string());
        if let Some(text) = from_system {
            // Output looks like: ( "de-DE", "en-DE" ). The first entry is the preferred language.
            let first = text.split('"').nth(1).unwrap_or("");
            if !first.is_empty() {
                return Lang::from_tag(first);
            }
        }
        Lang::from_tag(&std::env::var("LANG").unwrap_or_default())
    }

    fn from_tag(tag: &str) -> Lang {
        let tag = tag.to_ascii_lowercase();
        if tag.starts_with("de") {
            Lang::De
        } else if tag.starts_with("es") {
            Lang::Es
        } else {
            Lang::En
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum K {
    Title,
    Subtitle,
    Requirements,
    ReqTools,
    ReqToolsHelp,
    ReqRust,
    ReqRustHelp,
    ReqTarget,
    ReqDisk,
    ReqDiskHelp,
    ReqArch,
    ReqArchHelp,
    Install,
    InstallingTools,
    InstallingRust,
    CheckAgain,
    ChooseApp,
    InstallLocation,
    OptDmg,
    OptSkipCli,
    OptSkipCliNote,
    LocApplications,
    LocNextTo,
    LocChoose,
    LocMissing,
    LocPrompt,
    Build,
    UpdateBtn,
    UpdateNote,
    PickFirst,
    NeedRequirements,
    Preparing,
    ScriptMissingTitle,
    ScriptMissingText,
    Free,
    GigabyteShort,
    MacosVersion,
    LastLine,
    Cancel,
    Cancelling,
    Pause,
    Resume,
    PausedNote,
    SleepAfter,
    SleepCancel,
    CloseTitle,
    CloseText,
    CancelTitle,
    CancelText,
    CancelYes,
    CloseKeep,
    CloseQuit,
    PriorityLabel,
    PriorityStandard,
    PriorityBackground,
    ShowLog,
    CopyLog,
    CopyAllLog,
    CopySelection,
    ThemeLight,
    ThemeAuto,
    ThemeDark,
    FilterInstalled,
    FilterUpdates,
    NoAppMatches,
    LogCopied,
    WaitHint,
    BuildFailedTitle,
    BuildCancelled,
    BackToList,
    ShowInFinder,
    OpenApp,
    OpenLogInFinder,
    ReportIssue,
    CopyingNow,
    CleanupSection,
    KeepFiles,
    KeptNote,
    DeleteNeedsCopy,
    DeletingNow,
    ErrorPrefix,
    HintUndefined,
    HintFramework,
    HintPatch,
    HintGeneric,
    NotAnApp,
}

fn p(l: Lang, en: &'static str, de: &'static str, es: &'static str) -> &'static str {
    match l {
        Lang::En => en,
        Lang::De => de,
        Lang::Es => es,
    }
}

pub fn t(l: Lang, k: K) -> &'static str {
    match k {
        K::Title => "Craftalina",
        K::Subtitle => p(
            l,
            "Builds apps from source for Intel Macs with macOS 10.15 Catalina. Unofficial community tool.",
            "Baut Apps aus dem Quellcode für Intel-Macs mit macOS 10.15 Catalina. Inoffizielles Community-Werkzeug.",
            "Compila apps desde el código fuente para Mac Intel con macOS 10.15 Catalina. Herramienta no oficial de la comunidad.",
        ),
        K::Requirements => p(l, "1. What is needed", "1. Was gebraucht wird", "1. Lo que se necesita"),
        K::ReqTools => p(l, "Apple developer tools", "Apple-Entwicklerwerkzeuge", "Herramientas de desarrollo de Apple"),
        K::ReqToolsHelp => p(
            l,
            "Apple opens its own installer window. Click Install there and wait until it is finished; this can take a while. If macOS says the software is not available, see the README.",
            "Apple öffnet ein eigenes Installationsfenster. Dort auf Installieren klicken und warten, bis es fertig ist; das kann dauern. Sagt macOS, die Software sei nicht verfügbar, steht Näheres in der README.",
            "Apple abre su propia ventana de instalación. Haz clic allí en Instalar y espera a que termine; puede tardar. Si macOS dice que el software no está disponible, consulta el README.",
        ),
        K::ReqRust => p(l, "Rust", "Rust", "Rust"),
        K::ReqRustHelp => p(
            l,
            "Installed with the official installer from rustup.rs into your home folder. No administrator password needed.",
            "Wird mit dem offiziellen Installer von rustup.rs in deinen Benutzerordner installiert. Kein Administrator-Passwort nötig.",
            "Se instala en tu carpeta personal con el instalador oficial de rustup.rs. No hace falta contraseña de administrador.",
        ),
        K::ReqTarget => p(l, "Rust target for Intel Macs", "Rust-Ziel für Intel-Macs", "Destino de Rust para Mac Intel"),
        K::ReqDisk => p(l, "Free disk space", "Freier Speicherplatz", "Espacio libre en disco"),
        K::ReqDiskHelp => p(
            l,
            "A build needs several GB. At least 10 GB should be free.",
            "Ein Build braucht mehrere GB. Mindestens 10 GB sollten frei sein.",
            "Una compilación necesita varios GB. Conviene tener al menos 10 GB libres.",
        ),
        K::ReqArch => p(l, "Intel Mac", "Intel-Mac", "Mac Intel"),
        K::ReqArchHelp => p(
            l,
            "This Mac is not an Intel Mac. The apps already run on Apple silicon with macOS 11 or newer, you do not need this tool.",
            "Dieser Mac ist kein Intel-Mac. Die Apps laufen auf Apple-Silicon mit macOS 11 oder neuer ohnehin, du brauchst dieses Werkzeug nicht.",
            "Este Mac no es un Mac Intel. Las apps ya funcionan en Apple silicon con macOS 11 o posterior, no necesitas esta herramienta.",
        ),
        K::Install => p(l, "Install", "Installieren", "Instalar"),
        K::InstallingTools => p(
            l,
            "Waiting for Apple's installer ...",
            "Warte auf Apples Installer ...",
            "Esperando al instalador de Apple ...",
        ),
        K::InstallingRust => p(l, "Installing ...", "Installiere ...", "Instalando ..."),
        K::CheckAgain => p(l, "Check again", "Erneut prüfen", "Comprobar de nuevo"),
        K::ChooseApp => p(l, "2. Which app do you want to build?", "2. Welche App soll gebaut werden?", "2. ¿Qué app quieres compilar?"),
        K::InstallLocation => p(l, "Install location:", "Installationsort:", "Ubicación de instalación:"),
        K::OptDmg => p(l, "Also build the disk image (.dmg)", "Auch das Disk-Image (.dmg) bauen", "Crear también la imagen de disco (.dmg)"),
        K::OptSkipCli => p(
            l,
            "Faster build: leave out the command-line tool, if possible",
            "Schneller bauen: Kommandozeilen-Tool weglassen, wenn möglich",
            "Compilación más rápida: omitir la herramienta de línea de comandos, si es posible",
        ),
        K::OptSkipCliNote => p(
            l,
            "Some apps then lose their AI assistant connection (MCP), which hardly runs on macOS 10.15 anyway.",
            "Bei manchen Apps fehlt dann die KI-Assistent-Anbindung (MCP), die unter macOS 10.15 ohnehin kaum läuft.",
            "Algunas apps pierden así su conexión con asistentes de IA (MCP), que de todos modos apenas funciona en macOS 10.15.",
        ),
        K::LocApplications => p(l, "Applications", "Programme", "Aplicaciones"),
        K::LocNextTo => p(l, "Next to Craftalina", "Neben Craftalina", "Junto a Craftalina"),
        K::LocChoose => p(l, "Choose folder...", "Ordner wählen ...", "Elegir carpeta..."),
        K::LocMissing => p(l, "This folder does not exist. The Applications folder is used.", "Dieser Ordner existiert nicht. Es wird der Programme-Ordner benutzt.", "Esta carpeta no existe. Se usa la carpeta Aplicaciones."),
        K::LocPrompt => p(l, "Folder for the apps", "Ordner für die Apps", "Carpeta para las apps"),
        K::Build => p(l, "Build", "Bauen", "Compilar"),
        K::UpdateBtn => p(l, "Update", "Aktualisieren", "Actualizar"),
        K::UpdateNote => p(
            l,
            "Note: the app's own update function breaks the Catalina patch. To update, use Craftalina.",
            "Hinweis: Die Update-Funktion in der App selbst zerstört den Catalina-Patch. Zum Aktualisieren bitte Craftalina benutzen.",
            "Nota: la función de actualización de la propia app rompe el parche para Catalina. Para actualizar, usa Craftalina.",
        ),
        K::PickFirst => p(l, "Pick an app in the list.", "Wähle eine App in der Liste.", "Elige una app de la lista."),
        K::NeedRequirements => p(
            l,
            "Install the missing items above first.",
            "Installiere zuerst die oben fehlenden Teile.",
            "Instala primero lo que falta arriba.",
        ),
        K::Preparing => p(l, "Getting the newest build script ...", "Hole das neueste Bauskript ...", "Obteniendo el script de compilación más reciente ..."),
        K::ScriptMissingTitle => p(l, "install.sh not found", "install.sh nicht gefunden", "No se encontró install.sh"),
        K::ScriptMissingText => p(
            l,
            "Craftalina could not get install.sh from GitHub. Check your internet connection and start the program again. (Started from the source? Run it inside the craft-catalina folder, or set CRAFT_SCRIPT to the path of install.sh.)",
            "Craftalina konnte install.sh nicht von GitHub holen. Prüfe die Internetverbindung und starte das Programm neu. (Aus dem Quellcode gestartet? Dann im Ordner craft-catalina ausführen oder CRAFT_SCRIPT auf den Pfad von install.sh setzen.)",
            "Craftalina no pudo obtener install.sh de GitHub. Comprueba tu conexión a internet y vuelve a abrir el programa. (¿Lo has iniciado desde el código fuente? Ejecútalo dentro de la carpeta craft-catalina o define CRAFT_SCRIPT con la ruta de install.sh.)",
        ),
        K::Free => p(l, "free", "frei", "libres"),
        K::GigabyteShort => "GB",
        K::MacosVersion => "macOS",
        K::LastLine => p(l, "Last message", "Letzte Meldung", "Último mensaje"),
        K::Cancel => p(l, "Cancel build", "Bau abbrechen", "Cancelar compilación"),
        K::Cancelling => p(l, "Stopping ...", "Breche ab ...", "Deteniendo ..."),
        K::Pause => p(l, "Pause", "Pause", "Pausar"),
        K::Resume => p(l, "Resume", "Fortsetzen", "Reanudar"),
        K::PausedNote => p(
            l,
            "Paused. The build is frozen and the Mac may go to sleep. Press Resume to go on.",
            "Pausiert. Der Build ist eingefroren und der Mac darf schlafen. Mit Fortsetzen geht es weiter.",
            "En pausa. La compilación está congelada y el Mac puede entrar en reposo. Pulsa Reanudar para continuar.",
        ),
        K::SleepAfter => p(l, "Put the Mac to sleep when the build is finished", "Mac nach dem Bau in den Ruhezustand schicken", "Poner el Mac en reposo al terminar la compilación"),
        K::SleepCancel => p(l, "Don't sleep", "Nicht schlafen", "No poner en reposo"),
        K::CloseTitle => p(l, "Quit Craftalina?", "Craftalina beenden?", "¿Salir de Craftalina?"),
        K::CloseText => p(
            l,
            "A build is still running. If you quit now, the build is stopped.",
            "Ein Build läuft noch. Wenn du jetzt beendest, wird der Build abgebrochen.",
            "Todavía hay una compilación en curso. Si sales ahora, se detendrá.",
        ),
        K::CancelTitle => p(l, "Cancel the build?", "Build abbrechen?", "¿Cancelar la compilación?"),
        K::CancelText => p(
            l,
            "The build is stopped. Parts that are already finished stay in the cache, so a new start goes on from there.",
            "Der Build wird gestoppt. Fertige Teile bleiben im Cache, ein neuer Start macht dort weiter.",
            "La compilación se detiene. Las partes ya terminadas quedan en la caché, así que al volver a empezar continúa desde ahí.",
        ),
        K::CancelYes => p(l, "Yes, cancel the build", "Ja, Build abbrechen", "Sí, cancelar la compilación"),
        K::CloseKeep => p(l, "Keep building", "Weiter bauen", "Seguir compilando"),
        K::CloseQuit => p(l, "Stop the build and quit", "Build abbrechen und beenden", "Detener la compilación y salir"),
        K::PriorityLabel => p(l, "Build priority:", "Build-Priorität:", "Prioridad de compilación:"),
        K::PriorityStandard => p(l, "Standard", "Standard", "Normal"),
        K::PriorityBackground => p(
            l,
            "Background (the Mac stays usable, the build takes longer)",
            "Hintergrund (der Mac bleibt bedienbar, der Build dauert länger)",
            "Segundo plano (el Mac sigue siendo usable, la compilación tarda más)",
        ),
        K::CopyLog => p(l, "Copy the log (for an issue)", "Protokoll kopieren (für ein Issue)", "Copiar el registro (para un issue)"),
        K::FilterInstalled => p(l, "Installed apps", "Installierte Apps", "Apps instaladas"),
        K::FilterUpdates => p(l, "Apps with updates", "Apps mit Updates", "Apps con actualizaciones"),
        K::NoAppMatches => p(l, "No app matches the filter.", "Keine App passt zum Filter.", "Ninguna app coincide con el filtro."),
        K::ThemeLight => p(l, "Light", "Hell", "Claro"),
        K::ThemeAuto => p(l, "As the system is set", "Wie im System eingestellt", "Según el sistema"),
        K::ThemeDark => p(l, "Dark", "Dunkel", "Oscuro"),
        K::CopySelection => p(l, "Copy", "Kopieren", "Copiar"),
        K::CopyAllLog => p(l, "Copy the whole log", "Gesamtes Protokoll kopieren", "Copiar todo el registro"),
        K::LogCopied => p(l, "Copied!", "Kopiert!", "¡Copiado!"),
        K::ShowLog => p(l, "Show details (log)", "Details anzeigen (Protokoll)", "Mostrar detalles (registro)"),
        K::WaitHint => p(
            l,
            "A build can take from 30 minutes to well over an hour. Leave this window open; the Mac is kept awake while it runs.",
            "Ein Build dauert von 30 Minuten bis deutlich über eine Stunde. Lass dieses Fenster offen; der Mac schläft währenddessen nicht ein.",
            "Una compilación puede durar desde 30 minutos hasta bastante más de una hora. Deja esta ventana abierta; el Mac no entra en reposo mientras tanto.",
        ),
        K::BuildFailedTitle => p(l, "The build stopped", "Der Build wurde gestoppt", "La compilación se ha detenido"),
        K::BuildCancelled => p(l, "The build was cancelled.", "Der Build wurde abgebrochen.", "Se canceló la compilación."),
        K::BackToList => p(l, "Back to the list", "Zurück zur Liste", "Volver a la lista"),
        K::ShowInFinder => p(l, "Show in Finder", "Im Finder zeigen", "Mostrar en el Finder"),
        K::OpenApp => p(l, "Open the app", "App öffnen", "Abrir la app"),
        K::OpenLogInFinder => p(l, "Show log file in Finder", "Protokolldatei im Finder zeigen", "Mostrar el archivo de registro en el Finder"),
        K::ReportIssue => p(l, "Report on GitHub", "Auf GitHub melden", "Informar en GitHub"),
        K::CopyingNow => p(l, "Copying ...", "Kopiere ...", "Copiando ..."),
        K::CleanupSection => p(l, "Keep the source code and build files?", "Quellcode und Build-Dateien behalten?", "¿Conservar el código fuente y los archivos de compilación?"),
        K::KeepFiles => p(l, "Keep them", "Behalten", "Conservar"),
        K::KeptNote => p(l, "Kept. The next update will be much faster.", "Behalten. Das nächste Update geht deutlich schneller.", "Conservados. La próxima actualización será mucho más rápida."),
        K::DeleteNeedsCopy => p(
            l,
            "Copy the app first: the build folder also holds the finished app, and it would be deleted with it.",
            "Kopiere die App zuerst: Der Build-Ordner enthält auch die fertige App, sie würde mitgelöscht.",
            "Copia primero la app: la carpeta de compilación también contiene la app terminada y se borraría con ella.",
        ),
        K::DeletingNow => p(l, "Deleting ...", "Lösche ...", "Eliminando ..."),
        K::ErrorPrefix => p(l, "Message", "Meldung", "Mensaje"),
        K::HintUndefined => p(
            l,
            "The app uses a system function that Catalina does not have. It needs a patch for this app. Please report it on GitHub and attach the log file.",
            "Die App nutzt eine Systemfunktion, die Catalina nicht hat. Dafür braucht diese App einen Patch. Bitte melde es auf GitHub und hänge die Protokolldatei an.",
            "La app usa una función del sistema que Catalina no tiene. Esta app necesita un parche. Informa del problema en GitHub y adjunta el archivo de registro.",
        ),
        K::HintFramework => p(
            l,
            "The app needs a system framework that Catalina does not have. It needs a patch for this app. Please report it on GitHub and attach the log file.",
            "Die App braucht ein System-Framework, das Catalina nicht hat. Dafür braucht diese App einen Patch. Bitte melde es auf GitHub und hänge die Protokolldatei an.",
            "La app necesita un framework del sistema que Catalina no tiene. Esta app necesita un parche. Informa del problema en GitHub y adjunta el archivo de registro.",
        ),
        K::HintPatch => p(
            l,
            "The patch for this app does not fit the newest version. Please report it on GitHub; meanwhile an older version can be built with the terminal script.",
            "Der Patch für diese App passt nicht zur neuesten Version. Bitte melde es auf GitHub; solange lässt sich über das Terminal-Skript eine ältere Version bauen.",
            "El parche de esta app no encaja con la versión más reciente. Informa del problema en GitHub; mientras tanto, se puede compilar una versión anterior con el script de Terminal.",
        ),
        K::HintGeneric => p(
            l,
            "Open the details to see where it stopped. If you cannot tell, report it on GitHub and attach the log file.",
            "Öffne die Details, um zu sehen, wo es stehen blieb. Wenn du es nicht erkennst, melde es auf GitHub und hänge die Protokolldatei an.",
            "Abre los detalles para ver dónde se detuvo. Si no lo reconoces, informa en GitHub y adjunta el archivo de registro.",
        ),
        K::NotAnApp => p(l, "No finished app was found.", "Es wurde keine fertige App gefunden.", "No se encontró ninguna app terminada."),
    }
}

/// Short descriptions of the apps. Falls back to the English text from install.sh.
pub fn app_description(l: Lang, name: &str, fallback: &str) -> String {
    let translated = match l {
        Lang::En => None,
        Lang::De => description_de(name),
        Lang::Es => description_es(name),
    };
    translated.unwrap_or(fallback).to_string()
}

fn description_de(name: &str) -> Option<&'static str> {
    Some(match name {
        "anicraft" => "2D-Vektoranimation",
        "cadcraft" => "CAD und technisches Zeichnen",
        "craft-anything" => "Software erkunden und erstellen (frühe Alpha)",
        "deckcraft" => "Präsentationen",
        "designcraft" => "Seitenlayout und Publishing",
        "effectcraft" => "Motion Graphics und VFX",
        "figcraft" => "Oberflächendesign und Prototypen",
        "filmcraft" => "Videoschnitt",
        "gridcraft" => "Tabellen und Datenanalyse",
        "lightcraft" => "Fotobibliothek und RAW-Entwickler",
        "mailcraft" => "Mail, Kalender, Kontakte und Aufgaben (andere Autoren)",
        "materialcraft" => "Prozedurale Materialien",
        "pdfcraft" => "PDF-Werkzeug",
        "photocraft" => "Bildbearbeitung",
        "solidcraft" => "3D-CAD (andere Autoren)",
        "soundcraft" => "Digitale Audio-Workstation",
        "texturecraft" => "3D-Texturen malen",
        "vectorcraft" => "Vektorillustration",
        "wordcraft" => "Textverarbeitung",
        "firecraft" => "Raster- und Vektoreditor im Stil von Adobe Fireworks, für .fw.png-Dateien (Community-App)",
        "bridgecraft" => "Foto- und Dateibrowser wie Adobe Bridge: Bewertungen, Etiketten, Karte, Stapel-Umbenennen (Community-App)",
        "projectcraft" => "Projektplanung: Aufgaben, Gantt-Diagramm, kritischer Pfad, Ressourcen; öffnet Microsoft-Project-Dateien (frühe Pre-Alpha, Community-App)",
        "albumcraft" => "Foto- und Videoverwaltung mit verlustfreiem Editor (Community-App, ohne KI-Funktionen)",
        "drawcraft" => "Handgezeichnete Diagramme und Whiteboard, öffnet Excalidraw-Dateien (Community-App, zurzeit nicht verfügbar)",
        "fontcraft" => "Schriftverwaltung: Schriften ordnen, vergleichen und aktivieren, Google Fonts und Noto installieren",
        "glyphcraft" => "Schrifteditor: Zeichen gestalten, Abstände und Kerning, Schriften exportieren (Community-App)",
        "loopcraft" => "Musik-Workstation: Beats, Patterns und Songs (frühe Alpha)",
        "lorecraft" => "Offline-Editor für Spielgeschichten und Weltenbau: Story-Graph und Dialoge (Community-App)",
        "notecraft" => "Notizen: Notizbücher, Abschnitte und Seiten, OneNote-Import (Community-App)",
        "pubcraft" => "Desktop-Publishing: Layouts, Newsletter, Serienbriefe, PDF; öffnet Publisher-Dateien (Community-App)",
        "scriptcraft" => "Drehbücher: Final-Draft- und Fountain-Dateien, PDF-Export (Community-App)",
        "stencilcraft" => "Vorlagen für Schablonen, Vinyl- und Laserschnitt (frühe Alpha)",
        _ => return None,
    })
}

fn description_es(name: &str) -> Option<&'static str> {
    Some(match name {
        "anicraft" => "Animación vectorial 2D",
        "cadcraft" => "CAD y dibujo técnico",
        "craft-anything" => "Explorar y crear software (alfa temprana)",
        "deckcraft" => "Presentaciones",
        "designcraft" => "Maquetación y publicación",
        "effectcraft" => "Motion graphics y efectos visuales",
        "figcraft" => "Diseño de interfaces y prototipos",
        "filmcraft" => "Edición de vídeo",
        "gridcraft" => "Hojas de cálculo y análisis de datos",
        "lightcraft" => "Fototeca y revelado RAW",
        "mailcraft" => "Correo, calendario, contactos y tareas (otros autores)",
        "materialcraft" => "Materiales procedurales",
        "pdfcraft" => "Herramienta PDF",
        "photocraft" => "Edición de imágenes",
        "solidcraft" => "CAD 3D (otros autores)",
        "soundcraft" => "Estación de trabajo de audio digital",
        "texturecraft" => "Pintura de texturas 3D",
        "vectorcraft" => "Ilustración vectorial",
        "wordcraft" => "Procesador de textos",
        "albumcraft" => "Organizador de fotos y vídeos con editor no destructivo (app de la comunidad, sin funciones de IA)",
        "firecraft" => "Editor de mapas de bits y vectores al estilo de Adobe Fireworks, para archivos .fw.png (app de la comunidad)",
        "bridgecraft" => "Explorador de fotos y archivos al estilo de Adobe Bridge: valoraciones, etiquetas, mapa, renombrado por lotes (app de la comunidad)",
        "drawcraft" => "Diagramas dibujados a mano y pizarra, abre archivos de Excalidraw (app de la comunidad, no disponible por ahora)",
        "fontcraft" => "Gestor de fuentes: organizar, comparar y activar fuentes, instalar Google Fonts y Noto",
        "glyphcraft" => "Editor de fuentes: dibujar glifos, espaciado y kerning, exportar fuentes (app de la comunidad)",
        "loopcraft" => "Estación de trabajo musical: ritmos, patrones y canciones (alfa temprana)",
        "lorecraft" => "Editor narrativo sin conexión para juegos y creación de mundos: grafo de la historia y diálogos (app de la comunidad)",
        "notecraft" => "Notas: cuadernos, secciones y páginas, importación de OneNote (app de la comunidad)",
        "projectcraft" => "Planificación de proyectos: tareas, diagrama de Gantt, ruta crítica, recursos; abre archivos de Microsoft Project (pre-alfa temprana, app de la comunidad)",
        "pubcraft" => "Autoedición: maquetas, boletines, combinación de correspondencia, PDF; abre archivos de Publisher (app de la comunidad)",
        "scriptcraft" => "Guiones: archivos de Final Draft y Fountain, exportación a PDF (app de la comunidad)",
        "stencilcraft" => "Preparación de plantillas, vinilo y corte láser (alfa temprana)",
        _ => return None,
    })
}

// Texts with a value in them.

pub fn building_title(l: Lang, app: &str, version: &str) -> String {
    let app = if version.is_empty() { app.to_string() } else { format!("{app} {version}") };
    match l {
        Lang::En => format!("Building {app}"),
        Lang::De => format!("{app} wird gebaut"),
        Lang::Es => format!("Compilando {app}"),
    }
}

pub fn progress_text(l: Lang, n: u32, total: u32, percent: u32) -> String {
    match l {
        Lang::En => format!("Compiling: {n} / {total} parts ({percent} %)"),
        Lang::De => format!("Kompilieren: {n} / {total} Teile ({percent} %)"),
        Lang::Es => format!("Compilando: {n} / {total} partes ({percent} %)"),
    }
}

pub fn prep_text(l: Lang, percent: u32) -> String {
    match l {
        Lang::En => format!("Preparation (download, dependencies): {percent} %"),
        Lang::De => format!("Vorbereitung (Download, Abhängigkeiten): {percent} %"),
        Lang::Es => format!("Preparación (descarga, dependencias): {percent} %"),
    }
}

pub fn last_build_took(l: Lang, time: &str) -> String {
    match l {
        Lang::En => format!("The last build of this app took {time}."),
        Lang::De => format!("Der letzte Build dieser App dauerte {time}."),
        Lang::Es => format!("La última compilación de esta app tardó {time}."),
    }
}

pub fn sleep_countdown(l: Lang, secs: u64) -> String {
    match l {
        Lang::En => format!("The Mac goes to sleep in {secs} s."),
        Lang::De => format!("Der Mac geht in {secs} s in den Ruhezustand."),
        Lang::Es => format!("El Mac entrará en reposo en {secs} s."),
    }
}

pub fn build_time(l: Lang, time: &str) -> String {
    match l {
        Lang::En => format!("Build time: {time}"),
        Lang::De => format!("Bauzeit: {time}"),
        Lang::Es => format!("Tiempo de compilación: {time}"),
    }
}

pub fn elapsed(l: Lang, time: &str) -> String {
    match l {
        Lang::En => format!("Elapsed time: {time}"),
        Lang::De => format!("Vergangene Zeit: {time}"),
        Lang::Es => format!("Tiempo transcurrido: {time}"),
    }
}

pub fn built_title(l: Lang, app: &str, version: &str) -> String {
    let v = if version.is_empty() { String::new() } else { format!(" {version}") };
    match l {
        Lang::En => format!("{app}{v} is ready"),
        Lang::De => format!("{app}{v} ist fertig"),
        Lang::Es => format!("{app}{v} está lista"),
    }
}

/// `folder` is how the target folder is shown ("Applications", "~/ArtCraft", ...).
pub fn install_section(l: Lang, folder: &str) -> String {
    match l {
        Lang::En => format!("Put the app into {folder}?"),
        Lang::De => format!("App nach {folder} legen?"),
        Lang::Es => format!("¿Poner la app en {folder}?"),
    }
}

pub fn copy_button(l: Lang, folder: &str, replace: bool) -> String {
    match (l, replace) {
        (Lang::En, false) => format!("Copy to {folder}"),
        (Lang::En, true) => format!("Replace in {folder}"),
        (Lang::De, false) => format!("Nach {folder} kopieren"),
        (Lang::De, true) => format!("In {folder} ersetzen"),
        (Lang::Es, false) => format!("Copiar a {folder}"),
        (Lang::Es, true) => format!("Reemplazar en {folder}"),
    }
}

pub fn already_installed(l: Lang, version: &str, path: &str) -> String {
    let v = if version.is_empty() { String::new() } else { format!(" ({version})") };
    match l {
        Lang::En => format!("A version{v} is already installed: {path}. Copying replaces it."),
        Lang::De => format!("Es ist schon eine Version{v} installiert: {path}. Beim Kopieren wird sie ersetzt."),
        Lang::Es => format!("Ya hay una versión instalada{v}: {path}. Al copiar se reemplaza."),
    }
}

pub fn copied_to(l: Lang, folder: &str) -> String {
    match l {
        Lang::En => format!("Copied to {folder}"),
        Lang::De => format!("Nach {folder} kopiert"),
        Lang::Es => format!("Copiada en {folder}"),
    }
}

pub fn cleanup_text(l: Lang, size: &str) -> String {
    match l {
        Lang::En => format!("The sources and build files use {size}. Keeping them makes the next update of this app much faster; deleting frees the space."),
        Lang::De => format!("Die Quellen und Build-Dateien belegen {size}. Behält man sie, geht das nächste Update dieser App viel schneller; Löschen gibt den Platz frei."),
        Lang::Es => format!("El código fuente y los archivos de compilación ocupan {size}. Si los conservas, la próxima actualización de esta app será mucho más rápida; al eliminarlos se libera el espacio."),
    }
}

pub fn delete_button(l: Lang, size: &str) -> String {
    match l {
        Lang::En => format!("Delete ({size})"),
        Lang::De => format!("Löschen ({size})"),
        Lang::Es => format!("Eliminar ({size})"),
    }
}

pub fn deleted_note(l: Lang, size: &str) -> String {
    match l {
        Lang::En => format!("Deleted, {size} freed."),
        Lang::De => format!("Gelöscht, {size} frei geworden."),
        Lang::Es => format!("Eliminados, {size} liberados."),
    }
}

/// Status text in the app list for an installed app. `latest` is the newest stable version when it
/// is known: the text then says whether the installed one is current or can be updated.
pub fn installed_status(l: Lang, installed: &str, latest: Option<&str>, update: bool) -> String {
    match (l, latest, update) {
        (Lang::En, Some(n), true) => format!("Update: {installed} -> {n}"),
        (Lang::De, Some(n), true) => format!("Update: {installed} -> {n}"),
        (Lang::Es, Some(n), true) => format!("Actualizar: {installed} -> {n}"),
        (Lang::En, Some(_), false) => format!("Installed {installed}, current"),
        (Lang::De, Some(_), false) => format!("Installiert {installed}, aktuell"),
        (Lang::Es, Some(_), false) => format!("Instalada {installed}, al día"),
        (Lang::En, None, _) => format!("Installed {installed}"),
        (Lang::De, None, _) => format!("Installiert {installed}"),
        (Lang::Es, None, _) => format!("Instalada {installed}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_from_tag() {
        assert_eq!(Lang::from_tag("de-DE"), Lang::De);
        assert_eq!(Lang::from_tag("es-419"), Lang::Es);
        assert_eq!(Lang::from_tag("es_ES.UTF-8"), Lang::Es);
        assert_eq!(Lang::from_tag("fr-FR"), Lang::En);
        assert_eq!(Lang::from_tag(""), Lang::En);
    }

    #[test]
    fn every_app_has_descriptions() {
        let script = include_str!("../../install.sh");
        let list = script.split("\nAPPS=(").nth(1).and_then(|r| r.split(')').next()).expect("APPS");
        for app in list.split_whitespace() {
            assert!(description_de(app).is_some(), "no German description for {app}");
            assert!(description_es(app).is_some(), "no Spanish description for {app}");
        }
    }
}
