use ratatui::{
    Frame,
    layout::Rect,
    text::{Line, Span},
    widgets::{Clear, Paragraph},
};
use std::borrow::Cow;
use unicode_segmentation::UnicodeSegmentation;

use super::{Paint, clipped, panel, row, text};
use crate::{
    app::App,
    config::Config,
    messages::{Message, Template},
};

/// Both pickers edit at the end of the query. Keep that end visible, without
/// splitting a wide or combining grapheme to make room for the result count.
fn query_row(frame: &mut Frame, area: Rect, prefix: &str, query: &str, range: &str, paint: &Paint) {
    let range_width = Span::raw(range).width().min(area.width as usize) as u16;
    let width = area
        .width
        .saturating_sub(range_width)
        .saturating_sub(u16::from(range_width > 0));
    let mut start = query.len();
    let mut cells = 1; // '/' or '@'
    for (index, grapheme) in query.grapheme_indices(true).rev() {
        let next = cells + Span::raw(grapheme).width();
        if next > width as usize {
            break;
        }
        cells = next;
        start = index;
    }
    let marker = if start == 0 { prefix } else { "…" };
    text(
        frame,
        Rect::new(area.x, area.y, width.min(1), 1),
        marker,
        paint.accent,
    );
    if width > 1 {
        text(
            frame,
            Rect::new(area.x + 1, area.y, width - 1, 1),
            &query[start..],
            paint.accent,
        );
    }
    text(
        frame,
        Rect::new(area.right() - range_width, area.y, range_width, 1),
        range,
        paint.muted,
    );
}

pub(super) fn render(frame: &mut Frame, area: Rect, app: &App, config: &Config, paint: &Paint) {
    let Some(menu) = app.composer_menu else {
        return;
    };
    if area.height < 4 || area.width < 8 {
        return;
    }
    frame.render_widget(Clear, area);
    let block = panel(
        paint.hint(Message::ProvidersComposerAttachFileLocalCaptureReview),
        config,
        paint,
        true,
    );
    let content = block.inner(area);
    frame.render_widget(block, area);
    let rows = content.height.saturating_sub(2) as usize;
    let status = if app.task_id <= 0 {
        Some(paint.hint(Message::ProvidersComposerSavingLocalDraftBeforeSelectingContext))
    } else if app.composer_catalogue || app.sources.busy() {
        Some(paint.hint(Message::ProvidersComposerFindingEligibleRepositoryFiles))
    } else if !app.sources.error.is_empty() {
        Some(app.sources.error.as_str())
    } else {
        None
    };
    let count = if status.is_none() {
        app.composer_candidates().count()
    } else {
        0
    };
    let start = menu
        .selected
        .saturating_sub(rows / 2)
        .min(count.saturating_sub(rows));
    let range = if status.is_some() {
        Cow::Borrowed("")
    } else if count == 0 {
        Cow::Borrowed(paint.hint(Message::ProvidersComposer0Matches))
    } else {
        Cow::Owned(paint.format(
            Template::ProvidersComposerFilesRange,
            &[
                ("first", &(start + 1).to_string()),
                ("last", &(start + rows).min(count).to_string()),
                ("count", &count.to_string()),
            ],
        ))
    };
    query_row(
        frame,
        row(content, 0, 1),
        "@",
        app.composer_query(),
        &range,
        paint,
    );
    if count == 0 {
        let message = status.unwrap_or_else(|| {
            paint.hint(Message::ProvidersComposerNoEligibleMatchesIgnoredBinaryLinkedFiles)
        });
        text(frame, row(content, 1, rows as u16), message, paint.muted);
    } else {
        for (visible, index) in app.composer_candidates().skip(start).take(rows).enumerate() {
            let attached = app.sources.file_attachment(index).is_some();
            let selected = start + visible == menu.selected;
            let style = if selected {
                paint.selected
            } else if attached {
                paint.accent
            } else {
                paint.surface
            };
            let label = format!(
                "[{}] {:?}",
                if attached { "+" } else { " " },
                app.sources.files[index].path
            );
            let reason = app
                .composer_rank_reason(index)
                .map(|reason| super::chips::rank_reason(reason, paint));
            let reason_width = reason.map_or(0, |reason| {
                Span::raw(reason).width().min(content.width as usize / 3) as u16
            });
            let path_width = content
                .width
                .saturating_sub(2 + reason_width + u16::from(reason.is_some()));
            frame.render_widget(
                Paragraph::new(Line::from(vec![
                    Span::styled(if selected { "> " } else { "  " }, style),
                    Span::styled(clipped(&label, path_width as usize), style),
                ])),
                row(content, visible as u16 + 1, 1),
            );
            if let Some(reason) = reason {
                text(
                    frame,
                    Rect {
                        x: content.right() - reason_width,
                        width: reason_width,
                        ..row(content, visible as u16 + 1, 1)
                    },
                    reason,
                    style,
                );
            }
        }
    }
    text(
        frame,
        row(content, content.height.saturating_sub(1), 1),
        paint.hint(if count == 0 {
            Message::ProvidersComposerEscKeepDraft
        } else {
            Message::ProvidersComposerEnterReviewAttachDelRemoveEscKeep
        }),
        paint.muted,
    );
}

