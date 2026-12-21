// Keep Iced's exact page image. Add an invisible, selectable Unicode layer.
use super::{paper::PrintLine, Res};
use std::{collections::BTreeMap, fmt::Write as _, io::Write as _};
#[derive(Default)]
pub(super) struct FontLayer(BTreeMap<char, u16>);
impl FontLayer {
    pub fn draw(&mut self, out: &mut String, lines: Vec<PrintLine>) -> Res<()> {
        out.push_str("BT 3 Tr\n");
        for line in lines {
            let n = line.text.chars().count();
            if n == 0 || line.width <= 0. {
                continue;
            }
            let scale = line.width * 0.75 / n as f32;
            write!(
                out,
                "/F 1 Tf {scale:.4} 0 0 {:.3} {:.3} {:.3} Tm <",
                line.height * 0.56,
                line.x * 0.75,
                792. - line.y * 0.75
            )
            .unwrap();
            for c in line.text.chars() {
                let id = u16::try_from(self.0.len() + 1)
                    .map_err(|_| "Too many distinct characters for one PDF.")?;
                write!(out, "{:04X}", self.0.entry(c).or_insert(id)).unwrap();
            }
            out.push_str("> Tj\n");
        }
        out.push_str("ET\n");
        Ok(())
    }
    pub fn embed(self, b: &mut Vec<u8>, offsets: &mut [usize]) -> Res<()> {
        use skrifa::MetadataProvider;
        let font = include_bytes!("../../../assets/fonts/ECCSans-Medium.ttf");
        let face = skrifa::FontRef::new(font).map_err(|_| "Unable to read embedded PDF font.")?;
        let cmap = face.charmap();
        let mut gids = vec![0; (self.0.len() + 1) * 2];
        let mut map=String::from("/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n/CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def\n/CMapName /ECCUnicode def\n/CMapType 2 def\n1 begincodespacerange\n<0000> <FFFF>\nendcodespacerange\n");
        for block in self.0.into_iter().collect::<Vec<_>>().chunks(100) {
            writeln!(map, "{} beginbfchar", block.len()).unwrap();
            for &(c, id) in block {
                let i = id as usize * 2;
                let gid = cmap.map(c).map_or(0, |g| g.to_u32() as u16);
                gids[i..i + 2].copy_from_slice(&gid.to_be_bytes());
                write!(map, "<{id:04X}> <").unwrap();
                for u in c.encode_utf16(&mut [0; 2]) {
                    write!(map, "{u:04X}").unwrap();
                }
                map.push_str(">\n");
            }
            map.push_str("endbfchar\n");
        }
        map.push_str("endcmap\nCMapName currentdict /CMap defineresource pop\nend end\n");
        for (n,dict) in [
(3,"/Type /Font /Subtype /Type0 /BaseFont /ECCSans-Medium /Encoding /Identity-H /DescendantFonts [4 0 R] /ToUnicode 5 0 R"),
(4,"/Type /Font /Subtype /CIDFontType2 /BaseFont /ECCSans-Medium /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /FontDescriptor 6 0 R /DW 1000 /CIDToGIDMap 7 0 R"),
(6,"/Type /FontDescriptor /FontName /ECCSans-Medium /Flags 32 /FontBBox [-1100 -500 2400 1300] /ItalicAngle 0 /Ascent 970 /Descent -240 /CapHeight 730 /StemV 90 /FontFile2 8 0 R")
]{
 offsets[n-1]=b.len();
 writeln!(b,"{n} 0 obj\n<< {dict} >>\nendobj").unwrap();
}
        for (n, data) in [
            (5, map.as_bytes()),
            (7, gids.as_slice()),
            (8, font.as_slice()),
        ] {
            offsets[n - 1] = b.len();
            let size = if n == 8 {
                format!(" /Length1 {}", data.len())
            } else {
                String::new()
            };
            writeln!(b, "{n} 0 obj\n<< /Length {}{size} >>\nstream", data.len()).unwrap();
            b.extend_from_slice(data);
            b.extend_from_slice(b"\nendstream\nendobj\n");
        }
        Ok(())
    }
}
