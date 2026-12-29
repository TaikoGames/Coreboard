//! The app's languages. Every text shown to the user goes through [`tr`] (or [`trf`] when it has
//! values filled in), written in English; when Spanish is chosen, the Spanish line is shown
//! instead. Spanish is picked automatically when the computer is set to Spanish, and can be
//! changed in the Boards window.

use std::collections::HashMap;
use std::fmt::Display;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    English,
    Spanish,
    Catalan,
    French,
    Portuguese,
    German,
    Japanese,
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

/// The language setting as stored: "auto" follows the computer, "en" or "es" picks one.
pub fn apply(setting: &str) {
    let lang = match setting {
        "en" => Lang::English,
        "es" => Lang::Spanish,
        "ca" => Lang::Catalan,
        "fr" => Lang::French,
        "pt" => Lang::Portuguese,
        "de" => Lang::German,
        "ja" => Lang::Japanese,
        _ => system(),
    };
    CURRENT.store(lang as u8, Ordering::Relaxed);
}

/// The computer's language, if it's one Core Board speaks.
pub fn system() -> Lang {
    let locale = sys_locale::get_locale().unwrap_or_default().to_lowercase();
    if locale.starts_with("ca") {
        Lang::Catalan
    } else if locale.starts_with("es") {
        Lang::Spanish
    } else if locale.starts_with("fr") {
        Lang::French
    } else if locale.starts_with("pt") {
        Lang::Portuguese
    } else if locale.starts_with("de") {
        Lang::German
    } else if locale.starts_with("ja") {
        Lang::Japanese
    } else {
        Lang::English
    }
}

pub fn current() -> Lang {
    match CURRENT.load(Ordering::Relaxed) {
        1 => Lang::Spanish,
        2 => Lang::Catalan,
        3 => Lang::French,
        4 => Lang::Portuguese,
        5 => Lang::German,
        6 => Lang::Japanese,
        _ => Lang::English,
    }
}

/// `english` in the current language.
pub fn tr(english: &'static str) -> &'static str {
    match current() {
        Lang::English => english,
        Lang::Spanish => spanish().get(english).copied().unwrap_or(english),
        Lang::Catalan => catalan().get(english).copied().unwrap_or(english),
        Lang::French => french().get(english).copied().unwrap_or(english),
        Lang::Portuguese => portuguese().get(english).copied().unwrap_or(english),
        Lang::German => german().get(english).copied().unwrap_or(english),
        Lang::Japanese => japanese().get(english).copied().unwrap_or(english),
    }
}

/// [`tr`], then each `{}` replaced by the next of `values`.
pub fn trf(english: &'static str, values: &[&dyn Display]) -> String {
    fill(tr(english), values)
}

fn fill(template: &str, values: &[&dyn Display]) -> String {
    let mut out = String::with_capacity(template.len() + 16);
    let mut values = values.iter();
    let mut rest = template;
    while let Some(at) = rest.find("{}") {
        out.push_str(&rest[..at]);
        if let Some(v) = values.next() {
            out.push_str(&v.to_string());
        }
        rest = &rest[at + 2..];
    }
    out.push_str(rest);
    out
}

fn spanish() -> &'static HashMap<&'static str, &'static str> {
    static TABLE: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    TABLE.get_or_init(|| SPANISH.iter().copied().collect())
}

fn catalan() -> &'static HashMap<&'static str, &'static str> {
    static TABLE: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    TABLE.get_or_init(|| CATALAN.iter().copied().collect())
}

fn french() -> &'static HashMap<&'static str, &'static str> {
    static TABLE: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    TABLE.get_or_init(|| FRENCH.iter().copied().collect())
}

fn german() -> &'static HashMap<&'static str, &'static str> {
    static TABLE: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    TABLE.get_or_init(|| GERMAN.iter().copied().collect())
}

fn japanese() -> &'static HashMap<&'static str, &'static str> {
    static TABLE: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    TABLE.get_or_init(|| JAPANESE.iter().copied().collect())
}

fn portuguese() -> &'static HashMap<&'static str, &'static str> {
    static TABLE: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    TABLE.get_or_init(|| PORTUGUESE.iter().copied().collect())
}

/// English -> Spanish. Keep `{}` placeholders in the same order.
const SPANISH: &[(&str, &str)] = &[
    // Radial menu
    ("Similar\nvalues", "Valores\nsimilares"),
    ("Similar\npalette", "Paleta\nsimilar"),
    ("Search\nweb", "Buscar\nen la web"),
    ("Extract\npalette", "Sacar\npaleta"),
    ("Study\nview", "Vista de\nestudio"),
    ("Guide", "Guía"),
    ("Crop", "Recortar"),
    ("Note", "Nota"),
    ("Focus\nview", "Vista de\nenfoque"),
    ("Link", "Enlace"),
    ("Image\nslot", "Hueco de\nimagen"),
    ("Paste", "Pegar"),
    ("Fit\nview", "Ver\ntodo"),
    ("Surprise\nme", "Sorpréndeme"),
    ("Help", "Ayuda"),
    // Messages on the board
    (
        "{} locked item(s) kept · unlock with L",
        "{} elemento(s) bloqueado(s) se quedan · desbloquea con L",
    ),
    ("Select images first", "Selecciona imágenes primero"),
    ("Golden spiral turned", "Espiral áurea girada"),
    ("Value", "Valor"),
    ("Duplicated", "Duplicado"),
    ("Duplicated {} items", "{} elementos duplicados"),
    (
        "Values: whole board in grayscale",
        "Valores: todo el tablero en grises",
    ),
    (
        "Values: whole board in 3 tones",
        "Valores: todo el tablero en 3 tonos",
    ),
    ("Back to color", "De vuelta al color"),
    (
        "Select images to extract colors from",
        "Selecciona imágenes para sacar sus colores",
    ),
    ("Extracting colors…", "Sacando colores…"),
    (
        "Color extraction failed: {}",
        "No se pudieron sacar los colores: {}",
    ),
    ("Crop done", "Recorte hecho"),
    (
        "Select one image to crop",
        "Selecciona una imagen para recortar",
    ),
    (
        "Drag over the image to crop · Enter/Esc when done · Shift+X resets",
        "Arrastra sobre la imagen para recortar · Enter/Esc al terminar · Shift+X lo deshace",
    ),
    ("Crop reset", "Recorte deshecho"),
    ("Untitled", "Sin título"),
    (
        "Name this slot, e.g. Front view",
        "Nombra este hueco, p. ej. Vista frontal",
    ),
    (
        "Add a caption, e.g. Sargent, 1885, rim light",
        "Añade un pie de foto, p. ej. Sargent, 1885, luz de contorno",
    ),
    (
        "That file isn't an image I can read",
        "Ese archivo no es una imagen que pueda leer",
    ),
    (
        "That isn't a picture I can read",
        "Eso no es una imagen que pueda leer",
    ),
    (
        "Clipboard has no image",
        "No hay ninguna imagen en el portapapeles",
    ),
    ("Downloading picture…", "Descargando imagen…"),
    (
        "Couldn't get that picture: {}",
        "No se pudo conseguir esa imagen: {}",
    ),
    // Export
    ("all {} images", "las {} imágenes"),
    ("{} selected image(s)", "{} imagen(es) seleccionada(s)"),
    ("Export PNG", "Exportar PNG"),
    ("Exports {} as one PNG.", "Exporta {} en un solo PNG."),
    (
        "Watermark text (leave empty for none):",
        "Texto de la marca de agua (vacío para ninguna):",
    ),
    ("e.g. © Your Name", "p. ej. © Tu Nombre"),
    ("Position", "Posición"),
    ("Opacity", "Opacidad"),
    ("Exporting…", "Exportando…"),
    ("Export", "Exportar"),
    ("Cancel", "Cancelar"),
    ("Saved to {}", "Se guarda en {}"),
    ("Change…", "Cambiar…"),
    ("Folder for exports", "Carpeta para exportar"),
    ("Reset", "Restablecer"),
    ("Exported {}", "Exportado: {}"),
    ("✓ Exported {}", "✓ Exportado: {}"),
    ("Open folder", "Abrir carpeta"),
    ("Export failed: {}", "No se pudo exportar: {}"),
    ("Image to find", "Imagen por encontrar"),
    // Find more
    (
        "Select an image to find more like it",
        "Selecciona una imagen para encontrar otras parecidas",
    ),
    ("Find more", "Encontrar más"),
    ("Similar values", "Valores similares"),
    ("Similar palette", "Paleta similar"),
    ("Search the web", "Buscar en la web"),
    ("value structure", "estructura de valores"),
    ("colors", "colores"),
    (
        "Images on your other boards ranked by {}. Click one to copy it here.",
        "Imágenes de tus otros tableros ordenadas por {}. Haz clic en una para copiarla aquí.",
    ),
    ("Scanning your boards…", "Revisando tus tableros…"),
    (
        "No images on your other boards yet. Make more boards with Ctrl+O and drop references in; they'll show up here.",
        "Aún no hay imágenes en tus otros tableros. Crea más tableros con Ctrl+O y suelta referencias en ellos; aparecerán aquí.",
    ),
    (
        "Couldn't read this image: {}",
        "No se pudo leer esta imagen: {}",
    ),
    (
        "From {}\nClick to copy onto this board",
        "De {}\nHaz clic para copiarla a este tablero",
    ),
    (
        "Opens an image search in your browser.",
        "Abre una búsqueda de imágenes en tu navegador.",
    ),
    (
        "Subject, e.g. oak tree at dusk",
        "Tema, p. ej. roble al atardecer",
    ),
    ("Any color", "Cualquier color"),
    ("Black & white", "Blanco y negro"),
    ("{} (from this image)", "{} (de esta imagen)"),
    ("Color", "Color"),
    ("Type a subject to search.", "Escribe un tema para buscar."),
    ("Can't read {}", "No se puede leer {}"),
    // Boards window
    ("Boards", "Tableros"),
    ("New board", "Tablero nuevo"),
    (
        "Name, e.g. Character refs",
        "Nombre, p. ej. Refs de personaje",
    ),
    ("Create", "Crear"),
    (
        "Open or create in a folder…",
        "Abrir o crear en una carpeta…",
    ),
    ("Board folder", "Carpeta del tablero"),
    ("Recent", "Recientes"),
    ("No other boards yet", "Aún no hay otros tableros"),
    ("Animations", "Animaciones"),
    (
        "Glides, pops, swing and flicks. Turn off for a still board.",
        "Deslizamientos, rebotes, balanceos y lanzamientos. Desactívalas para un tablero quieto.",
    ),
    ("Mini-map", "Minimapa"),
    (
        "An overview of the whole board in the corner, while part of it is off screen. Click or drag in it to go there.",
        "Una vista de todo el tablero en la esquina cuando parte de él queda fuera de la pantalla. Haz clic o arrastra en ella para ir allí.",
    ),
    ("Close", "Cerrar"),
    ("Zoom out", "Alejar"),
    ("Zoom in", "Acercar"),
    ("Back to 100%", "Volver al 100%"),
    ("Fit everything (F)", "Ver todo (F)"),
    ("Close the help (H)", "Cerrar la ayuda (H)"),
    ("Shortcuts and help (H)", "Atajos y ayuda (H)"),
    ("Language", "Idioma"),
    ("Automatic ({})", "Automático ({})"),
    ("Can't open {}: {}", "No se puede abrir {}: {}"),
    ("Opened {}", "Abierto: {}"),
    ("Save failed: {}", "No se pudo guardar: {}"),
    ("Saved", "Guardado"),
    // Keys
    ("Drawings shown", "Dibujos visibles"),
    ("Drawings hidden", "Dibujos ocultos"),
    (
        "Color picker on: hover an image, click to copy its color",
        "Cuentagotas activado: pasa sobre una imagen y haz clic para copiar el color",
    ),
    ("Color picker off", "Cuentagotas desactivado"),
    ("Always on top: on", "Siempre encima: activado"),
    ("Always on top: off", "Siempre encima: desactivado"),
    ("Opacity {}%", "Opacidad {}%"),
    // Board
    ("Drop to fill “{}”", "Suelta para rellenar «{}»"),
    ("Drop to fill this slot", "Suelta para rellenar este hueco"),
    (
        "Drop images or files here, paste with Ctrl+V, or press N for a note",
        "Suelta imágenes o archivos aquí, pega con Ctrl+V o pulsa N para una nota",
    ),
    ("{} items", "{} elementos"),
    ("opacity {}%", "opacidad {}%"),
    ("on top", "siempre encima"),
    (
        "DRAW: drag anywhere, Esc when done",
        "DIBUJO: arrastra donde quieras, Esc al terminar",
    ),
    (
        "VALUES: whole board in grayscale (Shift+B)",
        "VALORES: todo el tablero en grises (Shift+B)",
    ),
    (
        "VALUES: whole board in 3 tones (Shift+B)",
        "VALORES: todo el tablero en 3 tonos (Shift+B)",
    ),
    (
        "CROP: drag over the image, Enter when done",
        "RECORTE: arrastra sobre la imagen, Enter al terminar",
    ),
    ("{} selected", "{} seleccionado(s)"),
    ("Empty note", "Nota vacía"),
    ("shortcuts", "atajos"),
    // Cards
    (
        "Can't find {}: it was moved or deleted",
        "No se encuentra {}: se movió o se borró",
    ),
    ("Couldn't open it: {}", "No se pudo abrir: {}"),
    ("Opening…", "Abriendo…"),
    ("Opening the PDF…", "Abriendo el PDF…"),
    ("it's password-protected", "tiene contraseña"),
    ("it couldn't be read", "no se pudo leer"),
    ("it has no pages", "no tiene páginas"),
    (
        "Couldn't show the PDF's pages: {}",
        "No se pudieron mostrar las páginas del PDF: {}",
    ),
    (
        "Added the first {} of {} pages from {}",
        "Añadidas las primeras {} de {} páginas de {}",
    ),
    ("Added {} pages from {}", "Añadidas {} páginas de {}"),
    ("Opening the video…", "Abriendo el vídeo…"),
    ("Add a link", "Añadir un enlace"),
    (
        "Paste or type a web address",
        "Pega o escribe una dirección web",
    ),
    ("Add", "Añadir"),
    (
        "Double-click the card to open the page.",
        "Haz doble clic en la tarjeta para abrir la página.",
    ),
    (
        "That doesn't look like a web address",
        "Eso no parece una dirección web",
    ),
    ("Folder", "Carpeta"),
    ("Shortcut", "Acceso directo"),
    ("App", "Aplicación"),
    // Drawing
    (
        "Draw: drag anywhere · Esc or D when done",
        "Dibujar: arrastra donde quieras · Esc o D al terminar",
    ),
    ("Drawing done", "Dibujo terminado"),
    ("Drawings cleared", "Dibujos borrados"),
    ("Clear", "Borrar"),
    (
        "Remove the drawings on the selected images",
        "Quita los dibujos de las imágenes seleccionadas",
    ),
    ("Hide", "Ocultar"),
    ("Show", "Mostrar"),
    (
        "Show or hide all drawings (Shift+D)",
        "Muestra u oculta todos los dibujos (Shift+D)",
    ),
    ("Done", "Listo"),
    ("Esc or D", "Esc o D"),
    ("Pen", "Lápiz"),
    ("Arrow", "Flecha"),
    ("Circle", "Círculo"),
    ("Box", "Caja"),
    // Focus view
    ("No images to focus on", "No hay imágenes que ver"),
    (
        "Add some images first, then press S for a surprise",
        "Añade algunas imágenes primero y luego pulsa S para una sorpresa",
    ),
    ("Surprise! From \u{201c}{}\u{201d}", "¡Sorpresa! De «{}»"),
    ("image {} of {}", "imagen {} de {}"),
    (
        "← → step   S surprise   scroll zoom   drag pan   V C B M R study   Esc back",
        "← → pasar   S sorpresa   rueda zoom   arrastrar mover   V C B M R estudio   Esc volver",
    ),
    // Organizing
    ("Unlocked", "Desbloqueado"),
    ("Locked", "Bloqueado"),
    ("Unpinned", "Desfijado"),
    ("Pinned to the screen", "Fijado a la pantalla"),
    ("Select something to tag", "Selecciona algo para etiquetar"),
    ("Tags · {} selected", "Etiquetas · {} seleccionado(s)"),
    ("No tags yet", "Aún no hay etiquetas"),
    ("Remove from the selection", "Quitar de la selección"),
    (
        "Add a tag and press Enter",
        "Añade una etiqueta y pulsa Enter",
    ),
    ("On this board", "En este tablero"),
    (
        "Search tags, notes and frame titles",
        "Busca etiquetas, notas y títulos de marcos",
    ),
    ("{} found", "{} encontrado(s)"),
    ("Select", "Seleccionar"),
    (
        "Select the matches and zoom to them (Enter)",
        "Selecciona los resultados y acércate a ellos (Enter)",
    ),
    ("Close search (Esc)", "Cerrar búsqueda (Esc)"),
    (
        "Select 3 or more items to space evenly",
        "Selecciona 3 o más elementos para espaciarlos por igual",
    ),
    ("Align", "Alinear"),
    ("Space", "Espaciar"),
    ("Across", "A lo ancho"),
    ("Down", "A lo alto"),
    ("Left", "Izquierda"),
    ("Center", "Centro"),
    ("Right", "Derecha"),
    ("Top", "Arriba"),
    ("Middle", "Medio"),
    ("Bottom", "Abajo"),
    // Slots
    ("Filled “{}”", "Rellenado «{}»"),
    ("Slot filled", "Hueco rellenado"),
    ("Drop an image here", "Suelta una imagen aquí"),
    // Updates
    ("Checking…", "Comprobando…"),
    ("Version {} is available", "La versión {} está disponible"),
    ("You're up to date ({})", "Tienes la última versión ({})"),
    (
        "Core Board {} is the latest version",
        "Core Board {} es la última versión",
    ),
    ("Couldn't check: {}", "No se pudo comprobar: {}"),
    (
        "Couldn't check for updates: {}",
        "No se pudieron buscar actualizaciones: {}",
    ),
    (
        "Update failed: {}. Opening the download page instead.",
        "La actualización falló: {}. Abriendo la página de descarga.",
    ),
    (
        "Core Board {} is available",
        "Core Board {} está disponible",
    ),
    ("(you have {})", "(tienes la {})"),
    ("Downloading the update…", "Descargando la actualización…"),
    ("Update now", "Actualizar ahora"),
    ("Download", "Descargar"),
    (
        "Downloads and installs it, then reopens Core Board. Your boards are saved first.",
        "La descarga y la instala, y vuelve a abrir Core Board. Tus tableros se guardan antes.",
    ),
    ("Opens the download page", "Abre la página de descarga"),
    ("What's new", "Novedades"),
    ("Later", "Más tarde"),
    ("Check for updates", "Buscar actualizaciones"),
    ("Download page", "Página de descarga"),
    (
        "mikibutler.ca/coreboard: every version, for Windows, macOS and Linux",
        "mikibutler.ca/coreboard: todas las versiones, para Windows, macOS y Linux",
    ),
    ("Show the update", "Ver la actualización"),
    (
        "Check for updates when Core Board starts",
        "Buscar actualizaciones al abrir Core Board",
    ),
    (
        "One small request to mikibutler.ca. Nothing about you or your boards is sent.",
        "Una pequeña consulta a mikibutler.ca. No se envía nada sobre ti ni tus tableros.",
    ),
    (
        "This board can't be opened in this version",
        "Este tablero no se puede abrir en esta versión",
    ),
    (
        "It was probably saved by a newer Core Board. Your board is safe: this version won't change or save over it. Update Core Board to open it.",
        "Seguramente se guardó con un Core Board más nuevo. Tu tablero está a salvo: esta versión no lo cambiará ni lo sobrescribirá. Actualiza Core Board para abrirlo.",
    ),
    ("Details: {}", "Detalles: {}"),
    ("Other boards…", "Otros tableros…"),
    // Watch a folder
    ("Can't watch {}: {}", "No se puede vigilar {}: {}"),
    (
        "Watching {} · new images will appear here",
        "Vigilando {} · las imágenes nuevas aparecerán aquí",
    ),
    ("{} images", "{} imágenes"),
    ("Added {} from {}", "Añadido {} de {}"),
    ("Watching: {}", "Vigilando: {}"),
    ("Watch a folder", "Vigilar una carpeta"),
    (
        "New images saved there (screenshots, renders) appear on this board.",
        "Las imágenes nuevas que se guarden allí (capturas, renders) aparecen en este tablero.",
    ),
    ("Choose folder…", "Elegir carpeta…"),
    ("Folder to watch", "Carpeta a vigilar"),
    ("or paste a folder path", "o pega la ruta de una carpeta"),
    ("Watch", "Vigilar"),
    ("Watching {}", "Vigilando {}"),
    ("Can't read it: {}", "No se puede leer: {}"),
    ("Add the {} already there", "Añadir las {} que ya hay"),
    ("Stop watching", "Dejar de vigilar"),
    // Study views and guides
    ("Normal view", "Vista normal"),
    ("Values: 3 tones", "Valores: 3 tonos"),
    ("Values: 5 tones", "Valores: 5 tonos"),
    ("Saturation map", "Mapa de saturación"),
    ("Noise / detail map", "Mapa de ruido / detalle"),
    ("Squint (big shapes)", "Ojos entrecerrados (formas grandes)"),
    ("No guide", "Sin guía"),
    ("Rule of thirds", "Regla de los tercios"),
    ("Phi grid", "Cuadrícula phi"),
    ("Golden spiral", "Espiral áurea"),
    ("Diagonals + reciprocals", "Diagonales + recíprocas"),
    ("Center cross", "Cruz central"),
    // Watermark positions
    ("Top left", "Arriba a la izquierda"),
    ("Top right", "Arriba a la derecha"),
    ("Bottom left", "Abajo a la izquierda"),
    ("Bottom right", "Abajo a la derecha"),
    ("Tiled", "En mosaico"),
    // Shortcuts overlay (H)
    ("Add & move around", "Añadir y moverse"),
    ("Drag & drop / Ctrl+V", "Arrastrar y soltar / Ctrl+V"),
    (
        "add images, or any file as a card",
        "añadir imágenes, o cualquier archivo como tarjeta",
    ),
    ("Ctrl+V a web link", "Ctrl+V con un enlace"),
    (
        "download its picture (or add a link)",
        "descargar su imagen (o añadir el enlace)",
    ),
    ("Ctrl+click empty spot", "Ctrl+clic en un sitio vacío"),
    ("add a link card", "añadir una tarjeta de enlace"),
    ("Double-click a card", "Doble clic en una tarjeta"),
    ("open the file or link", "abrir el archivo o enlace"),
    ("Scroll / pinch", "Rueda / pellizco"),
    ("zoom", "zoom"),
    (
        "Right/middle/Space drag",
        "Arrastrar con der./central/Espacio",
    ),
    ("pan", "mover la vista"),
    ("fit to view / zoom 100%", "ver todo / zoom 100%"),
    ("Drag empty space", "Arrastrar en vacío"),
    ("box select", "seleccionar con un recuadro"),
    ("Shift+click", "Shift+clic"),
    (
        "add to / remove from selection",
        "añadir a / quitar de la selección",
    ),
    ("Corner handle", "Esquina"),
    ("resize", "cambiar tamaño"),
    ("Del", "Supr"),
    ("remove", "borrar"),
    ("undo / redo", "deshacer / rehacer"),
    ("duplicate", "duplicar"),
    (
        "copy as a picture, to paste in any app",
        "copiar como imagen, para pegar en cualquier app",
    ),
    ("Select something to copy", "Selecciona algo para copiar"),
    ("Couldn't copy: {}", "No se pudo copiar: {}"),
    ("no clipboard", "no hay portapapeles"),
    (
        "Copied: paste it in any app",
        "Copiado: pégalo en cualquier app",
    ),
    (
        "Copied {} items as one picture",
        "{} elementos copiados como una imagen",
    ),
    ("Arrange", "Organizar"),
    (
        "grid arrange / same height",
        "ordenar en cuadrícula / misma altura",
    ),
    ("Alt+arrows, Alt+C / M", "Alt+flechas, Alt+C / M"),
    ("align", "alinear"),
    ("space evenly", "espaciar por igual"),
    ("Alt while dragging", "Alt al arrastrar"),
    ("move without snapping", "mover sin imanes"),
    ("lock / pin to screen", "bloquear / fijar a la pantalla"),
    ("frame around selection", "marco alrededor de la selección"),
    ("group / ungroup", "agrupar / desagrupar"),
    ("Ungrouped", "Desagrupado"),
    ("Grouped {} items", "{} elementos agrupados"),
    (
        "Select 2 or more items to group",
        "Selecciona 2 o más elementos para agrupar",
    ),
    ("Images", "Imágenes"),
    ("rotate 90° cw / ccw", "girar 90° horario / antihorario"),
    ("mirror", "espejo"),
    (
        "crop (drag) / reset crop",
        "recortar (arrastrar) / deshacer recorte",
    ),
    ("Double-click image", "Doble clic en imagen"),
    ("caption", "pie de foto"),
    (
        "focus view, ← → to step through",
        "vista de enfoque, ← → para pasar",
    ),
    (
        "surprise me: a random image",
        "sorpréndeme: una imagen al azar",
    ),
    ("Study", "Estudio"),
    (
        "value, saturation, noise, squint",
        "valor, saturación, ruido, entrecerrar",
    ),
    ("black & white", "blanco y negro"),
    ("whole board in values", "todo el tablero en valores"),
    (
        "composition guide / turn spiral",
        "guía de composición / girar espiral",
    ),
    (
        "color picker (HSV + value); click copies it",
        "cuentagotas (HSV + valor); clic para copiar",
    ),
    ("6 / 10 color palette", "paleta de 6 / 10 colores"),
    ("Hold Q", "Mantener Q"),
    ("Hold Z", "Mantener Z"),
    (
        "magnifier (scroll to change its zoom)",
        "lupa (la rueda cambia su aumento)",
    ),
    (
        "radial menu: find similar, web…",
        "menú radial: parecidas, web…",
    ),
    ("Notes & drawing", "Notas y dibujo"),
    ("new note / note color", "nota nueva / color de nota"),
    ("empty image slot", "hueco para imagen"),
    ("Double-click", "Doble clic"),
    (
        "edit a note, frame or slot",
        "editar una nota, marco o hueco",
    ),
    (
        "draw (anywhere) / hide drawings",
        "dibujar (donde sea) / ocultar dibujos",
    ),
    ("Boards & window", "Tableros y ventana"),
    (
        "boards, updates, settings",
        "tableros, actualizaciones, ajustes",
    ),
    ("tags / search", "etiquetas / buscar"),
    (
        "export a PNG, or a PDF contact sheet",
        "exportar un PNG o una hoja de contactos en PDF",
    ),
    ("window opacity", "opacidad de la ventana"),
    ("always on top", "siempre encima"),
    ("show / hide this help", "mostrar / ocultar esta ayuda"),
    // Right-click menu
    ("Focus view", "Vista de enfoque"),
    ("Compare side by side", "Comparar lado a lado"),
    ("No preview yet", "Aún sin vista previa"),
    (
        "Back to normal color vision",
        "Vuelta a la visión normal del color",
    ),
    (
        "Color-blind check: deuteranopia (no green, the most common)",
        "Daltonismo: deuteranopía (sin verde, la más común)",
    ),
    (
        "Color-blind check: protanopia (no red)",
        "Daltonismo: protanopía (sin rojo)",
    ),
    (
        "Color-blind check: tritanopia (no blue, rare)",
        "Daltonismo: tritanopía (sin azul, poco común)",
    ),
    ("Color-blind check", "Comprobar daltonismo"),
    (
        "color-blind check (3 kinds), then back",
        "comprobar daltonismo (3 tipos) y volver",
    ),
    (
        "save a view / go back to it",
        "guardar una vista / volver a ella",
    ),
    (
        "View {} saved: Ctrl+{} comes back here",
        "Vista {} guardada: Ctrl+{} vuelve aquí",
    ),
    ("View {}", "Vista {}"),
    (
        "No view {} yet: Ctrl+Shift+{} saves one",
        "Aún no hay vista {}: Ctrl+Mayús+{} guarda una",
    ),
    (
        "Added {} pictures from “{}”",
        "Añadidas {} imágenes de «{}»",
    ),
    ("Ctrl+Shift+1…9 / Ctrl+1…9", "Ctrl+Mayús+1…9 / Ctrl+1…9"),
    ("Snip from the screen", "Recortar de la pantalla"),
    (
        "snip part of the screen onto the board",
        "recortar parte de la pantalla al tablero",
    ),
    ("Snip added", "Recorte añadido"),
    ("Snip cancelled", "Recorte cancelado"),
    ("Couldn't snip: {}", "No se pudo recortar: {}"),
    (
        "no screenshot tool found (install gnome-screenshot, spectacle or flameshot)",
        "no se encontró ninguna herramienta de captura (instala gnome-screenshot, spectacle o flameshot)",
    ),
    (
        "Opening the video: “Add this frame” puts frames on the board",
        "Abriendo el vídeo: «Añadir este fotograma» lo pone en el tablero",
    ),
    ("{} frame(s) added", "{} fotograma(s) añadido(s)"),
    (
        "Add this frame to the board",
        "Añadir este fotograma al tablero",
    ),
    (
        "Enter grabs · , . step a frame · Space plays",
        "Intro captura · , . fotograma a fotograma · Espacio reproduce",
    ),
    ("Adjust…", "Ajustar…"),
    ("Adjust", "Ajustar"),
    (
        "Select a picture to adjust",
        "Selecciona una imagen para ajustarla",
    ),
    ("{} pictures", "{} imágenes"),
    ("Brightness", "Brillo"),
    ("Contrast", "Contraste"),
    ("Saturation", "Saturación"),
    (
        "The picture file isn't changed. Ctrl+Z undoes.",
        "El archivo de la imagen no cambia. Ctrl+Z lo deshace.",
    ),
    (
        "adjust brightness, contrast, saturation",
        "ajustar brillo, contraste y saturación",
    ),
    ("Report a problem…", "Informar de un problema…"),
    ("Suggest an idea…", "Sugerir una idea…"),
    (
        "Opens a short form on GitHub (needs a free GitHub account)",
        "Abre un formulario corto en GitHub (necesita una cuenta gratuita de GitHub)",
    ),
    (
        "Include perspective lines",
        "Incluir las líneas de perspectiva",
    ),
    ("Contact sheet (PDF)", "Hoja de contactos (PDF)"),
    (
        "The pictures in a neat grid with their captions, ready to print or send.",
        "Las imágenes en una cuadrícula ordenada con sus pies de foto, listas para imprimir o enviar.",
    ),
    ("Per row", "Por fila"),
    ("Paper", "Papel"),
    ("Save PDF…", "Guardar PDF…"),
    (
        "Select some pictures for the contact sheet",
        "Selecciona algunas imágenes para la hoja de contactos",
    ),
    ("Save contact sheet", "Guardar hoja de contactos"),
    (
        "Making the contact sheet…",
        "Haciendo la hoja de contactos…",
    ),
    ("Letter", "Carta"),
    ("{}  ·  page {} of {}", "{}  ·  página {} de {}"),
    ("no pictures to put on it", "no hay imágenes que poner"),
    (
        "Measure: drag across something to use it as the unit (a head, say)",
        "Medir: arrastra sobre algo para usarlo como unidad (una cabeza, por ejemplo)",
    ),
    (
        "Perspective lines removed",
        "Líneas de perspectiva quitadas",
    ),
    (
        "Perspective: click where lines meet to add a vanishing point",
        "Perspectiva: haz clic donde se juntan las líneas para añadir un punto de fuga",
    ),
    (
        "Select one picture, then press J for perspective lines",
        "Selecciona una imagen y pulsa J para las líneas de perspectiva",
    ),
    (
        "Select two or more pictures to sort",
        "Selecciona dos o más imágenes para ordenarlas",
    ),
    (
        "Sorted by color, grays last",
        "Ordenadas por color, los grises al final",
    ),
    ("Sorted from light to dark", "Ordenadas de clara a oscura"),
    (
        "Three points at most: drag one to move it, Backspace removes",
        "Tres puntos como máximo: arrastra uno para moverlo, Retroceso lo quita",
    ),
    (
        "Unit set: now drag across anything to compare",
        "Unidad fijada: ahora arrastra sobre lo que quieras comparar",
    ),
    ("unit", "unidad"),
    (
        "Measuring · drag across the unit (a head, say) · Shift keeps it straight · Esc done",
        "Midiendo · arrastra sobre la unidad (una cabeza, por ejemplo) · Mayús la mantiene recta · Esc terminar",
    ),
    (
        "Measuring · drag to compare · Backspace undo · Shift keeps it straight · Esc done",
        "Midiendo · arrastra para comparar · Retroceso deshacer · Mayús la mantiene recta · Esc terminar",
    ),
    (
        "Perspective · click to add a vanishing point · drag to move · Backspace remove · Esc done",
        "Perspectiva · clic para añadir un punto de fuga · arrastra para mover · Retroceso quitar · Esc terminar",
    ),
    (
        "measure: drag a unit, then compare lengths",
        "medir: arrastra una unidad y compara longitudes",
    ),
    (
        "perspective lines / remove them",
        "líneas de perspectiva / quitarlas",
    ),
    (
        "sort light to dark / by color",
        "ordenar de clara a oscura / por color",
    ),
    ("K", "K"),
    ("J / Shift+J", "J / Mayús+J"),
    ("Alt+L / Alt+R", "Alt+L / Alt+R"),
    (
        "Overlay: [ ] see-through, Shift+drag and Shift+scroll to line them up",
        "Superpuestas: [ ] transparencia, Mayús+arrastrar y Mayús+rueda para alinearlas",
    ),
    ("Side by side", "Lado a lado"),
    (
        "O side by side   [ ] see-through   Shift+drag move   Shift+scroll size   Esc back",
        "O lado a lado   [ ] transparencia   Mayús+arrastrar mover   Mayús+rueda tamaño   Esc volver",
    ),
    (
        "overlay · top picture {}% see-through",
        "superpuestas · imagen de arriba {}% transparente",
    ),
    ("Line up again", "Volver a alinear"),
    ("Earlier versions", "Versiones anteriores"),
    ("As it was on {}", "Como estaba el {}"),
    ("Restore", "Restaurar"),
    (
        "Puts the board back the way it was at the end of that day. Ctrl+Z undoes it.",
        "Deja el tablero como estaba al final de ese día. Ctrl+Z lo deshace.",
    ),
    (
        "Back to how it was on {}. Ctrl+Z undoes it.",
        "Vuelve a estar como el {}. Ctrl+Z lo deshace.",
    ),
    ("That backup couldn't be read", "No se pudo leer esa copia"),
    ("{} s", "{} s"),
    ("{} min", "{} min"),
    (
        "Add some images first, then start gesture practice",
        "Añade algunas imágenes y luego empieza la práctica de gestos",
    ),
    (
        "Gesture practice: G changes the time, Space pauses",
        "Práctica de gestos: G cambia el tiempo, Espacio pausa",
    ),
    (
        "Gesture practice: {} per picture",
        "Práctica de gestos: {} por imagen",
    ),
    ("Gesture practice off", "Práctica de gestos desactivada"),
    (
        "gesture practice · picture {} · {} each",
        "práctica de gestos · imagen {} · {} cada una",
    ),
    (
        "Space pause   → skip   G change time   Esc stop",
        "Espacio pausa   → saltar   G cambiar tiempo   Esc parar",
    ),
    ("paused", "en pausa"),
    ("Gesture practice", "Práctica de gestos"),
    (
        "gesture practice: timed drawing",
        "práctica de gestos: dibujo cronometrado",
    ),
    ("Save board as a file", "Guardar el tablero como archivo"),
    ("Open a board file", "Abrir un archivo de tablero"),
    (
        "Save this board as a file…",
        "Guardar este tablero como archivo…",
    ),
    ("Open a board file…", "Abrir un archivo de tablero…"),
    ("Starter boards", "Tableros de inicio"),
    ("Physics destruction", "Destrucción física"),
    ("Racing", "Carreras"),
    ("Sections to fill in for props that break: impact, fracture, collisions, debris", "Secciones para rellenar de objetos que se rompen: impacto, fractura, colisiones, escombros"),
    ("Sections to fill in for a race: car, track, lighting, motion, crash", "Secciones para rellenar de una carrera: coche, pista, iluminación, movimiento, choque"),
    ("Couldn't make {}: {}", "No se pudo crear {}: {}"),
    (
        "One file with the whole board and its pictures, to send to someone or keep as a backup",
        "Un solo archivo con todo el tablero y sus imágenes, para enviarlo a alguien o guardarlo como copia",
    ),
    (
        "Saved \u{201c}{}\u{201d} with {} pictures",
        "Guardado «{}» con {} imágenes",
    ),
    (
        "Couldn't save the board file: {}",
        "No se pudo guardar el archivo de tablero: {}",
    ),
    (
        "Couldn't open that board file: {}",
        "No se pudo abrir ese archivo de tablero: {}",
    ),
    (
        "save the board as one file",
        "guardar el tablero en un solo archivo",
    ),
    (
        "this isn't a Core Board file",
        "no es un archivo de Core Board",
    ),
    (
        "it was made by a newer Core Board, or is damaged ({})",
        "se hizo con un Core Board más nuevo o está dañado ({})",
    ),
    ("it's too big", "es demasiado grande"),
    ("2 images + Enter", "2 imágenes + Enter"),
    ("compare them side by side", "compararlas lado a lado"),
    ("comparing 2 images", "comparando 2 imágenes"),
    ("Copied {}", "Copiado {}"),
    (
        "← → change the second   O overlay   scroll zoom both   drag pan both   Esc back",
        "← → cambiar la segunda   O superponer   rueda zoom a ambas   arrastrar mueve ambas   Esc volver",
    ),
    ("Copy", "Copiar"),
    ("Duplicate", "Duplicar"),
    ("Rotate", "Girar"),
    ("Mirror", "Espejo"),
    ("Study view", "Vista de estudio"),
    ("Extract palette", "Sacar la paleta"),
    ("Find similar", "Buscar parecidas"),
    ("Caption", "Pie de foto"),
    ("Open", "Abrir"),
    ("Edit text", "Editar el texto"),
    ("Unlock", "Desbloquear"),
    ("Lock", "Bloquear"),
    ("Unpin from the screen", "Desfijar de la pantalla"),
    ("Pin to the screen", "Fijar a la pantalla"),
    ("Ungroup", "Desagrupar"),
    ("Group", "Agrupar"),
    ("Delete", "Borrar"),
    ("Add a note", "Añadir una nota"),
    ("Add an image slot", "Añadir un hueco de imagen"),
    ("Fit everything", "Ver todo"),
    ("Zoom 100%", "Zoom 100%"),
    ("Surprise me", "Sorpréndeme"),
    ("Boards…", "Tableros…"),
    ("Export PNG or PDF…", "Exportar PNG o PDF…"),
    ("Arrows / Shift+arrows", "Flechas / Shift+flechas"),
    ("nudge 1 / 10 points", "mover 1 / 10 puntos"),
];