pub(super) fn commands(frame: &mut Frame, area: Rect, app: &App, config: &Config, paint: &Paint) {
    let Some(popup) = &app.command_popup else {
        return;
    };
    let area = super::command_popup_area(area, app);
    frame.render_widget(Clear, area);
    let block = panel(
        paint.hint(Message::ProvidersComposerCommandsTypeToSearch),
        config,
        paint,
        true,
    );
    let content = block.inner(area);
    frame.render_widget(block, area);
    let count = popup.candidates().count();
    let selected = popup
        .selected
        .and_then(|index| popup.candidates().nth(index));
    let reason = selected.and_then(|choice| {
        choice
            .reason
            .clone()
            .or_else(|| app.command_disabled_reason(choice.command))
    });
    let argument_hint = popup.argument().and_then(|(name, argument)| {
        let action = match name {
            "model" => Message::ProvidersComposerUseExactModel,
            "effort" => Message::ProvidersComposerSetReasoning,
            "connect" => Message::ProvidersComposerChooseConnection,
            "lead" => Message::ProvidersComposerChoosePartner,
            _ => return None,
        };
        Some(paint.format(
            Template::ProvidersCommandArgument,
            &[
                ("action", paint.hint(action)),
                (
                    "argument",
                    &(clipped(argument, content.width.saturating_sub(24) as usize)),
                ),
            ],
        ))
    });
    let help = selected.map(|choice| {
        crate::command_help::key(choice.command)
            .map_or(choice.label.as_str(), |message| paint.hint(message))
    });
    let detail = reason
        .as_deref()
        .or(argument_hint.as_deref())
        .or(help)
        .unwrap_or_else(|| {
            paint.hint(Message::ProvidersComposerSearchActionsByNameOrDescriptionEsc)
        });
    let detail = if reason.is_some() {
        std::borrow::Cow::Owned(
            paint.format(Template::ProvidersCommandUnavailable, &[("reason", detail)]),
        )
    } else if argument_hint.is_none()
        && let Some(choice) = selected
        && matches!(
            choice.command,
            "send-role" | "lead" | "model-select" | "effort-select"
        )
    {
        std::borrow::Cow::Owned(paint.format(
            Template::ProvidersCommandIdentity,
            &[("description", detail), ("identity", &choice.label)],
        ))
    } else {
        std::borrow::Cow::Borrowed(detail)
    };
    let detail_rows = Paragraph::new(detail.as_ref())
        .wrap(ratatui::widgets::Wrap { trim: false })
        .line_count(content.width.max(1))
        .min(2) as u16;
    let rows = content.height.saturating_sub(detail_rows + 2) as usize;
    let start = popup
        .selected
        .unwrap_or(0)
        .saturating_sub(rows / 2)
        .min(count.saturating_sub(rows));
    let end = (start + rows).min(count);
    let range = if count == 0 {
        Cow::Borrowed(paint.hint(Message::ProvidersComposer0Matches))
    } else {
        Cow::Owned(format!("{}-{end}/{count}", start + 1))
    };
    query_row(frame, row(content, 0, 1), "/", &popup.query, &range, paint);
    let command_width = popup
        .candidates()
        .map(|choice| choice.command.len() + 1)
        .max()
        .unwrap_or(0)
        .min(content.width.saturating_sub(5) as usize / 2);
    for (visible, choice) in popup.candidates().skip(start).take(rows).enumerate() {
        let selected = popup.selected == Some(start + visible);
        let unavailable =
            choice.reason.is_some() || app.command_disabled_reason(choice.command).is_some();
        let style = if selected {
            paint.selected
        } else if unavailable {
            paint.muted
        } else {
            paint.surface
        };
        let command = format!("/{}", choice.command);
        let command = clipped(&command, command_width);
        let description = if matches!(
            choice.command,
            "send-role" | "lead" | "model-select" | "effort-select"
        ) {
            choice.label.as_str()
        } else {
            crate::command_help::key(choice.command)
                .map_or(choice.label.as_str(), |message| paint.hint(message))
        };
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(if selected { ">" } else { " " }, style),
                Span::styled(if unavailable { "x " } else { "  " }, style),
                Span::styled(
                    format!("{command:command_width$} "),
                    if selected || unavailable {
                        style
                    } else {
                        paint.accent
                    },
                ),
                Span::styled(description, if selected { style } else { paint.muted }),
            ]))
            .style(style),
            row(content, visible as u16 + 1, 1),
        );
    }
    if count == 0 {
        text(
            frame,
            row(content, 1, rows as u16),
            paint.hint(Message::ProvidersComposerNoMatchingCommandTryAShorterSearch),
            paint.muted,
        );
    }
    // Picker keys live in the footer; the popup ends with the selection detail.
    text(
        frame,
        row(
            content,
            content.height.saturating_sub(detail_rows),
            detail_rows,
        ),
        &clipped(&detail, content.width as usize * detail_rows as usize),
        paint.muted,
    );
}
