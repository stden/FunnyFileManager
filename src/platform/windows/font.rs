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
        Self::capture_with(console_dpi()?, read_font, write_font)
    }

    fn capture_with(
        dpi: NonZeroU32,
        read: fn(&OwnedHandle, &mut FontInfo) -> i32,
        write: fn(&OwnedHandle, &FontInfo) -> i32,
    ) -> io::Result<Self> {
        let output = io::stdout().as_handle().try_clone_to_owned()?;
        let mut original = FontInfo {
            cbSize: u32::try_from(size_of::<FontInfo>()).map_err(io::Error::other)?,
            ..FontInfo::default()
        };
        check_result(read(&output, &mut original))?;
        Ok(Self::new(
            original,
            dpi,
            Box::new(move |font| check_result(write(&output, font))),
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
    let visible =
        io::stdout().is_terminal() && !window.is_null() && unsafe { IsWindowVisible(window) } != 0;
    // SAFETY: The borrowed window handle is queried only. An invalid window returns zero.
    let dpi = unsafe { GetDpiForWindow(window) };
    visible_dpi(visible, dpi)
}

fn visible_dpi(visible: bool, dpi: u32) -> io::Result<NonZeroU32> {
    NonZeroU32::new(dpi)
        .filter(|_| visible)
        .ok_or_else(|| io::ErrorKind::Unsupported.into())
}

fn check_result(success: i32) -> io::Result<()> {
    if success == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[allow(
    unsafe_code,
    reason = "std cannot read the console screen buffer's font"
)]
fn read_font(output: &OwnedHandle, font: &mut FontInfo) -> i32 {
    // SAFETY: The handle remains open and font points to a writable structure
    // whose byte size is initialized as required by the console API.
    unsafe { GetCurrentConsoleFontEx(output.as_raw_handle(), 0, font) }
}

#[allow(unsafe_code, reason = "std cannot resize or restore console fonts")]
fn write_font(output: &OwnedHandle, font: &FontInfo) -> i32 {
    // SAFETY: The screen buffer handle remains open and the initialized font
    // read from the same buffer lives for the entire synchronous call.
    unsafe { SetCurrentConsoleFontEx(output.as_raw_handle(), 0, font) }
}

#[cfg(test)]
mod tests;