/// English -> Catalan, the same texts as [`SPANISH`].
const CATALAN: &[(&str, &str)] = &[
    ("Similar\nvalues", "Valors\nsimilars"),
    ("Similar\npalette", "Paleta\nsimilar"),
    ("Search\nweb", "Cercar\na la web"),
    ("Extract\npalette", "Treure\npaleta"),
    ("Study\nview", "Vista\nd'estudi"),
    ("Guide", "Guia"),
    ("Crop", "Retallar"),
    ("Note", "Nota"),
    ("Focus\nview", "Vista\nd'enfocament"),
    ("Link", "Enllaç"),
    ("Image\nslot", "Espai\nd'imatge"),
    ("Paste", "Enganxar"),
    ("Fit\nview", "Veure-ho\ntot"),
    ("Surprise\nme", "Sorprèn-me"),
    ("Help", "Ajuda"),
    (
        "{} locked item(s) kept · unlock with L",
        "{} element(s) bloquejat(s) es queden · desbloqueja amb L",
    ),
    ("Select images first", "Selecciona imatges primer"),
    ("Golden spiral turned", "Espiral àuria girada"),
    ("Value", "Valor"),
    ("Duplicated", "Duplicat"),
    ("Duplicated {} items", "{} elements duplicats"),
    (
        "Values: whole board in grayscale",
        "Valors: tot el tauler en grisos",
    ),
    (
        "Values: whole board in 3 tones",
        "Valors: tot el tauler en 3 tons",
    ),
    ("Back to color", "Tornem al color"),
    (
        "Select images to extract colors from",
        "Selecciona imatges per treure'n els colors",
    ),
    ("Extracting colors…", "Traient colors…"),
    (
        "Color extraction failed: {}",
        "No s'han pogut treure els colors: {}",
    ),
    ("Crop done", "Retall fet"),
    (
        "Select one image to crop",
        "Selecciona una imatge per retallar",
    ),
    (
        "Drag over the image to crop · Enter/Esc when done · Shift+X resets",
        "Arrossega sobre la imatge per retallar · Enter/Esc en acabar · Shift+X ho desfà",
    ),
    ("Crop reset", "Retall desfet"),
    ("Untitled", "Sense títol"),
    (
        "Name this slot, e.g. Front view",
        "Posa nom a aquest espai, p. ex. Vista frontal",
    ),
    (
        "Add a caption, e.g. Sargent, 1885, rim light",
        "Afegeix un peu de foto, p. ex. Sargent, 1885, llum de contorn",
    ),
    (
        "That file isn't an image I can read",
        "Aquest fitxer no és una imatge que pugui llegir",
    ),
    (
        "That isn't a picture I can read",
        "Això no és una imatge que pugui llegir",
    ),
    (
        "Clipboard has no image",
        "No hi ha cap imatge al porta-retalls",
    ),
    ("Downloading picture…", "Baixant la imatge…"),
    (
        "Couldn't get that picture: {}",
        "No s'ha pogut aconseguir la imatge: {}",
    ),
    ("all {} images", "les {} imatges"),
    ("{} selected image(s)", "{} imatge(s) seleccionada(es)"),
    ("Export PNG", "Exportar PNG"),
    ("Exports {} as one PNG.", "Exporta {} en un sol PNG."),
    (
        "Watermark text (leave empty for none):",
        "Text de la marca d'aigua (buit per a cap):",
    ),
    ("e.g. © Your Name", "p. ex. © El teu nom"),
    ("Position", "Posició"),
    ("Opacity", "Opacitat"),
    ("Exporting…", "Exportant…"),
    ("Export", "Exportar"),
    ("Cancel", "Cancel·lar"),
    ("Saved to {}", "Es desa a {}"),
    ("Change…", "Canviar…"),
    ("Folder for exports", "Carpeta per exportar"),
    ("Reset", "Restablir"),
    ("Exported {}", "Exportat: {}"),
    ("✓ Exported {}", "✓ Exportat: {}"),
    ("Open folder", "Obrir la carpeta"),
    ("Export failed: {}", "No s'ha pogut exportar: {}"),
    ("Image to find", "Imatge per trobar"),
    (
        "Select an image to find more like it",
        "Selecciona una imatge per trobar-ne d'altres de semblants",
    ),
    ("Find more", "Trobar-ne més"),
    ("Similar values", "Valors similars"),
    ("Similar palette", "Paleta similar"),
    ("Search the web", "Cercar a la web"),
    ("value structure", "estructura de valors"),
    ("colors", "colors"),
    (
        "Images on your other boards ranked by {}. Click one to copy it here.",
        "Imatges dels teus altres taulers ordenades per {}. Fes clic en una per copiar-la aquí.",
    ),
    ("Scanning your boards…", "Revisant els teus taulers…"),
    (
        "No images on your other boards yet. Make more boards with Ctrl+O and drop references in; they'll show up here.",
        "Encara no hi ha imatges als teus altres taulers. Crea'n més amb Ctrl+O i deixa-hi anar referències; apareixeran aquí.",
    ),
    (
        "Couldn't read this image: {}",
        "No s'ha pogut llegir aquesta imatge: {}",
    ),
    (
        "From {}\nClick to copy onto this board",
        "De {}\nFes clic per copiar-la en aquest tauler",
    ),
    (
        "Opens an image search in your browser.",
        "Obre una cerca d'imatges al navegador.",
    ),
    (
        "Subject, e.g. oak tree at dusk",
        "Tema, p. ex. roure al capvespre",
    ),
    ("Any color", "Qualsevol color"),
    ("Black & white", "Blanc i negre"),
    ("{} (from this image)", "{} (d'aquesta imatge)"),
    ("Color", "Color"),
    ("Type a subject to search.", "Escriu un tema per cercar."),
    ("Can't read {}", "No es pot llegir {}"),
    ("Boards", "Taulers"),
    ("New board", "Tauler nou"),
    (
        "Name, e.g. Character refs",
        "Nom, p. ex. Refs de personatge",
    ),
    ("Create", "Crear"),
    (
        "Open or create in a folder…",
        "Obrir o crear en una carpeta…",
    ),
    ("Board folder", "Carpeta del tauler"),
    ("Recent", "Recents"),
    ("No other boards yet", "Encara no hi ha altres taulers"),
    ("Animations", "Animacions"),
    (
        "Glides, pops, swing and flicks. Turn off for a still board.",
        "Lliscaments, rebots, balancejos i llançaments. Desactiva-les per tenir un tauler quiet.",
    ),
    ("Mini-map", "Minimapa"),
    (
        "An overview of the whole board in the corner, while part of it is off screen. Click or drag in it to go there.",
        "Una vista de tot el tauler a la cantonada quan una part queda fora de la pantalla. Fes clic o arrossega-hi per anar-hi.",
    ),
    ("Close", "Tancar"),
    ("Zoom out", "Allunyar"),
    ("Zoom in", "Apropar"),
    ("Back to 100%", "Tornar al 100%"),
    ("Fit everything (F)", "Veure-ho tot (F)"),
    ("Close the help (H)", "Tancar l'ajuda (H)"),
    ("Shortcuts and help (H)", "Dreceres i ajuda (H)"),
    ("Language", "Idioma"),
    ("Automatic ({})", "Automàtic ({})"),
    ("Can't open {}: {}", "No es pot obrir {}: {}"),
    ("Opened {}", "Obert: {}"),
    ("Save failed: {}", "No s'ha pogut desar: {}"),
    ("Saved", "Desat"),
    ("Drawings shown", "Dibuixos visibles"),
    ("Drawings hidden", "Dibuixos amagats"),
    (
        "Color picker on: hover an image, click to copy its color",
        "Comptagotes activat: passa per sobre d'una imatge i fes clic per copiar-ne el color",
    ),
    ("Color picker off", "Comptagotes desactivat"),
    ("Always on top: on", "Sempre a sobre: activat"),
    ("Always on top: off", "Sempre a sobre: desactivat"),
    ("Opacity {}%", "Opacitat {}%"),
    ("Drop to fill “{}”", "Deixa anar per omplir «{}»"),
    (
        "Drop to fill this slot",
        "Deixa anar per omplir aquest espai",
    ),
    (
        "Drop images or files here, paste with Ctrl+V, or press N for a note",
        "Deixa anar imatges o fitxers aquí, enganxa amb Ctrl+V o prem N per a una nota",
    ),
    ("{} items", "{} elements"),
    ("opacity {}%", "opacitat {}%"),
    ("on top", "sempre a sobre"),
    (
        "DRAW: drag anywhere, Esc when done",
        "DIBUIX: arrossega on vulguis, Esc en acabar",
    ),
    (
        "VALUES: whole board in grayscale (Shift+B)",
        "VALORS: tot el tauler en grisos (Shift+B)",
    ),
    (
        "VALUES: whole board in 3 tones (Shift+B)",
        "VALORS: tot el tauler en 3 tons (Shift+B)",
    ),
    (
        "CROP: drag over the image, Enter when done",
        "RETALL: arrossega sobre la imatge, Enter en acabar",
    ),
    ("{} selected", "{} seleccionat(s)"),
    ("Empty note", "Nota buida"),
    ("shortcuts", "dreceres"),
    (
        "Can't find {}: it was moved or deleted",
        "No es troba {}: s'ha mogut o esborrat",
    ),
    ("Couldn't open it: {}", "No s'ha pogut obrir: {}"),
    ("Opening…", "Obrint…"),
    ("Opening the PDF…", "Obrint el PDF…"),
    ("it's password-protected", "té contrasenya"),
    ("it couldn't be read", "no s'ha pogut llegir"),
    ("it has no pages", "no té pàgines"),
    (
        "Couldn't show the PDF's pages: {}",
        "No s'han pogut mostrar les pàgines del PDF: {}",
    ),
    (
        "Added the first {} of {} pages from {}",
        "Afegides les primeres {} de {} pàgines de {}",
    ),
    ("Added {} pages from {}", "Afegides {} pàgines de {}"),
    ("Opening the video…", "Obrint el vídeo…"),
    ("Add a link", "Afegir un enllaç"),
    (
        "Paste or type a web address",
        "Enganxa o escriu una adreça web",
    ),
    ("Add", "Afegir"),
    (
        "Double-click the card to open the page.",
        "Fes doble clic a la targeta per obrir la pàgina.",
    ),
    (
        "That doesn't look like a web address",
        "Això no sembla una adreça web",
    ),
    ("Folder", "Carpeta"),
    ("Shortcut", "Drecera"),
    ("App", "Aplicació"),
    (
        "Draw: drag anywhere · Esc or D when done",
        "Dibuixar: arrossega on vulguis · Esc o D en acabar",
    ),
    ("Drawing done", "Dibuix acabat"),
    ("Drawings cleared", "Dibuixos esborrats"),
    ("Clear", "Esborrar"),
    (
        "Remove the drawings on the selected images",
        "Treu els dibuixos de les imatges seleccionades",
    ),
    ("Hide", "Amagar"),
    ("Show", "Mostrar"),
    (
        "Show or hide all drawings (Shift+D)",
        "Mostra o amaga tots els dibuixos (Shift+D)",
    ),
    ("Done", "Fet"),
    ("Esc or D", "Esc o D"),
    ("Pen", "Llapis"),
    ("Arrow", "Fletxa"),
    ("Circle", "Cercle"),
    ("Box", "Caixa"),
    ("No images to focus on", "No hi ha imatges per veure"),
    (
        "Add some images first, then press S for a surprise",
        "Afegeix algunes imatges primer i després prem S per a una sorpresa",
    ),
    ("Surprise! From \u{201c}{}\u{201d}", "Sorpresa! De «{}»"),
    ("image {} of {}", "imatge {} de {}"),
    (
        "← → step   S surprise   scroll zoom   drag pan   V C B M R study   Esc back",
        "← → passar   S sorpresa   roda zoom   arrossegar moure   V C B M R estudi   Esc tornar",
    ),
    ("Unlocked", "Desbloquejat"),
    ("Locked", "Bloquejat"),
    ("Unpinned", "Desfixat"),
    ("Pinned to the screen", "Fixat a la pantalla"),
    (
        "Select something to tag",
        "Selecciona alguna cosa per etiquetar",
    ),
    ("Tags · {} selected", "Etiquetes · {} seleccionat(s)"),
    ("No tags yet", "Encara no hi ha etiquetes"),
    ("Remove from the selection", "Treure de la selecció"),
    (
        "Add a tag and press Enter",
        "Afegeix una etiqueta i prem Enter",
    ),
    ("On this board", "En aquest tauler"),
    (
        "Search tags, notes and frame titles",
        "Cerca etiquetes, notes i títols de marcs",
    ),
    ("{} found", "{} trobat(s)"),
    ("Select", "Seleccionar"),
    (
        "Select the matches and zoom to them (Enter)",
        "Selecciona els resultats i apropa-t'hi (Enter)",
    ),
    ("Close search (Esc)", "Tancar la cerca (Esc)"),
    (
        "Select 3 or more items to space evenly",
        "Selecciona 3 o més elements per espaiar-los igual",
    ),
    ("Align", "Alinear"),
    ("Space", "Espaiar"),
    ("Across", "En amplada"),
    ("Down", "En alçada"),
    ("Left", "Esquerra"),
    ("Center", "Centre"),
    ("Right", "Dreta"),
    ("Top", "Dalt"),
    ("Middle", "Mig"),
    ("Bottom", "Baix"),
    ("Filled “{}”", "Omplert «{}»"),
    ("Slot filled", "Espai omplert"),
    ("Drop an image here", "Deixa anar una imatge aquí"),
    ("Checking…", "Comprovant…"),
    ("Version {} is available", "La versió {} està disponible"),
    ("You're up to date ({})", "Tens l'última versió ({})"),
    (
        "Core Board {} is the latest version",
        "Core Board {} és l'última versió",
    ),
    ("Couldn't check: {}", "No s'ha pogut comprovar: {}"),
    (
        "Couldn't check for updates: {}",
        "No s'han pogut buscar actualitzacions: {}",
    ),
    (
        "Update failed: {}. Opening the download page instead.",
        "L'actualització ha fallat: {}. S'obre la pàgina de baixada.",
    ),
    (
        "Core Board {} is available",
        "Core Board {} està disponible",
    ),
    ("(you have {})", "(tens la {})"),
    ("Downloading the update…", "Baixant l'actualització…"),
    ("Update now", "Actualitzar ara"),
    ("Download", "Baixar"),
    (
        "Downloads and installs it, then reopens Core Board. Your boards are saved first.",
        "La baixa i la instal·la, i torna a obrir Core Board. Els teus taulers es desen abans.",
    ),
    ("Opens the download page", "Obre la pàgina de baixada"),
    ("What's new", "Novetats"),
    ("Later", "Més tard"),
    ("Check for updates", "Buscar actualitzacions"),
    ("Download page", "Pàgina de baixada"),
    (
        "mikibutler.ca/coreboard: every version, for Windows, macOS and Linux",
        "mikibutler.ca/coreboard: totes les versions, per a Windows, macOS i Linux",
    ),
    ("Show the update", "Veure l'actualització"),
    (
        "Check for updates when Core Board starts",
        "Buscar actualitzacions en obrir Core Board",
    ),
    (
        "One small request to mikibutler.ca. Nothing about you or your boards is sent.",
        "Una petita consulta a mikibutler.ca. No s'envia res sobre tu ni els teus taulers.",
    ),
    (
        "This board can't be opened in this version",
        "Aquest tauler no es pot obrir en aquesta versió",
    ),
    (
        "It was probably saved by a newer Core Board. Your board is safe: this version won't change or save over it. Update Core Board to open it.",
        "Segurament es va desar amb un Core Board més nou. El teu tauler està segur: aquesta versió no el canviarà ni el sobreescriurà. Actualitza Core Board per obrir-lo.",
    ),
    ("Details: {}", "Detalls: {}"),
    ("Other boards…", "Altres taulers…"),
    ("Can't watch {}: {}", "No es pot vigilar {}: {}"),
    (
        "Watching {} · new images will appear here",
        "Vigilant {} · les imatges noves apareixeran aquí",
    ),
    ("{} images", "{} imatges"),
    ("Added {} from {}", "Afegit {} de {}"),
    ("Watching: {}", "Vigilant: {}"),
    ("Watch a folder", "Vigilar una carpeta"),
    (
        "New images saved there (screenshots, renders) appear on this board.",
        "Les imatges noves que s'hi desin (captures, renders) apareixen en aquest tauler.",
    ),
    ("Choose folder…", "Triar carpeta…"),
    ("Folder to watch", "Carpeta per vigilar"),
    ("or paste a folder path", "o enganxa el camí d'una carpeta"),
    ("Watch", "Vigilar"),
    ("Watching {}", "Vigilant {}"),
    ("Can't read it: {}", "No es pot llegir: {}"),
    ("Add the {} already there", "Afegir les {} que ja hi ha"),
    ("Stop watching", "Deixar de vigilar"),
    ("Normal view", "Vista normal"),
    ("Values: 3 tones", "Valors: 3 tons"),
    ("Values: 5 tones", "Valors: 5 tons"),
    ("Saturation map", "Mapa de saturació"),
    ("Noise / detail map", "Mapa de soroll / detall"),
    ("Squint (big shapes)", "Ulls aclucats (formes grans)"),
    ("No guide", "Sense guia"),
    ("Rule of thirds", "Regla dels terços"),
    ("Phi grid", "Quadrícula phi"),
    ("Golden spiral", "Espiral àuria"),
    ("Diagonals + reciprocals", "Diagonals + recíproques"),
    ("Center cross", "Creu central"),
    ("Top left", "A dalt a l'esquerra"),
    ("Top right", "A dalt a la dreta"),
    ("Bottom left", "A baix a l'esquerra"),
    ("Bottom right", "A baix a la dreta"),
    ("Tiled", "En mosaic"),
    ("Add & move around", "Afegir i moure's"),
    ("Drag & drop / Ctrl+V", "Arrossegar i deixar anar / Ctrl+V"),
    (
        "add images, or any file as a card",
        "afegir imatges, o qualsevol fitxer com a targeta",
    ),
    ("Ctrl+V a web link", "Ctrl+V amb un enllaç"),
    (
        "download its picture (or add a link)",
        "baixar-ne la imatge (o afegir l'enllaç)",
    ),
    ("Ctrl+click empty spot", "Ctrl+clic en un lloc buit"),
    ("add a link card", "afegir una targeta d'enllaç"),
    ("Double-click a card", "Doble clic en una targeta"),
    ("open the file or link", "obrir el fitxer o l'enllaç"),
    ("Scroll / pinch", "Roda / pessic"),
    ("zoom", "zoom"),
    (
        "Right/middle/Space drag",
        "Arrossegar amb dret/central/Espai",
    ),
    ("pan", "moure la vista"),
    ("fit to view / zoom 100%", "veure-ho tot / zoom 100%"),
    ("Drag empty space", "Arrossegar en buit"),
    ("box select", "seleccionar amb un requadre"),
    ("Shift+click", "Shift+clic"),
    (
        "add to / remove from selection",
        "afegir a / treure de la selecció",
    ),
    ("Corner handle", "Cantonada"),
    ("resize", "canviar la mida"),
    ("Del", "Supr"),
    ("remove", "esborrar"),
    ("undo / redo", "desfer / refer"),
    ("duplicate", "duplicar"),
    (
        "copy as a picture, to paste in any app",
        "copiar com a imatge, per enganxar a qualsevol app",
    ),
    (
        "Select something to copy",
        "Selecciona alguna cosa per copiar",
    ),
    ("Couldn't copy: {}", "No s'ha pogut copiar: {}"),
    ("no clipboard", "no hi ha porta-retalls"),
    (
        "Copied: paste it in any app",
        "Copiat: enganxa-ho a qualsevol app",
    ),
    (
        "Copied {} items as one picture",
        "{} elements copiats com una imatge",
    ),
    ("Arrange", "Organitzar"),
    (
        "grid arrange / same height",
        "ordenar en quadrícula / mateixa alçada",
    ),
    ("Alt+arrows, Alt+C / M", "Alt+fletxes, Alt+C / M"),
    ("align", "alinear"),
    ("space evenly", "espaiar igual"),
    ("Alt while dragging", "Alt en arrossegar"),
    ("move without snapping", "moure sense imants"),
    ("lock / pin to screen", "bloquejar / fixar a la pantalla"),
    ("frame around selection", "marc al voltant de la selecció"),
    ("group / ungroup", "agrupar / desagrupar"),
    ("Ungrouped", "Desagrupat"),
    ("Grouped {} items", "{} elements agrupats"),
    (
        "Select 2 or more items to group",
        "Selecciona 2 o més elements per agrupar",
    ),
    ("Images", "Imatges"),
    ("rotate 90° cw / ccw", "girar 90° horari / antihorari"),
    ("mirror", "mirall"),
    (
        "crop (drag) / reset crop",
        "retallar (arrossegar) / desfer el retall",
    ),
    ("Double-click image", "Doble clic en una imatge"),
    ("caption", "peu de foto"),
    (
        "focus view, ← → to step through",
        "vista d'enfocament, ← → per passar",
    ),
    (
        "surprise me: a random image",
        "sorprèn-me: una imatge a l'atzar",
    ),
    ("Study", "Estudi"),
    (
        "value, saturation, noise, squint",
        "valor, saturació, soroll, aclucar",
    ),
    ("black & white", "blanc i negre"),
    ("whole board in values", "tot el tauler en valors"),
    (
        "composition guide / turn spiral",
        "guia de composició / girar l'espiral",
    ),
    (
        "color picker (HSV + value); click copies it",
        "comptagotes (HSV + valor); clic per copiar",
    ),
    ("6 / 10 color palette", "paleta de 6 / 10 colors"),
    ("Hold Q", "Mantenir Q"),
    ("Hold Z", "Mantenir Z"),
    (
        "magnifier (scroll to change its zoom)",
        "lupa (la roda en canvia l'augment)",
    ),
    (
        "radial menu: find similar, web…",
        "menú radial: semblants, web…",
    ),
    ("Notes & drawing", "Notes i dibuix"),
    ("new note / note color", "nota nova / color de nota"),
    ("empty image slot", "espai per a imatge"),
    ("Double-click", "Doble clic"),
    (
        "edit a note, frame or slot",
        "editar una nota, marc o espai",
    ),
    (
        "draw (anywhere) / hide drawings",
        "dibuixar (on sigui) / amagar dibuixos",
    ),
    ("Boards & window", "Taulers i finestra"),
    (
        "boards, updates, settings",
        "taulers, actualitzacions, ajustos",
    ),
    ("tags / search", "etiquetes / cercar"),
    (
        "export a PNG, or a PDF contact sheet",
        "exportar un PNG o un full de contactes en PDF",
    ),
    ("window opacity", "opacitat de la finestra"),
    ("always on top", "sempre a sobre"),
    ("show / hide this help", "mostrar / amagar aquesta ajuda"),
    // Right-click menu
    ("Focus view", "Vista d'enfocament"),
    ("Compare side by side", "Comparar una al costat de l'altra"),
    ("No preview yet", "Encara sense previsualització"),
    (
        "Back to normal color vision",
        "Tornada a la visió normal del color",
    ),
    (
        "Color-blind check: deuteranopia (no green, the most common)",
        "Daltonisme: deuteranopia (sense verd, la més comuna)",
    ),
    (
        "Color-blind check: protanopia (no red)",
        "Daltonisme: protanopia (sense vermell)",
    ),
    (
        "Color-blind check: tritanopia (no blue, rare)",
        "Daltonisme: tritanopia (sense blau, poc comuna)",
    ),
    ("Color-blind check", "Comprovar daltonisme"),
    (
        "color-blind check (3 kinds), then back",
        "comprovar daltonisme (3 tipus) i tornar",
    ),
    ("save a view / go back to it", "desar una vista / tornar-hi"),
    (
        "View {} saved: Ctrl+{} comes back here",
        "Vista {} desada: Ctrl+{} torna aquí",
    ),
    ("View {}", "Vista {}"),
    (
        "No view {} yet: Ctrl+Shift+{} saves one",
        "Encara no hi ha vista {}: Ctrl+Maj+{} en desa una",
    ),
    ("Added {} pictures from “{}”", "Afegides {} imatges de «{}»"),
    ("Ctrl+Shift+1…9 / Ctrl+1…9", "Ctrl+Maj+1…9 / Ctrl+1…9"),
    ("Snip from the screen", "Retallar de la pantalla"),
    (
        "snip part of the screen onto the board",
        "retallar part de la pantalla al tauler",
    ),
    ("Snip added", "Retall afegit"),
    ("Snip cancelled", "Retall cancel·lat"),
    ("Couldn't snip: {}", "No s'ha pogut retallar: {}"),
    (
        "no screenshot tool found (install gnome-screenshot, spectacle or flameshot)",
        "no s'ha trobat cap eina de captura (instal·la gnome-screenshot, spectacle o flameshot)",
    ),
    (
        "Opening the video: “Add this frame” puts frames on the board",
        "Obrint el vídeo: «Afegir aquest fotograma» el posa al tauler",
    ),
    ("{} frame(s) added", "{} fotograma(es) afegit(s)"),
    (
        "Add this frame to the board",
        "Afegir aquest fotograma al tauler",
    ),
    (
        "Enter grabs · , . step a frame · Space plays",
        "Retorn captura · , . fotograma a fotograma · Espai reprodueix",
    ),
    ("Adjust…", "Ajustar…"),
    ("Adjust", "Ajustar"),
    (
        "Select a picture to adjust",
        "Selecciona una imatge per ajustar-la",
    ),
    ("{} pictures", "{} imatges"),
    ("Brightness", "Brillantor"),
    ("Contrast", "Contrast"),
    ("Saturation", "Saturació"),
    (
        "The picture file isn't changed. Ctrl+Z undoes.",
        "El fitxer de la imatge no canvia. Ctrl+Z ho desfà.",
    ),
    (
        "adjust brightness, contrast, saturation",
        "ajustar brillantor, contrast i saturació",
    ),
    ("Report a problem…", "Informar d'un problema…"),
    ("Suggest an idea…", "Suggerir una idea…"),
    (
        "Opens a short form on GitHub (needs a free GitHub account)",
        "Obre un formulari curt a GitHub (cal un compte gratuït de GitHub)",
    ),
    (
        "Include perspective lines",
        "Incloure les línies de perspectiva",
    ),
    ("Contact sheet (PDF)", "Full de contactes (PDF)"),
    (
        "The pictures in a neat grid with their captions, ready to print or send.",
        "Les imatges en una graella ordenada amb els seus peus de foto, a punt per imprimir o enviar.",
    ),
    ("Per row", "Per fila"),
    ("Paper", "Paper"),
    ("Save PDF…", "Desar PDF…"),
    (
        "Select some pictures for the contact sheet",
        "Selecciona algunes imatges per al full de contactes",
    ),
    ("Save contact sheet", "Desar el full de contactes"),
    ("Making the contact sheet…", "Fent el full de contactes…"),
    ("Letter", "Carta"),
    ("{}  ·  page {} of {}", "{}  ·  pàgina {} de {}"),
    ("no pictures to put on it", "no hi ha imatges per posar-hi"),
    (
        "Measure: drag across something to use it as the unit (a head, say)",
        "Mesurar: arrossega sobre alguna cosa per fer-la servir d'unitat (un cap, per exemple)",
    ),
    ("Perspective lines removed", "Línies de perspectiva tretes"),
    (
        "Perspective: click where lines meet to add a vanishing point",
        "Perspectiva: fes clic on s'ajunten les línies per afegir un punt de fuga",
    ),
    (
        "Select one picture, then press J for perspective lines",
        "Selecciona una imatge i prem J per a les línies de perspectiva",
    ),
    (
        "Select two or more pictures to sort",
        "Selecciona dues o més imatges per ordenar-les",
    ),
    (
        "Sorted by color, grays last",
        "Ordenades per color, els grisos al final",
    ),
    ("Sorted from light to dark", "Ordenades de clara a fosca"),
    (
        "Three points at most: drag one to move it, Backspace removes",
        "Tres punts com a màxim: arrossega'n un per moure'l, Retrocés el treu",
    ),
    (
        "Unit set: now drag across anything to compare",
        "Unitat fixada: ara arrossega sobre el que vulguis comparar",
    ),
    ("unit", "unitat"),
    (
        "Measuring · drag across the unit (a head, say) · Shift keeps it straight · Esc done",
        "Mesurant · arrossega sobre la unitat (un cap, per exemple) · Maj la manté recta · Esc acabar",
    ),
    (
        "Measuring · drag to compare · Backspace undo · Shift keeps it straight · Esc done",
        "Mesurant · arrossega per comparar · Retrocés desfer · Maj la manté recta · Esc acabar",
    ),
    (
        "Perspective · click to add a vanishing point · drag to move · Backspace remove · Esc done",
        "Perspectiva · clic per afegir un punt de fuga · arrossega per moure · Retrocés treure · Esc acabar",
    ),
    (
        "measure: drag a unit, then compare lengths",
        "mesurar: arrossega una unitat i compara llargades",
    ),
    (
        "perspective lines / remove them",
        "línies de perspectiva / treure-les",
    ),
    (
        "sort light to dark / by color",
        "ordenar de clara a fosca / per color",
    ),
    ("K", "K"),
    ("J / Shift+J", "J / Maj+J"),
    ("Alt+L / Alt+R", "Alt+L / Alt+R"),
    (
        "Overlay: [ ] see-through, Shift+drag and Shift+scroll to line them up",
        "Superposades: [ ] transparència, Maj+arrossegar i Maj+roda per alinear-les",
    ),
    ("Side by side", "Una al costat de l'altra"),
    (
        "O side by side   [ ] see-through   Shift+drag move   Shift+scroll size   Esc back",
        "O una al costat de l'altra   [ ] transparència   Maj+arrossegar moure   Maj+roda mida   Esc tornar",
    ),
    (
        "overlay · top picture {}% see-through",
        "superposades · imatge de dalt {}% transparent",
    ),
    ("Line up again", "Tornar a alinear"),
    ("Earlier versions", "Versions anteriors"),
    ("As it was on {}", "Com estava el {}"),
    ("Restore", "Restaurar"),
    (
        "Puts the board back the way it was at the end of that day. Ctrl+Z undoes it.",
        "Deixa el tauler com estava al final d'aquell dia. Ctrl+Z ho desfà.",
    ),
    (
        "Back to how it was on {}. Ctrl+Z undoes it.",
        "Torna a estar com el {}. Ctrl+Z ho desfà.",
    ),
    (
        "That backup couldn't be read",
        "No s'ha pogut llegir aquesta còpia",
    ),
    ("{} s", "{} s"),
    ("{} min", "{} min"),
    (
        "Add some images first, then start gesture practice",
        "Afegeix algunes imatges i després comença la pràctica de gestos",
    ),
    (
        "Gesture practice: G changes the time, Space pauses",
        "Pràctica de gestos: G canvia el temps, Espai pausa",
    ),
    (
        "Gesture practice: {} per picture",
        "Pràctica de gestos: {} per imatge",
    ),
    ("Gesture practice off", "Pràctica de gestos desactivada"),
    (
        "gesture practice · picture {} · {} each",
        "pràctica de gestos · imatge {} · {} cadascuna",
    ),
    (
        "Space pause   → skip   G change time   Esc stop",
        "Espai pausa   → saltar   G canviar temps   Esc aturar",
    ),
    ("paused", "en pausa"),
    ("Gesture practice", "Pràctica de gestos"),
    (
        "gesture practice: timed drawing",
        "pràctica de gestos: dibuix cronometrat",
    ),
    ("Save board as a file", "Desar el tauler com a fitxer"),
    ("Open a board file", "Obrir un fitxer de tauler"),
    (
        "Save this board as a file…",
        "Desar aquest tauler com a fitxer…",
    ),
    ("Open a board file…", "Obrir un fitxer de tauler…"),
    ("Starter boards", "Taulers d'inici"),
    ("Physics destruction", "Destrucció física"),
    ("Racing", "Curses"),
    ("Sections to fill in for props that break: impact, fracture, collisions, debris", "Seccions per omplir d'objectes que es trenquen: impacte, fractura, col·lisions, runa"),
    ("Sections to fill in for a race: car, track, lighting, motion, crash", "Seccions per omplir d'una cursa: cotxe, circuit, llum, moviment, xoc"),
    ("Couldn't make {}: {}", "No s'ha pogut crear {}: {}"),
    (
        "One file with the whole board and its pictures, to send to someone or keep as a backup",
        "Un sol fitxer amb tot el tauler i les seves imatges, per enviar-lo a algú o guardar-lo com a còpia",
    ),
    (
        "Saved \u{201c}{}\u{201d} with {} pictures",
        "Desat «{}» amb {} imatges",
    ),
    (
        "Couldn't save the board file: {}",
        "No s'ha pogut desar el fitxer de tauler: {}",
    ),
    (
        "Couldn't open that board file: {}",
        "No s'ha pogut obrir aquest fitxer de tauler: {}",
    ),
    (
        "save the board as one file",
        "desar el tauler en un sol fitxer",
    ),
    (
        "this isn't a Core Board file",
        "no és un fitxer de Core Board",
    ),
    (
        "it was made by a newer Core Board, or is damaged ({})",
        "s'ha fet amb un Core Board més nou o està malmès ({})",
    ),
    ("it's too big", "és massa gran"),
    ("2 images + Enter", "2 imatges + Enter"),
    (
        "compare them side by side",
        "comparar-les una al costat de l'altra",
    ),
    ("comparing 2 images", "comparant 2 imatges"),
    ("Copied {}", "Copiat {}"),
    (
        "← → change the second   O overlay   scroll zoom both   drag pan both   Esc back",
        "← → canviar la segona   O superposar   roda zoom a totes dues   arrossegar mou totes dues   Esc tornar",
    ),
    ("Copy", "Copiar"),
    ("Duplicate", "Duplicar"),
    ("Rotate", "Girar"),
    ("Mirror", "Mirall"),
    ("Study view", "Vista d'estudi"),
    ("Extract palette", "Treure la paleta"),
    ("Find similar", "Buscar-ne de semblants"),
    ("Caption", "Peu de foto"),
    ("Open", "Obrir"),
    ("Edit text", "Editar el text"),
    ("Unlock", "Desbloquejar"),
    ("Lock", "Bloquejar"),
    ("Unpin from the screen", "Desfixar de la pantalla"),
    ("Pin to the screen", "Fixar a la pantalla"),
    ("Ungroup", "Desagrupar"),
    ("Group", "Agrupar"),
    ("Delete", "Esborrar"),
    ("Add a note", "Afegir una nota"),
    ("Add an image slot", "Afegir un espai d'imatge"),
    ("Fit everything", "Veure-ho tot"),
    ("Zoom 100%", "Zoom 100%"),
    ("Surprise me", "Sorprèn-me"),
    ("Boards…", "Taulers…"),
    ("Export PNG or PDF…", "Exportar PNG o PDF…"),
    ("Arrows / Shift+arrows", "Fletxes / Shift+fletxes"),
    ("nudge 1 / 10 points", "moure 1 / 10 punts"),
];

