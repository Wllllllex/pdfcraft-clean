//! Home tab: recommended tools, pinned tools, recent files and pinned folders (local only, never
//! another app's list), on the framework's start screen.

use std::cell::RefCell;

use craft::behavior::IconId;
use craft::behavior::{DisplayOrder, ItemSource, SizeHint};
use craft::keymap::CommandRef;
use craft::theme::TypeRole;
use craft::theme::variant::{Tone, Variant};
use craft::ui::buttons::{Button, IconButton};
use craft::ui::contract::Gap;
use craft::ui::contract::{ActivateOn, CollectionEvent, Pad, Props as _, Show as _, ShowCollection as _, ShowContainer as _, clicked};
use craft::ui::display::{PictureSize, Text};
use craft::ui::layout_components::{Row, Stack};
use craft::ui::list::ThumbSize;
use craft::ui::notices::Notice;
use craft::ui::runtime::env::Env;
use craft::ui::sections::{HeaderStrength, Section};
use craft::ui::shell::{RecentFile, StartAction, StartPlace, StartScreen};
use craft::ui::style::{DataColor, SurfaceKind};
use craft::ui::tile_grid::{CaptionPlace, GridZoom, Tile, TileGrid, TilePartEvent};
use pdfcraft_engine::catalog::{self, ToolGroup};

use crate::{PdfCraftApp, brand, panels::human_size};

pub mod folders_ui;

/// One card of the Acrobat-style "创建和编辑" grid: the caption it shows, the tool it selects
/// and, when there is no tool behind it, the group whose icon it borrows (those cards are greyed).
struct Card {
    label: &'static str,
    group: Option<&'static str>,
    icon_from: &'static str,
}

/// Acrobat's home grid, in Acrobat's order. Adobe Sign, Send for comments and Rich media have no
/// tool behind them here: their cards are drawn greyed and do nothing.
const CARDS: [Card; 12] = [
    Card { label: "创建 PDF", group: Some("create"), icon_from: "create" },
    Card { label: "合并文件", group: Some("combine"), icon_from: "combine" },
    Card { label: "组织页面", group: Some("organize"), icon_from: "organize" },
    Card { label: "编辑 PDF", group: Some("edit"), icon_from: "edit" },
    Card { label: "导出 PDF", group: Some("export"), icon_from: "export" },
    Card { label: "扫描和 OCR", group: Some("scan"), icon_from: "scan" },
    Card { label: "填写和签名", group: Some("fill_sign"), icon_from: "fill_sign" },
    Card { label: "注释", group: Some("comment"), icon_from: "comment" },
    Card { label: "保护", group: Some("protect"), icon_from: "protect" },
    Card { label: "Adobe Sign", group: None, icon_from: "certificate" },
    Card { label: "发送以供注释", group: None, icon_from: "actions" },
    Card { label: "富媒体", group: None, icon_from: "ai" },
];

/// The home grid: three cards across, Acrobat captions, grey cards for the tools we do not have.
fn acrobat_grid(ui: &mut egui::Ui, asked: &RefCell<Vec<Asked>>) {
    let out = TileGrid::<usize>::new("创建和编辑".to_string())
        .activate(ActivateOn::Click)
        .natural_height(true)
        .card()
        .card_text(craft::ui::tile_grid::CardText::Preset)
        .regular_card_padding()
        .aspect(1.55)
        .zoom(GridZoom::Fixed(1.0))
        .show_items(ui, &Tools(CARDS.len()), &mut |key, _| {
            let card = &CARDS[*key];
            let from = catalog::group(card.icon_from);
            let icon = from.map_or("file", |g| g.icon);
            let hue = from.map_or(egui::Color32::from_rgb(150, 150, 150), |g| egui::Color32::from_rgb(g.hue[0], g.hue[1], g.hue[2]));
            let tile = Tile::new(card.label.to_string())
                .icon(IconId::new(icon))
                .hue(DataColor::new(hue))
                .accessible_name(card.label.to_string())
                // An empty summary action is what centres a card: the icon goes above the centred name, as
                // Acrobat's cards show theirs. A click on the card itself still opens the tool.
                .summary_action(String::new());
            if card.group.is_some() { tile } else { tile.detail("本版本暂不提供".to_string()) }
        });
    for event in out.response.events {
        if let CollectionEvent::Activate(key) = event {
            if let Some(id) = CARDS[key].group {
                asked.borrow_mut().push(Asked::Select(id));
            }
        }
    }
}

