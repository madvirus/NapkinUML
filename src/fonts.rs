//! Fonts for diagram text: the built-in font plus common Windows fonts, loaded on demand.

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

/// Fonts offered in the font lists (display name, file in the Windows font folder).
const CANDIDATES: &[(&str, &str)] = &[
    ("Malgun Gothic", "malgun.ttf"),
    ("Gulim", "gulim.ttc"),
    ("Batang", "batang.ttc"),
    ("Segoe UI", "segoeui.ttf"),
    ("Arial", "arial.ttf"),
    ("Calibri", "calibri.ttf"),
    ("Verdana", "verdana.ttf"),
    ("Tahoma", "tahoma.ttf"),
    ("Times New Roman", "times.ttf"),
    ("Georgia", "georgia.ttf"),
    ("Cambria", "cambria.ttc"),
    ("Consolas", "consola.ttf"),
    ("Courier New", "cour.ttf"),
    ("Comic Sans MS", "comic.ttf"),
];

/// Bold files of the fonts that have one (display name, file in the Windows font folder).
/// Gulim and Batang have none: their text stays regular when Bold is on.
const BOLD_FILES: &[(&str, &str)] = &[
    ("Malgun Gothic", "malgunbd.ttf"),
    ("Segoe UI", "segoeuib.ttf"),
    ("Arial", "arialbd.ttf"),
    ("Calibri", "calibrib.ttf"),
    ("Verdana", "verdanab.ttf"),
    ("Tahoma", "tahomabd.ttf"),
    ("Times New Roman", "timesbd.ttf"),
    ("Georgia", "georgiab.ttf"),
    ("Cambria", "cambriab.ttf"),
    ("Consolas", "consolab.ttf"),
    ("Courier New", "courbd.ttf"),
    ("Comic Sans MS", "comicbd.ttf"),
];

/// The family name of a font's bold face ("Arial:bold"; "default:bold" for the built-in font).
pub fn bold_family(name: Option<&str>) -> String {
    format!("{}:bold", name.unwrap_or("default"))
}

/// The font family marker symbols are drawn in (the system's emoji font first).
pub const MARKER_FAMILY: &str = "marker-emoji";

fn font_dir() -> PathBuf {
    let win = std::env::var_os("WINDIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("C:\\Windows"));
    win.join("Fonts")
}

fn file_for(name: &str) -> Option<PathBuf> {
    CANDIDATES.iter().find(|(n, _)| *n == name).map(|(_, f)| font_dir().join(f))
}

/// Font names whose files exist on this computer.
pub fn available() -> &'static [&'static str] {
    static LIST: OnceLock<Vec<&'static str>> = OnceLock::new();
    LIST.get_or_init(|| CANDIDATES.iter().filter(|(_, f)| font_dir().join(f).exists()).map(|(n, _)| *n).collect())
}

/// Font definitions: egui's built-in fonts, a Hangul fallback, and each wanted font as
/// its own family (falling back to the built-in fonts for missing characters).
/// Returns the definitions, the names that really loaded, and the bold families made (see
/// `bold_family`): one for the built-in font (Malgun Gothic Bold, which has Hangul too) and one
/// for each loaded font with a bold file.
pub fn build(wanted: &[String]) -> (egui::FontDefinitions, Vec<String>, Vec<String>) {
    let mut fonts = egui::FontDefinitions::default();
    // Korean text needs a Hangul font; Windows ships Malgun Gothic.
    let hangul = [font_dir().join("malgun.ttf"), PathBuf::from("/System/Library/Fonts/AppleSDGothicNeo.ttc"), PathBuf::from("/usr/share/fonts/truetype/nanum/NanumGothic.ttf")];
    for c in hangul {
        if let Ok(bytes) = std::fs::read(&c) {
            fonts.font_data.insert("hangul".to_owned(), Arc::new(egui::FontData::from_owned(bytes)));
            for fam in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                fonts.families.entry(fam).or_default().push("hangul".to_owned());
            }
            break;
        }
    }
    // marker symbols missing from egui's own emoji font come from the system's emoji font
    // (drawn in one colour)
    // (drawn in one colour); marker symbols prefer it, as its shapes are bolder
    let emoji = [font_dir().join("seguiemj.ttf"), PathBuf::from("/usr/share/fonts/truetype/noto/NotoEmoji-Regular.ttf")];
    let mut marker = vec![];
    for c in emoji {
        if let Ok(bytes) = std::fs::read(&c) {
            fonts.font_data.insert("emoji-system".to_owned(), Arc::new(egui::FontData::from_owned(bytes)));
            fonts.families.entry(egui::FontFamily::Proportional).or_default().push("emoji-system".to_owned());
            marker.push("emoji-system".to_owned());
            break;
        }
    }
    marker.extend(fonts.families.get(&egui::FontFamily::Proportional).cloned().unwrap_or_default().into_iter().filter(|k| k != "emoji-system"));
    fonts.families.insert(egui::FontFamily::Name(MARKER_FAMILY.into()), marker);
    let base = fonts.families.get(&egui::FontFamily::Proportional).cloned().unwrap_or_default();
    let mut bold = vec![];
    // a bold face: its file first, then the regular fonts for characters it lacks
    let mut add_bold = |fonts: &mut egui::FontDefinitions, family: String, file: PathBuf, rest: &[String]| {
        let Ok(bytes) = std::fs::read(&file) else { return };
        let key = format!("bold:{family}");
        fonts.font_data.insert(key.clone(), Arc::new(egui::FontData::from_owned(bytes)));
        let mut list = vec![key];
        list.extend(rest.iter().cloned());
        fonts.families.insert(egui::FontFamily::Name(family.as_str().into()), list);
        bold.push(family);
    };
    add_bold(&mut fonts, bold_family(None), font_dir().join("malgunbd.ttf"), &base);
    let mut loaded = vec![];
    for name in wanted {
        if name.is_empty() || loaded.contains(name) {
            continue;
        }
        let Some(path) = file_for(name) else { continue };
        let Ok(bytes) = std::fs::read(&path) else { continue };
        let key = format!("font:{name}");
        fonts.font_data.insert(key.clone(), Arc::new(egui::FontData::from_owned(bytes)));
        let mut list = vec![key];
        list.extend(base.iter().cloned());
        if let Some((_, f)) = BOLD_FILES.iter().find(|(n, _)| *n == name.as_str()) {
            add_bold(&mut fonts, bold_family(Some(name)), font_dir().join(f), &list);
        }
        fonts.families.insert(egui::FontFamily::Name(name.as_str().into()), list);
        loaded.push(name.clone());
    }
    (fonts, loaded, bold)
}
