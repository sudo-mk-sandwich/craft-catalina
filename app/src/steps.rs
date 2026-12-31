//! install.sh reports its steps and errors in English. These are the German and Spanish texts for
//! the window; the log itself stays as it is, so that it can be attached to an issue.

use crate::i18n::Lang;

/// The step Craftalina itself adds before the ones of install.sh, and its text without a connection.
pub const FETCHING_SCRIPT: &str = "Getting the newest build script and patches";
pub const FETCH_FAILED: &str = "No connection: building with the build script from last time";

/// (English as install.sh prints it, German, Spanish). `{}` stands for a part that varies.
const TEXTS: &[(&str, &str, &str)] = &[
    (
        "Apple developer tools: found (SDK {})",
        "Apple-Entwicklerwerkzeuge: gefunden (SDK {})",
        "Herramientas de desarrollo de Apple: encontradas (SDK {})",
    ),
    (
        "Apple developer tools are missing",
        "Die Apple-Entwicklerwerkzeuge fehlen",
        "Faltan las herramientas de desarrollo de Apple",
    ),
    (
        "Rust: found ({})",
        "Rust: gefunden ({})",
        "Rust: encontrado ({})",
    ),
    (
        "Rust is not installed",
        "Rust ist nicht installiert",
        "Rust no está instalado",
    ),
    (
        "Updating Rust and adding the Intel target",
        "Aktualisiere Rust und füge das Intel-Ziel hinzu",
        "Actualizando Rust y añadiendo el destino Intel",
    ),
    (
        "Installing Rust (official installer from {}, no sudo)",
        "Installiere Rust (offizieller Installer von {}, ohne sudo)",
        "Instalando Rust (instalador oficial de {}, sin sudo)",
    ),
    (
        "Adding the Intel target",
        "Füge das Intel-Ziel hinzu",
        "Añadiendo el destino Intel",
    ),
    (
        "App: {}",
        "App: {}",
        "App: {}",
    ),
    (
        "Cloning {}",
        "Lade den Quellcode von {}",
        "Descargando el código de {}",
    ),
    (
        "Building (simulated; nothing is built)",
        "Baue (simuliert, es wird nichts gebaut)",
        "Compilando (simulado; no se compila nada)",
    ),
    (
        "Building (the first build of an app takes a long time; warnings are normal)",
        "Baue (der erste Build einer App dauert lange; Warnungen sind normal)",
        "Compilando (la primera compilación de una app tarda mucho; las advertencias son normales)",
    ),
    (
        "Building {} at {} ({})",
        "Baue {}, Stand {} ({})",
        "Compilando {}, versión {} ({})",
    ),
    (
        "Build priority: Standard",
        "Build-Priorität: Standard",
        "Prioridad de compilación: Normal",
    ),
    (
        "Build priority: Background",
        "Build-Priorität: Hintergrund",
        "Prioridad de compilación: Segundo plano",
    ),
    (
        "Lowering the minimum macOS version to 10.15",
        "Setze die macOS-Mindestversion auf 10.15 herab",
        "Bajando la versión mínima de macOS a 10.15",
    ),
    (
        "Applying {}",
        "Wende {} an",
        "Aplicando {}",
    ),
    (
        "Adding linker settings from {}",
        "Übernehme Linker-Einstellungen aus {}",
        "Añadiendo ajustes del enlazador de {}",
    ),
    (
        "Skipping the disk image (CRAFT_DMG=1 builds it)",
        "Disk-Image wird übersprungen (CRAFT_DMG=1 baut es)",
        "Se omite la imagen de disco (CRAFT_DMG=1 la crea)",
    ),
    (
        "Leaving out the command-line tool",
        "Kommandozeilen-Tool wird weggelassen",
        "Se omite la herramienta de línea de comandos",
    ),
    (
        "Downloading cmake {} (needed by NoteCraft)",
        "Lade cmake {} (wird für NoteCraft gebraucht)",
        "Descargando cmake {} (necesario para NoteCraft)",
    ),
    (
        "Installing resvg {} (needed for the disk image; takes a few minutes)",
        "Installiere resvg {} (für das Disk-Image nötig, dauert ein paar Minuten)",
        "Instalando resvg {} (necesario para la imagen de disco; tarda unos minutos)",
    ),
    (
        "Installing the Rust version that {} pins (rust-toolchain.toml)",
        "Installiere die von {} festgelegte Rust-Version (rust-toolchain.toml)",
        "Instalando la versión de Rust que fija {} (rust-toolchain.toml)",
    ),
    (
        "Done",
        "Fertig",
        "Terminado",
    ),
    (
        "The build stopped.",
        "Der Build wurde gestoppt.",
        "La compilación se ha detenido.",
    ),
    (
        "The Apple developer tools are missing.",
        "Die Apple-Entwicklerwerkzeuge fehlen.",
        "Faltan las herramientas de desarrollo de Apple.",
    ),
    (
        "Rust is missing.",
        "Rust fehlt.",
        "Falta Rust.",
    ),
    (
        "The Rust installation failed.",
        "Die Installation von Rust ist fehlgeschlagen.",
        "La instalación de Rust ha fallado.",
    ),
    (
        "cargo was not found after the installation{}",
        "cargo wurde nach der Installation nicht gefunden.",
        "No se encontró cargo después de la instalación.",
    ),
    (
        "rustup update failed",
        "rustup update ist fehlgeschlagen",
        "rustup update ha fallado",
    ),
    (
        "adding the Intel target failed",
        "Das Intel-Ziel konnte nicht hinzugefügt werden",
        "No se pudo añadir el destino Intel",
    ),
    (
        "cloning {} failed. Is the repository name right, and is the network up?",
        "Das Laden von {} ist fehlgeschlagen. Stimmt der Name, und besteht eine Netzwerkverbindung?",
        "La descarga de {} ha fallado. ¿Es correcto el nombre y hay conexión de red?",
    ),
    (
        "git fetch failed",
        "git fetch ist fehlgeschlagen",
        "git fetch ha fallado",
    ),
    (
        "checkout of {} failed",
        "Der Stand {} konnte nicht ausgecheckt werden",
        "No se pudo obtener la versión {}",
    ),
    (
        "ref not found: {}",
        "Stand nicht gefunden: {}",
        "Versión no encontrada: {}",
    ),
    (
        "unknown app: {}",
        "Unbekannte App: {}",
        "App desconocida: {}",
    ),
    (
        "{} does not apply to {}. The app changed the code the patch touches; the patch needs an update. Please open an issue.",
        "{} passt nicht zu {}. Die App hat den betroffenen Code geändert, der Patch muss angepasst werden. Bitte ein Issue öffnen.",
        "{} no se puede aplicar a {}. La app ha cambiado el código que toca el parche; hay que actualizarlo. Abre un issue.",
    ),
    (
        "Compiling {} failed.",
        "Das Kompilieren von {} ist fehlgeschlagen.",
        "La compilación de {} ha fallado.",
    ),
    (
        "Creating the placeholder for the framework {} failed.",
        "Der Platzhalter für das Framework {} konnte nicht erstellt werden.",
        "No se pudo crear el sustituto del framework {}.",
    ),
    (
        "Downloading cmake failed.",
        "Das Laden von cmake ist fehlgeschlagen.",
        "La descarga de cmake ha fallado.",
    ),
    (
        "The downloaded cmake does not match its checksum.",
        "Die geladene cmake-Datei passt nicht zur Prüfsumme.",
        "El cmake descargado no coincide con su suma de comprobación.",
    ),
    (
        "Unpacking cmake failed.",
        "Das Entpacken von cmake ist fehlgeschlagen.",
        "No se pudo descomprimir cmake.",
    ),
    (
        "cmake is not available.",
        "cmake ist nicht verfügbar.",
        "cmake no está disponible.",
    ),
    (
        "Installing resvg failed (see above).",
        "Die Installation von resvg ist fehlgeschlagen (siehe oben).",
        "La instalación de resvg ha fallado (ver arriba).",
    ),
    (
        "Installing the pinned Rust version failed.",
        "Die Installation der festgelegten Rust-Version ist fehlgeschlagen.",
        "No se pudo instalar la versión fijada de Rust.",
    ),
    (
        "Simulated failure before the build log exists.",
        "Simulierter Fehler, bevor es eine Protokolldatei gibt.",
        "Fallo simulado antes de que exista el registro.",
    ),
    (
        "The {} disk image was not found in {}.",
        "Das Disk-Image von {} wurde in {} nicht gefunden.",
        "No se encontró la imagen de disco de {} en {}.",
    ),
    (
        "Opening the {} disk image failed.",
        "Das Disk-Image von {} ließ sich nicht öffnen.",
        "No se pudo abrir la imagen de disco de {}.",
    ),
    (
        "Copying {} out of the disk image failed.",
        "{} konnte nicht aus dem Disk-Image kopiert werden.",
        "No se pudo copiar {} desde la imagen de disco.",
    ),
    (
        "There is no finished app for {}. Build it first.",
        "Für {} gibt es keine fertige App. Bitte zuerst bauen.",
        "No hay ninguna app terminada de {}. Compílala primero.",
    ),
    (
        "{} is running. Quit it and try again.",
        "{} läuft gerade. Bitte beenden und erneut versuchen.",
        "{} está abierta. Ciérrala e inténtalo de nuevo.",
    ),
    (
        "Copying to {} failed. Do you have permission to write there?",
        "Das Kopieren nach {} ist fehlgeschlagen. Hast du dort Schreibrechte?",
        "No se pudo copiar a {}. ¿Tienes permiso para escribir ahí?",
    ),
    (
        "Could not remove the old {}.",
        "Die alte Version von {} konnte nicht entfernt werden.",
        "No se pudo eliminar la versión anterior de {}.",
    ),
    (
        "Could not move the new {} into place.",
        "Die neue Version von {} konnte nicht an ihren Platz verschoben werden.",
        "No se pudo colocar la nueva versión de {}.",
    ),
    (
        "Getting the newest build script and patches",
        "Neuestes Bauskript und Patches laden",
        "Obtener el script de compilación y los parches más recientes",
    ),
    (
        "No connection: building with the build script from last time",
        "Keine Verbindung: Es wird mit dem Bauskript vom letzten Mal gebaut",
        "Sin conexión: se compila con el script de la última vez",
    ),
    (
        "Could not update Rust: using the installed version",
        "Rust konnte nicht aktualisiert werden: Die installierte Version wird verwendet",
        "No se pudo actualizar Rust: se usa la versión instalada",
    ),
    (
        "Could not fetch the newest source code: building what is already there",
        "Der neueste Quellcode konnte nicht geladen werden: Es wird der vorhandene Stand gebaut",
        "No se pudo descargar el código más reciente: se compila el que ya hay",
    ),
    (
        "The finished app needs {}, which this macOS does not have, so it would not start. Please open an issue.",
        "Die fertige App braucht {}, das es in diesem macOS nicht gibt. Sie würde deshalb nicht starten. Bitte ein Issue öffnen.",
        "La app compilada necesita {}, que no existe en este macOS, así que no se abriría. Abre una incidencia.",
    ),
    (
        "{} has no release tag (v*) yet. Name a branch or tag yourself, for example: {}",
        "{} hat noch keinen Release-Tag (v*). Bitte selbst einen Branch oder Tag angeben, zum Beispiel: {}",
        "{} todavía no tiene una etiqueta de versión (v*). Indica tú una rama o etiqueta, por ejemplo: {}",
    ),
    (
        "{}/package.sh not found in {}; this app is built differently and needs its own handling.",
        "{}/package.sh wurde in {} nicht gefunden; diese App wird anders gebaut und braucht eine eigene Behandlung.",
        "No se encontró {}/package.sh en {}; esta app se compila de otra forma y necesita un tratamiento propio.",
    ),
    (
        "No Info.plist.in found in {}; this app is built differently and needs its own handling.",
        "In {} gibt es keine Info.plist.in; diese App wird anders gebaut und braucht eine eigene Behandlung.",
        "No hay ningún Info.plist.in en {}; esta app se compila de otra forma y necesita un tratamiento propio.",
    ),
    (
        "MACOSX_DEPLOYMENT_TARGET is not 10.15 in package.sh after the change.{}",
        "MACOSX_DEPLOYMENT_TARGET steht nach der Änderung in package.sh nicht auf 10.15. Vermutlich hat die App diese Zeile geändert.",
        "MACOSX_DEPLOYMENT_TARGET no es 10.15 en package.sh tras el cambio. Puede que la app haya cambiado esa línea.",
    ),
    (
        "LSMinimumSystemVersion is not 10.15 in Info.plist.in after the change. Upstream may have changed that line.",
        "LSMinimumSystemVersion steht nach der Änderung in Info.plist.in nicht auf 10.15. Vermutlich hat die App diese Zeile geändert.",
        "LSMinimumSystemVersion no es 10.15 en Info.plist.in tras el cambio. Puede que la app haya cambiado esa línea.",
    ),
    (
        "{} already sets x86_64-apple-darwin options in .cargo/config.toml; merge {} into it by hand.",
        "{} setzt in .cargo/config.toml schon Optionen für x86_64-apple-darwin; {} muss von Hand ergänzt werden.",
        "{} ya define opciones para x86_64-apple-darwin en .cargo/config.toml; hay que añadir {} a mano.",
    ),
];

