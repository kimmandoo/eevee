//! A cell-only browser surface: no terminal graphics protocol or persistent screenshot.
use super::*;
use crate::app::browser::{Document, Panel};
use crate::config::ImageMode;
use image::{Rgb, RgbImage};

pub(super) fn render(
    frame: &mut Frame,
    area: Rect,
    browser: &Panel,
    config: &Config,
    paint: &Paint,
) {
    frame.render_widget(Clear, area);
    let block = panel("Browser", config, paint, true);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    address(frame, row(inner, 0, 1), browser, paint);
    let footer_rows = if browser.editing { 2 } else { 3 };
    let footer_at = inner.height.saturating_sub(footer_rows);
    let footer = row(inner, footer_at, footer_rows);
    let help = if browser.editing {
        "Enter load URL | Ctrl+L replace | Tab return to document\nLeft/Right edit | Home/End | Esc close"
    } else {
        "Up/Down scroll | PgUp/PgDn page | Tab/Shift+Tab links\nEnter follow | b Back | r reload | o open original\nCtrl+L URL | v preview | Esc close"
    };
    text(frame, footer, help, paint.muted);
    let status_rows = if browser.status.is_empty() {
        0
    } else {
        (Paragraph::new(browser.status.as_str())
            .wrap(Wrap { trim: false })
            .line_count(inner.width)
            .clamp(1, 3)) as u16
    };
    if status_rows > 0 {
        text(
            frame,
            row(inner, 1, status_rows),
            &browser.status,
            paint.accent,
        );
    }
    let body_at = 1 + status_rows;
    let body = row(inner, body_at, footer_at.saturating_sub(body_at));
    let Some(doc) = &browser.document else {
        if !browser.loading() {
            text(
                frame,
                body,
                "Enter an HTTP(S) address to read a document or preview a local app.\n\nChromium uses a temporary profile. Nothing here goes to your task or provider.",
                paint.surface,
            );
        }
        return;
    };

    // Preserve the loaded origin even when the address bar holds an unvisited edit.
    line(
        frame,
        row(body, 0, 1),
        Line::from(vec![
            Span::styled("Loaded: ", paint.muted),
            Span::raw(doc.page.url.as_str()),
        ]),
        paint.surface,
    );
    let link_start = body.height.saturating_sub(2);
    if let Some((label, href)) = doc.page.links.get(doc.selected) {
        line(
            frame,
            row(body, link_start, 1),
            Line::from(vec![
                Span::styled(
                    format!("Link {}/{}: ", doc.selected + 1, doc.page.links.len()),
                    paint.accent,
                ),
                Span::raw(label.as_str()),
            ]),
            paint.surface,
        );
        line(
            frame,
            row(body, link_start + 1, 1),
            Line::raw(href.as_str()),
            paint.muted,
        );
    } else {
        line(
            frame,
            row(body, link_start, 1),
            Line::raw("No links"),
            paint.muted,
        );
    }
    let content = row(body, 1, link_start.saturating_sub(1));
    let show_image = browser.preview && config.images != ImageMode::Off && content.height >= 4;
    let (preview, reading) = if !show_image {
        (Rect::default(), content)
    } else if content.width >= 84 {
        let w = (content.width.min(240) * 2 / 5).min(96);
        (
            Rect::new(content.x, content.y, w, content.height),
            Rect::new(
                content.x + w + 1,
                content.y,
                content.width - w - 1,
                content.height,
            ),
        )
    } else {
        let h = (content.height / 2).clamp(2, 18);
        (row(content, 0, h), row(content, h, content.height - h))
    };
    if show_image {
        line(
            frame,
            row(preview, 0, 1),
            Line::raw("Preview"),
            paint.accent,
        );
        screenshot(
            frame,
            row(preview, 1, preview.height.saturating_sub(1)),
            &doc.page.image,
            paint.color,
            paint.ascii,
        );
    }
    document(frame, reading, doc, paint);
}

fn line(frame: &mut Frame, area: Rect, value: Line<'_>, style: Style) {
    frame.render_widget(Paragraph::new(value).style(style), area);
}

fn address(frame: &mut Frame, area: Rect, browser: &Panel, paint: &Paint) {
    let prefix = "URL: ";
    let field = Rect::new(
        area.x + 5,
        area.y,
        area.width.saturating_sub(5),
        area.height,
    );
    line(frame, area, Line::raw(prefix), paint.accent);
    if field.is_empty() {
        return;
    }
    let mut start = 0;
    let mut cursor_x = 0;
    if browser.editing {
        // Leave a cell for the cursor even when it is just past a long address.
        start = browser.cursor;
        for (idx, glyph) in browser.address[..browser.cursor]
            .grapheme_indices(true)
            .rev()
        {
            let cells = Span::raw(glyph).width();
            if cursor_x + cells >= usize::from(field.width) {
                break;
            }
            cursor_x += cells;
            start = idx;
        }
    }
    line(
        frame,
        field,
        Line::raw(&browser.address[start..]),
        if browser.editing && browser.select_all {
            paint.selected
        } else {
            paint.surface
        },
    );
    if browser.editing {
        frame.set_cursor_position((field.x + cursor_x as u16, field.y));
    }
}

