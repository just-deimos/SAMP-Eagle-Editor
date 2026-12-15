use super::super::*;

const LANGUAGE_KEY: &str = "ui_language";
static RUSSIAN_UI: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum UiLanguage {
    #[default]
    English,
    Russian,
}

impl UiLanguage {
    const ALL: [Self; 2] = [Self::English, Self::Russian];

    fn from_preference(value: Option<&str>) -> Self {
        match value {
            Some("ru") => Self::Russian,
            _ => Self::English,
        }
    }

    fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Russian => "ru",
        }
    }

    pub(crate) fn write_preference(self, values: &mut BTreeMap<String, String>) {
        values.insert(LANGUAGE_KEY.into(), self.code().into());
    }

    fn name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Russian => "Русский",
        }
    }

    pub(crate) fn text(self, english: &str) -> &str {
        if self == Self::English {
            return english;
        }
        russian_messages().get(english).copied().unwrap_or(english)
    }
}

fn russian_messages() -> &'static HashMap<&'static str, &'static str> {
    static MESSAGES: OnceLock<HashMap<&str, &str>> = OnceLock::new();
    MESSAGES.get_or_init(|| {
        include_str!("localization/ru.tsv")
            .lines()
            .filter_map(|line| line.split_once('\t'))
            .collect()
    })
}

pub(crate) fn tr(english: &str) -> &str {
    ui_language().text(english)
}

pub(crate) fn ui_language() -> UiLanguage {
    if RUSSIAN_UI.load(Ordering::Relaxed) {
        UiLanguage::Russian
    } else {
        UiLanguage::English
    }
}

pub(crate) fn load_ui_language() {
    let values = load_preferences();
    set_ui_language(UiLanguage::from_preference(
        values.get(LANGUAGE_KEY).map(String::as_str),
    ));
}

pub(crate) fn set_ui_language(language: UiLanguage) {
    RUSSIAN_UI.store(language == UiLanguage::Russian, Ordering::Relaxed);
}

pub(crate) fn save_ui_language(language: UiLanguage) -> std::io::Result<()> {
    if language == ui_language() {
        return Ok(());
    }
    let mut values = load_preferences();
    language.write_preference(&mut values);
    save_preferences_checked(&values)?;
    set_ui_language(language);
    Ok(())
}

macro_rules! ui_format {
    ($english:literal, $russian:literal $(, $arg:expr)* $(,)?) => {
        match $crate::ui::ui_language() {
            $crate::ui::UiLanguage::English => format!($english $(, $arg)*),
            $crate::ui::UiLanguage::Russian => format!($russian $(, $arg)*),
        }
    };
}
pub(crate) use ui_format;

const CHOICE_WIDTH: f32 = 84.0;
const CHOICE_GAP: f32 = 6.0;

fn language_button(origin: Vec2, index: usize) -> Rect {
    Rect::new(
        origin.x + index as f32 * (CHOICE_WIDTH + CHOICE_GAP),
        origin.y,
        CHOICE_WIDTH,
        30.0,
    )
}

pub(crate) fn draw_language_choices(font: &Font, origin: Vec2, current: UiLanguage) {
    for (index, language) in UiLanguage::ALL.into_iter().enumerate() {
        draw_dialog_button(
            font,
            language_button(origin, index),
            language.name(),
            language == current,
        );
    }
}

pub(crate) fn clicked_language(origin: Vec2, mouse: Vec2) -> Option<UiLanguage> {
    UiLanguage::ALL
        .into_iter()
        .enumerate()
        .find_map(|(index, language)| {
            language_button(origin, index)
                .contains(mouse)
                .then_some(language)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_preferences_default_to_english_and_round_trip() {
        assert_eq!(UiLanguage::from_preference(None), UiLanguage::English);
        assert_eq!(
            UiLanguage::from_preference(Some("unknown")),
            UiLanguage::English
        );
        for language in UiLanguage::ALL {
            let mut values = BTreeMap::new();
            language.write_preference(&mut values);
            assert_eq!(
                UiLanguage::from_preference(values.get(LANGUAGE_KEY).map(String::as_str)),
                language
            );
        }
    }

    #[test]
    fn bundled_ui_fonts_contain_the_russian_alphabet() {
        for bytes in [
            include_bytes!("../../assets/fonts/NotoSans-Regular.ttf").as_slice(),
            include_bytes!("../../assets/fonts/NotoSans-Bold.ttf").as_slice(),
        ] {
            let font = fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default()).unwrap();
            assert!(
                ('А'..='я')
                    .chain(['Ё', 'ё'])
                    .all(|ch| font.lookup_glyph_index(ch) != 0)
            );
        }
    }

    #[test]
    fn russian_catalog_has_unique_keys_and_english_fallback() {
        let rows: Vec<_> = include_str!("localization/ru.tsv").lines().collect();
        assert!(rows.iter().all(|row| {
            row.split_once('\t').is_some_and(|(key, value)| {
                !key.is_empty() && !value.is_empty() && !value.contains('\t')
            })
        }));
        assert_eq!(rows.len(), russian_messages().len());
        assert_eq!(
            UiLanguage::Russian.text("Default SA Map"),
            "Карта SA по умолчанию"
        );
        assert_eq!(UiLanguage::English.text("Default SA Map"), "Default SA Map");
        assert_eq!(UiLanguage::Russian.text("example.dff"), "example.dff");
    }
}
