//! Small, local line drawings in the order of PAGES. Coordinates use a 20-unit grid.
use iced::{widget::image::Handle, Color};
use std::{cell::RefCell, collections::HashMap};
use tiny_skia::{LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform};

type Line = &'static [(u8, u8)];
const ICONS: [&[Line]; super::PAGES.len()] = [
    &[&[(2,9),(10,2),(18,9)], &[(4,8),(4,18),(8,18),(8,12),(12,12),(12,18),(16,18),(16,8)]],
    &[&[(7,4),(4,4),(4,18),(16,18),(16,4),(13,4)], &[(7,2),(13,2),(13,6),(7,6),(7,2)], &[(7,11),(9,13),(13,9)]],
    &[&[(2,4),(18,4),(18,18),(2,18),(2,4)], &[(2,8),(18,8)], &[(6,2),(6,6)], &[(14,2),(14,6)]],
    &[&[(2,4),(18,4),(18,18),(2,18),(2,4)], &[(2,8),(18,8)], &[(6,2),(6,6)], &[(14,2),(14,6)], &[(5,11),(6,11)], &[(9,11),(10,11)], &[(13,11),(14,11)], &[(5,14),(6,14)], &[(9,14),(10,14)]],
    &[&[(10,2),(6,3),(3,6),(2,10),(3,14),(6,17),(10,18),(14,17),(17,14),(18,10)], &[(10,6),(7,7),(6,10),(7,13),(10,14),(13,13),(14,10)], &[(10,10),(18,2)], &[(14,2),(14,6),(18,6)]],
    &[&[(6,6),(7,3),(10,2),(13,3),(14,6),(13,9),(10,10),(7,9),(6,6)], &[(3,18),(4,14),(7,12),(13,12),(16,14),(17,18)]],
    &[&[(7,7),(8,4),(10,3),(12,4),(13,7),(12,9),(10,10),(8,9),(7,7)], &[(4,17),(5,14),(8,12),(12,12),(15,14),(16,17)], &[(5,5),(3,5),(2,7),(3,10),(5,10)], &[(15,5),(17,5),(18,7),(17,10),(15,10)], &[(1,16),(2,13),(4,12)], &[(19,16),(18,13),(16,12)]],
    &[&[(3,5),(10,2),(17,5),(16,12),(13,16),(10,18),(7,16),(4,12),(3,5)], &[(10,3),(10,17)], &[(4,8),(16,8)]],
    &[&[(4,2),(16,2),(16,18),(4,18),(4,2)], &[(7,2),(7,18)], &[(10,6),(14,6)], &[(10,10),(14,10)]],
    &[&[(2,17),(13,6)], &[(10,3),(12,2),(18,8),(16,10),(10,3)], &[(3,4),(5,2),(9,6),(7,8),(3,4)], &[(10,10),(18,18)]],
    &[&[(6,2),(14,2),(14,8),(13,10),(10,12),(7,10),(6,8),(6,2)], &[(6,4),(2,4),(3,8),(6,9)], &[(14,4),(18,4),(17,8),(14,9)], &[(10,12),(10,16)], &[(6,18),(14,18)], &[(8,16),(12,16)]],
    &[&[(8,4),(10,2),(16,2),(18,4),(16,6),(10,6),(8,4),(8,8)], &[(18,4),(18,13),(16,15),(13,15)], &[(12,10),(16,10),(18,8)], &[(2,11),(4,9),(10,9),(12,11),(10,13),(4,13),(2,11),(2,16),(4,18),(10,18),(12,16),(12,11)]],
    &[&[(4,2),(17,2),(17,18),(4,18),(4,2)], &[(4,15),(17,15)], &[(7,2),(7,15)], &[(10,6),(14,6)], &[(10,9),(14,9)]],
    &[&[(8,2),(12,2),(13,5),(16,4),(18,8),(16,10),(18,12),(16,16),(13,15),(12,18),(8,18),(7,15),(4,16),(2,12),(4,10),(2,8),(4,4),(7,5),(8,2)], &[(7,10),(8,8),(10,7),(12,8),(13,10),(12,12),(10,13),(8,12),(7,10)]],
    &[&[(2,4),(18,4),(18,18),(2,18),(2,4)], &[(2,8),(18,8)], &[(6,2),(6,6)], &[(14,2),(14,6)], &[(6,13),(9,15),(14,10)]],
    &[&[(2,2),(6,3),(16,15),(14,16),(3,6),(2,2)], &[(11,16),(16,11)], &[(14,14),(18,18)], &[(18,2),(14,3),(10,8)], &[(18,2),(17,6),(13,10)], &[(4,11),(9,16)], &[(2,18),(8,12)]],
    &[&[(6,6),(7,3),(10,2),(13,3),(14,6),(13,9),(10,11),(7,9),(6,6)], &[(2,18),(3,15),(6,12),(10,11),(14,12),(17,15),(18,18)]],
    &[&[(3,7),(4,4),(7,3),(10,4),(11,7),(10,10),(7,11),(4,10),(3,7)], &[(1,17),(2,14),(5,12),(9,12),(12,14),(13,17)], &[(13,4),(16,5),(17,8),(16,10),(13,11)], &[(14,12),(17,13),(19,17)]],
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

// Ledger symbols use the same stroke, scale and palette cache as navigation.
#[derive(Clone, Copy)]
pub(super) enum Ledger { Purse, Bank, Coins, Income, Expense, Net }
const LEDGER: [&[Line]; 6] = [
    &[&[(7,6),(5,2),(15,2),(13,6),(18,12),(18,15),(15,18),(5,18),(2,15),(2,12),(7,6),(13,6)], &[(10,10),(10,14)]],
    &[&[(2,7),(10,2),(18,7),(2,7)], &[(4,9),(4,15)], &[(10,9),(10,15)], &[(16,9),(16,15)], &[(2,18),(18,18)]],
    &[&[(3,5),(6,3),(14,3),(17,5),(14,7),(6,7),(3,5),(3,15),(6,17),(14,17),(17,15),(17,5)], &[(3,10),(6,12),(14,12),(17,10)]],
    &[&[(2,16),(8,10),(11,13),(18,4)], &[(11,4),(18,4),(18,11)]],
    &[&[(2,4),(8,10),(11,7),(18,16)], &[(11,16),(18,16),(18,9)]],
    &[&[(10,2),(10,17)], &[(6,18),(14,18)], &[(4,5),(16,5)], &[(4,5),(1,12),(7,12),(4,5)], &[(16,5),(13,12),(19,12),(16,5)]],
];

pub(super) fn ledger(symbol: Ledger, tint: Color) -> Handle {
    icon(ICONS.len() + symbol as usize, tint)
}

fn pixels(page: usize, rgba: [u8; 4]) -> Vec<u8> {
    let mut path = PathBuilder::new();
    let lines = if page < ICONS.len() { ICONS[page] } else { LEDGER[page - ICONS.len()] };
    for line in lines {
        let (x, y) = line[0];
        path.move_to(x.into(), y.into());
        for &(x, y) in &line[1..] {
            path.line_to(x.into(), y.into());
        }
    }
    let stroke = Stroke {
        width: 1.35,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    let mut paint = Paint::default();
    paint.set_color_rgba8(255, 255, 255, rgba[3]);
    let mut pixmap = Pixmap::new(80, 80).unwrap();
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
            .or_insert_with(|| Handle::from_rgba(80, 80, pixels(page, rgba)))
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
        for i in 0..ICONS.len() + LEDGER.len() {
            let data = pixels(i, [20, 90, 140, 255]);
            assert!(data.chunks_exact(4).any(|p| p[3] == 255));
            assert!(data.chunks_exact(4).any(|p| p[3] == 0));
            assert!(unique.insert(data));
        }
    }
}
