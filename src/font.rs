//! Only live sessions get a font controller. Clones share a single restore guard.
use std::io;

#[cfg(any(windows, test))]
pub mod profile;

#[derive(Clone, Default)]
pub enum Host {
    #[default]
    Detached,
    External,
    #[cfg(windows)]
    Console(std::sync::Arc<std::sync::Mutex<crate::platform::ConsoleFont>>),
    #[cfg(any(windows, test))]
    WindowsTerminal(profile::Profile),
}

impl Host {
    #[cfg(not(windows))]
    pub(crate) fn attach(_: Option<u16>, _: bool) -> Self {
        Self::External
    }

    #[cfg(windows)]
    pub(crate) fn attach(size: Option<u16>, explicit: bool) -> Self {
        if std::env::var_os("WT_SESSION").is_some() {
            return profile::Profile::current().map_or_else(
                |error| {
                    crate::diagnostics::log_error(&format!("Terminal profile: {error}"));
                    Self::External
                },
                Self::WindowsTerminal,
            );
        }
        Self::console(crate::platform::ConsoleFont::capture(), size, explicit)
    }

    #[cfg(windows)]
    fn console(
        captured: io::Result<crate::platform::ConsoleFont>,
        size: Option<u16>,
        explicit: bool,
    ) -> Self {
        let Ok(mut font) = captured else {
            return Self::External;
        };
        if explicit || size.is_some_and(|points| points > font.original_points()) {
            if let Err(error) = font.apply(size) {
                crate::diagnostics::log_error(&format!("Console font: {error}"));
            }
        }
        Self::Console(std::sync::Arc::new(std::sync::Mutex::new(font)))
    }

    #[cfg_attr(
        not(windows),
        expect(
            clippy::unnecessary_wraps,
            reason = "Windows console font preview returns io::Error"
        )
    )]
    pub(crate) fn preview(&self, size: Option<u16>) -> io::Result<&'static str> {
        match self {
            #[cfg(windows)]
            Self::Console(font) => {
                font.lock()
                    .map_err(|_error| io::Error::other("Font unavailable"))?
                    .apply(size)?;
                Ok("Font applied. Shift+F9 saves it for future sessions.")
            }
            #[cfg(any(windows, test))]
            Self::WindowsTerminal(_) => {
                Ok("Shift+F9 saves the font. Reopen the FunnyFileManager profile.")
            }
            Self::External if size.is_none() => Ok("Using the terminal font. Shift+F9 saves it."),
            Self::External => {
                Ok("This terminal controls its own font. Shift+F9 saves the preference.")
            }
            Self::Detached => Ok("Font preference set. Shift+F9 saves it."),
        }
    }

    #[cfg_attr(
        not(any(windows, test)),
        expect(
            clippy::unnecessary_wraps,
            reason = "Windows Terminal profile writes can return io::Error"
        )
    )]
    pub(crate) fn saved(&self, size: Option<u16>) -> io::Result<Option<&'static str>> {
        match self {
            #[cfg(any(windows, test))]
            Self::WindowsTerminal(profile) => {
                profile.update(size)?;
                Ok(Some(
                    "Saved. Reopen Windows Terminal with the FunnyFileManager profile.",
                ))
            }
            Self::External if size.is_some() => {
                Ok(Some("Saved. This terminal controls its own font."))
            }
            _ => Ok(None),
        }
    }
}

#[cfg(test)]
mod tests;