/// What a section of the page asked for; the page runs it once the screen has been shown.
enum Asked {
    Select(&'static str),
    Open,
    Unpin(&'static str),
    PinTools,
    CloseCommunityCard,
    Link(&'static str),
}

/// Recommended actions use the compact cards, followed by the file picker.
fn recommended_grid(ui: &mut egui::Ui, groups: &[&'static ToolGroup], asked: &RefCell<Vec<Asked>>) {
    let out = TileGrid::<usize>::new(tl!("Recommended tools").to_string())
        .activate(ActivateOn::Click)
        .natural_height(true)
        .card()
        .caption(CaptionPlace::None)
        .aspect(2.0)
        .zoom(GridZoom::Fixed(1.05))
        .show_items(ui, &Tools(groups.len() + 1), &mut |key, _| {
            if let Some(g) = groups.get(*key) {
                let description =
                    g.sections.first().map(|s| s.items.iter().take(3).map(|i| tl!(i.label)).collect::<Vec<_>>().join(" · ")).unwrap_or_default();
                tool_tile(g, false).accessible_name(tl!(g.label).to_string()).detail(description).summary_action(tl!("Use now").to_string())
            } else {
                Tile::new(tl!("Open file").to_string()).icon(IconId::new("folder_open")).summary_action("")
            }
        });
    for event in out.response.events {
        if let CollectionEvent::Activate(key) = event {
            if let Some(g) = groups.get(key) {
                asked.borrow_mut().push(Asked::Select(g.id));
            } else if key == groups.len() {
                asked.borrow_mut().push(Asked::Open);
            }
        }
    }
}

/// Tool tiles keyed by their position in the shown list.
struct Tools(usize);

impl DisplayOrder<usize> for Tools {
    fn len(&self) -> usize {
        self.0
    }

    fn key(&self, at: usize) -> usize {
        at
    }

    fn index_of(&self, key: &usize) -> Option<usize> {
        (*key < self.0).then_some(*key)
    }
}

impl ItemSource<usize> for Tools {
    fn size_hint(&self, _at: usize) -> SizeHint {
        SizeHint::Aspect(1.0)
    }
}

/// The tile of tool group `g`; `unpinnable` adds the hover action that takes it off Home.
fn tool_tile(g: &'static ToolGroup, unpinnable: bool) -> Tile<'static> {
    let hue = DataColor::new(egui::Color32::from_rgb(g.hue[0], g.hue[1], g.hue[2]));
    let tile = Tile::new(tl!(g.label).to_string()).icon(IconId::new(g.icon)).hue(hue);
    if unpinnable { tile.action(IconId::new("close"), CommandRef::new("home.unpin_tool")) } else { tile }
}

/// A grid of the tools `groups`; a click selects a tool and, with `unpinnable`, the hover action unpins it.
///
/// The start page scrolls as a whole, so the grid takes the height of its rows and owns no scroll.
fn tool_grid(ui: &mut egui::Ui, name: &str, groups: &[&'static ToolGroup], unpinnable: bool, asked: &RefCell<Vec<Asked>>) {
    let out = TileGrid::<usize>::new(name.to_string()).activate(ActivateOn::Click).natural_height(true).show_items(
        ui,
        &Tools(groups.len()),
        &mut |key, _| tool_tile(groups[*key], unpinnable),
    );
    for event in out.response.events {
        match event {
            CollectionEvent::Activate(key) => {
                if let Some(g) = groups.get(key) {
                    asked.borrow_mut().push(Asked::Select(g.id));
                }
            }
            CollectionEvent::Item(key, TilePartEvent::Action(0)) => {
                if let Some(g) = groups.get(key) {
                    asked.borrow_mut().push(Asked::Unpin(g.id));
                }
            }
            _ => {}
        }
    }
}

/// Draw the Home page: the welcome text, community card, tools, recent files and pinned folders.
pub fn show(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    #[cfg(not(target_arch = "wasm32"))]
    app.refresh_pinned(ui.input(|i| i.time));

    let files: Vec<RecentFile> = app
        .recent
        .iter()
        .map(|r| {
            let pages = crate::i18n::trn(crate::i18n::current(), r.pages as u64, "{n} page", "{n} pages");
            RecentFile::new(r.path.as_str(), r.name.as_str()).note(format!("{pages} · {}", human_size(r.size)))
        })
        .collect();
    #[cfg(not(target_arch = "wasm32"))]
    let pinned_folders = app.pinned_folders(&Env::of(ui));

    let pinned_tools: Vec<&'static ToolGroup> = app.pinned_tools.iter().filter_map(|id| catalog::group(id)).collect();
    let asked = RefCell::new(Vec::new());

    // PLAN: assumed fields `recent_view: RecentView` and `recent_sort: RecentSort` on PdfCraftApp (pdf-hub-w1).
    let (mut view, mut sort) = (app.recent_view, app.recent_sort);
    let mut screen = StartScreen::new(craft::ui::contract::Bind::bound(&mut view), craft::ui::contract::Bind::bound(&mut sort), &files)
        .max_recent(app.recent_limit)
        // Production's start screen: heading-strength section titles (Clear recent beside Recent) and the pinned
        // folders above the recent files.
        .heading_sections()
        .pinned_first()
        .offers_new(false)
        // Open is in the title bar, as in production.
        .offers_open(false)
        .pinned_title(tl!("Folders").to_string())
        .drop_hint(tl!("Files you open in PdfCraft appear here").to_string())
        .section(StartPlace::BeforeRecent, |ui, _| {
            let _ = Text::new(tl!("Welcome to PdfCraft").to_string()).role(TypeRole::Display).show(ui);
            let _ = Text::new(tl!("An open-source PDF workbench — local, private, and scriptable.").to_string()).show(ui);
            // Acrobat's home: one "创建和编辑" card grid, Acrobat's captions and grey cards where this
            // build has no tool behind them.
            Stack::new().label("创建和编辑").fill_width().surface(SurfaceKind::Raised).pad(Pad::Regular).show(ui, |ui, _| {
                let _ = Text::new("创建和编辑".to_string()).role(TypeRole::Heading).show(ui);
                acrobat_grid(ui, &asked);
            });
            // The heading is the page's, with "Pin a tool…" at its end, as the framework's own sections show theirs.
            let _ = Section::fixed(tl!("Pinned Tools").to_string())
                .strength(HeaderStrength::Heading)
                .quiet_header()
                .header_gap(Gap::Section)
                .controls(|ui, _| {
                    if Button::new(tl!("Pin a tool…").to_string())
                        .id_salt("pin-a-tool")
                        .variant(Variant::GHOST)
                        .icon(IconId::new("pin"))
                        .show(ui)
                        .clicks
                        > 0
                    {
                        asked.borrow_mut().push(Asked::PinTools);
                    }
                })
                .show(ui, |ui, _| {
                    if pinned_tools.is_empty() {
                        let _ = Notice::new(Tone::Neutral, tl!("Pin your favorite tools here for quick access.").to_string()).show(ui);
                    } else {
                        tool_grid(ui, tl!("Pinned Tools"), &pinned_tools, true, &asked);
                    }
                });
        })
        .section(StartPlace::AfterSections, |ui, _| {
            let _ = Text::new(tl!("Privacy").to_uppercase()).role(TypeRole::Label).show(ui);
            let _ =
                Text::new(tl!("PdfCraft works offline. No telemetry, no account, and no cloud processing unless you add a provider.").to_string())
                    .show(ui);
        });
    #[cfg(not(target_arch = "wasm32"))]
    {
        screen = screen.pinned(&pinned_folders);
    }
    let actions = screen.show(ui).actions;
    app.recent_view = view;
    app.recent_sort = sort;

    for action in actions {
        match action {
            StartAction::Open => app.open_dialog(),
            StartAction::OpenRecent(path) | StartAction::OpenPinnedFile(path) => app.open_recent(&path.to_string_lossy()),
            StartAction::RemoveRecent(path) => {
                let path = path.to_string_lossy();
                app.recent.retain(|r| r.path != path);
            }
            StartAction::ClearRecent => {
                app.execute(ui.ctx(), "file.clear_recent");
            }
            #[cfg(not(target_arch = "wasm32"))]
            StartAction::RevealRecent(path) | StartAction::OpenPinned(path) => crate::menus::tab_context::reveal_on_jobs(app, path),
            StartAction::PinFolder => app.pin_folder_dialog(),
            StartAction::UnpinFolder(path) => app.unpin_folder(&path.to_string_lossy()),
            StartAction::FoldPinned(path) => app.pinned.toggle_collapsed(&path.to_string_lossy()),
            StartAction::ExpandPinned(path) => app.pinned.toggle_expanded(&path.to_string_lossy()),
            _ => {}
        }
    }
    for ask in asked.into_inner() {
        match ask {
            Asked::Select(id) => app.select_tool(ui.ctx(), id),
            Asked::Open => app.open_dialog(),
            Asked::Unpin(id) => app.unpin_tool(id),
            // PLAN: assumed `PdfCraftApp::open_pin_tools(&mut self)` (pdf-dialogs-w9).
            Asked::PinTools => app.open_pin_tools(),
            Asked::CloseCommunityCard => app.community_card_closed = true,
            Asked::Link(id) => {
                app.execute(ui.ctx(), id);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn review_pinned_recommended_tools_appear_once() {
        use egui_kittest::kittest::Queryable;
        let label = catalog::group("edit").map_or("", |g| g.label);
        let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(1500.0, 1200.0)).build_eframe(|cc| {
            crate::PdfCraftApp::install_runtime(&cc.egui_ctx);
            {
                let info = craft::host::AppInfo { id: "pdfcraft", name: "PdfCraft", version: "0" };
                let jobs = std::sync::Arc::new(craft::host::ManualJobs::new());
                let host = craft::host::Host::builder(info).jobs(jobs).build();
                let mut app = PdfCraftApp::for_unit_tests_on(std::sync::Arc::new(host));
                app.set_option(&egui::Context::default(), "language", "en").ok();
                app.pinned_tools = vec!["edit".into()];
                app
            }
        });
        h.run_steps(4);
        // The tiles of Home's two tool grids; the All tools panel beside Home lists the tool too.
        let tiles: usize = [tl!("Recommended tools"), tl!("Pinned Tools")]
            .into_iter()
            .filter_map(|grid| h.query_by_role_and_label(egui::accesskit::Role::ListBox, grid))
            .map(|grid| grid.query_all_by_role_and_label(egui::accesskit::Role::ListItem, tl!(label)).count())
            .sum();
        assert_eq!(tiles, 1, "one tile for the tool");
    }
}
