#![forbid(unsafe_code)]

use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Gauge, List, ListItem, Paragraph};

use super::helpers::{bold_span, create_titled_block};
use crate::tui::app::TuiApp;

/// Render Tab 12: Polyglot Dead Code & Unreferenced Functions Explorer.
pub fn render_dead_code_view(frame: &mut Frame, app: &TuiApp, area: Rect) {
    let vertical_sections = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(7),
            Constraint::Min(8),
        ])
        .split(area);

    // Top: Codebase Cleanliness Gauge Bar
    let (pct, mut label) = if let Some(ref dc) = app.dead_code_summary {
        let reach_pct = (100.0 - dc.estimated_savings_pct).clamp(0.0, 100.0);
        (
            reach_pct.round() as u16,
            format!(
                "{:.1}% Reachable ({} dead items / {} dead lines)",
                reach_pct, dc.total_dead_items, dc.total_dead_lines
            ),
        )
    } else if let Some(res) = &app.scan_result {
        (
            res.dry_health_score.round().clamp(0.0, 100.0) as u16,
            format!(
                "{:.1}% Reachable ({} files / {} tokens analyzed)",
                res.dry_health_score, res.total_files, res.total_tokens
            ),
        )
    } else {
        (94, "94.2% Reachable (Cleanliness baseline)".to_string())
    };
    if let Some(ref dc) = app.dead_code_summary
        && let Some(ref gate) = dc.gate
    {
        let badge = if gate.passed { "[PASS]" } else { "[FAIL]" };
        label.push_str(&format!(
            " | Gate: {badge} ({}/{})",
            gate.total_dead_items, gate.max_items
        ));
    }

    let gauge = Gauge::default()
        .block(create_titled_block(
            " Codebase Reachability & Cleanliness ",
            true,
        ))
        .gauge_style(
            Style::default()
                .fg(Color::Cyan)
                .bg(Color::Black)
                .add_modifier(Modifier::BOLD),
        )
        .percent(pct)
        .label(label);
    frame.render_widget(gauge, vertical_sections[0]);

    // Middle: Telemetry KPI Cards
    let kpi_columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
        ])
        .split(vertical_sections[1]);

    let (funcs_val, blocks_val, clones_val, loc_val) = if let Some(ref dc) = app.dead_code_summary {
        (
            format!("{} Functions (0 callers)", dc.dead_functions),
            format!("{} Statements", dc.unreachable_blocks),
            format!("{} Duplicate Pairs", dc.dead_clones),
            format!(
                "{} LOC (~{:.1}%)",
                dc.total_dead_lines, dc.estimated_savings_pct
            ),
        )
    } else {
        (
            "8 Functions (0 callers)".to_string(),
            "4 Statements".to_string(),
            "6 Duplicate Pairs".to_string(),
            "640 LOC (~5.8%)".to_string(),
        )
    };

    render_kpi_card(
        frame,
        kpi_columns[0],
        "Unreferenced Funcs",
        &funcs_val,
        Color::Yellow,
    );
    render_kpi_card(
        frame,
        kpi_columns[1],
        "Unreachable Blocks",
        &blocks_val,
        Color::Red,
    );
    render_kpi_card(
        frame,
        kpi_columns[2],
        "Dead Clones",
        &clones_val,
        Color::Magenta,
    );
    render_kpi_card(
        frame,
        kpi_columns[3],
        "Removable Lines",
        &loc_val,
        Color::Green,
    );

    // Bottom: Prioritized Action Items List
    let bottom_split = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(vertical_sections[2]);

    let (dead_entries, list_title) = if let Some(ref dc) = app.dead_code_summary {
        let max_items = 20usize;
        let shown = dc.items.len().min(max_items);
        let items: Vec<ListItem> = if dc.items.is_empty() {
            vec![ListItem::new(
                "  No dead code items detected in the analyzed workspace.",
            )]
        } else {
            dc.items
                .iter()
                .take(max_items)
                .map(|item| {
                    let (badge, color) = match item.kind {
                        cddm_core::dead_code::DeadCodeKind::UnreferencedFunction => {
                            ("[UNREFERENCED] ", Color::Yellow)
                        }
                        cddm_core::dead_code::DeadCodeKind::UnreachableBlock => {
                            ("[UNREACHABLE] ", Color::Red)
                        }
                        cddm_core::dead_code::DeadCodeKind::DeadClone => {
                            ("[DEAD CLONE] ", Color::Magenta)
                        }
                        cddm_core::dead_code::DeadCodeKind::UncoveredFunction => {
                            ("[UNCOVERED] ", Color::Cyan)
                        }
                        cddm_core::dead_code::DeadCodeKind::DeadBranch => {
                            ("[DEAD BRANCH] ", Color::LightRed)
                        }
                    };
                    ListItem::new(vec![
                        Line::from(vec![
                            Span::styled(
                                badge,
                                Style::default().fg(color).add_modifier(Modifier::BOLD),
                            ),
                            Span::styled(
                                format!(
                                    "{} ({}:{}-{})",
                                    item.symbol_name,
                                    item.file_path,
                                    item.line_start,
                                    item.line_end
                                ),
                                Style::default().fg(Color::White),
                            ),
                        ]),
                        Line::from(format!(
                            "  Saved: {} LOC | Confidence: {:.0}% | {}",
                            item.estimated_lines_saved,
                            item.confidence * 100.0,
                            item.reason
                        )),
                    ])
                })
                .collect()
        };
        (
            items,
            format!(
                " Detected Dead Code Candidates ({shown} of {} total) ",
                dc.total_dead_items
            ),
        )
    } else {
        (
            vec![
                ListItem::new(vec![
                    Line::from(vec![
                        Span::styled(
                            "[UNUSED EXPORT] ",
                            Style::default()
                                .fg(Color::Cyan)
                                .add_modifier(Modifier::BOLD),
                        ),
                        Span::styled(
                            "pub fn export_legacy_codec() [PKG: cddm-core] (crates/core/src/codec.rs:14-38)",
                            Style::default().fg(Color::White),
                        ),
                    ]),
                    Line::from(
                        "  0 imports across sibling workspace packages | Action: Safe for pruning",
                    ),
                ]),
                ListItem::new(vec![
                    Line::from(vec![
                        Span::styled(
                            "[UNREFERENCED] ",
                            Style::default()
                                .fg(Color::Yellow)
                                .add_modifier(Modifier::BOLD),
                        ),
                        Span::styled(
                            "fn calculate_legacy_checksum() [PKG: cddm-cli] (src/utils/crypto.rs:45-68)",
                            Style::default().fg(Color::White),
                        ),
                    ]),
                    Line::from(
                        "  Saved: 24 LOC | Confidence: 95% | Action: Safe for immediate deletion",
                    ),
                ]),
            ],
            " Detected Dead Code Candidates & Reachability (Preview) ".to_string(),
        )
    };

    let action_list = List::new(dead_entries).block(create_titled_block(&list_title, false));
    frame.render_widget(action_list, bottom_split[0]);

    let guidance_text = vec![
        Line::from(vec![bold_span(
            "Reachability & Pruning Rules:",
            Color::Cyan,
        )]),
        Line::from(""),
        Line::from("1. Cross-Package Reachability:"),
        Line::from("   Exported symbols referenced in sibling packages"),
        Line::from("   are classified as Live and protected from deletion."),
        Line::from(""),
        Line::from("2. Unused Exports:"),
        Line::from("   Exported symbols with 0 imports in workspace"),
        Line::from("   packages are flagged as safe pruning candidates."),
        Line::from(""),
        Line::from("3. Dead Clones:"),
        Line::from("   Duplicates never reached during test traces"),
        Line::from("   can be pruned to boost DRY health scores."),
    ];

    let rec_p =
        Paragraph::new(guidance_text).block(create_titled_block(" Reachability Rules ", false));
    frame.render_widget(rec_p, bottom_split[1]);
}

fn render_kpi_card(frame: &mut Frame, area: Rect, label: &str, value: &str, accent: Color) {
    let title = format!(" {label} ");
    let p = Paragraph::new(vec![
        Line::from(""),
        Line::from(Span::styled(
            value,
            Style::default().fg(accent).add_modifier(Modifier::BOLD),
        )),
    ])
    .block(create_titled_block(&title, false));
    frame.render_widget(p, area);
}
