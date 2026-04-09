use std::fmt::Write as FmtWrite;
use std::io;
use std::io::Write as IoWrite;

use ratatui::backend::Backend;
use ratatui::buffer::Cell;
use ratatui::layout::{Rect, Size};
use ratatui::style::{Color, Modifier};
use tokio::sync::mpsc;

pub struct SshBackend {
    buf: Vec<u8>,
    writer: mpsc::UnboundedSender<Vec<u8>>,
    width: u16,
    height: u16,
}

impl SshBackend {
    pub fn new(writer: mpsc::UnboundedSender<Vec<u8>>, width: u16, height: u16) -> Self {
        Self {
            buf: Vec::with_capacity(4096),
            writer,
            width,
            height,
        }
    }

    pub fn resize(&mut self, width: u16, height: u16) {
        self.width = width;
        self.height = height;
    }

    pub fn enter_alternate_screen(&mut self) {
        self.buf.extend_from_slice(b"\x1b[?1049h");
    }

    pub fn leave_alternate_screen(&mut self) {
        // Exit alternate screen, show cursor, reset all SGR attributes
        self.buf.extend_from_slice(b"\x1b[?1049l\x1b[?25h\x1b[0m");
    }
}

impl Backend for SshBackend {
    fn draw<'a, I>(&mut self, content: I) -> io::Result<()>
    where
        I: Iterator<Item = (u16, u16, &'a Cell)>,
    {
        let mut sgr = String::with_capacity(64);
        for (x, y, cell) in content {
            // Move cursor (1-indexed)
            write!(&mut self.buf, "\x1b[{};{}H", y + 1, x + 1)?;

            // Build SGR sequence
            sgr.clear();
            sgr.push_str("\x1b[0");
            append_fg(&mut sgr, cell.fg);
            append_bg(&mut sgr, cell.bg);
            append_modifiers(&mut sgr, cell.modifier);
            sgr.push('m');

            self.buf.extend_from_slice(sgr.as_bytes());
            self.buf.extend_from_slice(cell.symbol().as_bytes());
        }
        // Reset style at end
        self.buf.extend_from_slice(b"\x1b[0m");
        Ok(())
    }

    fn hide_cursor(&mut self) -> io::Result<()> {
        self.buf.extend_from_slice(b"\x1b[?25l");
        Ok(())
    }

    fn show_cursor(&mut self) -> io::Result<()> {
        self.buf.extend_from_slice(b"\x1b[?25h");
        Ok(())
    }

    fn get_cursor(&mut self) -> io::Result<(u16, u16)> {
        Ok((0, 0))
    }

    fn set_cursor(&mut self, x: u16, y: u16) -> io::Result<()> {
        write!(&mut self.buf, "\x1b[{};{}H", y + 1, x + 1)?;
        Ok(())
    }

    fn clear(&mut self) -> io::Result<()> {
        self.buf.extend_from_slice(b"\x1b[2J\x1b[H");
        Ok(())
    }

    fn size(&self) -> io::Result<Rect> {
        Ok(Rect::new(0, 0, self.width, self.height))
    }

    fn window_size(&mut self) -> io::Result<ratatui::backend::WindowSize> {
        Ok(ratatui::backend::WindowSize {
            columns_rows: Size::new(self.width, self.height),
            pixels: Size::new(0, 0),
        })
    }

    fn flush(&mut self) -> io::Result<()> {
        if !self.buf.is_empty() {
            let data = std::mem::take(&mut self.buf);
            self.writer.send(data).map_err(|_| {
                io::Error::new(io::ErrorKind::BrokenPipe, "SSH channel closed")
            })?;
        }
        Ok(())
    }
}

fn append_fg(sgr: &mut String, color: Color) {
    match color {
        Color::Reset => sgr.push_str(";39"),
        Color::Black => sgr.push_str(";30"),
        Color::Red => sgr.push_str(";31"),
        Color::Green => sgr.push_str(";32"),
        Color::Yellow => sgr.push_str(";33"),
        Color::Blue => sgr.push_str(";34"),
        Color::Magenta => sgr.push_str(";35"),
        Color::Cyan => sgr.push_str(";36"),
        Color::Gray => sgr.push_str(";37"),
        Color::DarkGray => sgr.push_str(";90"),
        Color::LightRed => sgr.push_str(";91"),
        Color::LightGreen => sgr.push_str(";92"),
        Color::LightYellow => sgr.push_str(";93"),
        Color::LightBlue => sgr.push_str(";94"),
        Color::LightMagenta => sgr.push_str(";95"),
        Color::LightCyan => sgr.push_str(";96"),
        Color::White => sgr.push_str(";97"),
        Color::Indexed(i) => {
            let _ = write!(sgr, ";38;5;{i}");
        }
        Color::Rgb(r, g, b) => {
            let _ = write!(sgr, ";38;2;{r};{g};{b}");
        }
    }
}

fn append_bg(sgr: &mut String, color: Color) {
    match color {
        Color::Reset => sgr.push_str(";49"),
        Color::Black => sgr.push_str(";40"),
        Color::Red => sgr.push_str(";41"),
        Color::Green => sgr.push_str(";42"),
        Color::Yellow => sgr.push_str(";43"),
        Color::Blue => sgr.push_str(";44"),
        Color::Magenta => sgr.push_str(";45"),
        Color::Cyan => sgr.push_str(";46"),
        Color::Gray => sgr.push_str(";47"),
        Color::DarkGray => sgr.push_str(";100"),
        Color::LightRed => sgr.push_str(";101"),
        Color::LightGreen => sgr.push_str(";102"),
        Color::LightYellow => sgr.push_str(";103"),
        Color::LightBlue => sgr.push_str(";104"),
        Color::LightMagenta => sgr.push_str(";105"),
        Color::LightCyan => sgr.push_str(";106"),
        Color::White => sgr.push_str(";107"),
        Color::Indexed(i) => {
            let _ = write!(sgr, ";48;5;{i}");
        }
        Color::Rgb(r, g, b) => {
            let _ = write!(sgr, ";48;2;{r};{g};{b}");
        }
    }
}

fn append_modifiers(sgr: &mut String, modifier: Modifier) {
    if modifier.contains(Modifier::BOLD) {
        sgr.push_str(";1");
    }
    if modifier.contains(Modifier::DIM) {
        sgr.push_str(";2");
    }
    if modifier.contains(Modifier::ITALIC) {
        sgr.push_str(";3");
    }
    if modifier.contains(Modifier::UNDERLINED) {
        sgr.push_str(";4");
    }
    if modifier.contains(Modifier::SLOW_BLINK) {
        sgr.push_str(";5");
    }
    if modifier.contains(Modifier::RAPID_BLINK) {
        sgr.push_str(";6");
    }
    if modifier.contains(Modifier::REVERSED) {
        sgr.push_str(";7");
    }
    if modifier.contains(Modifier::HIDDEN) {
        sgr.push_str(";8");
    }
    if modifier.contains(Modifier::CROSSED_OUT) {
        sgr.push_str(";9");
    }
}

