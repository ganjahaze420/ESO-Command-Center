//! Gold line art on a 24-unit grid. Curves keep small and large symbols smooth.
use iced::{widget::image::Handle, Color};
use std::{cell::RefCell, collections::HashMap};
use tiny_skia::{LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform};


enum Command { M(i8,i8), L(i8,i8), Q(i8,i8,i8,i8), C(i8,i8,i8,i8,i8,i8), O(i8,i8,i8,i8), Z }
use Command::*;

// Destination indices follow PAGES. Larger illustrations have a lighter pen.
const ART: [&[Command]; super::PAGES.len()+16] = [
    &[M(2,11), L(12,2), L(22,11), M(5,9), L(5,21), L(10,21), L(10,14), L(14,14), L(14,21), L(19,21), L(19,9)], // Home
    &[M(9,4), L(6,4), Q(4,4,4,6), L(4,20), Q(4,22,6,22), L(18,22), Q(20,22,20,20), L(20,6), Q(20,4,18,4), L(15,4), M(9,6), L(9,2), L(15,2), L(15,6), Z, M(8,13), L(11,16), L(16,10)], // Checklist
    &[M(5,5), L(19,5), Q(22,5,22,8), L(22,18), Q(22,21,19,21), L(5,21), Q(2,21,2,18), L(2,8), Q(2,5,5,5), Z, M(7,2), L(7,7), M(17,2), L(17,7), M(2,10), L(22,10)], // Daily
    &[M(5,5), L(19,5), Q(22,5,22,8), L(22,18), Q(22,21,19,21), L(5,21), Q(2,21,2,18), L(2,8), Q(2,5,5,5), Z, M(7,2), L(7,7), M(17,2), L(17,7), M(2,10), L(22,10), M(6,14), L(7,14), M(11,14), L(12,14), M(16,14), L(17,14), M(6,17), L(7,17), M(11,17), L(12,17)], // Week
    &[M(13,3), C(1,1,-2,21,12,22), C(18,22,22,17,21,11), M(12,7), C(5,7,5,18,12,18), Q(17,18,17,13), M(12,12), L(22,2), M(17,7), L(17,3), L(19,1), M(17,7), L(21,7), L(23,5)], // Goal
    &[O(12,7,4,5), M(3,21), Q(4,14,12,14), Q(20,14,21,21), Z], // Character
    &[O(12,7,3,3), M(6,21), C(6,12,18,12,18,21), M(6,8), C(1,7,1,15,6,14), M(1,19), Q(1,15,7,16), M(18,8), C(23,7,23,15,18,14), M(23,19), Q(23,15,17,16)], // Roster
    &[M(12,2), L(21,5), Q(21,18,12,22), Q(3,18,3,5), Z, M(12,3), L(12,21), M(4,10), L(20,10)], // Shield
    &[M(6,2), L(20,2), L(20,22), L(6,22), Z, M(3,6), L(8,6), M(3,12), L(8,12), M(3,18), L(8,18), M(11,7), L(17,7), M(11,11), L(15,11)], // Journal
    &[M(3,21), L(15,9), M(13,7), L(18,2), L(22,6), L(20,8), L(18,6), L(15,9), Z, M(21,21), L(8,8), M(2,7), L(7,2), L(10,5), L(5,10), Z, M(4,9), L(6,11)], // Craft
    &[M(6,3), L(18,3), C(18,20,6,20,6,3), Z, M(6,5), L(2,5), Q(2,12,8,12), M(18,5), L(22,5), Q(22,12,16,12), M(12,16), L(12,19), Q(12,21,7,21), L(17,21), Q(12,21,12,19)], // Trophy
    &[O(15,5,6,3), M(9,5), L(9,10), M(21,5), L(21,15), Q(21,18,15,18), M(10,9), Q(15,13,21,9), M(15,14), Q(19,14,21,12), O(8,14,6,3), M(2,14), L(2,19), C(2,23,14,23,14,19), L(14,14)], // Currency
    &[M(7,2), L(20,2), L(20,22), L(7,22), Q(4,22,4,19), L(4,5), Q(4,2,7,2), Z, M(8,2), L(8,22), M(11,7), L(17,7), M(11,11), L(17,11), M(11,15), L(15,15)], // Notebook
    &[O(12,12,4,4), M(10,2), L(14,2), L(15,5), L(17,6), L(20,5), L(22,9), L(20,11), L(20,13), L(22,15), L(20,19), L(17,18), L(15,19), L(14,22), L(10,22), L(9,19), L(7,18), L(4,19), L(2,15), L(4,13), L(4,11), L(2,9), L(4,5), L(7,6), L(9,5), Z], // Settings
    &[M(5,5), L(19,5), Q(22,5,22,8), L(22,19), Q(22,22,19,22), L(5,22), Q(2,22,2,19), L(2,8), Q(2,5,5,5), Z, M(7,2), L(7,7), M(17,2), L(17,7), M(2,10), L(22,10), M(8,15), L(11,18), L(16,13)], // Routine
    &[M(2,2), L(6,3), L(18,15), L(15,18), L(3,6), Z, M(13,20), L(20,13), M(17,17), L(21,21), M(20,22), L(22,20), M(14,8), L(18,3), L(22,2), L(21,6), L(16,10), M(10,16), L(8,18), L(6,16), L(8,14), M(4,13), L(11,20), M(7,17), L(3,21), M(2,20), L(4,22)], // Duel
    &[O(12,7,5,5), M(3,21), C(3,10,21,10,21,21), Z], // Player
    &[O(9,8,4,4), M(2,20), C(2,11,16,11,16,20), Z, M(15,4), C(21,4,21,12,15,12), M(16,14), Q(22,14,22,20), L(19,20)], // Companion
    &[M(12,6),Q(7,2,2,4),L(2,20),Q(7,18,12,22),Q(17,18,22,20),L(22,4),Q(17,2,12,6),L(12,22),M(16,4),L(16,12),L(18,10),L(20,12),L(20,4)], // Adventure Journal
    &[M(9,7), L(6,2), L(10,3), L(12,1), L(14,3), L(18,2), L(15,7), C(24,17,23,22,12,22), C(1,22,0,17,9,7), Z, M(8,7), L(16,7), M(14,12), C(10,9,8,14,12,14), C(16,14,14,19,10,16), M(12,10), L(12,18)], // Purse
    &[M(2,8), L(12,2), L(22,8), Z, M(5,10), L(5,18), M(10,10), L(10,18), M(14,10), L(14,18), M(19,10), L(19,18), M(3,20), L(21,20), M(1,22), L(23,22)], // Bank
    &[O(15,4,6,2), M(9,4), L(9,10), M(21,4), L(21,16), Q(21,18,15,18), M(9,7), Q(15,11,21,7), M(14,12), Q(19,12,21,10), M(15,15), Q(19,15,21,13), O(8,13,6,2), M(2,13), L(2,20), C(2,23,14,23,14,20), L(14,13), M(2,16), C(2,19,14,19,14,16)], // Coins
    &[M(2,20), L(9,12), L(13,15), L(22,4), M(17,4), L(22,4), L(22,9)], // Income
    &[M(2,4), L(12,13), L(15,12), L(22,20), M(16,20), L(22,20), L(22,14)], // Expense
    &[M(12,5), L(12,21), M(7,22), L(17,22), M(3,6), L(10,4), M(14,4), L(21,6), O(12,3,2,2), M(5,6), L(1,15), Q(5,21,9,15), Z, M(1,15), L(9,15), M(19,6), L(15,15), Q(19,21,23,15), Z, M(15,15), L(23,15)], // Net
    &[O(12,12,8,8), M(12,1), L(14,10), L(23,12), L(14,14), L(12,23), L(10,14), L(1,12), L(10,10), Z, M(12,1), L(12,23), M(1,12), L(23,12), M(4,4), L(10,10), M(14,14), L(20,20), M(4,20), L(10,14), M(14,10), L(20,4)], // Compass
    &[M(2,16), L(5,12), L(2,12), L(7,8), L(4,7), L(11,6), L(9,4), Q(15,3,17,6), L(22,7), L(21,12), L(20,10), Q(11,10,19,16), L(21,14), Q(20,21,14,17), L(10,14), L(7,21), M(15,7), L(16,8)], // Beast
    &[M(3,21), L(15,9), M(6,18), Q(0,5,21,3), Q(20,22,6,18), Z], // Leaf
    &[M(7,2), Q(12,7,17,2), L(19,6), L(15,12), L(19,21), Q(12,23,5,21), L(9,12), L(5,6), Z, M(9,12), L(15,12)], // Outfit
    &[M(3,22), L(21,22), M(6,21), L(6,8), Q(12,-3,18,8), L(18,21), M(12,16), C(5,15,11,7,14,11), Q(16,15,12,13)], // Wayshrine
    &[M(3,19), L(13,9), Q(12,2,19,2), L(16,6), L(18,8), L(22,5), Q(23,12,15,12), L(6,22), Z], // Repair
    &[M(2,10), Q(2,5,7,5), L(17,5), Q(22,5,22,10), L(22,20), L(2,20), Z, M(2,12), L(22,12), M(10,12), L(10,15), L(14,15), L(14,12), M(6,5), L(6,20), M(18,5), L(18,20)], // Loot
    &[M(2,3), L(12,3), L(22,13), L(13,22), L(2,11), Z, O(7,8,2,2)], // Tag
    &[M(3,21), L(4,16), L(17,3), Q(18,2,19,3), L(21,5), Q(22,6,21,7), L(8,20), Z, M(15,5), L(19,9), M(4,16), L(8,20)], // Pencil
    &[M(3,22), L(16,8), M(6,18), Q(4,6,22,2), Q(21,9,18,13), L(13,14), L(16,15), Q(12,19,6,18)], // Quill
];

