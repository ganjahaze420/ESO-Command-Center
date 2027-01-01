//! A small visual companion to the reset engine's timezone-aware countdown.
//! Only keep the latest two textures, even after theme and schedule changes.
use super::*;
use iced::widget::{column, image::Handle};
use std::cell::RefCell;

const SIDE: u32 = 128;
type Tint = [u8; 4];
type Slot = Option<(Tint, Tint, u8, Handle)>;
thread_local! {
    static LAST: RefCell<[Slot; 2]> = const { RefCell::new([None, None]) };
}

fn remaining(seconds: i64, weekly: bool) -> u8 {
    // Daylight saving transitions can make a cycle longer than its nominal span.
    let span = if weekly { 604_800 } else { 86_400 };
    ((seconds.clamp(0, span) * 100 + span - 1) / span) as u8
}

fn pixels(track: Tint, fill: Tint, percent: u8) -> Vec<u8> {
    let mut bytes = Vec::with_capacity((SIDE * SIDE * 4) as usize);
    let center = SIDE as f32 / 2.;
    let sweep = f32::from(percent) * std::f32::consts::TAU / 100.;
    for y in 0..SIDE {
        for x in 0..SIDE {
            let dx = x as f32 + 0.5 - center;
            let dy = y as f32 + 0.5 - center;
            let distance = (dx * dx + dy * dy).sqrt();
            let coverage = (5.5 - (distance - 57.).abs()).clamp(0., 1.);
            let mut color = if coverage > 0.
                && dx.atan2(-dy).rem_euclid(std::f32::consts::TAU) < sweep {
                fill
            } else {
                track
            };
            color[3] = (f32::from(color[3]) * coverage).round() as u8;
            bytes.extend_from_slice(&color);
        }
    }
    bytes
}

fn texture(scheme: &appearance::Scheme, weekly: bool, percent: u8) -> Handle {
    let track = scheme.edge.into_rgba8();
    let fill = (if weekly { scheme.gold } else { scheme.accent }).into_rgba8();
    LAST.with(|cache| {
        let mut cache = cache.borrow_mut();
        let slot = &mut cache[usize::from(weekly)];
        if let Some((a, b, p, handle)) = slot.as_ref() {
            if (*a, *b, *p) == (track, fill, percent) {
                return handle.clone();
            }
        }
        let handle = Handle::from_rgba(SIDE, SIDE, pixels(track, fill, percent));
        *slot = Some((track, fill, percent, handle.clone()));
        handle
    })
}

pub(super) fn widget(scheme: &appearance::Scheme, weekly: bool, seconds: i64, auto: bool, large: bool) -> El<'static> {
    use crate::typography::{label as text, px};
    let title = if weekly { "Weekly reset" } else { "Daily reset" };
    let time = if seconds < 0 {
        "Unavailable".to_owned()
    } else if weekly {
        format!("{}d {:02}h {:02}m", seconds / 86400, seconds / 3600 % 24, seconds / 60 % 60)
    } else {
        format!("{:02}:{:02}:{:02}", seconds / 3600, seconds / 60 % 60, seconds % 60)
    };
    let ring = image(texture(scheme, weekly, remaining(seconds, weekly))).width(80).height(80);
    let symbol = image(navigation::icon(if weekly { 3 } else { 2 }, scheme.gold))
        .width(33).height(33);
    let gauge = iced::widget::stack![ring, container(symbol).center(80)].width(80).height(80);
    let info = column![
        widget_heading(title),
        text(time).size(px(if weekly {24} else {30})).font(crate::typography::HEADING)
            .style(appearance::paint(if weekly { GOLD } else { SAGE })),
    ].spacing(3).width(Fill);
    let status = if auto { "Automatic resets on" } else { "Automatic resets off" };
    // Give enlarged timer text a full row in narrow dashboard slots.
    let top: El<'static> = if px(21) > 21. || !large {
        column![gauge, info].spacing(6).into()
    } else {
        row![gauge, info].align_y(Alignment::Center).spacing(10).into()
    };
    card(column![
        top,
        text(status).size(px(13)).style(appearance::paint(MUTED))
    ].spacing(8))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nominal_fraction_handles_dst_and_unknown_times() {
        assert_eq!(remaining(-1, false), 0);
        assert_eq!(remaining(0, true), 0);
        assert_eq!(remaining(1, false), 1);
        assert_eq!(remaining(43_200, false), 50);
        assert_eq!(remaining(302_400, true), 50);
        assert_eq!(remaining(90_000, false), 100);
    }

    #[test]
    fn gauge_sweeps_clockwise_without_obscuring_icon() {
        let track = [10, 20, 30, 255];
        let fill = [90, 80, 70, 255];
        let data = pixels(track, fill, 50);
        let offset = |x: usize| (64 * SIDE as usize + x) * 4;
        assert_eq!(&data[offset(121)..offset(122)], &fill);
        assert_eq!(&data[offset(7)..offset(8)], &track);
        assert_eq!(data[offset(64) + 3], 0);
    }
}