fn document(frame: &mut Frame, area: Rect, doc: &Document, paint: &Paint) {
    line(
        frame,
        row(area, 0, 1),
        Line::from(vec![
            Span::styled("Document: ", paint.accent),
            Span::raw(doc.page.title.as_str()),
        ]),
        paint.surface,
    );
    let body = row(area, 1, area.height.saturating_sub(1));
    if doc.page.text.is_empty() {
        text(frame, body, "No visible document text.", paint.muted);
    } else {
        doc.visible_rows(body.width, body.height, |offset, slice| {
            line(frame, row(body, offset, 1), Line::raw(slice), paint.surface);
        });
    }
}

fn screenshot(frame: &mut Frame, area: Rect, image: &RgbImage, mode: ColorMode, ascii: bool) {
    let (iw, ih) = image.dimensions();
    if area.is_empty() || iw == 0 || ih == 0 {
        return;
    }
    // Two sampled pixels per 1:2 terminal cell. Never enlarge the capture;
    // cap work even if this surface is later used with a larger source image.
    let fit_w = u32::from(area.width.min(96)).min(iw);
    let fit_h = u32::from(area.height.min(40)) * 2;
    let pixel_w =
        (u64::from(fit_h) * u64::from(iw) / u64::from(ih)).clamp(1, u64::from(fit_w)) as u32;
    let pixel_h =
        (u64::from(pixel_w) * u64::from(ih) / u64::from(iw)).clamp(1, u64::from(fit_h)) as u32;
    let h = pixel_h.div_ceil(2);
    let x0 = area.x + (area.width - pixel_w as u16) / 2;
    let y0 = area.y + (area.height - h as u16) / 2;
    let buffer = frame.buffer_mut();
    let sample = |p: u32, extent: u32, dest: u32| {
        (u64::from(2 * p + 1) * u64::from(extent) / u64::from(2 * dest)) as u32
    };
    for y in 0..h {
        let top = sample(y * 2, ih, pixel_h);
        let bottom = sample((y * 2 + 1).min(pixel_h - 1), ih, pixel_h);
        for x in 0..pixel_w {
            let sx = sample(x, iw, pixel_w);
            let upper = *image.get_pixel(sx, top);
            let lower = *image.get_pixel(sx, bottom);
            let cell = &mut buffer[(x0 + x as u16, y0 + y as u16)];
            if ascii || mode == ColorMode::Mono {
                const RAMP: &[u8] = b" .:-=+*#%@";
                let luma =
                    |Rgb([r, g, b])| 54 * u32::from(r) + 183 * u32::from(g) + 19 * u32::from(b);
                let level =
                    (luma(upper) + luma(lower)) as usize * (RAMP.len() - 1) / (2 * 255 * 256);
                cell.set_char(char::from(RAMP[level]));
            } else {
                cell.set_char('▀')
                    .set_fg(pixel_color(upper, mode))
                    .set_bg(pixel_color(lower, mode));
            }
        }
    }
}

fn pixel_color(Rgb([r, g, b]): Rgb<u8>, mode: ColorMode) -> Color {
    if mode == ColorMode::TrueColor {
        return Color::Rgb(r, g, b);
    }
    if r == g && g == b && (8..=238).contains(&r) {
        return Color::Indexed(232 + ((r - 8 + 5) / 10).min(23));
    }
    let cube = |c: u8| match c {
        0..=47 => 0,
        48..=114 => 1,
        115..=154 => 2,
        155..=194 => 3,
        195..=234 => 4,
        _ => 5,
    };
    Color::Indexed(16 + 36 * cube(r) + 6 * cube(g) + cube(b))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn screenshot_uses_source_pixels_in_color_indexed_and_luminance_modes() {
        let image = RgbImage::from_fn(2, 2, |x, y| match (x, y) {
            (0, 0) => Rgb([255, 0, 0]),
            (0, _) => Rgb([0, 0, 255]),
            _ => Rgb([255, 255, 255]),
        });
        for (mode, ascii) in [
            (ColorMode::TrueColor, false),
            (ColorMode::Indexed, false),
            (ColorMode::Mono, false),
            (ColorMode::TrueColor, true),
        ] {
            let mut term = Terminal::new(TestBackend::new(4, 3)).unwrap();
            term.draw(|frame| screenshot(frame, frame.area(), &image, mode, ascii))
                .unwrap();
            let buffer = term.backend().buffer();
            let cell = &buffer[(1, 1)];
            if ascii || mode == ColorMode::Mono {
                assert_eq!(buffer[(2, 1)].symbol(), "@");
                assert_ne!(cell.symbol(), "@");
            } else {
                assert_eq!(cell.symbol(), "▀");
                let expected = if mode == ColorMode::TrueColor {
                    (Color::Rgb(255, 0, 0), Color::Rgb(0, 0, 255))
                } else {
                    (Color::Indexed(196), Color::Indexed(21))
                };
                assert_eq!((cell.fg, cell.bg), expected);
            }
            assert_eq!(buffer[(0, 0)].symbol(), " ");
        }
    }
}
