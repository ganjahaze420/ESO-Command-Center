use super::*;
use std::{io::Write, path::Path};
use store::Res;
fn object(bytes: &mut Vec<u8>, offsets: &mut Vec<usize>, body: &str) {
    offsets.push(bytes.len());
    writeln!(bytes, "{} 0 obj\n{body}", offsets.len()).unwrap();
}
mod text_layer;
fn pdf(doc: Doc, dir: &Path) -> Res<Vec<u8>> {
    let mut bytes = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec();
    let mut offsets = vec![];
    object(
        &mut bytes,
        &mut offsets,
        "<< /Type /Catalog /Pages 2 0 R >>\nendobj",
    );
    offsets.push(0);
    let mut pages = vec![];
    let mut layer = text_layer::FontLayer::default();
    offsets.resize(8, 0);
    paper::pages(doc, dir, |pm, lines| {
        let page = offsets.len() + 1;
        pages.push(format!("{page} 0 R"));
        object(&mut bytes,&mut offsets,&format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F 3 0 R >> /XObject << /I {} 0 R >> >> /Contents {} 0 R >>\nendobj",page+2,page+1));
        let mut draw = String::from("q 612 0 0 792 0 0 cm /I Do Q\n");
        layer.draw(&mut draw, lines)?;
        object(
            &mut bytes,
            &mut offsets,
            &format!(
                "<< /Length {} >>\nstream\n{draw}endstream\nendobj",
                draw.len()
            ),
        );
        let mut zip = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
        let mut rgb = Vec::with_capacity(pm.width() as usize * 3);
        for row in pm.data().chunks_exact(pm.width() as usize * 4) {
            rgb.clear();
            for p in row.chunks_exact(4) {
                rgb.extend_from_slice(&[p[2], p[1], p[0]])
            }
            zip.write_all(&rgb).map_err(|e| e.to_string())?;
        }
        let compressed = zip.finish().map_err(|e| e.to_string())?;
        object(&mut bytes,&mut offsets,&format!("<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /FlateDecode /Length {} >>\nstream",pm.width(),pm.height(),compressed.len()));
        bytes.extend_from_slice(&compressed);
        bytes.extend_from_slice(b"\nendstream\nendobj\n");
        if bytes.len() > 128 << 20 {
            return Err("PDF exceeds 128 MiB.".into());
        }
        Ok(())
    })?;
    layer.embed(&mut bytes, &mut offsets)?;
    if bytes.len() > 128 << 20 {
        return Err("PDF exceeds 128 MiB.".into());
    }
    offsets[1] = bytes.len();
    writeln!(
        bytes,
        "2 0 obj\n<< /Type /Pages /Count {} /Kids [{}] >>\nendobj",
        pages.len(),
        pages.join(" ")
    )
    .unwrap();
    let start = bytes.len();
    let n = offsets.len() + 1;
    writeln!(bytes, "xref\n0 {n}\n0000000000 65535 f ").unwrap();
    for off in offsets {
        writeln!(bytes, "{off:010} 00000 n ").unwrap()
    }
    writeln!(
        bytes,
        "trailer\n<< /Size {n} /Root 1 0 R >>\nstartxref\n{start}\n%%EOF"
    )
    .unwrap();
    Ok(bytes)
}
impl Editor {
    fn print_doc(&self, selection: bool) -> Res<Doc> {
        if selection {
            let range = self.f.range();
            if range.is_empty() {
                return Err("Select text first.".into());
            }
            if self.source {
                return Ok(formats::markdown(&self.f.selected()));
            }
            let mut atoms = self.f.doc.0[range.clone()].to_vec();
            if atoms.last().is_some_and(|a| a.end.is_none()) {
                let mut end = self.f.doc.0[self.f.doc.end(range.end)].clone();
                if let Some(b) = &mut end.end {
                    b.image.clear();
                }
                atoms.push(end)
            }
            return Ok(Doc(atoms));
        }

        let mut d = if self.source {
            formats::markdown(&self.f.doc.text())
        } else {
            self.f.doc.clone()
        };
        let title = self.note().title.trim();
        if !title.is_empty()
            && title != "Untitled"
            && d.rows().next().is_none_or(|(a, _)| string(a) != title)
        {
            let mut t = Doc::plain(title);
            t.0.last_mut().unwrap().end.as_mut().unwrap().kind = 1;
            t.0.append(&mut d.0);
            d = t;
        }
        Ok(d)
    }
    pub(super) fn export_pdf(&mut self, path: &Path, selection: bool) -> Res<()> {
        if !path
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("pdf"))
        {
            return Err("Choose a filename ending in .pdf".into());
        }
        let parent = path
            .parent()
            .ok_or("Choose a folder")?
            .canonicalize()
            .map_err(|e| e.to_string())?;
        let root = self.dir.parent().unwrap_or(&self.dir);
        if root.exists() && parent.starts_with(root.canonicalize().map_err(|e| e.to_string())?) {
            return Err("Save outside the workspace.".into());
        }
        let b = pdf(self.print_doc(selection)?, &self.dir)?;
        store::atomic(path, &b)?;
        self.status = format!("PDF saved to {}", path.display());
        self.tool = 0;
        Ok(())
    }
    pub(super) fn print_task(&mut self, selection: bool) -> Task<Msg> {
        let dir = self.dir.clone();
        let doc = match self.print_doc(selection) {
            Ok(doc) => doc,
            Err(e) => {
                self.status = e;
                return Task::none();
            }
        };
        self.status = "Preparing print job…".into();
        Task::perform(
            async move { send(doc, &dir).unwrap_or_else(|e| format!("Could not print. {e}")) },
            |s| Extra(extra::Action::Printed(s)),
        )
    }
}
#[cfg(unix)]
fn send(doc: Doc, dir: &Path) -> Res<String> {
    use std::process::{Command, Stdio};
    let bytes = pdf(doc, dir)?;
    let mut queue = Command::new("/usr/bin/lp");
    #[cfg(target_os = "linux")]
    queue.args(["-h", "/run/cups/cups.sock"]);
    #[cfg(target_os = "macos")]
    queue.env_remove("CUPS_SERVER");
    let mut child = queue
        .args(["-t", "ESO Command Center note", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Check CUPS and your default printer. {e}"))?;
    let result = child.stdin.take().unwrap().write_all(&bytes);
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_owned());
    }
    result.map_err(|e| e.to_string())?;
    Ok("Sent to the default print queue.".into())
}
#[cfg(windows)]
fn send(doc: Doc, dir: &Path) -> Res<String> {
    use std::{mem::size_of, ptr::null};
    use windows_sys::Win32::{
        Graphics::{Gdi::*, Printing::GetDefaultPrinterW},
        Storage::Xps::*,
    };
    let mut name = [0u16; 1024];
    let mut len = name.len() as u32;
    let title: Vec<u16> = "ESO Command Center note\0".encode_utf16().collect();
    // SAFETY: the printer API receives bounded UTF-16 buffers. The device context
    // lives through EndDoc or AbortDoc. Each draw borrows the complete BGRA page.
    unsafe {
        if GetDefaultPrinterW(name.as_mut_ptr(), &mut len) == 0 {
            return Err("Choose a default printer in Windows.".into());
        }
        let dc = CreateDCW(null(), name.as_ptr(), null(), null());
        if dc.is_null() {
            return Err("Could not open the default printer.".into());
        }
        let info = DOCINFOW {
            cbSize: size_of::<DOCINFOW>() as i32,
            lpszDocName: title.as_ptr(),
            ..Default::default()
        };
        if StartDocW(dc, &info) <= 0 {
            DeleteDC(dc);
            return Err("Print job cancelled or unavailable.".into());
        }
        let result = paper::pages(doc, dir, |pm, _| {
            let (w, h) = (pm.width() as i32, pm.height() as i32);
            let (pw, ph) = (
                GetDeviceCaps(dc, HORZRES as i32),
                GetDeviceCaps(dc, VERTRES as i32),
            );
            let scale = (pw as f32 / w as f32).min(ph as f32 / h as f32);
            let (dw, dh) = ((w as f32 * scale) as i32, (h as f32 * scale) as i32);
            let mut bmi = BITMAPINFO::default();
            bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            bmi.bmiHeader.biWidth = w;
            bmi.bmiHeader.biHeight = -h;
            bmi.bmiHeader.biPlanes = 1;
            bmi.bmiHeader.biBitCount = 32;
            if StartPage(dc) <= 0
                || StretchDIBits(
                    dc,
                    (pw - dw) / 2,
                    (ph - dh) / 2,
                    dw,
                    dh,
                    0,
                    0,
                    w,
                    h,
                    pm.data().as_ptr().cast(),
                    &bmi,
                    DIB_RGB_COLORS,
                    SRCCOPY,
                ) <= 0
                || EndPage(dc) <= 0
            {
                return Err("Printer did not accept a page.".into());
            }
            Ok(())
        });
        let ok = if result.is_ok() {
            EndDoc(dc) > 0
        } else {
            AbortDoc(dc);
            false
        };
        DeleteDC(dc);
        result?;
        if !ok {
            return Err("Printer did not confirm the job.".into());
        }
    }
    Ok("Sent to the default Windows printer.".into())
}
#[test]
fn pdf_pages() {
    crate::typography::test_font();
    let b = pdf(
        Doc::plain(&"One printable checklist line · Café 雪\n".repeat(70)),
        Path::new("."),
    )
    .unwrap();
    assert!(b.windows(10).any(|w| w == b"/ToUnicode"));
    assert!(b.starts_with(b"%PDF-"));
    assert!(b.ends_with(b"%%EOF\n"));
    assert!(b.windows(11).filter(|s| *s == b"/Type /Page").count() >= 3);
    if std::env::var_os("ESO_PREVIEW_PNG").is_some() {
        std::fs::write("target/note-preview.pdf", b).unwrap();
    }
}
#[test]
fn export_only_selected_text() {
    let mut e = Editor::open(crate::test_support::temp_dir("selected"));
    e.f = Frame::new(Doc::plain("prefix chosen suffix"));
    assert!(e.print_doc(true).is_err());
    e.f.go(7, false);
    e.f.go(13, true);
    assert_eq!(e.print_doc(true).unwrap().text(), "chosen");
}
