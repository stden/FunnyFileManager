//! Keep the classic Windows console's original font for the lifetime of a live session.

use std::io::{self, IsTerminal};
use std::num::NonZeroU32;
use std::os::windows::io::{AsHandle, AsRawHandle, OwnedHandle};
use windows_sys::Win32::System::Console::{
    GetConsoleWindow, GetCurrentConsoleFontEx, SetCurrentConsoleFontEx,
    CONSOLE_FONT_INFOEX as FontInfo, COORD,
};
use windows_sys::Win32::UI::{HiDpi::GetDpiForWindow, WindowsAndMessaging::IsWindowVisible};

type SetFont = Box<dyn Fn(&FontInfo) -> io::Result<()> + Send + Sync>;

/// A session-scoped font change on the original screen buffer.
pub struct ConsoleFont {
    original: FontInfo,
    dpi: NonZeroU32,
    height: i16,
    set: SetFont,
}

impl ConsoleFont {
    /// Hidden pseudoconsole windows cannot change the terminal emulator's font.
    pub fn capture() -> io::Result<Self> {
        let dpi = console_dpi()?;
        let output = io::stdout().as_handle().try_clone_to_owned()?;
        let original = read_font(&output)?;
        Ok(Self::new(
            original,
            dpi,
            Box::new(move |font| write_font(&output, font)),
        ))
    }

    fn new(original: FontInfo, dpi: NonZeroU32, set: SetFont) -> Self {
        Self {
            original,
            dpi,
            height: original.dwFontSize.Y,
            set,
        }
    }

    /// Round the initial cell height back to points for the default-size comparison.
    pub fn original_points(&self) -> u16 {
        let height = u64::from(self.original.dwFontSize.Y.unsigned_abs());
        let dpi = std::num::NonZeroU64::from(self.dpi);
        u16::try_from((height * 72 + dpi.get() / 2) / dpi).unwrap_or(u16::MAX)
    }

    /// Use the original typeface and weight. `None` restores the exact original font.
    pub fn apply(&mut self, size: Option<u16>) -> io::Result<()> {
        let mut next = self.original;
        if let Some(points) = size {
            let height = pixel_height(points, self.dpi)?;
            if height != self.original.dwFontSize.Y {
                // Let the console use the face's natural width at this height.
                next.dwFontSize = COORD { X: 0, Y: height };
            }
        }
        if next.dwFontSize.Y != self.height {
            (self.set)(&next)?;
            self.height = next.dwFontSize.Y;
        }
        Ok(())
    }
}

impl Drop for ConsoleFont {
    fn drop(&mut self) {
        // Final best-effort cleanup, including when the window was already closed.
        // Callers that need the OS error can restore explicitly via apply(None).
        drop(self.apply(None));
    }
}

fn pixel_height(points: u16, dpi: NonZeroU32) -> io::Result<i16> {
    if !(8..=36).contains(&points) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let pixels = (u64::from(points) * u64::from(dpi.get()) + 36) / 72;
    i16::try_from(pixels)
        .ok()
        .filter(|&value| value > 0)
        .ok_or_else(|| io::ErrorKind::InvalidInput.into())
}

#[allow(
    unsafe_code,
    reason = "std cannot query console window visibility or DPI"
)]
fn console_dpi() -> io::Result<NonZeroU32> {
    // SAFETY: This query takes no pointers and returns a borrowed window handle.
    let window = unsafe { GetConsoleWindow() };
    // SAFETY: The handle came from Windows and is only queried, never released.
    if !io::stdout().is_terminal() || window.is_null() || unsafe { IsWindowVisible(window) } == 0 {
        return Err(io::ErrorKind::Unsupported.into());
    }
    // SAFETY: The visible console's handle is borrowed for this query only.
    let dpi = unsafe { GetDpiForWindow(window) };
    NonZeroU32::new(dpi).ok_or_else(|| io::ErrorKind::Unsupported.into())
}

#[allow(
    unsafe_code,
    reason = "std cannot read the console screen buffer's font"
)]
fn read_font(output: &OwnedHandle) -> io::Result<FontInfo> {
    let mut font = FontInfo {
        cbSize: u32::try_from(size_of::<FontInfo>()).map_err(io::Error::other)?,
        ..FontInfo::default()
    };
    // SAFETY: The handle remains open and font points to a writable structure
    // whose byte size is initialized as required by the console API.
    if unsafe { GetCurrentConsoleFontEx(output.as_raw_handle(), 0, &raw mut font) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(font)
}

#[allow(unsafe_code, reason = "std cannot resize or restore console fonts")]
fn write_font(output: &OwnedHandle, font: &FontInfo) -> io::Result<()> {
    // SAFETY: The screen buffer handle remains open and the initialized font
    // read from the same buffer lives for the entire synchronous call.
    if unsafe { SetCurrentConsoleFontEx(output.as_raw_handle(), 0, font) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(test)]
mod tests;