pub(super) fn group(page: usize, native: bool) -> &'static str {
    match page {
        0 | 1 => "OVERVIEW",
        13 => "APPLICATION",
        _ if !native => "SAMPLE DATA",
        16 | 17 => "ADVENTURERS",
        2..=4 => "PROGRESSION",
        _ => "ACTIVITIES",
    }
}


#[derive(Clone, Copy)]
pub(super) enum Ledger { Purse, Bank, Coins, Income, Expense, Net, Compass, Beast, Leaf, Outfit, Wayshrine, Repair, Loot, Tag, Pencil, Quill }

pub(super) fn ledger(symbol: Ledger, tint: Color) -> Handle {
    icon(super::PAGES.len() + symbol as usize, tint)
}

fn pixels(page: usize, rgba: [u8; 4]) -> Vec<u8> {
    let mut path = PathBuilder::new();
    for command in ART[page] {
        match *command {
            M(x,y) => path.move_to(x.into(),y.into()),
            L(x,y) => path.line_to(x.into(),y.into()),
            Q(a,b,x,y) => path.quad_to(a.into(),b.into(),x.into(),y.into()),
            C(a,b,c,d,x,y) => path.cubic_to(a.into(),b.into(),c.into(),d.into(),x.into(),y.into()),
            O(x,y,w,h) => {
                let (x,y,w,h)=(x as f32,y as f32,w as f32,h as f32);
                let (a,b)=(w*0.552285,h*0.552285);
                path.move_to(x+w,y);
                path.cubic_to(x+w,y+b,x+a,y+h,x,y+h);
                path.cubic_to(x-a,y+h,x-w,y+b,x-w,y);
                path.cubic_to(x-w,y-b,x-a,y-h,x,y-h);
                path.cubic_to(x+a,y-h,x+w,y-b,x+w,y);
                path.close();
            }
            Z => path.close(),
        }
    }
    let stroke = Stroke {
        width: match page { 24 => 0.48, 6 | 14 | 15 | 18..=25 => 1.12, _ => 1.65 },
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    let mut paint = Paint::default();
    paint.set_color_rgba8(255, 255, 255, rgba[3]);
    let mut pixmap = Pixmap::new(96, 96).unwrap();
    pixmap.stroke_path(&path.finish().unwrap(), &paint, &stroke, Transform::from_scale(4., 4.), None);
    // Iced expects straight RGBA. Retain only the rasterized coverage for alpha.
    let mut data = pixmap.take();
    for pixel in data.chunks_exact_mut(4) {
        pixel[..3].copy_from_slice(&rgba[..3]);
    }
    data
}

pub(super) fn icon(page: usize, color: Color) -> Handle {
    type Cache = HashMap<(usize, [u8; 4]), Handle>;
    thread_local! { static CACHE: RefCell<Cache> = RefCell::new(HashMap::new()); }
    let rgba = color.into_rgba8();
    CACHE.with(|cache| {
        cache.borrow_mut().entry((page, rgba))
            .or_insert_with(|| Handle::from_rgba(96, 96, pixels(page, rgba)))
            .clone()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sections_keep_their_group_when_neighbors_are_hidden() {
        assert_eq!(group(1, true), group(0, true));
        assert_eq!(group(17, true), "ADVENTURERS");
        assert_eq!(group(4, true), "PROGRESSION");
        assert_eq!(group(12, true), "ACTIVITIES");
        assert_eq!(group(12, false), "SAMPLE DATA");
        assert_eq!(group(13, false), "APPLICATION");
    }

    #[test]
    fn every_destination_has_a_distinct_visible_icon() {
        let mut unique = std::collections::HashSet::new();
        for i in 0..ART.len() {
            let data = pixels(i, [20, 90, 140, 255]);
            assert!(data.chunks_exact(4).any(|p| p[3] == 255));
            assert!(data.chunks_exact(4).any(|p| p[3] == 0));
            assert!(unique.insert(data));
        }
    }
}