/// English -> French, the same texts as [`SPANISH`].
const FRENCH: &[(&str, &str)] = &[
    ("Similar\nvalues", "Valeurs\nsemblables"),
    ("Similar\npalette", "Palette\nsemblable"),
    ("Search\nweb", "Recherche\nweb"),
    ("Extract\npalette", "Extraire la\npalette"),
    ("Study\nview", "Vue\nétude"),
    ("Guide", "Guide"),
    ("Crop", "Recadrer"),
    ("Note", "Note"),
    ("Focus\nview", "Vue\nconcentrée"),
    ("Link", "Lien"),
    ("Image\nslot", "Emplacement\nd'image"),
    ("Paste", "Coller"),
    ("Fit\nview", "Ajuster\nà la vue"),
    ("Surprise\nme", "Surprends-\nmoi"),
    ("Help", "Aide"),
    (
        "{} locked item(s) kept · unlock with L",
        "{} élément(s) verrouillé(s) conservé(s) · déverrouiller avec L",
    ),
    ("Select images first", "Sélectionnez d'abord des images"),
    ("Golden spiral turned", "Spirale dorée tournée"),
    ("Value", "Valeur"),
    ("Duplicated", "Dupliqué"),
    ("Duplicated {} items", "{} éléments dupliqués"),
    (
        "Values: whole board in grayscale",
        "Valeurs : tableau entier en niveaux de gris",
    ),
    (
        "Values: whole board in 3 tones",
        "Valeurs : tableau entier en 3 tons",
    ),
    ("Back to color", "Retour à la couleur"),
    (
        "Select images to extract colors from",
        "Sélectionnez les images dont extraire les couleurs",
    ),
    ("Extracting colors…", "Extraction des couleurs…"),
    (
        "Color extraction failed: {}",
        "Échec de l'extraction des couleurs : {}",
    ),
    ("Crop done", "Recadrage terminé"),
    (
        "Select one image to crop",
        "Sélectionnez une image à recadrer",
    ),
    (
        "Drag over the image to crop · Enter/Esc when done · Shift+X resets",
        "Glissez sur l'image pour recadrer · Entrée/Échap pour terminer · Maj+X réinitialise",
    ),
    ("Crop reset", "Recadrage réinitialisé"),
    ("Untitled", "Sans titre"),
    (
        "Name this slot, e.g. Front view",
        "Nommez cet emplacement, p. ex. Vue de face",
    ),
    (
        "Add a caption, e.g. Sargent, 1885, rim light",
        "Ajoutez une légende, p. ex. Sargent, 1885, contre-jour",
    ),
    (
        "That file isn't an image I can read",
        "Ce fichier n'est pas une image que je peux lire",
    ),
    (
        "That isn't a picture I can read",
        "Ce n'est pas une image lisible",
    ),
    (
        "Clipboard has no image",
        "Le presse-papiers ne contient pas d'image",
    ),
    ("Downloading picture…", "Téléchargement de l'image…"),
    (
        "Couldn't get that picture: {}",
        "Impossible d'obtenir cette image : {}",
    ),
    ("all {} images", "toutes les {} images"),
    ("{} selected image(s)", "{} image(s) sélectionnée(s)"),
    ("Export PNG", "Exporter en PNG"),
    ("Exports {} as one PNG.", "Exporte {} en un seul PNG."),
    (
        "Watermark text (leave empty for none):",
        "Texte du filigrane (laisser vide pour aucun) :",
    ),
    ("e.g. © Your Name", "p. ex. © Votre nom"),
    ("Position", "Position"),
    ("Opacity", "Opacité"),
    ("Exporting…", "Exportation…"),
    ("Export", "Exporter"),
    ("Cancel", "Annuler"),
    ("Saved to {}", "Enregistré dans {}"),
    ("Change…", "Modifier…"),
    ("Folder for exports", "Dossier des exports"),
    ("Reset", "Réinitialiser"),
    ("Exported {}", "Exporté {}"),
    ("✓ Exported {}", "✓ Exporté {}"),
    ("Open folder", "Ouvrir le dossier"),
    ("Export failed: {}", "Échec de l'export : {}"),
    ("Image to find", "Image à trouver"),
    (
        "Select an image to find more like it",
        "Sélectionnez une image pour en trouver de semblables",
    ),
    ("Find more", "Plus de résultats"),
    ("Similar values", "Valeurs semblables"),
    ("Similar palette", "Palette semblable"),
    ("Search the web", "Rechercher sur le web"),
    ("value structure", "structure des valeurs"),
    ("colors", "couleurs"),
    (
        "Images on your other boards ranked by {}. Click one to copy it here.",
        "Images de vos autres tableaux, classées par {}. Cliquez sur une pour la copier ici.",
    ),
    ("Scanning your boards…", "Analyse de vos tableaux…"),
    (
        "No images on your other boards yet. Make more boards with Ctrl+O and drop references in; they'll show up here.",
        "Aucune image dans vos autres tableaux pour l'instant. Créez d'autres tableaux avec Ctrl+O et déposez-y des références : elles apparaîtront ici.",
    ),
    (
        "Couldn't read this image: {}",
        "Impossible de lire cette image : {}",
    ),
    (
        "From {}\nClick to copy onto this board",
        "De {}\nCliquez pour copier sur ce tableau",
    ),
    (
        "Opens an image search in your browser.",
        "Ouvre une recherche d'images dans votre navigateur.",
    ),
    (
        "Subject, e.g. oak tree at dusk",
        "Sujet, p. ex. chêne au crépuscule",
    ),
    ("Any color", "Toutes les couleurs"),
    ("Black & white", "Noir et blanc"),
    ("{} (from this image)", "{} (de cette image)"),
    ("Color", "Couleur"),
    (
        "Type a subject to search.",
        "Saisissez un sujet à rechercher.",
    ),
    ("Can't read {}", "Impossible de lire {}"),
    ("Boards", "Tableaux"),
    ("New board", "Nouveau tableau"),
    (
        "Name, e.g. Character refs",
        "Nom, p. ex. Références personnages",
    ),
    ("Create", "Créer"),
    (
        "Open or create in a folder…",
        "Ouvrir ou créer dans un dossier…",
    ),
    ("Board folder", "Dossier du tableau"),
    ("Recent", "Récents"),
    ("No other boards yet", "Aucun autre tableau pour l'instant"),
    ("Animations", "Animations"),
    (
        "Glides, pops, swing and flicks. Turn off for a still board.",
        "Glissements, apparitions, balancements et envolées. Désactivez pour un tableau statique.",
    ),
    ("Mini-map", "Mini-carte"),
    (
        "An overview of the whole board in the corner, while part of it is off screen. Click or drag in it to go there.",
        "Une vue d'ensemble du tableau dans le coin, quand une partie est hors écran. Cliquez ou glissez dedans pour y aller.",
    ),
    ("Close", "Fermer"),
    ("Zoom out", "Zoom arrière"),
    ("Zoom in", "Zoom avant"),
    ("Back to 100%", "Revenir à 100 %"),
    ("Fit everything (F)", "Tout afficher (F)"),
    ("Close the help (H)", "Fermer l'aide (H)"),
    ("Shortcuts and help (H)", "Raccourcis et aide (H)"),
    ("Language", "Langue"),
    ("Automatic ({})", "Automatique ({})"),
    ("Can't open {}: {}", "Impossible d'ouvrir {} : {}"),
    ("Opened {}", "{} ouvert"),
    ("Save failed: {}", "Échec de l'enregistrement : {}"),
    ("Saved", "Enregistré"),
    ("Drawings shown", "Dessins affichés"),
    ("Drawings hidden", "Dessins masqués"),
    (
        "Color picker on: hover an image, click to copy its color",
        "Pipette activée : survolez une image, cliquez pour copier sa couleur",
    ),
    ("Color picker off", "Pipette désactivée"),
    ("Always on top: on", "Toujours au premier plan : activé"),
    ("Always on top: off", "Toujours au premier plan : désactivé"),
    ("Opacity {}%", "Opacité {}%"),
    ("Drop to fill “{}”", "Déposez pour remplir « {} »"),
    (
        "Drop to fill this slot",
        "Déposez pour remplir cet emplacement",
    ),
    (
        "Drop images or files here, paste with Ctrl+V, or press N for a note",
        "Déposez des images ou des fichiers ici, collez avec Ctrl+V ou appuyez sur N pour une note",
    ),
    ("{} items", "{} éléments"),
    ("opacity {}%", "opacité {}%"),
    ("on top", "sur le dessus"),
    (
        "DRAW: drag anywhere, Esc when done",
        "DESSIN : glissez n'importe où, Échap quand c'est fini",
    ),
    (
        "VALUES: whole board in grayscale (Shift+B)",
        "VALEURS : tableau entier en niveaux de gris (Maj+B)",
    ),
    (
        "VALUES: whole board in 3 tones (Shift+B)",
        "VALEURS : tableau entier en 3 tons (Maj+B)",
    ),
    (
        "CROP: drag over the image, Enter when done",
        "GLISSEZ sur l'image, Entrée quand c'est fini",
    ),
    ("{} selected", "{} sélectionné(s)"),
    ("Empty note", "Note vide"),
    ("shortcuts", "raccourcis"),
    (
        "Can't find {}: it was moved or deleted",
        "Impossible de trouver {} : il a été déplacé ou supprimé",
    ),
    ("Couldn't open it: {}", "Impossible de l'ouvrir : {}"),
    ("Opening…", "Ouverture…"),
    ("Opening the PDF…", "Ouverture du PDF…"),
    (
        "it's password-protected",
        "il est protégé par un mot de passe",
    ),
    ("it couldn't be read", "il n'a pas pu être lu"),
    ("it has no pages", "il n'a aucune page"),
    (
        "Couldn't show the PDF's pages: {}",
        "Impossible d'afficher les pages du PDF : {}",
    ),
    (
        "Added the first {} of {} pages from {}",
        "Ajout des {} premières pages sur {} de {}",
    ),
    ("Added {} pages from {}", "{} pages ajoutées depuis {}"),
    ("Opening the video…", "Ouverture de la vidéo…"),
    ("Add a link", "Ajouter un lien"),
    (
        "Paste or type a web address",
        "Collez ou saisissez une adresse web",
    ),
    ("Add", "Ajouter"),
    (
        "Double-click the card to open the page.",
        "Double-cliquez sur la carte pour ouvrir la page.",
    ),
    (
        "That doesn't look like a web address",
        "Cela ne ressemble pas à une adresse web",
    ),
    ("Folder", "Dossier"),
    ("Shortcut", "Raccourci"),
    ("App", "App"),
    (
        "Draw: drag anywhere · Esc or D when done",
        "Dessiner : glissez n'importe où · Échap ou D quand c'est fini",
    ),
    ("Drawing done", "Dessin terminé"),
    ("Drawings cleared", "Dessins effacés"),
    ("Clear", "Effacer"),
    (
        "Remove the drawings on the selected images",
        "Supprimer les dessins des images sélectionnées",
    ),
    ("Hide", "Masquer"),
    ("Show", "Afficher"),
    (
        "Show or hide all drawings (Shift+D)",
        "Afficher ou masquer tous les dessins (Maj+D)",
    ),
    ("Done", "Terminé"),
    ("Esc or D", "Échap ou D"),
    ("Pen", "Crayon"),
    ("Arrow", "Flèche"),
    ("Circle", "Cercle"),
    ("Box", "Carré"),
    (
        "No images to focus on",
        "Aucune image à afficher en plein écran",
    ),
    (
        "Add some images first, then press S for a surprise",
        "Ajoutez d'abord des images, puis appuyez sur S pour une surprise",
    ),
    (
        "Surprise! From \u{201c}{}\u{201d}",
        "Surprise ! Depuis « {} »",
    ),
    ("image {} of {}", "image {} sur {}"),
    (
        "← → step   S surprise   scroll zoom   drag pan   V C B M R study   Esc back",
        "← → suivante   S surprise   molette zoom   glisser déplacer   V C B M R étude   Échap retour",
    ),
    ("Unlocked", "Déverrouillé"),
    ("Locked", "Verrouillé"),
    ("Unpinned", "Désépinglé"),
    ("Pinned to the screen", "Épinglé à l'écran"),
    (
        "Select something to tag",
        "Sélectionnez quelque chose à étiqueter",
    ),
    ("Tags · {} selected", "Étiquettes · {} sélectionné(s)"),
    ("No tags yet", "Aucune étiquette pour l'instant"),
    ("Remove from the selection", "Retirer de la sélection"),
    (
        "Add a tag and press Enter",
        "Ajoutez une étiquette et appuyez sur Entrée",
    ),
    ("On this board", "Sur ce tableau"),
    (
        "Search tags, notes and frame titles",
        "Rechercher dans les étiquettes, notes et titres de cadres",
    ),
    ("{} found", "{} trouvé(s)"),
    ("Select", "Sélectionner"),
    (
        "Select the matches and zoom to them (Enter)",
        "Sélectionner les résultats et zoomer dessus (Entrée)",
    ),
    ("Close search (Esc)", "Fermer la recherche (Échap)"),
    (
        "Select 3 or more items to space evenly",
        "Sélectionnez 3 éléments ou plus pour les répartir",
    ),
    ("Align", "Aligner"),
    ("Space", "Espacer"),
    ("Across", "Horizontalement"),
    ("Down", "Verticalement"),
    ("Left", "Gauche"),
    ("Center", "Centre"),
    ("Right", "Droite"),
    ("Top", "Haut"),
    ("Middle", "Milieu"),
    ("Bottom", "Bas"),
    ("Filled “{}”", "« {} » rempli"),
    ("Slot filled", "Emplacement rempli"),
    ("Drop an image here", "Déposez une image ici"),
    ("Checking…", "Vérification…"),
    ("Version {} is available", "La version {} est disponible"),
    ("You're up to date ({})", "Vous êtes à jour ({})"),
    (
        "Core Board {} is the latest version",
        "Core Board {} est la dernière version",
    ),
    ("Couldn't check: {}", "Impossible de vérifier : {}"),
    (
        "Couldn't check for updates: {}",
        "Impossible de vérifier les mises à jour : {}",
    ),
    (
        "Update failed: {}. Opening the download page instead.",
        "Échec de la mise à jour : {}. Ouverture de la page de téléchargement à la place.",
    ),
    ("Core Board {} is available", "Core Board {} est disponible"),
    ("(you have {})", "(vous avez {})"),
    (
        "Downloading the update…",
        "Téléchargement de la mise à jour…",
    ),
    ("Update now", "Mettre à jour maintenant"),
    ("Download", "Télécharger"),
    (
        "Downloads and installs it, then reopens Core Board. Your boards are saved first.",
        "Télécharge et installe la mise à jour, puis rouvre Core Board. Vos tableaux sont enregistrés avant.",
    ),
    ("Opens the download page", "Ouvre la page de téléchargement"),
    ("What's new", "Nouveautés"),
    ("Later", "Plus tard"),
    ("Check for updates", "Rechercher les mises à jour"),
    ("Download page", "Page de téléchargement"),
    (
        "mikibutler.ca/coreboard: every version, for Windows, macOS and Linux",
        "mikibutler.ca/coreboard : toutes les versions, pour Windows, macOS et Linux",
    ),
    ("Show the update", "Afficher la mise à jour"),
    (
        "Check for updates when Core Board starts",
        "Vérifier les mises à jour au démarrage de Core Board",
    ),
    (
        "One small request to mikibutler.ca. Nothing about you or your boards is sent.",
        "Une petite requête vers mikibutler.ca. Aucune information sur vous ou vos tableaux n'est envoyée.",
    ),
    (
        "This board can't be opened in this version",
        "Ce tableau ne peut pas être ouvert dans cette version",
    ),
    (
        "It was probably saved by a newer Core Board. Your board is safe: this version won't change or save over it. Update Core Board to open it.",
        "Il a probablement été enregistré par une version plus récente de Core Board. Votre tableau est en sécurité : cette version ne le modifiera pas et n'écrasera rien. Mettez à jour Core Board pour l'ouvrir.",
    ),
    ("Details: {}", "Détails : {}"),
    ("Other boards…", "Autres tableaux…"),
    ("Can't watch {}: {}", "Impossible de surveiller {} : {}"),
    (
        "Watching {} · new images will appear here",
        "Surveillance de {} · les nouvelles images apparaîtront ici",
    ),
    ("{} images", "{} images"),
    ("Added {} from {}", "{} ajouté(s) depuis {}"),
    ("Watching: {}", "Surveillance : {}"),
    ("Watch a folder", "Surveiller un dossier"),
    (
        "New images saved there (screenshots, renders) appear on this board.",
        "Les nouvelles images enregistrées ici (captures d'écran, rendus) apparaissent sur ce tableau.",
    ),
    ("Choose folder…", "Choisir le dossier…"),
    ("Folder to watch", "Dossier à surveiller"),
    ("or paste a folder path", "ou collez le chemin d'un dossier"),
    ("Watch", "Surveiller"),
    ("Watching {}", "Surveillance de {}"),
    ("Can't read it: {}", "Impossible de le lire : {}"),
    ("Add the {} already there", "Ajouter les {} déjà présentes"),
    ("Stop watching", "Arrêter la surveillance"),
    ("Normal view", "Affichage normal"),
    ("Values: 3 tones", "Valeurs : 3 tons"),
    ("Values: 5 tones", "Valeurs : 5 tons"),
    ("Saturation map", "Carte de saturation"),
    ("Noise / detail map", "Carte de bruit / détails"),
    (
        "Squint (big shapes)",
        "Plissement des yeux (grandes formes)",
    ),
    ("No guide", "Aucun guide"),
    ("Rule of thirds", "Règle des tiers"),
    ("Phi grid", "Grille phi"),
    ("Golden spiral", "Spirale dorée"),
    ("Diagonals + reciprocals", "Diagonales + réciproques"),
    ("Center cross", "Croix centrale"),
    ("Top left", "En haut à gauche"),
    ("Top right", "En haut à droite"),
    ("Bottom left", "En bas à gauche"),
    ("Bottom right", "En bas à droite"),
    ("Tiled", "En mosaïque"),
    ("Add & move around", "Ajouter et déplacer"),
    ("Drag & drop / Ctrl+V", "Glisser-déposer / Ctrl+V"),
    (
        "add images, or any file as a card",
        "ajouter des images, ou n'importe quel fichier comme carte",
    ),
    ("Ctrl+V a web link", "Ctrl+V un lien web"),
    (
        "download its picture (or add a link)",
        "télécharger son image (ou ajouter un lien)",
    ),
    ("Ctrl+click empty spot", "Ctrl+clic sur un espace vide"),
    ("add a link card", "ajouter une carte de lien"),
    ("Double-click a card", "Double-clic sur une carte"),
    ("open the file or link", "ouvrir le fichier ou le lien"),
    ("Scroll / pinch", "Molette / pincement"),
    ("zoom", "zoom"),
    (
        "Right/middle/Space drag",
        "Glisser avec le bouton droit, le milieu ou Espace",
    ),
    ("pan", "déplacer"),
    ("fit to view / zoom 100%", "ajuster à la vue / zoom 100 %"),
    ("Drag empty space", "Glisser dans un espace vide"),
    ("box select", "sélection par cadre"),
    ("Shift+click", "Maj+clic"),
    (
        "add to / remove from selection",
        "ajouter à la sélection / retirer",
    ),
    ("Corner handle", "Poignée d'angle"),
    ("resize", "redimensionner"),
    ("Del", "Suppr"),
    ("remove", "supprimer"),
    ("undo / redo", "annuler / rétablir"),
    ("duplicate", "dupliquer"),
    (
        "copy as a picture, to paste in any app",
        "copier comme image, à coller dans n'importe quelle appli",
    ),
    (
        "Select something to copy",
        "Sélectionnez quelque chose à copier",
    ),
    ("Couldn't copy: {}", "Impossible de copier : {}"),
    ("no clipboard", "pas de presse-papiers"),
    (
        "Copied: paste it in any app",
        "Copié : collez-le dans n'importe quelle appli",
    ),
    (
        "Copied {} items as one picture",
        "{} éléments copiés comme une seule image",
    ),
    ("Arrange", "Organiser"),
    (
        "grid arrange / same height",
        "organiser en grille / même hauteur",
    ),
    ("Alt+arrows, Alt+C / M", "Alt+flèches, Alt+C / M"),
    ("align", "aligner"),
    ("space evenly", "répartir uniformément"),
    ("Alt while dragging", "Alt pendant le glissement"),
    ("move without snapping", "déplacer sans aimantation"),
    ("lock / pin to screen", "verrouiller / épingler à l'écran"),
    ("frame around selection", "cadre autour de la sélection"),
    ("group / ungroup", "grouper / dégrouper"),
    ("Ungrouped", "Dégroupé"),
    ("Grouped {} items", "{} éléments groupés"),
    (
        "Select 2 or more items to group",
        "Sélectionnez 2 éléments ou plus pour les grouper",
    ),
    ("Images", "Images"),
    (
        "rotate 90° cw / ccw",
        "pivoter de 90° sens horaire / antihoraire",
    ),
    ("mirror", "miroir"),
    (
        "crop (drag) / reset crop",
        "recadrer (glisser) / réinitialiser",
    ),
    ("Double-click image", "Double-clic sur une image"),
    ("caption", "légende"),
    (
        "focus view, ← → to step through",
        "vue concentrée, ← → pour parcourir",
    ),
    (
        "surprise me: a random image",
        "surprise : une image au hasard",
    ),
    ("Study", "Étude"),
    (
        "value, saturation, noise, squint",
        "valeur, saturation, bruit, plissement",
    ),
    ("black & white", "noir et blanc"),
    ("whole board in values", "tableau entier en valeurs"),
    (
        "composition guide / turn spiral",
        "guide de composition / tourner la spirale",
    ),
    (
        "color picker (HSV + value); click copies it",
        "pipette (HSV + valeur) ; clic pour copier",
    ),
    ("6 / 10 color palette", "palette de 6 / 10 couleurs"),
    ("Hold Q", "Maintenir Q"),
    ("Hold Z", "Maintenir Z"),
    (
        "magnifier (scroll to change its zoom)",
        "loupe (molette pour changer le zoom)",
    ),
    (
        "radial menu: find similar, web…",
        "menu radial : similaires, web…",
    ),
    ("Notes & drawing", "Notes et dessin"),
    ("new note / note color", "nouvelle note / couleur de note"),
    ("empty image slot", "emplacement d'image vide"),
    ("Double-click", "Double-clic"),
    (
        "edit a note, frame or slot",
        "modifier une note, un cadre ou un emplacement",
    ),
    (
        "draw (anywhere) / hide drawings",
        "dessiner (partout) / masquer les dessins",
    ),
    ("Boards & window", "Tableaux et fenêtre"),
    (
        "boards, updates, settings",
        "tableaux, mises à jour, réglages",
    ),
    ("tags / search", "étiquettes / recherche"),
    (
        "export a PNG, or a PDF contact sheet",
        "exporter un PNG ou une planche de contacts PDF",
    ),
    ("window opacity", "opacité de la fenêtre"),
    ("always on top", "toujours au premier plan"),
    ("show / hide this help", "afficher / masquer cette aide"),
    ("Focus view", "Vue concentrée"),
    ("Compare side by side", "Comparer côte à côte"),
    ("No preview yet", "Pas encore d'aperçu"),
    (
        "Back to normal color vision",
        "Retour à la vision normale des couleurs",
    ),
    (
        "Color-blind check: deuteranopia (no green, the most common)",
        "Test de daltonisme : deutéranopie (pas de vert, la plus courante)",
    ),
    (
        "Color-blind check: protanopia (no red)",
        "Test de daltonisme : protanopie (pas de rouge)",
    ),
    (
        "Color-blind check: tritanopia (no blue, rare)",
        "Test de daltonisme : tritanopie (pas de bleu, rare)",
    ),
    ("Color-blind check", "Test de daltonisme"),
    (
        "color-blind check (3 kinds), then back",
        "test de daltonisme (3 types), puis retour",
    ),
    (
        "save a view / go back to it",
        "enregistrer une vue / y revenir",
    ),
    (
        "View {} saved: Ctrl+{} comes back here",
        "Vue {} enregistrée : Ctrl+{} revient ici",
    ),
    ("View {}", "Vue {}"),
    (
        "No view {} yet: Ctrl+Shift+{} saves one",
        "Pas encore de vue {} : Ctrl+Maj+{} en enregistre une",
    ),
    (
        "Added {} pictures from “{}”",
        "{} images ajoutées depuis « {} »",
    ),
    ("Ctrl+Shift+1…9 / Ctrl+1…9", "Ctrl+Maj+1…9 / Ctrl+1…9"),
    ("Snip from the screen", "Recadrer depuis l'écran"),
    (
        "snip part of the screen onto the board",
        "capturer une partie de l'écran sur le tableau",
    ),
    ("Snip added", "Recadrage ajouté"),
    ("Snip cancelled", "Recadrage annulé"),
    ("Couldn't snip: {}", "Impossible de recadrer : {}"),
    (
        "no screenshot tool found (install gnome-screenshot, spectacle or flameshot)",
        "aucun outil de capture trouvé (installez gnome-screenshot, spectacle ou flameshot)",
    ),
    (
        "Opening the video: “Add this frame” puts frames on the board",
        "Ouverture de la vidéo : « Ajouter cette image » place des images sur le tableau",
    ),
    ("{} frame(s) added", "{} image(s) ajoutée(s)"),
    (
        "Add this frame to the board",
        "Ajouter cette image au tableau",
    ),
    (
        "Enter grabs · , . step a frame · Space plays",
        "Entrée capture · , . image par image · Espace lit",
    ),
    ("Adjust…", "Ajuster…"),
    ("Adjust", "Ajuster"),
    (
        "Select a picture to adjust",
        "Sélectionnez une image à ajuster",
    ),
    ("{} pictures", "{} images"),
    ("Brightness", "Luminosité"),
    ("Contrast", "Contraste"),
    ("Saturation", "Saturation"),
    (
        "The picture file isn't changed. Ctrl+Z undoes.",
        "Le fichier de l'image n'est pas modifié. Ctrl+Z annule.",
    ),
    (
        "adjust brightness, contrast, saturation",
        "ajuster luminosité, contraste, saturation",
    ),
    ("Report a problem…", "Signaler un problème…"),
    ("Suggest an idea…", "Proposer une idée…"),
    (
        "Opens a short form on GitHub (needs a free GitHub account)",
        "Ouvre un court formulaire sur GitHub (compte GitHub gratuit nécessaire)",
    ),
    (
        "Include perspective lines",
        "Inclure les lignes de perspective",
    ),
    ("Contact sheet (PDF)", "Planche de contacts (PDF)"),
    (
        "The pictures in a neat grid with their captions, ready to print or send.",
        "Les images en grille avec leurs légendes, prêtes à imprimer ou à envoyer.",
    ),
    ("Per row", "Par ligne"),
    ("Paper", "Papier"),
    ("Save PDF…", "Enregistrer le PDF…"),
    (
        "Select some pictures for the contact sheet",
        "Sélectionnez des images pour la planche de contacts",
    ),
    ("Save contact sheet", "Enregistrer la planche de contacts"),
    (
        "Making the contact sheet…",
        "Création de la planche de contacts…",
    ),
    ("Letter", "Lettre"),
    ("{}  ·  page {} of {}", "{}  ·  page {} sur {}"),
    ("no pictures to put on it", "rien à y mettre"),
    (
        "Measure: drag across something to use it as the unit (a head, say)",
        "Mesurer : glissez sur quelque chose pour l'utiliser comme unité (une tête, par exemple)",
    ),
    (
        "Perspective lines removed",
        "Lignes de perspective retirées",
    ),
    (
        "Perspective: click where lines meet to add a vanishing point",
        "Perspective : cliquez où les lignes se rejoignent pour ajouter un point de fuite",
    ),
    (
        "Select one picture, then press J for perspective lines",
        "Sélectionnez une image, puis appuyez sur J pour les lignes de perspective",
    ),
    (
        "Select two or more pictures to sort",
        "Sélectionnez deux images ou plus à trier",
    ),
    (
        "Sorted by color, grays last",
        "Triées par couleur, gris à la fin",
    ),
    ("Sorted from light to dark", "Triées de clair à foncé"),
    (
        "Three points at most: drag one to move it, Backspace removes",
        "Trois points au maximum : glissez-en un pour le déplacer, Retour arrière le supprime",
    ),
    (
        "Unit set: now drag across anything to compare",
        "Unité définie : glissez maintenant sur ce que vous voulez comparer",
    ),
    ("unit", "unité"),
    (
        "Measuring · drag across the unit (a head, say) · Shift keeps it straight · Esc done",
        "Mesure · glissez sur l'unité (une tête, par exemple) · Maj garde la ligne droite · Échap terminer",
    ),
    (
        "Measuring · drag to compare · Backspace undo · Shift keeps it straight · Esc done",
        "Mesure · glissez pour comparer · Retour arrière annuler · Maj garde la ligne droite · Échap terminer",
    ),
    (
        "Perspective · click to add a vanishing point · drag to move · Backspace remove · Esc done",
        "Perspective · cliquez pour ajouter un point de fuite · glissez pour déplacer · Retour arrière supprimer · Échap terminer",
    ),
    (
        "measure: drag a unit, then compare lengths",
        "mesurer : glissez une unité, puis comparez les longueurs",
    ),
    (
        "perspective lines / remove them",
        "lignes de perspective / les retirer",
    ),
    (
        "sort light to dark / by color",
        "trier de clair à foncé / par couleur",
    ),
    ("K", "K"),
    ("J / Shift+J", "J / Maj+J"),
    ("Alt+L / Alt+R", "Alt+L / Alt+R"),
    (
        "Overlay: [ ] see-through, Shift+drag and Shift+scroll to line them up",
        "Superposition : [ ] transparence, Maj+glisser et Maj+molette pour les aligner",
    ),
    ("Side by side", "Côte à côte"),
    (
        "O side by side   [ ] see-through   Shift+drag move   Shift+scroll size   Esc back",
        "O côte à côte   [ ] transparence   Maj+glisser déplacer   Maj+molette taille   Échap retour",
    ),
    (
        "overlay · top picture {}% see-through",
        "superposition · image du dessus {} % transparente",
    ),
    ("Line up again", "Réaligner"),
    ("Earlier versions", "Versions précédentes"),
    ("As it was on {}", "Comme elle était le {}"),
    ("Restore", "Restaurer"),
    (
        "Puts the board back the way it was at the end of that day. Ctrl+Z undoes it.",
        "Remet le tableau tel qu'il était à la fin de ce jour-là. Ctrl+Z annule.",
    ),
    (
        "Back to how it was on {}. Ctrl+Z undoes it.",
        "Retour à l'état du {}. Ctrl+Z annule.",
    ),
    (
        "That backup couldn't be read",
        "Impossible de lire cette sauvegarde",
    ),
    ("{} s", "{} s"),
    ("{} min", "{} min"),
    (
        "Add some images first, then start gesture practice",
        "Ajoutez d'abord des images, puis commencez la pratique du geste",
    ),
    (
        "Gesture practice: G changes the time, Space pauses",
        "Pratique du geste : G change le temps, Espace met en pause",
    ),
    (
        "Gesture practice: {} per picture",
        "Pratique du geste : {} par image",
    ),
    ("Gesture practice off", "Pratique du geste désactivée"),
    (
        "gesture practice · picture {} · {} each",
        "pratique du geste · image {} · {} chacune",
    ),
    (
        "Space pause   → skip   G change time   Esc stop",
        "Espace pause   → passer   G changer le temps   Échap arrêter",
    ),
    ("paused", "en pause"),
    ("Gesture practice", "Pratique du geste"),
    ("gesture practice: timed drawing", "dessin chronométré"),
    (
        "Save board as a file",
        "Enregistrer le tableau sous forme de fichier",
    ),
    ("Open a board file", "Ouvrir un fichier de tableau"),
    (
        "Save this board as a file…",
        "Enregistrer ce tableau sous forme de fichier…",
    ),
    ("Open a board file…", "Ouvrir un fichier de tableau…"),
    ("Starter boards", "Tableaux de départ"),
    ("Physics destruction", "Destruction physique"),
    ("Racing", "Course"),
    ("Sections to fill in for props that break: impact, fracture, collisions, debris", "Sections à remplir pour les accessoires qui se brisent : impact, fracture, collisions, débris"),
    ("Sections to fill in for a race: car, track, lighting, motion, crash", "Sections à remplir pour une course : voiture, piste, lumière, mouvement, accident"),
    ("Couldn't make {}: {}", "Impossible de créer {} : {}"),
    (
        "One file with the whole board and its pictures, to send to someone or keep as a backup",
        "Un seul fichier contenant tout le tableau et ses images, à envoyer à quelqu'un ou garder en sauvegarde",
    ),
    (
        "Saved \u{201c}{}\u{201d} with {} pictures",
        "« {} » enregistré avec {} images",
    ),
    (
        "Couldn't save the board file: {}",
        "Impossible d'enregistrer le fichier de tableau : {}",
    ),
    (
        "Couldn't open that board file: {}",
        "Impossible d'ouvrir ce fichier de tableau : {}",
    ),
    (
        "save the board as one file",
        "enregistrer le tableau sous forme de fichier",
    ),
    (
        "this isn't a Core Board file",
        "ceci n'est pas un fichier Core Board",
    ),
    (
        "it was made by a newer Core Board, or is damaged ({})",
        "il a été créé par une version plus récente de Core Board, ou il est endommagé ({})",
    ),
    ("it's too big", "il est trop volumineux"),
    ("2 images + Enter", "2 images + Entrée"),
    ("compare them side by side", "les comparer côte à côte"),
    ("comparing 2 images", "comparaison de 2 images"),
    ("Copied {}", "Copié {}"),
    (
        "← → change the second   O overlay   scroll zoom both   drag pan both   Esc back",
        "← → changer la seconde   O superposition   molette zoom sur les deux   glisser déplacer les deux   Échap retour",
    ),
    ("Copy", "Copier"),
    ("Duplicate", "Dupliquer"),
    ("Rotate", "Pivoter"),
    ("Mirror", "Miroir"),
    ("Study view", "Vue d'étude"),
    ("Extract palette", "Extraire la palette"),
    ("Find similar", "Trouver des similaires"),
    ("Caption", "Légende"),
    ("Open", "Ouvrir"),
    ("Edit text", "Modifier le texte"),
    ("Unlock", "Déverrouiller"),
    ("Lock", "Verrouiller"),
    ("Unpin from the screen", "Détacher de l'écran"),
    ("Pin to the screen", "Épingler à l'écran"),
    ("Ungroup", "Dégrouper"),
    ("Group", "Grouper"),
    ("Delete", "Supprimer"),
    ("Add a note", "Ajouter une note"),
    ("Add an image slot", "Ajouter un emplacement d'image"),
    ("Fit everything", "Tout afficher"),
    ("Zoom 100%", "Zoom 100 %"),
    ("Surprise me", "Surprends-moi"),
    ("Boards…", "Tableaux…"),
    ("Export PNG or PDF…", "Exporter en PNG ou PDF…"),
    ("Arrows / Shift+arrows", "Flèches / Maj+flèches"),
    ("nudge 1 / 10 points", "déplacer de 1 / 10 points"),
];