/// The message in the chosen language; a message that is not in the list stays as it is.
pub fn translate(l: Lang, message: &str) -> String {
    if l == Lang::En {
        return message.to_string();
    }
    for (en, de, es) in TEXTS {
        if let Some(parts) = matches(en, message) {
            let mut pieces = if l == Lang::De { de } else { es }.split("{}");
            let mut out = pieces.next().unwrap_or("").to_string();
            for (piece, part) in pieces.zip(parts) {
                out.push_str(part);
                out.push_str(piece);
            }
            return out;
        }
    }
    message.to_string()
}

/// The last line of output below the progress bars: a step ("==> ...") or a line of cargo.
pub fn translate_line(l: Lang, line: &str) -> String {
    if l == Lang::En {
        return line.to_string();
    }
    if let Some(step) = line.strip_prefix("==> ") {
        return translate(l, step);
    }
    for (en, de, es) in [("Compiling ", "Kompiliere ", "Compilando "), ("Downloaded ", "Geladen: ", "Descargado: ")] {
        if let Some(rest) = line.strip_prefix(en) {
            return format!("{}{rest}", if l == Lang::De { de } else { es });
        }
    }
    line.to_string()
}

/// The varying parts of `message` when it has the form of `pattern`.
fn matches<'a>(pattern: &str, message: &'a str) -> Option<Vec<&'a str>> {
    let mut pieces = pattern.split("{}").peekable();
    let mut rest = message.strip_prefix(pieces.next()?)?;
    let mut parts = Vec::new();
    while let Some(piece) = pieces.next() {
        let at = if pieces.peek().is_none() {
            // The last fixed piece ends the message.
            rest.strip_suffix(piece)?;
            rest.len() - piece.len()
        } else {
            rest.find(piece)?
        };
        parts.push(&rest[..at]);
        rest = &rest[at + piece.len()..];
    }
    rest.is_empty().then_some(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translates_with_variable_parts() {
        let step = "Building deckcraft at v0.21.0 (fc21937d)";
        assert_eq!(translate(Lang::De, step), "Baue deckcraft, Stand v0.21.0 (fc21937d)");
        assert_eq!(translate(Lang::Es, step), "Compilando deckcraft, versión v0.21.0 (fc21937d)");
        assert_eq!(translate(Lang::En, step), step);
        assert_eq!(translate(Lang::De, "Rust: found (cargo 1.0 (abc 2026-12-16))"), "Rust: gefunden (cargo 1.0 (abc 2026-12-16))");
        assert_eq!(translate(Lang::De, "something new"), "something new");
        assert_eq!(translate_line(Lang::Es, "Compiling foo v1.0"), "Compilando foo v1.0");
        assert_eq!(translate_line(Lang::De, "==> Done"), "Fertig");
    }

    /// Every message of install.sh that can reach the window needs a translation.
    #[test]
    fn every_message_of_install_sh_is_translated() {
        // Only printed when the script is used in Terminal.
        const TERMINAL_ONLY: &[&str] = &["no app chosen", "Rust is required", "not a number", "number out of range", "No app given", "Run this script again", "The build stopped (see", "unknown option", "for macOS.", "python3", "meson", "pkgconf", "Installing the build tools", "Checking for updates", "install.sh was updated", "git pull", "needs a value", "refusing to clean", "unexpected app name"];
        let script = include_str!("../../install.sh");
        let mut missing = Vec::new();
        for line in script.lines().filter(|l| !l.trim_start().starts_with('#')) {
            for call in ["say \"", "die \""] {
                for (at, _) in line.match_indices(call) {
                    let Some(message) = literal(&line[at + call.len()..]) else { continue };
                    if TERMINAL_ONLY.iter().any(|t| message.contains(t)) {
                        continue;
                    }
                    // A message that is the same in both languages still has to be in the list.
                    if !TEXTS.iter().any(|(en, _, _)| matches(en, &message).is_some()) {
                        missing.push(message);
                    }
                }
            }
        }
        assert!(missing.is_empty(), "no translation for: {missing:#?}");
    }

    /// The text of a shell string up to its closing quote, with every variable replaced by "x".
    fn literal(rest: &str) -> Option<String> {
        let mut out = String::new();
        let mut chars = rest.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '"' => return Some(out),
                '\\' => out.push(chars.next()?),
                '$' => {
                    match chars.peek() {
                        Some('(') | Some('{') => {
                            let mut depth = 0;
                            for d in chars.by_ref() {
                                match d {
                                    '(' | '{' => depth += 1,
                                    ')' | '}' => depth -= 1,
                                    _ => {}
                                }
                                if depth == 0 {
                                    break;
                                }
                            }
                        }
                        _ => while chars.next_if(|d| d.is_ascii_alphanumeric() || "_*@[]".contains(*d)).is_some() {},
                    }
                    out.push('x');
                }
                _ => out.push(c),
            }
        }
        None
    }
}
