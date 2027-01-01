//! Render the same filtered totals as the category buttons. The chart is an
//! optional visual aid. Amounts, percentages and filters remain available.
use super::*;
use iced::widget::{column, image::Handle};
use std::cell::RefCell;

type Slice = (u32, [u8; 4]);
const SIDE: usize = 320;
const FULL: u32 = 36000;
thread_local! {
    static LAST: RefCell<Option<(Vec<Slice>, Handle)>> = const { RefCell::new(None) };
}

fn slices(total: i128, entries: &[(String, i128)], palette: &[Color]) -> Vec<Slice> {
    if total <= 0 { return Vec::new(); }
    let mut sum = 0;
    entries.iter().enumerate().map(|(i, (_, amount))| {
        sum += *amount;
        let end = (sum * i128::from(FULL) / total) as u32;
        (end, palette[i % palette.len()].into_rgba8())
    }).collect()
}

fn pixels(parts: &[Slice]) -> Vec<u8> {
    let mut bytes = vec![0; SIDE * SIDE * 4];
    if parts.is_empty() { return bytes; }
    let center = SIDE as f32 / 2. - 0.5;
    for (i, pixel) in bytes.chunks_exact_mut(4).enumerate() {
        let dx = (i % SIDE) as f32 - center;
        let dy = (i / SIDE) as f32 - center;
        let radius = (dx * dx + dy * dy).sqrt();
        let alpha = (158. - radius).min(radius - 101.).clamp(0., 1.);
        if alpha == 0. { continue; }
        let angle = (dx.atan2(-dy) / std::f32::consts::TAU).rem_euclid(1.);
        let point = (angle * FULL as f32) as u32;
        let index = parts.partition_point(|(end, _)| *end <= point).min(parts.len()-1);
        pixel.copy_from_slice(&parts[index].1);
        pixel[3] = (alpha * 255.).round() as u8;
    }
    bytes
}

fn texture(parts: Vec<Slice>) -> Handle {
    LAST.with(|last| {
        let mut last = last.borrow_mut();
        if let Some((key, handle)) = last.as_ref() {
            if *key == parts { return handle.clone(); }
        }
        let handle = Handle::from_rgba(SIDE as u32, SIDE as u32, pixels(&parts));
        *last = Some((parts, handle.clone()));
        handle
    })
}

pub(super) fn view(scheme: &appearance::Scheme, total: i128, entries: Vec<(String, i128)>,
                   show: bool, income: bool, wide: bool) -> El<'static> {
    let palette = [scheme.gold, scheme.accent, scheme.foreground(BLUE),
        scheme.foreground(PURPLE), scheme.foreground(RED), scheme.foreground(GREEN)];
    let ring = show.then(|| {
        let side:u16 = if wide { 242 } else { 180 };
        let ring=image(texture(slices(total, &entries, &palette))).width(side).height(side);
        let figure=gold(total);
        let mut center=column![].align_x(Alignment::Center).spacing(3);
        let font=crate::typography::px(if wide {24} else {18});
        if figure.len() as f32 * font * 0.6 < side as f32 * 0.57 {
            center=center.push(crate::typography::label(figure).font(crate::typography::HEADING).size(font));
        }
        center=center.push(label(if income {"EARNED"} else {"SPENT"}));
        iced::widget::stack![ring,container(center).center(side)].width(side).height(side)
    });
    let mut bars = Column::new().width(Fill).spacing(8);
    for (i, (category, amount)) in entries.into_iter().enumerate() {
        let share = amount as f32 / total as f32;
        let tint = palette[i % palette.len()];
        let glyph = match category.as_str() {
            "Gear" => navigation::icon(15,scheme.gold),
            "Materials" => navigation::ledger(Ledger::Leaf,scheme.gold),
            "Outfit Station" => navigation::ledger(Ledger::Outfit,scheme.gold),
            "Wayshrine Travel" => navigation::ledger(Ledger::Wayshrine,scheme.gold),
            "Repairs" => navigation::ledger(Ledger::Repair,scheme.gold),
            "Loot & Rewards" => navigation::ledger(Ledger::Loot,scheme.gold),
            "Housing & Furnishings" => navigation::icon(0,scheme.gold),
            "Listing Fees" | "Guild Trader Sales" => navigation::icon(11,scheme.gold),
            _ => navigation::ledger(Ledger::Tag,scheme.gold),
        };
        let name = crate::keys::button(crate::typography::button_text(category.clone()))
            .style(button::text).on_press(E(Field("category", category)));
        let name=row![image(glyph).width(26).height(26), name].spacing(4).align_y(Alignment::Center);
        let value = crate::typography::label(format!("{}  ·  {:.1}%", gold(amount), share * 100.));
        let bar=progress_bar(0.0..=1., share).height(16)
            .style(move |theme| iced::widget::progress_bar::Style {
                background: appearance::palette(theme).edge.into(),
                bar: tint.into(),
                border: Border { radius: 4.into(), ..Default::default() },
            });
        if wide {
            bars=bars.push(row![container(name).width(iced::Length::FillPortion(2)),
                bar.width(iced::Length::FillPortion(3)),container(value).width(190).align_x(Alignment::End)]
                .spacing(14).align_y(Alignment::Center));
        } else {
            bars=bars.push(row![container(name).width(Fill),value].spacing(8).align_y(Alignment::Center)).push(bar);
        }
    }
    match ring {
        Some(ring) if wide => row![ring, bars].align_y(Alignment::Center).spacing(22).into(),
        Some(ring) => column![container(ring).center_x(Fill), bars].spacing(10).into(),
        None => bars.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_uses_cumulative_shares_and_leaves_the_center_open() {
        let palette = [GOLD, SAGE];
        let parts = slices(100, &[("Gear".into(), 65), ("Repairs".into(), 35)], &palette);
        assert_eq!(parts[0].0, 23400);
        assert_eq!(parts[1].0, FULL);
        let data = pixels(&parts);
        let pixel = |x: usize| (SIDE / 2 * SIDE + x) * 4;
        assert_eq!(data[pixel(160)+3], 0);
        assert_eq!(&data[pixel(290)..pixel(291)], &GOLD.into_rgba8());
        assert_eq!(&data[pixel(30)..pixel(31)], &SAGE.into_rgba8());
        assert!(slices(0, &[], &palette).is_empty());
    }
}