/// English -> Brazilian Portuguese, the same texts as [`SPANISH`].
const PORTUGUESE: &[(&str, &str)] = &[
    ("Similar\nvalues", "Valores\nsemelhantes"),
    ("Similar\npalette", "Paleta\nsemelhante"),
    ("Search\nweb", "Pesquisar\nna web"),
    ("Extract\npalette", "Extrair\npaleta"),
    ("Study\nview", "Vista\nde estudo"),
    ("Guide", "Guia"),
    ("Crop", "Cortar"),
    ("Note", "Nota"),
    ("Focus\nview", "Vista\nfocada"),
    ("Link", "Link"),
    ("Image\nslot", "Espaço\nde imagem"),
    ("Paste", "Colar"),
    ("Fit\nview", "Ajustar\nà vista"),
    ("Surprise\nme", "Me\nsurpreenda"),
    ("Help", "Ajuda"),
    (
        "{} locked item(s) kept · unlock with L",
        "{} item(ns) bloqueado(s) mantido(s) · desbloqueie com L",
    ),
    ("Select images first", "Selecione as imagens primeiro"),
    ("Golden spiral turned", "Espiral dourada girada"),
    ("Value", "Valor"),
    ("Duplicated", "Duplicado"),
    ("Duplicated {} items", "{} itens duplicados"),
    (
        "Values: whole board in grayscale",
        "Valores: quadro inteiro em tons de cinza",
    ),
    (
        "Values: whole board in 3 tones",
        "Valores: quadro inteiro em 3 tons",
    ),
    ("Back to color", "De volta à cor"),
    (
        "Select images to extract colors from",
        "Selecione as imagens para extrair as cores",
    ),
    ("Extracting colors…", "Extraindo cores…"),
    ("Color extraction failed: {}", "Falha ao extrair cores: {}"),
    ("Crop done", "Corte concluído"),
    (
        "Select one image to crop",
        "Selecione uma imagem para cortar",
    ),
    (
        "Drag over the image to crop · Enter/Esc when done · Shift+X resets",
        "Arraste sobre a imagem para cortar · Enter/Esc ao terminar · Shift+X redefine",
    ),
    ("Crop reset", "Corte redefinido"),
    ("Untitled", "Sem título"),
    (
        "Name this slot, e.g. Front view",
        "Dê um nome a este espaço, ex.: Vista frontal",
    ),
    (
        "Add a caption, e.g. Sargent, 1885, rim light",
        "Adicione uma legenda, ex.: Sargent, 1885, contraluz",
    ),
    (
        "That file isn't an image I can read",
        "Esse arquivo não é uma imagem que eu consiga ler",
    ),
    (
        "That isn't a picture I can read",
        "Isso não é uma imagem legível",
    ),
    (
        "Clipboard has no image",
        "A área de transferência não tem imagem",
    ),
    ("Downloading picture…", "Baixando imagem…"),
    (
        "Couldn't get that picture: {}",
        "Não foi possível obter a imagem: {}",
    ),
    ("all {} images", "todas as {} imagens"),
    ("{} selected image(s)", "{} imagem(ns) selecionada(s)"),
    ("Export PNG", "Exportar PNG"),
    ("Exports {} as one PNG.", "Exporta {} como um único PNG."),
    (
        "Watermark text (leave empty for none):",
        "Texto da marca d'água (deixe vazio para nenhuma):",
    ),
    ("e.g. © Your Name", "ex.: © Seu nome"),
    ("Position", "Posição"),
    ("Opacity", "Opacidade"),
    ("Exporting…", "Exportando…"),
    ("Export", "Exportar"),
    ("Cancel", "Cancelar"),
    ("Saved to {}", "Salvo em {}"),
    ("Change…", "Alterar…"),
    ("Folder for exports", "Pasta para exportações"),
    ("Reset", "Redefinir"),
    ("Exported {}", "Exportado {}"),
    ("✓ Exported {}", "✓ Exportado {}"),
    ("Open folder", "Abrir pasta"),
    ("Export failed: {}", "Falha na exportação: {}"),
    ("Image to find", "Imagem para encontrar"),
    (
        "Select an image to find more like it",
        "Selecione uma imagem para encontrar parecidas",
    ),
    ("Find more", "Encontrar mais"),
    ("Similar values", "Valores semelhantes"),
    ("Similar palette", "Paleta semelhante"),
    ("Search the web", "Pesquisar na web"),
    ("value structure", "estrutura de valores"),
    ("colors", "cores"),
    (
        "Images on your other boards ranked by {}. Click one to copy it here.",
        "Imagens dos seus outros quadros, ordenadas por {}. Clique em uma para copiá-la aqui.",
    ),
    ("Scanning your boards…", "Analisando seus quadros…"),
    (
        "No images on your other boards yet. Make more boards with Ctrl+O and drop references in; they'll show up here.",
        "Nenhuma imagem nos seus outros quadros ainda. Crie mais quadros com Ctrl+O e solte referências neles; elas aparecerão aqui.",
    ),
    (
        "Couldn't read this image: {}",
        "Não foi possível ler esta imagem: {}",
    ),
    (
        "From {}\nClick to copy onto this board",
        "De {}\nClique para copiar para este quadro",
    ),
    (
        "Opens an image search in your browser.",
        "Abre uma pesquisa de imagens no seu navegador.",
    ),
    (
        "Subject, e.g. oak tree at dusk",
        "Assunto, ex.: carvalho ao entardecer",
    ),
    ("Any color", "Qualquer cor"),
    ("Black & white", "Preto e branco"),
    ("{} (from this image)", "{} (desta imagem)"),
    ("Color", "Cor"),
    (
        "Type a subject to search.",
        "Digite um assunto para pesquisar.",
    ),
    ("Can't read {}", "Não é possível ler {}"),
    ("Boards", "Quadros"),
    ("New board", "Novo quadro"),
    (
        "Name, e.g. Character refs",
        "Nome, ex.: Referências de personagens",
    ),
    ("Create", "Criar"),
    (
        "Open or create in a folder…",
        "Abrir ou criar em uma pasta…",
    ),
    ("Board folder", "Pasta do quadro"),
    ("Recent", "Recentes"),
    ("No other boards yet", "Nenhum outro quadro ainda"),
    ("Animations", "Animações"),
    (
        "Glides, pops, swing and flicks. Turn off for a still board.",
        "Deslizes, surgimentos, balanços e lançamentos. Desative para um quadro estático.",
    ),
    ("Mini-map", "Mini-mapa"),
    (
        "An overview of the whole board in the corner, while part of it is off screen. Click or drag in it to go there.",
        "Uma visão geral do quadro inteiro no canto, quando parte dele está fora da tela. Clique ou arraste nela para ir até lá.",
    ),
    ("Close", "Fechar"),
    ("Zoom out", "Diminuir zoom"),
    ("Zoom in", "Aumentar zoom"),
    ("Back to 100%", "Voltar a 100%"),
    ("Fit everything (F)", "Ver tudo (F)"),
    ("Close the help (H)", "Fechar a ajuda (H)"),
    ("Shortcuts and help (H)", "Atalhos e ajuda (H)"),
    ("Language", "Idioma"),
    ("Automatic ({})", "Automático ({})"),
    ("Can't open {}: {}", "Não é possível abrir {}: {}"),
    ("Opened {}", "{} aberto"),
    ("Save failed: {}", "Falha ao salvar: {}"),
    ("Saved", "Salvo"),
    ("Drawings shown", "Desenhos exibidos"),
    ("Drawings hidden", "Desenhos ocultos"),
    (
        "Color picker on: hover an image, click to copy its color",
        "Conta-gotas ativado: passe sobre uma imagem, clique para copiar a cor",
    ),
    ("Color picker off", "Conta-gotas desativado"),
    ("Always on top: on", "Sempre no topo: ativado"),
    ("Always on top: off", "Sempre no topo: desativado"),
    ("Opacity {}%", "Opacidade {}%"),
    ("Drop to fill “{}”", "Solte para preencher “{}”"),
    ("Drop to fill this slot", "Solte para preencher este espaço"),
    (
        "Drop images or files here, paste with Ctrl+V, or press N for a note",
        "Solte imagens ou arquivos aqui, cole com Ctrl+V ou aperte N para uma nota",
    ),
    ("{} items", "{} itens"),
    ("opacity {}%", "opacidade {}%"),
    ("on top", "no topo"),
    (
        "DRAW: drag anywhere, Esc when done",
        "DESENHO: arraste em qualquer lugar, Esc ao terminar",
    ),
    (
        "VALUES: whole board in grayscale (Shift+B)",
        "VALORES: quadro inteiro em tons de cinza (Shift+B)",
    ),
    (
        "VALUES: whole board in 3 tones (Shift+B)",
        "VALORES: quadro inteiro em 3 tons (Shift+B)",
    ),
    (
        "CROP: drag over the image, Enter when done",
        "ARRASTE sobre a imagem, Enter ao terminar",
    ),
    ("{} selected", "{} selecionado(s)"),
    ("Empty note", "Nota vazia"),
    ("shortcuts", "atalhos"),
    (
        "Can't find {}: it was moved or deleted",
        "Não encontrado: {}. Foi movido ou excluído",
    ),
    ("Couldn't open it: {}", "Não foi possível abri-lo: {}"),
    ("Opening…", "Abrindo…"),
    ("Opening the PDF…", "Abrindo o PDF…"),
    ("it's password-protected", "ele está protegido por senha"),
    ("it couldn't be read", "ele não pôde ser lido"),
    ("it has no pages", "ele não tem páginas"),
    (
        "Couldn't show the PDF's pages: {}",
        "Não foi possível mostrar as páginas do PDF: {}",
    ),
    (
        "Added the first {} of {} pages from {}",
        "Adicionadas as primeiras {} de {} páginas de {}",
    ),
    ("Added {} pages from {}", "Adicionadas {} páginas de {}"),
    ("Opening the video…", "Abrindo o vídeo…"),
    ("Add a link", "Adicionar um link"),
    (
        "Paste or type a web address",
        "Cole ou digite um endereço da web",
    ),
    ("Add", "Adicionar"),
    (
        "Double-click the card to open the page.",
        "Clique duas vezes no cartão para abrir a página.",
    ),
    (
        "That doesn't look like a web address",
        "Isso não parece um endereço da web",
    ),
    ("Folder", "Pasta"),
    ("Shortcut", "Atalho"),
    ("App", "App"),
    (
        "Draw: drag anywhere · Esc or D when done",
        "Desenhar: arraste em qualquer lugar · Esc ou D ao terminar",
    ),
    ("Drawing done", "Desenho concluído"),
    ("Drawings cleared", "Desenhos apagados"),
    ("Clear", "Limpar"),
    (
        "Remove the drawings on the selected images",
        "Remover os desenhos das imagens selecionadas",
    ),
    ("Hide", "Ocultar"),
    ("Show", "Mostrar"),
    (
        "Show or hide all drawings (Shift+D)",
        "Mostrar ou ocultar todos os desenhos (Shift+D)",
    ),
    ("Done", "Concluído"),
    ("Esc or D", "Esc ou D"),
    ("Pen", "Lápis"),
    ("Arrow", "Seta"),
    ("Circle", "Círculo"),
    ("Box", "Quadrado"),
    ("No images to focus on", "Nenhuma imagem para focar"),
    (
        "Add some images first, then press S for a surprise",
        "Adicione algumas imagens primeiro e aperte S para uma surpresa",
    ),
    ("Surprise! From \u{201c}{}\u{201d}", "Surpresa! De “{}”"),
    ("image {} of {}", "imagem {} de {}"),
    (
        "← → step   S surprise   scroll zoom   drag pan   V C B M R study   Esc back",
        "← → passar   S surpresa   roda zoom   arrastar mover   V C B M R estudo   Esc voltar",
    ),
    ("Unlocked", "Desbloqueado"),
    ("Locked", "Bloqueado"),
    ("Unpinned", "Desafixado"),
    ("Pinned to the screen", "Fixado na tela"),
    ("Select something to tag", "Selecione algo para marcar"),
    ("Tags · {} selected", "Marcadores · {} selecionado(s)"),
    ("No tags yet", "Nenhum marcador ainda"),
    ("Remove from the selection", "Remover da seleção"),
    (
        "Add a tag and press Enter",
        "Adicione um marcador e aperte Enter",
    ),
    ("On this board", "Neste quadro"),
    (
        "Search tags, notes and frame titles",
        "Pesquisar em marcadores, notas e títulos de quadros",
    ),
    ("{} found", "{} encontrado(s)"),
    ("Select", "Selecionar"),
    (
        "Select the matches and zoom to them (Enter)",
        "Selecionar os resultados e ampliar (Enter)",
    ),
    ("Close search (Esc)", "Fechar a pesquisa (Esc)"),
    (
        "Select 3 or more items to space evenly",
        "Selecione 3 ou mais itens para espaçá-los igualmente",
    ),
    ("Align", "Alinhar"),
    ("Space", "Espaçar"),
    ("Across", "Horizontalmente"),
    ("Down", "Verticalmente"),
    ("Left", "Esquerda"),
    ("Center", "Centro"),
    ("Right", "Direita"),
    ("Top", "Topo"),
    ("Middle", "Meio"),
    ("Bottom", "Base"),
    ("Filled “{}”", "“{}” preenchido"),
    ("Slot filled", "Espaço preenchido"),
    ("Drop an image here", "Solte uma imagem aqui"),
    ("Checking…", "Verificando…"),
    ("Version {} is available", "A versão {} está disponível"),
    (
        "You're up to date ({})",
        "Você está na versão mais recente ({})",
    ),
    (
        "Core Board {} is the latest version",
        "Core Board {} é a versão mais recente",
    ),
    ("Couldn't check: {}", "Não foi possível verificar: {}"),
    (
        "Couldn't check for updates: {}",
        "Não foi possível verificar atualizações: {}",
    ),
    (
        "Update failed: {}. Opening the download page instead.",
        "Falha na atualização: {}. Abrindo a página de download no lugar.",
    ),
    (
        "Core Board {} is available",
        "Core Board {} está disponível",
    ),
    ("(you have {})", "(você tem {})"),
    ("Downloading the update…", "Baixando a atualização…"),
    ("Update now", "Atualizar agora"),
    ("Download", "Baixar"),
    (
        "Downloads and installs it, then reopens Core Board. Your boards are saved first.",
        "Baixa e instala a atualização e reabre o Core Board. Seus quadros são salvos antes.",
    ),
    ("Opens the download page", "Abre a página de download"),
    ("What's new", "Novidades"),
    ("Later", "Mais tarde"),
    ("Check for updates", "Verificar atualizações"),
    ("Download page", "Página de download"),
    (
        "mikibutler.ca/coreboard: every version, for Windows, macOS and Linux",
        "mikibutler.ca/coreboard: todas as versões, para Windows, macOS e Linux",
    ),
    ("Show the update", "Mostrar a atualização"),
    (
        "Check for updates when Core Board starts",
        "Verificar atualizações ao iniciar o Core Board",
    ),
    (
        "One small request to mikibutler.ca. Nothing about you or your boards is sent.",
        "Uma pequena requisição para mikibutler.ca. Nada sobre você ou seus quadros é enviado.",
    ),
    (
        "This board can't be opened in this version",
        "Este quadro não pode ser aberto nesta versão",
    ),
    (
        "It was probably saved by a newer Core Board. Your board is safe: this version won't change or save over it. Update Core Board to open it.",
        "Provavelmente foi salvo por uma versão mais nova do Core Board. Seu quadro está seguro: esta versão não o alterará nem sobrescreverá. Atualize o Core Board para abri-lo.",
    ),
    ("Details: {}", "Detalhes: {}"),
    ("Other boards…", "Outros quadros…"),
    ("Can't watch {}: {}", "Não é possível observar {}: {}"),
    (
        "Watching {} · new images will appear here",
        "Observando {} · novas imagens aparecerão aqui",
    ),
    ("{} images", "{} imagens"),
    ("Added {} from {}", "{} adicionado(s) de {}"),
    ("Watching: {}", "Observando: {}"),
    ("Watch a folder", "Observar uma pasta"),
    (
        "New images saved there (screenshots, renders) appear on this board.",
        "Novas imagens salvas ali (capturas de tela, renders) aparecem neste quadro.",
    ),
    ("Choose folder…", "Escolher pasta…"),
    ("Folder to watch", "Pasta a observar"),
    ("or paste a folder path", "ou cole o caminho de uma pasta"),
    ("Watch", "Observar"),
    ("Watching {}", "Observando {}"),
    ("Can't read it: {}", "Não foi possível ler: {}"),
    (
        "Add the {} already there",
        "Adicionar as {} que já estão lá",
    ),
    ("Stop watching", "Parar de observar"),
    ("Normal view", "Visualização normal"),
    ("Values: 3 tones", "Valores: 3 tons"),
    ("Values: 5 tones", "Valores: 5 tons"),
    ("Saturation map", "Mapa de saturação"),
    ("Noise / detail map", "Mapa de ruído / detalhes"),
    (
        "Squint (big shapes)",
        "Semicerrar os olhos (formas grandes)",
    ),
    ("No guide", "Nenhuma guia"),
    ("Rule of thirds", "Regra dos terços"),
    ("Phi grid", "Grade phi"),
    ("Golden spiral", "Espiral dourada"),
    ("Diagonals + reciprocals", "Diagonais + recíprocas"),
    ("Center cross", "Cruz central"),
    ("Top left", "Superior esquerdo"),
    ("Top right", "Superior direito"),
    ("Bottom left", "Inferior esquerdo"),
    ("Bottom right", "Inferior direito"),
    ("Tiled", "Em mosaico"),
    ("Add & move around", "Adicionar e mover"),
    ("Drag & drop / Ctrl+V", "Arrastar e soltar / Ctrl+V"),
    (
        "add images, or any file as a card",
        "adicionar imagens ou qualquer arquivo como cartão",
    ),
    ("Ctrl+V a web link", "Ctrl+V um link da web"),
    (
        "download its picture (or add a link)",
        "baixar a imagem dele (ou adicionar um link)",
    ),
    ("Ctrl+click empty spot", "Ctrl+clique em um espaço vazio"),
    ("add a link card", "adicionar um cartão de link"),
    ("Double-click a card", "Clique duas vezes em um cartão"),
    ("open the file or link", "abrir o arquivo ou o link"),
    ("Scroll / pinch", "Roda / pinça"),
    ("zoom", "zoom"),
    (
        "Right/middle/Space drag",
        "Arrastar com botão direito, meio ou Espaço",
    ),
    ("pan", "mover"),
    ("fit to view / zoom 100%", "ajustar à vista / zoom 100%"),
    ("Drag empty space", "Arrastar em espaço vazio"),
    ("box select", "seleção por caixa"),
    ("Shift+click", "Shift+clique"),
    (
        "add to / remove from selection",
        "adicionar à seleção / remover",
    ),
    ("Corner handle", "Alça do canto"),
    ("resize", "redimensionar"),
    ("Del", "Del"),
    ("remove", "excluir"),
    ("undo / redo", "desfazer / refazer"),
    ("duplicate", "duplicar"),
    (
        "copy as a picture, to paste in any app",
        "copiar como imagem, para colar em qualquer app",
    ),
    ("Select something to copy", "Selecione algo para copiar"),
    ("Couldn't copy: {}", "Não foi possível copiar: {}"),
    ("no clipboard", "sem área de transferência"),
    (
        "Copied: paste it in any app",
        "Copiado: cole em qualquer app",
    ),
    (
        "Copied {} items as one picture",
        "{} itens copiados como uma única imagem",
    ),
    ("Arrange", "Organizar"),
    (
        "grid arrange / same height",
        "organizar em grade / mesma altura",
    ),
    ("Alt+arrows, Alt+C / M", "Alt+setas, Alt+C / M"),
    ("align", "alinhar"),
    ("space evenly", "espaçar igualmente"),
    ("Alt while dragging", "Alt enquanto arrasta"),
    ("move without snapping", "mover sem encaixar"),
    ("lock / pin to screen", "bloquear / fixar na tela"),
    ("frame around selection", "moldura ao redor da seleção"),
    ("group / ungroup", "agrupar / desagrupar"),
    ("Ungrouped", "Desagrupado"),
    ("Grouped {} items", "{} itens agrupados"),
    (
        "Select 2 or more items to group",
        "Selecione 2 ou mais itens para agrupar",
    ),
    ("Images", "Imagens"),
    ("rotate 90° cw / ccw", "girar 90° horário / anti-horário"),
    ("mirror", "espelhar"),
    ("crop (drag) / reset crop", "cortar (arrastar) / redefinir"),
    ("Double-click image", "Clique duas vezes na imagem"),
    ("caption", "legenda"),
    (
        "focus view, ← → to step through",
        "vista focada, ← → para navegar",
    ),
    (
        "surprise me: a random image",
        "surpresa: uma imagem aleatória",
    ),
    ("Study", "Estudo"),
    (
        "value, saturation, noise, squint",
        "valor, saturação, ruído, semicerrar os olhos",
    ),
    ("black & white", "preto e branco"),
    ("whole board in values", "quadro inteiro em valores"),
    (
        "composition guide / turn spiral",
        "guia de composição / girar a espiral",
    ),
    (
        "color picker (HSV + value); click copies it",
        "conta-gotas (HSV + valor); clique para copiar",
    ),
    ("6 / 10 color palette", "paleta de 6 / 10 cores"),
    ("Hold Q", "Segure Q"),
    ("Hold Z", "Segure Z"),
    (
        "magnifier (scroll to change its zoom)",
        "lupa (roda para mudar o zoom)",
    ),
    (
        "radial menu: find similar, web…",
        "menu radial: semelhantes, web…",
    ),
    ("Notes & drawing", "Notas e desenho"),
    ("new note / note color", "nova nota / cor da nota"),
    ("empty image slot", "espaço de imagem vazio"),
    ("Double-click", "Clique duas vezes"),
    (
        "edit a note, frame or slot",
        "editar uma nota, moldura ou espaço",
    ),
    (
        "draw (anywhere) / hide drawings",
        "desenhar (em qualquer lugar) / ocultar desenhos",
    ),
    ("Boards & window", "Quadros e janela"),
    (
        "boards, updates, settings",
        "quadros, atualizações, configurações",
    ),
    ("tags / search", "marcadores / pesquisa"),
    (
        "export a PNG, or a PDF contact sheet",
        "exportar um PNG ou uma folha de contatos em PDF",
    ),
    ("window opacity", "opacidade da janela"),
    ("always on top", "sempre no topo"),
    ("show / hide this help", "mostrar / ocultar esta ajuda"),
    ("Focus view", "Vista focada"),
    ("Compare side by side", "Comparar lado a lado"),
    ("No preview yet", "Ainda sem prévia"),
    (
        "Back to normal color vision",
        "De volta à visão normal das cores",
    ),
    (
        "Color-blind check: deuteranopia (no green, the most common)",
        "Teste de daltonismo: deuteranopia (sem verde, a mais comum)",
    ),
    (
        "Color-blind check: protanopia (no red)",
        "Teste de daltonismo: protanopia (sem vermelho)",
    ),
    (
        "Color-blind check: tritanopia (no blue, rare)",
        "Teste de daltonismo: tritanopia (sem azul, rara)",
    ),
    ("Color-blind check", "Teste de daltonismo"),
    (
        "color-blind check (3 kinds), then back",
        "teste de daltonismo (3 tipos), depois volta",
    ),
    (
        "save a view / go back to it",
        "salvar uma vista / voltar a ela",
    ),
    (
        "View {} saved: Ctrl+{} comes back here",
        "Vista {} salva: Ctrl+{} volta aqui",
    ),
    ("View {}", "Vista {}"),
    (
        "No view {} yet: Ctrl+Shift+{} saves one",
        "Ainda não há vista {}: Ctrl+Shift+{} salva uma",
    ),
    (
        "Added {} pictures from “{}”",
        "{} imagens adicionadas de “{}”",
    ),
    ("Ctrl+Shift+1…9 / Ctrl+1…9", "Ctrl+Shift+1…9 / Ctrl+1…9"),
    ("Snip from the screen", "Recortar da tela"),
    (
        "snip part of the screen onto the board",
        "capturar parte da tela para o quadro",
    ),
    ("Snip added", "Recorte adicionado"),
    ("Snip cancelled", "Recorte cancelado"),
    ("Couldn't snip: {}", "Não foi possível recortar: {}"),
    (
        "no screenshot tool found (install gnome-screenshot, spectacle or flameshot)",
        "nenhuma ferramenta de captura encontrada (instale gnome-screenshot, spectacle ou flameshot)",
    ),
    (
        "Opening the video: “Add this frame” puts frames on the board",
        "Abrindo o vídeo: “Adicionar este quadro” coloca quadros no quadro",
    ),
    ("{} frame(s) added", "{} quadro(s) adicionado(s)"),
    (
        "Add this frame to the board",
        "Adicionar este quadro ao quadro",
    ),
    (
        "Enter grabs · , . step a frame · Space plays",
        "Enter captura · , . quadro a quadro · Espaço reproduz",
    ),
    ("Adjust…", "Ajustar…"),
    ("Adjust", "Ajustar"),
    (
        "Select a picture to adjust",
        "Selecione uma imagem para ajustar",
    ),
    ("{} pictures", "{} imagens"),
    ("Brightness", "Brilho"),
    ("Contrast", "Contraste"),
    ("Saturation", "Saturação"),
    (
        "The picture file isn't changed. Ctrl+Z undoes.",
        "O arquivo da imagem não é alterado. Ctrl+Z desfaz.",
    ),
    (
        "adjust brightness, contrast, saturation",
        "ajustar brilho, contraste e saturação",
    ),
    ("Report a problem…", "Relatar um problema…"),
    ("Suggest an idea…", "Sugerir uma ideia…"),
    (
        "Opens a short form on GitHub (needs a free GitHub account)",
        "Abre um formulário curto no GitHub (é preciso uma conta gratuita do GitHub)",
    ),
    (
        "Include perspective lines",
        "Incluir as linhas de perspectiva",
    ),
    ("Contact sheet (PDF)", "Folha de contatos (PDF)"),
    (
        "The pictures in a neat grid with their captions, ready to print or send.",
        "As imagens em grade com suas legendas, prontas para imprimir ou enviar.",
    ),
    ("Per row", "Por linha"),
    ("Paper", "Papel"),
    ("Save PDF…", "Salvar PDF…"),
    (
        "Select some pictures for the contact sheet",
        "Selecione algumas imagens para a folha de contatos",
    ),
    ("Save contact sheet", "Salvar a folha de contatos"),
    ("Making the contact sheet…", "Criando a folha de contatos…"),
    ("Letter", "Carta"),
    ("{}  ·  page {} of {}", "{}  ·  página {} de {}"),
    ("no pictures to put on it", "nada para colocar nela"),
    (
        "Measure: drag across something to use it as the unit (a head, say)",
        "Medir: arraste sobre algo para usá-lo como unidade (uma cabeça, por exemplo)",
    ),
    (
        "Perspective lines removed",
        "Linhas de perspectiva removidas",
    ),
    (
        "Perspective: click where lines meet to add a vanishing point",
        "Perspectiva: clique onde as linhas se encontram para adicionar um ponto de fuga",
    ),
    (
        "Select one picture, then press J for perspective lines",
        "Selecione uma imagem e aperte J para as linhas de perspectiva",
    ),
    (
        "Select two or more pictures to sort",
        "Selecione duas ou mais imagens para ordenar",
    ),
    (
        "Sorted by color, grays last",
        "Ordenadas por cor, cinzas por último",
    ),
    ("Sorted from light to dark", "Ordenadas do claro ao escuro"),
    (
        "Three points at most: drag one to move it, Backspace removes",
        "No máximo três pontos: arraste um para movê-lo, Backspace o remove",
    ),
    (
        "Unit set: now drag across anything to compare",
        "Unidade definida: agora arraste sobre o que quiser comparar",
    ),
    ("unit", "unidade"),
    (
        "Measuring · drag across the unit (a head, say) · Shift keeps it straight · Esc done",
        "Medindo · arraste sobre a unidade (uma cabeça, por exemplo) · Shift mantém reto · Esc concluir",
    ),
    (
        "Measuring · drag to compare · Backspace undo · Shift keeps it straight · Esc done",
        "Medindo · arraste para comparar · Backspace desfaz · Shift mantém reto · Esc concluir",
    ),
    (
        "Perspective · click to add a vanishing point · drag to move · Backspace remove · Esc done",
        "Perspectiva · clique para adicionar um ponto de fuga · arraste para mover · Backspace remove · Esc concluir",
    ),
    (
        "measure: drag a unit, then compare lengths",
        "medir: arraste uma unidade e compare os comprimentos",
    ),
    (
        "perspective lines / remove them",
        "linhas de perspectiva / removê-las",
    ),
    (
        "sort light to dark / by color",
        "ordenar do claro ao escuro / por cor",
    ),
    ("K", "K"),
    ("J / Shift+J", "J / Shift+J"),
    ("Alt+L / Alt+R", "Alt+L / Alt+R"),
    (
        "Overlay: [ ] see-through, Shift+drag and Shift+scroll to line them up",
        "Sobreposição: [ ] transparência, Shift+arrastar e Shift+roda para alinhar",
    ),
    ("Side by side", "Lado a lado"),
    (
        "O side by side   [ ] see-through   Shift+drag move   Shift+scroll size   Esc back",
        "O lado a lado   [ ] transparência   Shift+arrastar mover   Shift+roda tamanho   Esc voltar",
    ),
    (
        "overlay · top picture {}% see-through",
        "sobreposição · imagem de cima {}% transparente",
    ),
    ("Line up again", "Alinhar de novo"),
    ("Earlier versions", "Versões anteriores"),
    ("As it was on {}", "Como estava em {}"),
    ("Restore", "Restaurar"),
    (
        "Puts the board back the way it was at the end of that day. Ctrl+Z undoes it.",
        "Devolve o quadro ao estado do fim daquele dia. Ctrl+Z desfaz.",
    ),
    (
        "Back to how it was on {}. Ctrl+Z undoes it.",
        "De volta ao estado de {}. Ctrl+Z desfaz.",
    ),
    (
        "That backup couldn't be read",
        "Não foi possível ler esta cópia",
    ),
    ("{} s", "{} s"),
    ("{} min", "{} min"),
    (
        "Add some images first, then start gesture practice",
        "Adicione algumas imagens primeiro, depois comece a prática de gestos",
    ),
    (
        "Gesture practice: G changes the time, Space pauses",
        "Prática de gestos: G muda o tempo, Espaço pausa",
    ),
    (
        "Gesture practice: {} per picture",
        "Prática de gestos: {} por imagem",
    ),
    ("Gesture practice off", "Prática de gestos desativada"),
    (
        "gesture practice · picture {} · {} each",
        "prática de gestos · imagem {} · {} cada",
    ),
    (
        "Space pause   → skip   G change time   Esc stop",
        "Espaço pausa   → pular   G mudar tempo   Esc parar",
    ),
    ("paused", "pausado"),
    ("Gesture practice", "Prática de gestos"),
    ("gesture practice: timed drawing", "desenho cronometrado"),
    ("Save board as a file", "Salvar o quadro como arquivo"),
    ("Open a board file", "Abrir um arquivo de quadro"),
    (
        "Save this board as a file…",
        "Salvar este quadro como arquivo…",
    ),
    ("Open a board file…", "Abrir um arquivo de quadro…"),
    ("Starter boards", "Quadros iniciais"),
    ("Physics destruction", "Destruição física"),
    ("Racing", "Corrida"),
    ("Sections to fill in for props that break: impact, fracture, collisions, debris", "Seções para preencher de objetos que quebram: impacto, fratura, colisões, detritos"),
    ("Sections to fill in for a race: car, track, lighting, motion, crash", "Seções para preencher de uma corrida: carro, pista, iluminação, movimento, batida"),
    ("Couldn't make {}: {}", "Não foi possível criar {}: {}"),
    (
        "One file with the whole board and its pictures, to send to someone or keep as a backup",
        "Um único arquivo com todo o quadro e suas imagens, para enviar a alguém ou guardar como cópia",
    ),
    (
        "Saved \u{201c}{}\u{201d} with {} pictures",
        "“{}” salvo com {} imagens",
    ),
    (
        "Couldn't save the board file: {}",
        "Não foi possível salvar o arquivo do quadro: {}",
    ),
    (
        "Couldn't open that board file: {}",
        "Não foi possível abrir este arquivo de quadro: {}",
    ),
    ("save the board as one file", "salvar o quadro como arquivo"),
    (
        "this isn't a Core Board file",
        "isto não é um arquivo do Core Board",
    ),
    (
        "it was made by a newer Core Board, or is damaged ({})",
        "foi criado por um Core Board mais novo, ou está danificado ({})",
    ),
    ("it's too big", "ele é grande demais"),
    ("2 images + Enter", "2 imagens + Enter"),
    ("compare them side by side", "compará-las lado a lado"),
    ("comparing 2 images", "comparando 2 imagens"),
    ("Copied {}", "Copiado {}"),
    (
        "← → change the second   O overlay   scroll zoom both   drag pan both   Esc back",
        "← → trocar a segunda   O sobreposição   roda zoom nas duas   arrastar mover as duas   Esc voltar",
    ),
    ("Copy", "Copiar"),
    ("Duplicate", "Duplicar"),
    ("Rotate", "Girar"),
    ("Mirror", "Espelhar"),
    ("Study view", "Vista de estudo"),
    ("Extract palette", "Extrair paleta"),
    ("Find similar", "Encontrar semelhantes"),
    ("Caption", "Legenda"),
    ("Open", "Abrir"),
    ("Edit text", "Editar texto"),
    ("Unlock", "Desbloquear"),
    ("Lock", "Bloquear"),
    ("Unpin from the screen", "Desafixar da tela"),
    ("Pin to the screen", "Fixar na tela"),
    ("Ungroup", "Desagrupar"),
    ("Group", "Agrupar"),
    ("Delete", "Excluir"),
    ("Add a note", "Adicionar uma nota"),
    ("Add an image slot", "Adicionar um espaço de imagem"),
    ("Fit everything", "Ver tudo"),
    ("Zoom 100%", "Zoom 100%"),
    ("Surprise me", "Me surpreenda"),
    ("Boards…", "Quadros…"),
    ("Export PNG or PDF…", "Exportar PNG ou PDF…"),
    ("Arrows / Shift+arrows", "Setas / Shift+setas"),
    ("nudge 1 / 10 points", "mover 1 / 10 pontos"),
];

