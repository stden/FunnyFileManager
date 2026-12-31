//! Purpose: The colour slots of a theme and a palette that fills all of them.

use ratatui::style::Color;

macro_rules! slots {
    ($($slot:ident = $name:literal,)*) => {
        /// One colour a theme chooses, named as theme files spell it.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Slot {
            $($slot,)*
        }

        impl Slot {
            pub const ALL: [Self; [$($name),*].len()] = [$(Self::$slot),*];

            #[must_use]
            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$slot => $name,)*
                }
            }

            #[must_use]
            pub fn named(name: &str) -> Option<Self> {
                Self::ALL.into_iter().find(|slot| slot.name() == name)
            }
        }
    };
}

slots! {
    PanelBg = "panel_bg",
    PanelText = "panel_text",
    PanelFrame = "panel_frame",
    PanelFile = "panel_file",
    PanelInfo = "panel_info",
    PanelDirectory = "panel_directory",
    PanelExecutable = "panel_executable",
    PanelHidden = "panel_hidden",
    PanelIgnored = "panel_ignored",
    PanelDirtyRepo = "panel_dirty_repo",
    PanelMarked = "panel_marked",
    PanelHotkey = "panel_hotkey",
    CursorBg = "cursor_bg",
    CursorFg = "cursor_fg",
    CursorMarked = "cursor_marked",
    TitleBg = "title_bg",
    TitleFg = "title_fg",
    MenuBg = "menu_bg",
    MenuFg = "menu_fg",
    MenuHotkey = "menu_hotkey",
    PopupBg = "popup_bg",
    PopupFg = "popup_fg",
    SelectedBg = "selected_bg",
    SelectedFg = "selected_fg",
    KeybarBg = "keybar_bg",
    KeybarFg = "keybar_fg",
    KeybarNumberBg = "keybar_number_bg",
    KeybarNumberFg = "keybar_number_fg",
    DialogBg = "dialog_bg",
    DialogFg = "dialog_fg",
    FieldBg = "field_bg",
    FieldFg = "field_fg",
    ButtonBg = "button_bg",
    ButtonFg = "button_fg",
    ErrorBg = "error_bg",
    ErrorFg = "error_fg",
    ErrorHotkey = "error_hotkey",
    ShadowBg = "shadow_bg",
    ShadowFg = "shadow_fg",
    CodeText = "code_text",
    CodeKeyword = "code_keyword",
    CodeString = "code_string",
    CodeNumber = "code_number",
    CodeComment = "code_comment",
    CodeType = "code_type",
    CodeTag = "code_tag",
    CodeUrl = "code_url",
}

/// A colour for every slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette([Color; Slot::ALL.len()]);

impl Palette {
    pub(super) fn from_tables(tables: &[&[(Slot, Color)]]) -> Self {
        let mut palette = Self([Color::Reset; Slot::ALL.len()]);
        for &(slot, color) in tables.iter().copied().flatten() {
            palette.set(slot, color);
        }
        palette
    }

    #[must_use]
    pub fn get(&self, slot: Slot) -> Color {
        Slot::ALL
            .into_iter()
            .zip(self.0)
            .find(|(found, _)| *found == slot)
            .map_or(Color::Reset, |(_, color)| color)
    }

    pub(super) fn set(&mut self, slot: Slot, color: Color) {
        for (found, entry) in Slot::ALL.into_iter().zip(&mut self.0) {
            if found == slot {
                *entry = color;
            }
        }
    }

    #[must_use]
    pub fn map(self, convert: fn(Color) -> Color) -> Self {
        Self(self.0.map(convert))
    }
}