/// English -> German, the same texts as the Spanish table.
const GERMAN: &[(&str, &str)] = &[
    ("Similar\nvalues", "Ähnliche\nWerte"),
    ("Similar\npalette", "Ähnliche\nPalette"),
    ("Search\nweb", "Im Web\nsuchen"),
    ("Extract\npalette", "Palette\nextrahieren"),
    ("Study\nview", "Studien-\nansicht"),
    ("Guide", "Hilfslinie"),
    ("Crop", "Zuschneiden"),
    ("Note", "Notiz"),
    ("Focus\nview", "Fokus-\nansicht"),
    ("Link", "Link"),
    ("Image\nslot", "Bild-\nplatz"),
    ("Paste", "Einfügen"),
    ("Fit\nview", "An Ansicht\nanpassen"),
    ("Surprise\nme", "Überrasch\nmich"),
    ("Help", "Hilfe"),
    (
        "{} locked item(s) kept · unlock with L",
        "{} gesperrte(s) Element(e) bleibt/bleiben · mit L entsperren",
    ),
    ("Select images first", "Wählen Sie zuerst Bilder aus"),
    ("Golden spiral turned", "Goldene Spirale gedreht"),
    ("Value", "Wert"),
    ("Duplicated", "Dupliziert"),
    ("Duplicated {} items", "{} Elemente dupliziert"),
    (
        "Values: whole board in grayscale",
        "Werte: ganzes Board in Graustufen",
    ),
    (
        "Values: whole board in 3 tones",
        "Werte: ganzes Board in 3 Tönen",
    ),
    ("Back to color", "Zurück zur Farbe"),
    (
        "Select images to extract colors from",
        "Wählen Sie Bilder, aus denen Farben extrahiert werden sollen",
    ),
    ("Extracting colors…", "Farben werden extrahiert…"),
    (
        "Color extraction failed: {}",
        "Farbextraktion fehlgeschlagen: {}",
    ),
    ("Crop done", "Zuschneiden fertig"),
    (
        "Select one image to crop",
        "Wählen Sie ein Bild zum Zuschneiden aus",
    ),
    (
        "Drag over the image to crop · Enter/Esc when done · Shift+X resets",
        "Über das Bild ziehen zum Zuschneiden · Enter/Esc wenn fertig · Umschalt+X setzt zurück",
    ),
    ("Crop reset", "Zuschnitt zurückgesetzt"),
    ("Untitled", "Ohne Titel"),
    (
        "Name this slot, e.g. Front view",
        "Benennen Sie diesen Platz, z. B. Vorderansicht",
    ),
    (
        "Add a caption, e.g. Sargent, 1885, rim light",
        "Bildunterschrift hinzufügen, z. B. Sargent, 1885, Konturlicht",
    ),
    (
        "That file isn't an image I can read",
        "Diese Datei ist kein Bild, das ich lesen kann",
    ),
    (
        "That isn't a picture I can read",
        "Das ist kein Bild, das ich lesen kann",
    ),
    (
        "Clipboard has no image",
        "Die Zwischenablage enthält kein Bild",
    ),
    ("Downloading picture…", "Bild wird heruntergeladen…"),
    (
        "Couldn't get that picture: {}",
        "Dieses Bild konnte nicht geladen werden: {}",
    ),
    ("all {} images", "alle {} Bilder"),
    ("{} selected image(s)", "{} ausgewählte(s) Bild(er)"),
    ("Export PNG", "PNG exportieren"),
    ("Exports {} as one PNG.", "Exportiert {} als ein PNG."),
    (
        "Watermark text (leave empty for none):",
        "Wasserzeichen-Text (leer lassen für keinen):",
    ),
    ("e.g. © Your Name", "z. B. © Ihr Name"),
    ("Position", "Position"),
    ("Opacity", "Deckkraft"),
    ("Exporting…", "Wird exportiert…"),
    ("Export", "Exportieren"),
    ("Cancel", "Abbrechen"),
    ("Saved to {}", "Gespeichert in {}"),
    ("Change…", "Ändern…"),
    ("Folder for exports", "Ordner für Exporte"),
    ("Reset", "Zurücksetzen"),
    ("Exported {}", "{} exportiert"),
    ("✓ Exported {}", "✓ {} exportiert"),
    ("Open folder", "Ordner öffnen"),
    ("Export failed: {}", "Export fehlgeschlagen: {}"),
    ("Image to find", "Zu suchendes Bild"),
    (
        "Select an image to find more like it",
        "Wählen Sie ein Bild aus, um ähnliche zu finden",
    ),
    ("Find more", "Mehr finden"),
    ("Similar values", "Ähnliche Werte"),
    ("Similar palette", "Ähnliche Palette"),
    ("Search the web", "Im Web suchen"),
    ("value structure", "Wertstruktur"),
    ("colors", "Farben"),
    (
        "Images on your other boards ranked by {}. Click one to copy it here.",
        "Bilder auf deinen anderen Boards, sortiert nach {}. Klicke eins an, um es hierher zu kopieren.",
    ),
    ("Scanning your boards…", "Deine Boards werden durchsucht…"),
    (
        "No images on your other boards yet. Make more boards with Ctrl+O and drop references in; they'll show up here.",
        "Noch keine Bilder auf deinen anderen Boards. Lege mit Strg+O weitere Boards an und ziehe Referenzen hinein – sie erscheinen dann hier.",
    ),
    (
        "Couldn't read this image: {}",
        "Dieses Bild konnte nicht gelesen werden: {}",
    ),
    (
        "From {}\nClick to copy onto this board",
        "Von {}\nKlicken, um auf dieses Board zu kopieren",
    ),
    (
        "Opens an image search in your browser.",
        "Öffnet eine Bildsuche in deinem Browser.",
    ),
    (
        "Subject, e.g. oak tree at dusk",
        "Motiv, z. B. Eiche bei Sonnenuntergang",
    ),
    ("Any color", "Beliebige Farbe"),
    ("Black & white", "Schwarz-Weiß"),
    ("{} (from this image)", "{} (aus diesem Bild)"),
    ("Color", "Farbe"),
    (
        "Type a subject to search.",
        "Gib ein Motiv ein, um zu suchen.",
    ),
    ("Can't read {}", "{} kann nicht gelesen werden"),
    ("Boards", "Boards"),
    ("New board", "Neues Board"),
    ("Name, e.g. Character refs", "Name, z. B. Figurenreferenzen"),
    ("Create", "Erstellen"),
    (
        "Open or create in a folder…",
        "Ordner öffnen oder in einem Ordner erstellen…",
    ),
    ("Board folder", "Board-Ordner"),
    ("Recent", "Zuletzt verwendet"),
    ("No other boards yet", "Noch keine anderen Boards"),
    ("Animations", "Animationen"),
    (
        "Glides, pops, swing and flicks. Turn off for a still board.",
        "Gleiten, Aufpoppen, Schwingen und Werfen. Ausschalten für ein ruhiges Board.",
    ),
    ("Mini-map", "Minikarte"),
    (
        "An overview of the whole board in the corner, while part of it is off screen. Click or drag in it to go there.",
        "Eine Übersicht des ganzen Boards in der Ecke, wenn ein Teil außerhalb des Bildschirms liegt. Klicken oder ziehen, um dorthin zu gelangen.",
    ),
    ("Close", "Schließen"),
    ("Zoom out", "Verkleinern"),
    ("Zoom in", "Vergrößern"),
    ("Back to 100%", "Zurück auf 100 %"),
    ("Fit everything (F)", "Alles einpassen (F)"),
    ("Close the help (H)", "Hilfe schließen (H)"),
    ("Shortcuts and help (H)", "Tastenkürzel und Hilfe (H)"),
    ("Language", "Sprache"),
    ("Automatic ({})", "Automatisch ({})"),
    ("Can't open {}: {}", "{} kann nicht geöffnet werden: {}"),
    ("Opened {}", "{} geöffnet"),
    ("Save failed: {}", "Speichern fehlgeschlagen: {}"),
    ("Saved", "Gespeichert"),
    ("Drawings shown", "Zeichnungen angezeigt"),
    ("Drawings hidden", "Zeichnungen ausgeblendet"),
    (
        "Color picker on: hover an image, click to copy its color",
        "Farbpipette an: über ein Bild fahren, klicken, um die Farbe zu kopieren",
    ),
    ("Color picker off", "Farbpipette aus"),
    ("Always on top: on", "Immer im Vordergrund: an"),
    ("Always on top: off", "Immer im Vordergrund: aus"),
    ("Opacity {}%", "Deckkraft {}%"),
    ("Drop to fill “{}”", "Zum Füllen von „{}“ ablegen"),
    (
        "Drop to fill this slot",
        "Zum Füllen dieses Platzes ablegen",
    ),
    (
        "Drop images or files here, paste with Ctrl+V, or press N for a note",
        "Bilder oder Dateien hier ablegen, mit Strg+V einfügen oder N für eine Notiz drücken",
    ),
    ("{} items", "{} Elemente"),
    ("opacity {}%", "Deckkraft {}%"),
    ("on top", "oben"),
    (
        "DRAW: drag anywhere, Esc when done",
        "ZEICHNEN: überall ziehen, Esc wenn fertig",
    ),
    (
        "VALUES: whole board in grayscale (Shift+B)",
        "WERTE: ganzes Board in Graustufen (Umschalt+B)",
    ),
    (
        "VALUES: whole board in 3 tones (Shift+B)",
        "WERTE: ganzes Board in 3 Tönen (Umschalt+B)",
    ),
    (
        "CROP: drag over the image, Enter when done",
        "ZIEHEN über das Bild, Enter wenn fertig",
    ),
    ("{} selected", "{} ausgewählt"),
    ("Empty note", "Leere Notiz"),
    ("shortcuts", "Tastenkürzel"),
    (
        "Can't find {}: it was moved or deleted",
        "{} kann nicht gefunden werden: Es wurde verschoben oder gelöscht",
    ),
    ("Couldn't open it: {}", "Kann nicht geöffnet werden: {}"),
    ("Opening…", "Wird geöffnet…"),
    ("Opening the PDF…", "PDF wird geöffnet…"),
    ("it's password-protected", "ist passwortgeschützt"),
    ("it couldn't be read", "konnte nicht gelesen werden"),
    ("it has no pages", "hat keine Seiten"),
    (
        "Couldn't show the PDF's pages: {}",
        "Die Seiten der PDF können nicht angezeigt werden: {}",
    ),
    (
        "Added the first {} of {} pages from {}",
        "Die ersten {} von {} Seiten aus {} hinzugefügt",
    ),
    ("Added {} pages from {}", "{} Seiten aus {} hinzugefügt"),
    ("Opening the video…", "Video wird geöffnet…"),
    ("Add a link", "Link hinzufügen"),
    (
        "Paste or type a web address",
        "Webadresse einfügen oder eingeben",
    ),
    ("Add", "Hinzufügen"),
    (
        "Double-click the card to open the page.",
        "Doppelklicken Sie auf die Karte, um die Seite zu öffnen.",
    ),
    (
        "That doesn't look like a web address",
        "Das sieht nicht nach einer Webadresse aus",
    ),
    ("Folder", "Ordner"),
    ("Shortcut", "Verknüpfung"),
    ("App", "App"),
    (
        "Draw: drag anywhere · Esc or D when done",
        "Zeichnen: überall ziehen · Esc oder D wenn fertig",
    ),
    ("Drawing done", "Zeichnung fertig"),
    ("Drawings cleared", "Zeichnungen entfernt"),
    ("Clear", "Leeren"),
    (
        "Remove the drawings on the selected images",
        "Zeichnungen auf den ausgewählten Bildern entfernen",
    ),
    ("Hide", "Ausblenden"),
    ("Show", "Anzeigen"),
    (
        "Show or hide all drawings (Shift+D)",
        "Alle Zeichnungen ein-/ausblenden (Umschalt+D)",
    ),
    ("Done", "Fertig"),
    ("Esc or D", "Esc oder D"),
    ("Pen", "Stift"),
    ("Arrow", "Pfeil"),
    ("Circle", "Kreis"),
    ("Box", "Kasten"),
    ("No images to focus on", "Keine Bilder zum Fokussieren"),
    (
        "Add some images first, then press S for a surprise",
        "Füge zuerst einige Bilder hinzu und drücke dann S für eine Überraschung",
    ),
    (
        "Surprise! From \u{201c}{}\u{201d}",
        "Überraschung! Aus „{}“",
    ),
    ("image {} of {}", "Bild {} von {}"),
    (
        "← → step   S surprise   scroll zoom   drag pan   V C B M R study   Esc back",
        "← → weiter   S Überraschung   Mausrad Zoom   Ziehen verschieben   V C B M R Studie   Esc zurück",
    ),
    ("Unlocked", "Entsperrt"),
    ("Locked", "Gesperrt"),
    ("Unpinned", "Nicht mehr angeheftet"),
    ("Pinned to the screen", "Am Bildschirm angeheftet"),
    (
        "Select something to tag",
        "Wählen Sie etwas zum Markieren aus",
    ),
    ("Tags · {} selected", "Markierungen · {} ausgewählt"),
    ("No tags yet", "Noch keine Markierungen"),
    ("Remove from the selection", "Aus der Auswahl entfernen"),
    (
        "Add a tag and press Enter",
        "Markierung hinzufügen und Enter drücken",
    ),
    ("On this board", "Auf diesem Board"),
    (
        "Search tags, notes and frame titles",
        "Markierungen, Notizen und Rahmentitel durchsuchen",
    ),
    ("{} found", "{} gefunden"),
    ("Select", "Auswählen"),
    (
        "Select the matches and zoom to them (Enter)",
        "Treffer auswählen und hineinzoomen (Enter)",
    ),
    ("Close search (Esc)", "Suche schließen (Esc)"),
    (
        "Select 3 or more items to space evenly",
        "Wählen Sie 3 oder mehr Elemente zum gleichmäßigen Verteilen aus",
    ),
    ("Align", "Ausrichten"),
    ("Space", "Abstand"),
    ("Across", "Horizontal"),
    ("Down", "Vertikal"),
    ("Left", "Links"),
    ("Center", "Mitte"),
    ("Right", "Rechts"),
    ("Top", "Oben"),
    ("Middle", "Mitte"),
    ("Bottom", "Unten"),
    ("Filled “{}”", "„{}“ gefüllt"),
    ("Slot filled", "Platz gefüllt"),
    ("Drop an image here", "Bild hier ablegen"),
    ("Checking…", "Wird geprüft…"),
    ("Version {} is available", "Version {} ist verfügbar"),
    (
        "You're up to date ({})",
        "Sie sind auf dem neuesten Stand ({})",
    ),
    (
        "Core Board {} is the latest version",
        "Core Board {} ist die neueste Version",
    ),
    ("Couldn't check: {}", "Prüfung fehlgeschlagen: {}"),
    (
        "Couldn't check for updates: {}",
        "Update-Prüfung fehlgeschlagen: {}",
    ),
    (
        "Update failed: {}. Opening the download page instead.",
        "Update fehlgeschlagen: {}. Stattdessen wird die Download-Seite geöffnet.",
    ),
    ("Core Board {} is available", "Core Board {} ist verfügbar"),
    ("(you have {})", "(Sie haben {})"),
    ("Downloading the update…", "Update wird heruntergeladen…"),
    ("Update now", "Jetzt aktualisieren"),
    ("Download", "Herunterladen"),
    (
        "Downloads and installs it, then reopens Core Board. Your boards are saved first.",
        "Lädt das Update herunter und installiert es, dann wird Core Board neu geöffnet. Ihre Boards werden vorher gespeichert.",
    ),
    ("Opens the download page", "Öffnet die Download-Seite"),
    ("What's new", "Neuigkeiten"),
    ("Later", "Später"),
    ("Check for updates", "Nach Updates suchen"),
    ("Download page", "Download-Seite"),
    (
        "mikibutler.ca/coreboard: every version, for Windows, macOS and Linux",
        "mikibutler.ca/coreboard: alle Versionen für Windows, macOS und Linux",
    ),
    ("Show the update", "Update anzeigen"),
    (
        "Check for updates when Core Board starts",
        "Beim Start von Core Board nach Updates suchen",
    ),
    (
        "One small request to mikibutler.ca. Nothing about you or your boards is sent.",
        "Eine kleine Anfrage an mikibutler.ca. Es werden keine Angaben zu Ihnen oder Ihren Boards gesendet.",
    ),
    (
        "This board can't be opened in this version",
        "Dieses Board kann in dieser Version nicht geöffnet werden",
    ),
    (
        "It was probably saved by a newer Core Board. Your board is safe: this version won't change or save over it. Update Core Board to open it.",
        "Es wurde wahrscheinlich mit einer neueren Core Board-Version gespeichert. Ihr Board ist sicher: Diese Version ändert oder überschreibt es nicht. Aktualisieren Sie Core Board, um es zu öffnen.",
    ),
    ("Details: {}", "Details: {}"),
    ("Other boards…", "Andere Boards…"),
    ("Can't watch {}: {}", "{} kann nicht überwacht werden: {}"),
    (
        "Watching {} · new images will appear here",
        "{} wird überwacht · neue Bilder erscheinen hier",
    ),
    ("{} images", "{} Bilder"),
    ("Added {} from {}", "{} aus {} hinzugefügt"),
    ("Watching: {}", "Überwache: {}"),
    ("Watch a folder", "Ordner überwachen"),
    (
        "New images saved there (screenshots, renders) appear on this board.",
        "Neue Bilder, die dort gespeichert werden (Screenshots, Renderings), erscheinen auf diesem Board.",
    ),
    ("Choose folder…", "Ordner wählen…"),
    ("Folder to watch", "Zu überwachender Ordner"),
    ("or paste a folder path", "oder Ordnerpfad einfügen"),
    ("Watch", "Überwachen"),
    ("Watching {}", "Überwache {}"),
    ("Can't read it: {}", "Kann nicht gelesen werden: {}"),
    (
        "Add the {} already there",
        "{} bereits vorhandene hinzufügen",
    ),
    ("Stop watching", "Überwachung beenden"),
    ("Normal view", "Normale Ansicht"),
    ("Values: 3 tones", "Werte: 3 Töne"),
    ("Values: 5 tones", "Werte: 5 Töne"),
    ("Saturation map", "Sättigungskarte"),
    ("Noise / detail map", "Rausch-/Detailkarte"),
    (
        "Squint (big shapes)",
        "Zusammengekniffene Augen (große Formen)",
    ),
    ("No guide", "Keine Hilfslinie"),
    ("Rule of thirds", "Drittel-Regel"),
    ("Phi grid", "Phi-Gitter"),
    ("Golden spiral", "Goldene Spirale"),
    ("Diagonals + reciprocals", "Diagonalen + Gegendiagonalen"),
    ("Center cross", "Mittelkreuz"),
    ("Top left", "Oben links"),
    ("Top right", "Oben rechts"),
    ("Bottom left", "Unten links"),
    ("Bottom right", "Unten rechts"),
    ("Tiled", "Kachelung"),
    ("Add & move around", "Hinzufügen & bewegen"),
    ("Drag & drop / Ctrl+V", "Ziehen & ablegen / Strg+V"),
    (
        "add images, or any file as a card",
        "Bilder oder beliebige Datei als Karte hinzufügen",
    ),
    ("Ctrl+V a web link", "Strg+V für einen Webverweis"),
    (
        "download its picture (or add a link)",
        "dessen Bild herunterladen (oder Link hinzufügen)",
    ),
    ("Ctrl+click empty spot", "Strg+Klick auf leere Stelle"),
    ("add a link card", "Linkkarte hinzufügen"),
    ("Double-click a card", "Doppelklick auf eine Karte"),
    ("open the file or link", "Datei oder Link öffnen"),
    ("Scroll / pinch", "Scrollen / Pinch"),
    ("zoom", "Zoomen"),
    (
        "Right/middle/Space drag",
        "Ziehen mit rechter/mittlerer Taste oder Leertaste",
    ),
    ("pan", "Verschieben"),
    (
        "fit to view / zoom 100%",
        "An Ansicht anpassen / 100 % Zoom",
    ),
    ("Drag empty space", "Leeren Bereich ziehen"),
    ("box select", "Rahmenauswahl"),
    ("Shift+click", "Umschalt+Klick"),
    (
        "add to / remove from selection",
        "zur Auswahl hinzufügen / entfernen",
    ),
    ("Corner handle", "Eckgriff"),
    ("resize", "Größe ändern"),
    ("Del", "Entf"),
    ("remove", "entfernen"),
    ("undo / redo", "Rückgängig / Wiederholen"),
    ("duplicate", "duplizieren"),
    (
        "copy as a picture, to paste in any app",
        "als Bild kopieren, in jede App einfügbar",
    ),
    (
        "Select something to copy",
        "Wählen Sie etwas zum Kopieren aus",
    ),
    ("Couldn't copy: {}", "Kann nicht kopiert werden: {}"),
    ("no clipboard", "keine Zwischenablage"),
    (
        "Copied: paste it in any app",
        "Kopiert: in jede App einfügbar",
    ),
    (
        "Copied {} items as one picture",
        "{} Elemente als ein Bild kopiert",
    ),
    ("Arrange", "Anordnen"),
    ("grid arrange / same height", "Raster / gleiche Höhe"),
    ("Alt+arrows, Alt+C / M", "Alt+Pfeile, Alt+C / M"),
    ("align", "ausrichten"),
    ("space evenly", "gleichmäßig verteilen"),
    ("Alt while dragging", "Alt beim Ziehen"),
    ("move without snapping", "ohne Einrasten verschieben"),
    ("lock / pin to screen", "sperren / am Bildschirm anheften"),
    ("frame around selection", "Rahmen um Auswahl"),
    ("group / ungroup", "gruppieren / Gruppierung aufheben"),
    ("Ungrouped", "Gruppierung aufgehoben"),
    ("Grouped {} items", "{} Elemente gruppiert"),
    (
        "Select 2 or more items to group",
        "Wählen Sie 2 oder mehr Elemente zum Gruppieren aus",
    ),
    ("Images", "Bilder"),
    (
        "rotate 90° cw / ccw",
        "um 90° im/gegen Uhrzeigersinn drehen",
    ),
    ("mirror", "spiegeln"),
    (
        "crop (drag) / reset crop",
        "zuschneiden (ziehen) / Zuschnitt zurücksetzen",
    ),
    ("Double-click image", "Doppelklick auf Bild"),
    ("caption", "Bildunterschrift"),
    (
        "focus view, ← → to step through",
        "Fokusansicht, ← → zum Durchschalten",
    ),
    (
        "surprise me: a random image",
        "Überraschung: ein zufälliges Bild",
    ),
    ("Study", "Studie"),
    (
        "value, saturation, noise, squint",
        "Wert, Sättigung, Rauschen, zusammengekniffene Augen",
    ),
    ("black & white", "Schwarz-Weiß"),
    ("whole board in values", "ganzes Board als Werte"),
    (
        "composition guide / turn spiral",
        "Komposition / Spirale drehen",
    ),
    (
        "color picker (HSV + value); click copies it",
        "Farbpipette (HSV + Wert); Klick kopiert die Farbe",
    ),
    ("6 / 10 color palette", "6 / 10 Farben Palette"),
    ("Hold Q", "Q gedrückt halten"),
    ("Hold Z", "Z gedrückt halten"),
    (
        "magnifier (scroll to change its zoom)",
        "Lupe (Mausrad ändert die Vergrößerung)",
    ),
    (
        "radial menu: find similar, web…",
        "Radialmenü: ähnliche Bilder, Web…",
    ),
    ("Notes & drawing", "Notizen & Zeichnen"),
    ("new note / note color", "neue Notiz / Notizfarbe"),
    ("empty image slot", "leerer Bildplatz"),
    ("Double-click", "Doppelklick"),
    (
        "edit a note, frame or slot",
        "Notiz, Rahmen oder Platz bearbeiten",
    ),
    (
        "draw (anywhere) / hide drawings",
        "zeichnen (überall) / Zeichnungen ausblenden",
    ),
    ("Boards & window", "Boards & Fenster"),
    (
        "boards, updates, settings",
        "Boards, Updates, Einstellungen",
    ),
    ("tags / search", "Tags / Suche"),
    (
        "export a PNG, or a PDF contact sheet",
        "PNG oder PDF-Kontaktbogen exportieren",
    ),
    ("window opacity", "Fensterdeckkraft"),
    ("always on top", "immer im Vordergrund"),
    (
        "show / hide this help",
        "Tastenkürzel und Hilfe ein-/ausblenden",
    ),
    ("Focus view", "Fokusansicht"),
    ("Compare side by side", "Nebeneinander vergleichen"),
    ("No preview yet", "Noch keine Vorschau"),
    (
        "Back to normal color vision",
        "Zurück zum normalen Farbsehen",
    ),
    (
        "Color-blind check: deuteranopia (no green, the most common)",
        "Farbenblindheit-Check: Deuteranopie (kein Grün, am häufigsten)",
    ),
    (
        "Color-blind check: protanopia (no red)",
        "Farbenblindheit-Check: Protanopie (kein Rot)",
    ),
    (
        "Color-blind check: tritanopia (no blue, rare)",
        "Farbenblindheit-Check: Tritanopie (kein Blau, selten)",
    ),
    ("Color-blind check", "Farbenblindheit-Check"),
    (
        "color-blind check (3 kinds), then back",
        "Farbenblindheit-Check (3 Arten), dann zurück",
    ),
    (
        "save a view / go back to it",
        "eine Ansicht speichern / dorthin zurückkehren",
    ),
    (
        "View {} saved: Ctrl+{} comes back here",
        "Ansicht {} gespeichert: Strg+{} führt hierher zurück",
    ),
    ("View {}", "Ansicht {}"),
    (
        "No view {} yet: Ctrl+Shift+{} saves one",
        "Noch keine Ansicht {}: Strg+Umschalt+{} speichert eine",
    ),
    (
        "Added {} pictures from “{}”",
        "{} Bilder aus „{}“ hinzugefügt",
    ),
    ("Ctrl+Shift+1…9 / Ctrl+1…9", "Strg+Umschalt+1…9 / Strg+1…9"),
    ("Snip from the screen", "Ausschnitt vom Bildschirm"),
    (
        "snip part of the screen onto the board",
        "einen Teil des Bildschirms auf das Board schneiden",
    ),
    ("Snip added", "Ausschnitt hinzugefügt"),
    ("Snip cancelled", "Ausschnitt abgebrochen"),
    ("Couldn't snip: {}", "Ausschnitt fehlgeschlagen: {}"),
    (
        "no screenshot tool found (install gnome-screenshot, spectacle or flameshot)",
        "kein Screenshot-Werkzeug gefunden (installieren Sie gnome-screenshot, spectacle oder flameshot)",
    ),
    (
        "Opening the video: “Add this frame” puts frames on the board",
        "Video wird geöffnet: „Diesen Frame hinzufügen“ legt Frames auf das Board",
    ),
    ("{} frame(s) added", "{} Frame(s) hinzugefügt"),
    (
        "Add this frame to the board",
        "Diesen Frame zum Board hinzufügen",
    ),
    (
        "Enter grabs · , . step a frame · Space plays",
        "Enter übernimmt · , . Frame für Frame · Leertaste abspielen",
    ),
    ("Adjust…", "Anpassen…"),
    ("Adjust", "Anpassen"),
    (
        "Select a picture to adjust",
        "Wählen Sie ein Bild zum Anpassen aus",
    ),
    ("{} pictures", "{} Bilder"),
    ("Brightness", "Helligkeit"),
    ("Contrast", "Kontrast"),
    ("Saturation", "Sättigung"),
    (
        "The picture file isn't changed. Ctrl+Z undoes.",
        "Die Bilddatei wird nicht verändert. Strg+Z macht es rückgängig.",
    ),
    (
        "adjust brightness, contrast, saturation",
        "Helligkeit, Kontrast und Sättigung anpassen",
    ),
    ("Report a problem…", "Problem melden…"),
    ("Suggest an idea…", "Idee vorschlagen…"),
    (
        "Opens a short form on GitHub (needs a free GitHub account)",
        "Öffnet ein kurzes Formular auf GitHub (ein kostenloses GitHub-Konto ist nötig)",
    ),
    ("Include perspective lines", "Perspektivlinien einschließen"),
    ("Contact sheet (PDF)", "Kontaktbogen (PDF)"),
    (
        "The pictures in a neat grid with their captions, ready to print or send.",
        "Die Bilder als ordentliches Raster mit ihren Bildunterschriften, bereit zum Drucken oder Senden.",
    ),
    ("Per row", "Pro Reihe"),
    ("Paper", "Papier"),
    ("Save PDF…", "PDF speichern…"),
    (
        "Select some pictures for the contact sheet",
        "Wählen Sie Bilder für den Kontaktbogen aus",
    ),
    ("Save contact sheet", "Kontaktbogen speichern"),
    ("Making the contact sheet…", "Kontaktbogen wird erstellt…"),
    ("Letter", "Letter"),
    ("{}  ·  page {} of {}", "{}  ·  Seite {} von {}"),
    ("no pictures to put on it", "nichts zum Aufnehmen"),
    (
        "Measure: drag across something to use it as the unit (a head, say)",
        "Messen: über etwas ziehen, um es als Einheit zu nehmen (z. B. einen Kopf)",
    ),
    ("Perspective lines removed", "Perspektivlinien entfernt"),
    (
        "Perspective: click where lines meet to add a vanishing point",
        "Perspektive: auf die Stelle klicken, an der sich Linien treffen, um einen Fluchtpunkt hinzuzufügen",
    ),
    (
        "Select one picture, then press J for perspective lines",
        "Wählen Sie ein Bild aus und drücken Sie J für Perspektivlinien",
    ),
    (
        "Select two or more pictures to sort",
        "Wählen Sie zwei oder mehr Bilder zum Sortieren aus",
    ),
    (
        "Sorted by color, grays last",
        "Nach Farbe sortiert, Graustufen am Ende",
    ),
    ("Sorted from light to dark", "Von hell nach dunkel sortiert"),
    (
        "Three points at most: drag one to move it, Backspace removes",
        "Höchstens drei Punkte: einen ziehen zum Verschieben, Rücktaste entfernt",
    ),
    (
        "Unit set: now drag across anything to compare",
        "Einheit festgelegt: Jetzt über etwas ziehen, um zu vergleichen",
    ),
    ("unit", "Einheit"),
    (
        "Measuring · drag across the unit (a head, say) · Shift keeps it straight · Esc done",
        "Messen · über die Einheit ziehen (z. B. Kopf) · Umschalt hält gerade · Esc fertig",
    ),
    (
        "Measuring · drag to compare · Backspace undo · Shift keeps it straight · Esc done",
        "Messen · ziehen zum Vergleichen · Rücktaste rückgängig · Umschalt hält gerade · Esc fertig",
    ),
    (
        "Perspective · click to add a vanishing point · drag to move · Backspace remove · Esc done",
        "Perspektive · klicken für Fluchtpunkt · ziehen zum Verschieben · Rücktaste entfernen · Esc fertig",
    ),
    (
        "measure: drag a unit, then compare lengths",
        "messen: eine Einheit ziehen, dann Längen vergleichen",
    ),
    (
        "perspective lines / remove them",
        "Perspektivlinien / entfernen",
    ),
    (
        "sort light to dark / by color",
        "sortieren hell nach dunkel / nach Farbe",
    ),
    ("K", "K"),
    ("J / Shift+J", "J / Umschalt+J"),
    ("Alt+L / Alt+R", "Alt+L / Alt+R"),
    (
        "Overlay: [ ] see-through, Shift+drag and Shift+scroll to line them up",
        "Überlagerung: [ ] Transparenz, Umschalt+ziehen und Umschalt+Mausrad zum Ausrichten",
    ),
    ("Side by side", "Nebeneinander"),
    (
        "O side by side   [ ] see-through   Shift+drag move   Shift+scroll size   Esc back",
        "O nebeneinander   [ ] Transparenz   Umschalt+ziehen verschieben   Umschalt+Mausrad Größe   Esc zurück",
    ),
    (
        "overlay · top picture {}% see-through",
        "Überlagerung · oberes Bild {} % transparent",
    ),
    ("Line up again", "Neu ausrichten"),
    ("Earlier versions", "Frühere Versionen"),
    ("As it was on {}", "So wie am {}"),
    ("Restore", "Wiederherstellen"),
    (
        "Puts the board back the way it was at the end of that day. Ctrl+Z undoes it.",
        "Stellt das Board so wieder her, wie es am Ende dieses Tages war. Strg+Z macht es rückgängig.",
    ),
    (
        "Back to how it was on {}. Ctrl+Z undoes it.",
        "Zurück zum Stand vom {}. Strg+Z macht es rückgängig.",
    ),
    (
        "That backup couldn't be read",
        "Diese Sicherung kann nicht gelesen werden",
    ),
    ("{} s", "{} s"),
    ("{} min", "{} Min."),
    (
        "Add some images first, then start gesture practice",
        "Fügen Sie zuerst einige Bilder hinzu, dann starten Sie die Gestenübung",
    ),
    (
        "Gesture practice: G changes the time, Space pauses",
        "Gestenübung: G ändert die Zeit, Leertaste pausiert",
    ),
    (
        "Gesture practice: {} per picture",
        "Gestenübung: {} pro Bild",
    ),
    ("Gesture practice off", "Gestenübung aus"),
    (
        "gesture practice · picture {} · {} each",
        "Gestenübung · Bild {} · je {}",
    ),
    (
        "Space pause   → skip   G change time   Esc stop",
        "Leertaste pausieren   → überspringen   G Zeit ändern   Esc beenden",
    ),
    ("paused", "pausiert"),
    ("Gesture practice", "Gestenübung"),
    ("gesture practice: timed drawing", "Zeichnung mit Zeitlimit"),
    ("Save board as a file", "Board als Datei speichern"),
    ("Open a board file", "Board-Datei öffnen"),
    (
        "Save this board as a file…",
        "Dieses Board als Datei speichern…",
    ),
    ("Open a board file…", "Board-Datei öffnen…"),
    ("Starter boards", "Startvorlagen"),
    ("Physics destruction", "Physikalische Zerstörung"),
    ("Racing", "Rennen"),
    ("Sections to fill in for props that break: impact, fracture, collisions, debris", "Abschnitte zum Ausfüllen für Requisiten, die zerbrechen: Aufprall, Bruch, Kollisionen, Trümmer"),
    ("Sections to fill in for a race: car, track, lighting, motion, crash", "Abschnitte zum Ausfüllen für ein Rennen: Auto, Strecke, Licht, Bewegung, Unfall"),
    ("Couldn't make {}: {}", "{} konnte nicht erstellt werden: {}"),
    (
        "One file with the whole board and its pictures, to send to someone or keep as a backup",
        "Eine Datei mit dem ganzen Board und seinen Bildern, zum Senden oder als Sicherung",
    ),
    (
        "Saved \u{201c}{}\u{201d} with {} pictures",
        "„{}“ mit {} Bildern gespeichert",
    ),
    (
        "Couldn't save the board file: {}",
        "Board-Datei konnte nicht gespeichert werden: {}",
    ),
    (
        "Couldn't open that board file: {}",
        "Diese Board-Datei konnte nicht geöffnet werden: {}",
    ),
    (
        "save the board as one file",
        "das Board als eine Datei speichern",
    ),
    (
        "this isn't a Core Board file",
        "dies ist keine Core Board-Datei",
    ),
    (
        "it was made by a newer Core Board, or is damaged ({})",
        "sie wurde von einer neueren Core Board-Version erstellt oder ist beschädigt ({})",
    ),
    ("it's too big", "sie ist zu groß"),
    ("2 images + Enter", "2 Bilder + Enter"),
    ("compare them side by side", "nebeneinander vergleichen"),
    ("comparing 2 images", "Vergleich von 2 Bildern"),
    ("Copied {}", "{} kopiert"),
    (
        "← → change the second   O overlay   scroll zoom both   drag pan both   Esc back",
        "← → zweites Bild wechseln   O Überlagerung   Mausrad Zoom auf beiden   Ziehen verschiebt beide   Esc zurück",
    ),
    ("Copy", "Kopieren"),
    ("Duplicate", "Duplizieren"),
    ("Rotate", "Drehen"),
    ("Mirror", "Spiegeln"),
    ("Study view", "Studienansicht"),
    ("Extract palette", "Palette extrahieren"),
    ("Find similar", "Ähnliche finden"),
    ("Caption", "Bildunterschrift"),
    ("Open", "Öffnen"),
    ("Edit text", "Text bearbeiten"),
    ("Unlock", "Entsperren"),
    ("Lock", "Sperren"),
    ("Unpin from the screen", "Vom Bildschirm lösen"),
    ("Pin to the screen", "Am Bildschirm anheften"),
    ("Ungroup", "Gruppierung aufheben"),
    ("Group", "Gruppieren"),
    ("Delete", "Löschen"),
    ("Add a note", "Notiz hinzufügen"),
    ("Add an image slot", "Bildplatz hinzufügen"),
    ("Fit everything", "Alles einpassen"),
    ("Zoom 100%", "Zoom 100 %"),
    ("Surprise me", "Überrasch mich"),
    ("Boards…", "Boards…"),
    ("Export PNG or PDF…", "PNG oder PDF exportieren…"),
    ("Arrows / Shift+arrows", "Pfeile / Umschalt+Pfeile"),
    ("nudge 1 / 10 points", "1 / 10 Punkte verschieben"),
];

/// English -> Japanese, the same texts as the Spanish table.
const JAPANESE: &[(&str, &str)] = &[
    ("Similar\nvalues", "類似の\n明暗"),
    ("Similar\npalette", "類似の\nパレット"),
    ("Search\nweb", "Im Web\n検索"),
    ("Extract\npalette", "パレットを\n抽出"),
    ("Study\nview", "研究\nビュー"),
    ("Guide", "ガイド"),
    ("Crop", "切り抜き"),
    ("Note", "メモ"),
    ("Focus\nview", "フォーカス\nビュー"),
    ("Link", "リンク"),
    ("Image\nslot", "画像\nスロット"),
    ("Paste", "貼り付け"),
    ("Fit\nview", "表示に\n合わせる"),
    ("Surprise\nme", "おまかせ\n表示"),
    ("Help", "ヘルプ"),
    (
        "{} locked item(s) kept · unlock with L",
        "{} 個のロックされた要素を残しました · L でロック解除",
    ),
    ("Select images first", "先に画像を選択してください"),
    ("Golden spiral turned", "黄金比の螺旋を回転しました"),
    ("Value", "明度"),
    ("Duplicated", "複製しました"),
    ("Duplicated {} items", "{} 個の要素を複製しました"),
    (
        "Values: whole board in grayscale",
        "明暗: ボード全体をグレースケールで表示",
    ),
    (
        "Values: whole board in 3 tones",
        "明暗: ボード全体を3段階で表示",
    ),
    ("Back to color", "カラーに戻す"),
    (
        "Select images to extract colors from",
        "色を抽出する画像を選択してください",
    ),
    ("Extracting colors…", "色を抽出しています…"),
    ("Color extraction failed: {}", "色の抽出に失敗しました: {}"),
    ("Crop done", "切り抜き完了"),
    (
        "Select one image to crop",
        "切り抜く画像を1つ選択してください",
    ),
    (
        "Drag over the image to crop · Enter/Esc when done · Shift+X resets",
        "画像の上をドラッグして切り抜き · 完了は Enter/Esc · Shift+X でリセット",
    ),
    ("Crop reset", "切り抜きをリセットしました"),
    ("Untitled", "無題"),
    (
        "Name this slot, e.g. Front view",
        "このスロットに名前を付けてください（例: 正面）",
    ),
    (
        "Add a caption, e.g. Sargent, 1885, rim light",
        "キャプションを追加（例: Sargent, 1885, 輪郭光）",
    ),
    (
        "That file isn't an image I can read",
        "この読み込める画像ではありません",
    ),
    (
        "That isn't a picture I can read",
        "読み込める画像ではありません",
    ),
    ("Clipboard has no image", "クリップボードに画像がありません"),
    ("Downloading picture…", "画像をダウンロード中…"),
    (
        "Couldn't get that picture: {}",
        "その画像を取得できませんでした: {}",
    ),
    ("all {} images", "すべての {} 枚の画像"),
    ("{} selected image(s)", "選択した {} 枚の画像"),
    ("Export PNG", "PNG を書き出し"),
    (
        "Exports {} as one PNG.",
        "{} を1つの PNG として書き出します。",
    ),
    (
        "Watermark text (leave empty for none):",
        "透かしのテキスト（空欄で透かしなし）:",
    ),
    ("e.g. © Your Name", "例: © あなたの名前"),
    ("Position", "位置"),
    ("Opacity", "不透明度"),
    ("Exporting…", "書き出し中…"),
    ("Export", "書き出し"),
    ("Cancel", "キャンセル"),
    ("Saved to {}", "保存先: {}"),
    ("Change…", "変更…"),
    ("Folder for exports", "書き出し先フォルダー"),
    ("Reset", "リセット"),
    ("Exported {}", "{} を書き出しました"),
    ("✓ Exported {}", "✓ {} を書き出しました"),
    ("Open folder", "フォルダーを開く"),
    ("Export failed: {}", "書き出しに失敗しました: {}"),
    ("Image to find", "検索する画像"),
    (
        "Select an image to find more like it",
        "似た画像を探すには画像を選択してください",
    ),
    ("Find more", "さらに探す"),
    ("Similar values", "類似の明暗"),
    ("Similar palette", "類似のパレット"),
    ("Search the web", "Web で検索"),
    ("value structure", "明暗の構成"),
    ("colors", "色"),
    (
        "Images on your other boards ranked by {}. Click one to copy it here.",
        "他のボードの画像（{} で並べ替え）。クリックするとここにコピーされます。",
    ),
    ("Scanning your boards…", "ボードを検索しています…"),
    (
        "No images on your other boards yet. Make more boards with Ctrl+O and drop references in; they'll show up here.",
        "他のボードにまだ画像がありません。Ctrl+O で別のボードを作って参考画像を入れると、ここに表示されます。",
    ),
    (
        "Couldn't read this image: {}",
        "この画像を読み込めませんでした: {}",
    ),
    (
        "From {}\nClick to copy onto this board",
        "{} から\nクリックでこのボードにコピー",
    ),
    (
        "Opens an image search in your browser.",
        "ブラウザーで画像検索を開きます。",
    ),
    (
        "Subject, e.g. oak tree at dusk",
        "題材（例: 夕暮れの樫の木）",
    ),
    ("Any color", "すべての色"),
    ("Black & white", "白黒"),
    ("{} (from this image)", "{}（この画像から）"),
    ("Color", "カラー"),
    (
        "Type a subject to search.",
        "検索する題材を入力してください。",
    ),
    ("Can't read {}", "{} を読み込めません"),
    ("Boards", "ボード"),
    ("New board", "新しいボード"),
    ("Name, e.g. Character refs", "名前（例: キャラクター参考）"),
    ("Create", "作成"),
    (
        "Open or create in a folder…",
        "フォルダーを開く／フォルダーに作成…",
    ),
    ("Board folder", "ボードのフォルダー"),
    ("Recent", "最近使ったもの"),
    ("No other boards yet", "他のボードはまだありません"),
    ("Animations", "アニメーション"),
    (
        "Glides, pops, swing and flicks. Turn off for a still board.",
        "スライド、ポップ、揺れ、投げ動作。オフにすると静止したボードになります。",
    ),
    ("Mini-map", "ミニマップ"),
    (
        "An overview of the whole board in the corner, while part of it is off screen. Click or drag in it to go there.",
        "ボード全体の概要を角に表示します（一部が画面外にあるとき）。クリックかドラッグで移動できます。",
    ),
    ("Close", "閉じる"),
    ("Zoom out", "縮小"),
    ("Zoom in", "拡大"),
    ("Back to 100%", "100% に戻す"),
    ("Fit everything (F)", "すべてを表示 (F)"),
    ("Close the help (H)", "ヘルプを閉じる (H)"),
    ("Shortcuts and help (H)", "ショートカットとヘルプ (H)"),
    ("Language", "言語"),
    ("Automatic ({})", "自動 ({})"),
    ("Can't open {}: {}", "{} を開けません: {}"),
    ("Opened {}", "{} を開きました"),
    ("Save failed: {}", "保存に失敗しました: {}"),
    ("Saved", "保存しました"),
    ("Drawings shown", "描画を表示しました"),
    ("Drawings hidden", "描画を非表示にしました"),
    (
        "Color picker on: hover an image, click to copy its color",
        "スポイトオン: 画像の上にカーソルを置き、クリックで色をコピー",
    ),
    ("Color picker off", "スポイトオフ"),
    ("Always on top: on", "常に手前に表示: オン"),
    ("Always on top: off", "常に手前に表示: オフ"),
    ("Opacity {}%", "不透明度 {}%"),
    ("Drop to fill “{}”", "„{}“ を埋めるためにドロップ"),
    (
        "Drop to fill this slot",
        "このスロットを埋めるためにドロップ",
    ),
    (
        "Drop images or files here, paste with Ctrl+V, or press N for a note",
        "ここに画像やファイルをドロップ、Ctrl+V で貼り付け、N でメモ",
    ),
    ("{} items", "{} 個の要素"),
    ("opacity {}%", "不透明度 {}%"),
    ("on top", "手前"),
    (
        "DRAW: drag anywhere, Esc when done",
        "描画: どこでもドラッグ · 完了は Esc",
    ),
    (
        "VALUES: whole board in grayscale (Shift+B)",
        "明暗: ボード全体をグレースケール (Shift+B)",
    ),
    (
        "VALUES: whole board in 3 tones (Shift+B)",
        "明暗: ボード全体を3段階 (Shift+B)",
    ),
    (
        "CROP: drag over the image, Enter when done",
        "画像の上をドラッグ · 完了は Enter",
    ),
    ("{} selected", "{} 個選択中"),
    ("Empty note", "空のメモ"),
    ("shortcuts", "ショートカット"),
    (
        "Can't find {}: it was moved or deleted",
        "{} が見つかりません。移動または削除されました",
    ),
    ("Couldn't open it: {}", "開けませんでした: {}"),
    ("Opening…", "開いています…"),
    ("Opening the PDF…", "PDF を開いています…"),
    ("it's password-protected", "パスワードで保護されています"),
    ("it couldn't be read", "読み込めませんでした"),
    ("it has no pages", "ページがありません"),
    (
        "Couldn't show the PDF's pages: {}",
        "PDF のページを表示できません: {}",
    ),
    (
        "Added the first {} of {} pages from {}",
        "{} のうち最初の {} ページを追加しました（全 {} ページ）",
    ),
    ("Added {} pages from {}", "{} から {} ページを追加しました"),
    ("Opening the video…", "動画を開いています…"),
    ("Add a link", "リンクを追加"),
    (
        "Paste or type a web address",
        "Web アドレスを貼り付けるか入力",
    ),
    ("Add", "追加"),
    (
        "Double-click the card to open the page.",
        "カードをダブルクリックするとページを開きます。",
    ),
    (
        "That doesn't look like a web address",
        "Web アドレスではないようです",
    ),
    ("Folder", "フォルダー"),
    ("Shortcut", "ショートカット"),
    ("App", "アプリ"),
    (
        "Draw: drag anywhere · Esc or D when done",
        "描画: どこでもドラッグ · 完了は Esc または D",
    ),
    ("Drawing done", "描画完了"),
    ("Drawings cleared", "描画を削除しました"),
    ("Clear", "クリア"),
    (
        "Remove the drawings on the selected images",
        "選択した画像の描画を削除",
    ),
    ("Hide", "非表示"),
    ("Show", "表示"),
    (
        "Show or hide all drawings (Shift+D)",
        "すべての描画の表示を切り替え (Shift+D)",
    ),
    ("Done", "完了"),
    ("Esc or D", "Esc または D"),
    ("Pen", "ペン"),
    ("Arrow", "矢印"),
    ("Circle", "円"),
    ("Box", "ボックス"),
    ("No images to focus on", "フォーカスする画像がありません"),
    (
        "Add some images first, then press S for a surprise",
        "先に画像を追加し、S を押すとランダムに表示します",
    ),
    (
        "Surprise! From \u{201c}{}\u{201d}",
        "サプライズ！「{}」から",
    ),
    ("image {} of {}", "画像 {} / {}"),
    (
        "← → step   S surprise   scroll zoom   drag pan   V C B M R study   Esc back",
        "← → 次へ   S サプライズ   ホイール ズーム   ドラッグ 移動   V C B M R 研究   Esc 戻る",
    ),
    ("Unlocked", "ロック解除"),
    ("Locked", "ロック"),
    ("Unpinned", "ピン留めを解除"),
    ("Pinned to the screen", "画面に固定"),
    (
        "Select something to tag",
        "マークする要素を選択してください",
    ),
    ("Tags · {} selected", "タグ · {} 個選択中"),
    ("No tags yet", "タグはまだありません"),
    ("Remove from the selection", "選択から外す"),
    ("Add a tag and press Enter", "タグを追加して Enter を押す"),
    ("On this board", "このボード内"),
    (
        "Search tags, notes and frame titles",
        "タグ、メモ、フレームのタイトルを検索",
    ),
    ("{} found", "{} 件見つかりました"),
    ("Select", "選択"),
    (
        "Select the matches and zoom to them (Enter)",
        "一致する要素を選択してズーム (Enter)",
    ),
    ("Close search (Esc)", "検索を閉じる (Esc)"),
    (
        "Select 3 or more items to space evenly",
        "3 個以上の要素を選択して等間隔に配置してください",
    ),
    ("Align", "整列"),
    ("Space", "間隔"),
    ("Across", "横"),
    ("Down", "縦"),
    ("Left", "左"),
    ("Center", "中央"),
    ("Right", "右"),
    ("Top", "上"),
    ("Middle", "中央"),
    ("Bottom", "下"),
    ("Filled “{}”", "„{}“ を配置しました"),
    ("Slot filled", "スロットを埋めました"),
    ("Drop an image here", "ここに画像をドロップ"),
    ("Checking…", "確認中…"),
    ("Version {} is available", "バージョン {} が利用できます"),
    ("You're up to date ({})", "最新版です（{}）"),
    (
        "Core Board {} is the latest version",
        "Core Board {} が最新版です",
    ),
    ("Couldn't check: {}", "確認できませんでした: {}"),
    (
        "Couldn't check for updates: {}",
        "アップデートの確認に失敗しました: {}",
    ),
    (
        "Update failed: {}. Opening the download page instead.",
        "アップデートに失敗しました: {}。ダウンロードページを開きます。",
    ),
    ("Core Board {} is available", "Core Board {} が利用可能です"),
    ("(you have {})", "（お使いのバージョン: {}）"),
    ("Downloading the update…", "アップデートをダウンロード中…"),
    ("Update now", "今すぐ更新"),
    ("Download", "ダウンロード"),
    (
        "Downloads and installs it, then reopens Core Board. Your boards are saved first.",
        "アップデートをダウンロードしてインストールし、Core Board を再起動します。ボードは先に保存されます。",
    ),
    ("Opens the download page", "ダウンロードページを開く"),
    ("What's new", "新機能"),
    ("Later", "後で"),
    ("Check for updates", "アップデートを確認"),
    ("Download page", "ダウンロードページ"),
    (
        "mikibutler.ca/coreboard: every version, for Windows, macOS and Linux",
        "mikibutler.ca/coreboard: すべてのバージョン（Windows・macOS・Linux）",
    ),
    ("Show the update", "アップデートを表示"),
    (
        "Check for updates when Core Board starts",
        "Core Board の起動時にアップデートを確認",
    ),
    (
        "One small request to mikibutler.ca. Nothing about you or your boards is sent.",
        "mikibutler.ca への小さな問い合わせです。あなたやボードの情報は送信されません。",
    ),
    (
        "This board can't be opened in this version",
        "このバージョンではこのボードを開けません",
    ),
    (
        "It was probably saved by a newer Core Board. Your board is safe: this version won't change or save over it. Update Core Board to open it.",
        "おそらく新しいバージョンの Core Board で保存されています。ボードは安全です。このバージョンでは変更や上書きをしません。開くには Core Board を更新してください。",
    ),
    ("Details: {}", "詳細: {}"),
    ("Other boards…", "他のボード…"),
    ("Can't watch {}: {}", "{} を監視できません: {}"),
    (
        "Watching {} · new images will appear here",
        "{} を監視中 · 新しい画像はここに表示されます",
    ),
    ("{} images", "{} 枚の画像"),
    ("Added {} from {}", "{} を {} から追加しました"),
    ("Watching: {}", "監視中: {}"),
    ("Watch a folder", "フォルダーを監視"),
    (
        "New images saved there (screenshots, renders) appear on this board.",
        "そこに保存された新しい画像（スクリーンショット、レンダリングなど）がこのボードに表示されます。",
    ),
    ("Choose folder…", "フォルダーを選択…"),
    ("Folder to watch", "監視するフォルダー"),
    ("or paste a folder path", "またはフォルダーのパスを貼り付け"),
    ("Watch", "監視"),
    ("Watching {}", "{} を監視"),
    ("Can't read it: {}", "読み込めません: {}"),
    ("Add the {} already there", "すでにある {} 個を追加"),
    ("Stop watching", "監視を停止"),
    ("Normal view", "通常表示"),
    ("Values: 3 tones", "明暗: 3段階"),
    ("Values: 5 tones", "明暗: 5段階"),
    ("Saturation map", "彩度マップ"),
    ("Noise / detail map", "ノイズ／ディテールマップ"),
    ("Squint (big shapes)", "目を細めた表示（大きな形）"),
    ("No guide", "ガイドなし"),
    ("Rule of thirds", "三分割法"),
    ("Phi grid", "ファイグリッド"),
    ("Golden spiral", "黄金比の螺旋"),
    ("Diagonals + reciprocals", "対角線＋反対角線"),
    ("Center cross", "中央の十字"),
    ("Top left", "左上"),
    ("Top right", "右上"),
    ("Bottom left", "左下"),
    ("Bottom right", "右下"),
    ("Tiled", "タイル表示"),
    ("Add & move around", "追加と移動"),
    ("Drag & drop / Ctrl+V", "ドラッグ＆ドロップ / Ctrl+V"),
    (
        "add images, or any file as a card",
        "画像や任意のファイルをカードとして追加",
    ),
    ("Ctrl+V a web link", "Ctrl+V で Web リンク"),
    (
        "download its picture (or add a link)",
        "その画像をダウンロード（またはリンクを追加）",
    ),
    ("Ctrl+click empty spot", "Ctrl+クリック（空きスペース）"),
    ("add a link card", "リンクカードを追加"),
    ("Double-click a card", "カードをダブルクリック"),
    ("open the file or link", "ファイルまたはリンクを開く"),
    ("Scroll / pinch", "スクロール／ピンチ"),
    ("zoom", "ズーム"),
    ("Right/middle/Space drag", "右／中ボタン・Space＋ドラッグ"),
    ("pan", "パン"),
    ("fit to view / zoom 100%", "表示に合わせる／100% ズーム"),
    ("Drag empty space", "空きスペースをドラッグ"),
    ("box select", "範囲選択"),
    ("Shift+click", "Shift+クリック"),
    ("add to / remove from selection", "選択に追加／削除"),
    ("Corner handle", "コーナーハンドル"),
    ("resize", "リサイズ"),
    ("Del", "Del"),
    ("remove", "削除"),
    ("undo / redo", "元に戻す／やり直し"),
    ("duplicate", "複製"),
    (
        "copy as a picture, to paste in any app",
        "画像としてコピー（どのアプリにも貼り付け可能）",
    ),
    (
        "Select something to copy",
        "コピーする要素を選択してください",
    ),
    ("Couldn't copy: {}", "コピーできません: {}"),
    ("no clipboard", "クリップボードがありません"),
    (
        "Copied: paste it in any app",
        "コピーしました: どのアプリにも貼り付けできます",
    ),
    (
        "Copied {} items as one picture",
        "{} 個の要素を1枚の画像としてコピーしました",
    ),
    ("Arrange", "整列"),
    ("grid arrange / same height", "グリッド配置／高さをそろえる"),
    ("Alt+arrows, Alt+C / M", "Alt+矢印, Alt+C / M"),
    ("align", "揃える"),
    ("space evenly", "等間隔に配置"),
    ("Alt while dragging", "ドラッグ中の Alt"),
    ("move without snapping", "スナップなしで移動"),
    ("lock / pin to screen", "ロック／画面に固定"),
    ("frame around selection", "選択範囲の周りに枠"),
    ("group / ungroup", "グループ化／グループ解除"),
    ("Ungrouped", "グループを解除しました"),
    ("Grouped {} items", "{} 個の要素をグループ化しました"),
    (
        "Select 2 or more items to group",
        "グループ化するには2つ以上選択してください",
    ),
    ("Images", "画像"),
    ("rotate 90° cw / ccw", "90° 右／左に回転"),
    ("mirror", "反転"),
    (
        "crop (drag) / reset crop",
        "切り抜き（ドラッグ）／切り抜きリセット",
    ),
    ("Double-click image", "画像をダブルクリック"),
    ("caption", "キャプション"),
    (
        "focus view, ← → to step through",
        "フォーカスビュー、← → で切り替え",
    ),
    ("surprise me: a random image", "サプライズ：ランダムな画像"),
    ("Study", "研究"),
    (
        "value, saturation, noise, squint",
        "明度、彩度、ノイズ、目を細めた表示",
    ),
    ("black & white", "白黒"),
    ("whole board in values", "ボード全体を明暗で表示"),
    ("composition guide / turn spiral", "構図ガイド／螺旋を回転"),
    (
        "color picker (HSV + value); click copies it",
        "スポイト（HSV＋明度）; クリックで色をコピー",
    ),
    ("6 / 10 color palette", "6／10色のパレット"),
    ("Hold Q", "Q を押し続ける"),
    ("Hold Z", "Z を押し続ける"),
    (
        "magnifier (scroll to change its zoom)",
        "ルーペ（ホイールで倍率を変更）",
    ),
    (
        "radial menu: find similar, web…",
        "円形メニュー: 類似画像、Web…",
    ),
    ("Notes & drawing", "メモと描画"),
    ("new note / note color", "新しいメモ／メモの色"),
    ("empty image slot", "空の画像スロット"),
    ("Double-click", "ダブルクリック"),
    (
        "edit a note, frame or slot",
        "メモ・フレーム・スロットを編集",
    ),
    (
        "draw (anywhere) / hide drawings",
        "描画（どこでも）／描画を非表示",
    ),
    ("Boards & window", "ボードとウィンドウ"),
    ("boards, updates, settings", "ボード、アップデート、設定"),
    ("tags / search", "タグ／検索"),
    (
        "export a PNG, or a PDF contact sheet",
        "PNG または PDF のコンタクトシートを書き出し",
    ),
    ("window opacity", "ウィンドウの不透明度"),
    ("always on top", "常に手前に表示"),
    ("show / hide this help", "ヘルプを表示／非表示"),
    ("Focus view", "フォーカスビュー"),
    ("Compare side by side", "並べて比較"),
    ("No preview yet", "まだプレビューがありません"),
    ("Back to normal color vision", "通常の色覚表示に戻す"),
    (
        "Color-blind check: deuteranopia (no green, the most common)",
        "色覚チェック: 緑が見えない（デューテラノピア、最も一般的）",
    ),
    (
        "Color-blind check: protanopia (no red)",
        "色覚チェック: 赤が見えない（プロタノピア）",
    ),
    (
        "Color-blind check: tritanopia (no blue, rare)",
        "色覚チェック: 青が見えない（トリタノピア、まれ）",
    ),
    ("Color-blind check", "色覚チェック"),
    (
        "color-blind check (3 kinds), then back",
        "色覚チェック（3種類）、その後戻る",
    ),
    (
        "save a view / go back to it",
        "ビューを保存／そのビューに戻る",
    ),
    (
        "View {} saved: Ctrl+{} comes back here",
        "ビュー {} を保存しました: Ctrl+{} で戻ります",
    ),
    ("View {}", "ビュー {}"),
    (
        "No view {} yet: Ctrl+Shift+{} saves one",
        "ビュー {} はまだありません: Ctrl+Shift+{} で保存",
    ),
    (
        "Added {} pictures from “{}”",
        "„{}“ から {} 枚の画像を追加しました",
    ),
    ("Ctrl+Shift+1…9 / Ctrl+1…9", "Ctrl+Shift+1…9 / Ctrl+1…9"),
    ("Snip from the screen", "画面の一部を切り取り"),
    (
        "snip part of the screen onto the board",
        "画面の一部を切り取って、ボードに追加",
    ),
    ("Snip added", "切り取りを追加しました"),
    ("Snip cancelled", "切り取りをキャンセルしました"),
    ("Couldn't snip: {}", "切り取りに失敗しました: {}"),
    (
        "no screenshot tool found (install gnome-screenshot, spectacle or flameshot)",
        "スクリーンショットツールが見つかりません（gnome-screenshot、spectacle、flameshot のいずれかをインストールしてください）",
    ),
    (
        "Opening the video: “Add this frame” puts frames on the board",
        "動画を開いています: 「このフレームを追加」でフレームをボードに追加します",
    ),
    ("{} frame(s) added", "{} 枚のフレームを追加しました"),
    ("Add this frame to the board", "このフレームをボードに追加"),
    (
        "Enter grabs · , . step a frame · Space plays",
        "Enter で取り込み · , . コマ送り · Space で再生",
    ),
    ("Adjust…", "調整…"),
    ("Adjust", "調整"),
    (
        "Select a picture to adjust",
        "調整する画像を選択してください",
    ),
    ("{} pictures", "{} 枚の画像"),
    ("Brightness", "明るさ"),
    ("Contrast", "コントラスト"),
    ("Saturation", "彩度"),
    (
        "The picture file isn't changed. Ctrl+Z undoes.",
        "画像ファイルは変更されません。Ctrl+Z で元に戻せます。",
    ),
    (
        "adjust brightness, contrast, saturation",
        "明るさ、コントラスト、彩度を調整",
    ),
    ("Report a problem…", "問題を報告…"),
    ("Suggest an idea…", "アイデアを提案…"),
    (
        "Opens a short form on GitHub (needs a free GitHub account)",
        "GitHub で短いフォームを開きます（無料の GitHub アカウントが必要です）",
    ),
    ("Include perspective lines", "パースペクティブ線を含める"),
    ("Contact sheet (PDF)", "コンタクトシート（PDF）"),
    (
        "The pictures in a neat grid with their captions, ready to print or send.",
        "画像をキャプション付きのきれいなグリッドにまとめ、印刷や送付に使えます。",
    ),
    ("Per row", "1行あたり"),
    ("Paper", "用紙"),
    ("Save PDF…", "PDF を保存…"),
    (
        "Select some pictures for the contact sheet",
        "コンタクトシートにする画像を選択してください",
    ),
    ("Save contact sheet", "コンタクトシートを保存"),
    (
        "Making the contact sheet…",
        "コンタクトシートを作成しています…",
    ),
    ("Letter", "レター"),
    ("{}  ·  page {} of {}", "{}  ·  ページ {} / {}"),
    ("no pictures to put on it", "載せるものがありません"),
    (
        "Measure: drag across something to use it as the unit (a head, say)",
        "計測: 基準にしたいもの（頭など）をドラッグして単位を設定",
    ),
    (
        "Perspective lines removed",
        "パースペクティブ線を削除しました",
    ),
    (
        "Perspective: click where lines meet to add a vanishing point",
        "パースペクティブ: 線が交わる場所をクリックして消失点を追加",
    ),
    (
        "Select one picture, then press J for perspective lines",
        "画像を1つ選択して J を押すとパースペクティブ線を表示します",
    ),
    (
        "Select two or more pictures to sort",
        "並べ替えるには2つ以上の画像を選択してください",
    ),
    (
        "Sorted by color, grays last",
        "色で並べ替え（グレーは最後）",
    ),
    ("Sorted from light to dark", "明るい順に並べ替えました"),
    (
        "Three points at most: drag one to move it, Backspace removes",
        "消失点は最大3つまでです: ドラッグで移動、Backspace で削除",
    ),
    (
        "Unit set: now drag across anything to compare",
        "単位を設定しました: 比べたいものをドラッグしてください",
    ),
    ("unit", "単位"),
    (
        "Measuring · drag across the unit (a head, say) · Shift keeps it straight · Esc done",
        "計測 · 単位をドラッグ（頭など）· Shift で水平・垂直 · Esc で完了",
    ),
    (
        "Measuring · drag to compare · Backspace undo · Shift keeps it straight · Esc done",
        "計測 · ドラッグで比較 · Backspace で取り消し · Shift で水平・垂直 · Esc で完了",
    ),
    (
        "Perspective · click to add a vanishing point · drag to move · Backspace remove · Esc done",
        "パースペクティブ · クリックで消失点を追加 · ドラッグで移動 · Backspace で削除 · Esc で完了",
    ),
    (
        "measure: drag a unit, then compare lengths",
        "計測: 単位をドラッグしてから長さを比べる",
    ),
    (
        "perspective lines / remove them",
        "パースペクティブ線／削除",
    ),
    ("sort light to dark / by color", "明るい順／色で並べ替え"),
    ("K", "K"),
    ("J / Shift+J", "J / Shift+J"),
    ("Alt+L / Alt+R", "Alt+L / Alt+R"),
    (
        "Overlay: [ ] see-through, Shift+drag and Shift+scroll to line them up",
        "重ね合わせ: [ ] 透明度、Shift+ドラッグ・Shift+ホイールで位置合わせ",
    ),
    ("Side by side", "並べて表示"),
    (
        "O side by side   [ ] see-through   Shift+drag move   Shift+scroll size   Esc back",
        "O 並べて表示   [ ] 透明度   Shift+ドラッグ 移動   Shift+ホイール サイズ   Esc 戻る",
    ),
    (
        "overlay · top picture {}% see-through",
        "重ね合わせ · 上の画像 {}% 透過",
    ),
    ("Line up again", "位置をリセット"),
    ("Earlier versions", "過去のバージョン"),
    ("As it was on {}", "{} 時点の状態"),
    ("Restore", "復元"),
    (
        "Puts the board back the way it was at the end of that day. Ctrl+Z undoes it.",
        "その日の終わりの状態に戻します。Ctrl+Z で元に戻せます。",
    ),
    (
        "Back to how it was on {}. Ctrl+Z undoes it.",
        "{} の状態に戻しました。Ctrl+Z で元に戻せます。",
    ),
    (
        "That backup couldn't be read",
        "このバックアップは読み込めません",
    ),
    ("{} s", "{} 秒"),
    ("{} min", "{} 分"),
    (
        "Add some images first, then start gesture practice",
        "先に画像を追加してから、ジェスチャー練習を始めてください",
    ),
    (
        "Gesture practice: G changes the time, Space pauses",
        "ジェスチャー練習: G で時間を変更、Space で一時停止",
    ),
    (
        "Gesture practice: {} per picture",
        "ジェスチャー練習: 1枚 {}",
    ),
    ("Gesture practice off", "ジェスチャー練習オフ"),
    (
        "gesture practice · picture {} · {} each",
        "ジェスチャー練習 · {} 枚目 · 各 {}",
    ),
    (
        "Space pause   → skip   G change time   Esc stop",
        "Space 一時停止   → スキップ   G 時間変更   Esc 終了",
    ),
    ("paused", "一時停止中"),
    ("Gesture practice", "ジェスチャー練習"),
    ("gesture practice: timed drawing", "時間制限付きの描画"),
    ("Save board as a file", "ボードをファイルに保存"),
    ("Open a board file", "ボードファイルを開く"),
    (
        "Save this board as a file…",
        "このボードをファイルとして保存…",
    ),
    ("Open a board file…", "ボードファイルを開く…"),
    ("Starter boards", "スターターボード"),
    ("Physics destruction", "物理的な破壊"),
    ("Racing", "レース"),
    ("Sections to fill in for props that break: impact, fracture, collisions, debris", "壊れる小道具のためのセクション：衝突、破壊、接触、破片"),
    ("Sections to fill in for a race: car, track, lighting, motion, crash", "レースのためのセクション：車、コース、照明、動き、クラッシュ"),
    ("Couldn't make {}: {}", "{}を作成できませんでした：{}"),
    (
        "One file with the whole board and its pictures, to send to someone or keep as a backup",
        "ボード全体と画像を1つのファイルにまとめます（送付やバックアップに）",
    ),
    (
        "Saved \u{201c}{}\u{201d} with {} pictures",
        "„{}“ を {} 枚の画像とともに保存しました",
    ),
    (
        "Couldn't save the board file: {}",
        "ボードファイルを保存できませんでした: {}",
    ),
    (
        "Couldn't open that board file: {}",
        "このボードファイルを開けませんでした: {}",
    ),
    (
        "save the board as one file",
        "ボードを1つのファイルとして保存",
    ),
    (
        "this isn't a Core Board file",
        "Core Board のファイルではありません",
    ),
    (
        "it was made by a newer Core Board, or is damaged ({})",
        "新しいバージョンの Core Board で作成されたか、破損しています（{}）",
    ),
    ("it's too big", "ファイルが大きすぎます"),
    ("2 images + Enter", "2枚の画像 + Enter"),
    ("compare them side by side", "並べて比較"),
    ("comparing 2 images", "2枚の画像を比較中"),
    ("Copied {}", "{} をコピーしました"),
    (
        "← → change the second   O overlay   scroll zoom both   drag pan both   Esc back",
        "← → 2枚目を変更   O 重ね合わせ   ホイール 両方ズーム   ドラッグ 両方移動   Esc 戻る",
    ),
    ("Copy", "コピー"),
    ("Duplicate", "複製"),
    ("Rotate", "回転"),
    ("Mirror", "反転"),
    ("Study view", "研究ビュー"),
    ("Extract palette", "パレットを抽出"),
    ("Find similar", "類似画像を探す"),
    ("Caption", "キャプション"),
    ("Open", "開く"),
    ("Edit text", "テキストを編集"),
    ("Unlock", "ロック解除"),
    ("Lock", "ロック"),
    ("Unpin from the screen", "画面から外す"),
    ("Pin to the screen", "画面に固定"),
    ("Ungroup", "グループ解除"),
    ("Group", "グループ化"),
    ("Delete", "削除"),
    ("Add a note", "メモを追加"),
    ("Add an image slot", "画像スロットを追加"),
    ("Fit everything", "すべてを表示"),
    ("Zoom 100%", "ズーム 100%"),
    ("Surprise me", "サプライズ"),
    ("Boards…", "ボード…"),
    ("Export PNG or PDF…", "PNG または PDF を書き出し…"),
    ("Arrows / Shift+arrows", "矢印／Shift+矢印"),
    ("nudge 1 / 10 points", "1／10 ポイント移動"),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Every text the app shows (wrapped in `tr`/`trf` anywhere in the source, plus the
    /// shortcut list and align buttons, which are translated where they're drawn) has a Spanish
    /// line, with the same `{}` placeholders.
    #[test]
    fn every_text_has_spanish() {
        let sources = [
            include_str!("app.rs"),
            include_str!("app/cards.rs"),
            include_str!("app/draw.rs"),
            include_str!("app/focus.rs"),
            include_str!("app/organize.rs"),
            include_str!("app/slots.rs"),
            include_str!("app/updates.rs"),
            include_str!("app/watch.rs"),
            include_str!("app/minimap.rs"),
            include_str!("app/motion.rs"),
            include_str!("board.rs"),
            include_str!("export.rs"),
            include_str!("pdf.rs"),
            include_str!("app/copy.rs"),
            include_str!("app/pdfs.rs"),
            include_str!("app/groups.rs"),
            include_str!("app/context.rs"),
            include_str!("app/loupe.rs"),
            include_str!("app/boardfiles.rs"),
            include_str!("app/tools.rs"),
            include_str!("app/previews.rs"),
            include_str!("app/snip.rs"),
            include_str!("frames.rs"),
            include_str!("app/adjust.rs"),
            include_str!("contact.rs"),
            include_str!("app/sorting.rs"),
            include_str!("boardfile.rs"),
        ];
        let mut missing = Vec::new();
        for source in sources {
            for key in keys(source) {
                // Pure key names ("Ctrl+D", "F / 1") read the same in Spanish.
                let words = key.split(|c: char| !c.is_alphabetic()).any(|w| {
                    w.chars().count() >= 3
                        && !["Ctrl", "Shift", "Alt", "Esc", "Enter", "PNG", "HSV"].contains(&w)
                });
                if words && !spanish().contains_key(key.as_str()) {
                    missing.push(key.clone());
                }
                if words && !catalan().contains_key(key.as_str()) {
                    missing.push(format!("(Catalan) {key}"));
                }
                if words && !french().contains_key(key.as_str()) {
                    missing.push(format!("(French) {key}"));
                }
                if words && !portuguese().contains_key(key.as_str()) {
                    missing.push(format!("(Portuguese) {key}"));
                }
                if words && !german().contains_key(key.as_str()) {
                    missing.push(format!("(German) {key}"));
                }
                if words && !japanese().contains_key(key.as_str()) {
                    missing.push(format!("(Japanese) {key}"));
                }
            }
        }
        assert!(missing.is_empty(), "no Spanish for: {missing:#?}");
        for (en, translated) in SPANISH
            .iter()
            .chain(CATALAN)
            .chain(FRENCH)
            .chain(PORTUGUESE)
            .chain(GERMAN)
            .chain(JAPANESE)
        {
            assert_eq!(
                en.matches("{}").count(),
                translated.matches("{}").count(),
                "{en}"
            );
        }
        assert_eq!(
            spanish().len(),
            SPANISH.len(),
            "an English line is listed twice"
        );
        assert_eq!(
            catalan().len(),
            CATALAN.len(),
            "an English line is listed twice"
        );
        assert_eq!(
            french().len(),
            FRENCH.len(),
            "an English line is listed twice"
        );
        assert_eq!(
            portuguese().len(),
            PORTUGUESE.len(),
            "an English line is listed twice"
        );
        assert_eq!(
            german().len(),
            GERMAN.len(),
            "an English line is listed twice"
        );
        // Both translations cover exactly the same texts.
        let mut es: Vec<&str> = SPANISH.iter().map(|(en, _)| *en).collect();
        let mut ca: Vec<&str> = CATALAN.iter().map(|(en, _)| *en).collect();
        let mut fr: Vec<&str> = FRENCH.iter().map(|(en, _)| *en).collect();
        let mut pt: Vec<&str> = PORTUGUESE.iter().map(|(en, _)| *en).collect();
        es.sort_unstable();
        ca.sort_unstable();
        fr.sort_unstable();
        pt.sort_unstable();
        assert_eq!(es, ca);
        assert_eq!(es, fr);
        assert_eq!(es, pt);
        let mut de: Vec<&str> = GERMAN.iter().map(|(en, _)| *en).collect();
        de.sort_unstable();
        assert_eq!(es, de);
        let mut ja: Vec<&str> = JAPANESE.iter().map(|(en, _)| *en).collect();
        ja.sort_unstable();
        assert_eq!(es, ja);
    }

    /// The literal texts passed to `tr`/`trf`, plus those in the shortcut table and align
    /// buttons, as Rust would read them (line continuations joined, \n and \u{..} decoded).
    fn keys(source: &str) -> Vec<String> {
        let source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let mut keys = Vec::new();
        let mut rest = source;
        let mut in_help = false;
        while let Some(quote) = rest.find('"') {
            let before = &rest[..quote];
            if before.contains("const HELP") {
                in_help = true;
            }
            if before.contains("fn paint_help") {
                in_help = false;
            }
            let call = before.trim_end();
            let wrapped = call.ends_with("tr(") || call.ends_with("trf(");
            let align = call.ends_with("(Align::Left,")
                || call.contains("(Align::") && call.ends_with(',') && !call.ends_with("\",");
            let Some(end) = string_end(&rest[quote + 1..]) else {
                break;
            };
            let literal = &rest[quote + 1..quote + 1 + end];
            if wrapped
                || (in_help && !literal.is_empty())
                || (align && literal.chars().all(char::is_alphabetic))
            {
                keys.push(decode(literal));
            }
            rest = &rest[quote + 1 + end + 1..];
        }
        keys
    }

    fn string_end(s: &str) -> Option<usize> {
        let mut escaped = false;
        for (i, c) in s.char_indices() {
            match c {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '"' => return Some(i),
                _ => {}
            }
        }
        None
    }

    fn decode(literal: &str) -> String {
        let mut out = String::new();
        let mut chars = literal.chars().peekable();
        while let Some(c) = chars.next() {
            if c != '\\' {
                out.push(c);
                continue;
            }
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('\n') => {
                    while chars.peek().is_some_and(|c| c.is_whitespace()) {
                        chars.next();
                    }
                }
                Some('u') => {
                    let code: String = chars.by_ref().skip(1).take_while(|&c| c != '}').collect();
                    if let Some(c) = u32::from_str_radix(&code, 16).ok().and_then(char::from_u32) {
                        out.push(c);
                    }
                }
                Some(other) => out.push(other),
                None => {}
            }
        }
        out
    }

    #[test]
    fn fills_values_in_order() {
        assert_eq!(fill("{} of {}", &[&3, &"7"]), "3 of 7");
        assert_eq!(fill("no values", &[&1]), "no values");
    }
}
