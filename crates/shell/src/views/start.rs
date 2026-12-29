//! Start and search are one panel: typing turns the first into the second.
use crate::state::*;
use crate::ui::*;
use smooth_core::color::{rgb, Color};
use smooth_core::config::{Beside, Shelf, StartAt, StartSize};
use smooth_core::i18n::tr;
use smooth_core::start::Tile;
use smooth_core::{rect, Rect};
use smooth_platform::apps::App;
use std::collections::BTreeMap;

const PAD: f32 = 18.0;
const TILE: f32 = 92.0;
const COLUMN: f32 = 604.0 / 6.0;
/// Around a pinned icon with its name, and without one.
const NAMED: f32 = TILE - ICON_SIZE;
const BARE: f32 = 20.0;
/// A tile narrower than this has no room for a name.
const NARROW: f32 = 60.0;
/// The card at the side: room around it and within.
const GAP: f32 = 14.0;
const EDGE: f32 = 12.0;
/// What the button for the rest of the pins is known by.
const PINS: &str = "\npins";
/// So many recent files are looked up.
pub const FILES: usize = 24;
pub const ICON_SIZE: f32 = 40.0;
pub const FOLDER_RADIUS: f32 = 11.5;
const HEADER: f32 = 30.0;
const FOLDER_COLS: usize = 4;
pub const ROWS: usize = 7;
const ROW: f32 = 50.0;
/// The card next to the results: its picture, names and button, and a line for everything else that can be done.
const CARD: f32 = 198.0;
const LINE: f32 = 34.0;
/// What stands above the recent files and all apps.
const HEADING: f32 = 34.0;
const FILE: f32 = 48.0;
/// All apps as a list: a letter, and an app or a folder.
const LETTER: f32 = 30.0;
const APP: f32 = 42.0;
const AZ: &str = "A–Z";

/// How many apps are next to each other, how many rows of pins there are before one has to scroll, and how many of all apps.
fn shape(st: &State) -> (usize, usize, f32) {
    match st.cfg.search.start_size {
        StartSize::Small if beside(st) => (4, 2, 1.4),
        StartSize::Normal if beside(st) => (4, 3, 2.4),
        StartSize::Large if beside(st) => (6, 4, 3.4),
        StartSize::Small => (5, 2, 1.4),
        StartSize::Normal => (6, 3, 2.4),
        StartSize::Large => (8, 4, 3.4),
    }
}
/// How many pins are next to each other, in Start itself and in a folder.
pub fn cols(st: &State, folder: bool) -> usize {
    if folder {
        FOLDER_COLS
    } else if beside(st) {
        st.cfg.search.side.pins.columns.into()
    } else {
        shape(st).0
    }
}
/// How large the icon of a pin is, in Start itself and in a folder.
pub fn icon_size(st: &State, folder: bool) -> f32 {
    if !folder && beside(st) {
        st.cfg.search.side.pins.icon
    } else {
        ICON_SIZE
    }
}
/// Whether the pins and the recent files stand next to all apps. Without those there is nothing to stand next to.
fn beside(st: &State) -> bool {
    let cfg = &st.cfg.search;
    cfg.side.on && cfg.all_apps && (cfg.pinned || cfg.recent)
}
/// How wide the list and the card next to it are. On a small screen the card gives way first.
fn widths(st: &State, ctx: Ctx) -> (f32, f32) {
    let least = Beside::WIDTHS.0;
    let room = ctx.w - 24.0 - 2.0 * PAD - GAP;
    let list = match st.cfg.search.start_size {
        StartSize::Small => 340.0,
        StartSize::Normal => 4.0 * COLUMN,
        StartSize::Large => 6.0 * COLUMN,
    };
    let list = list.min(room - least);
    (list, st.cfg.search.side.width.min(room - list))
}
/// How long an app may lie around before it counts as not used, in days.
const UNUSED: i64 = 30;

/// Whether an app is put away. `used`: the days on record, and the seconds of each app.
fn hides(st: &State, a: &App, used: &(usize, BTreeMap<String, i64>)) -> bool {
    let cfg = &st.cfg.search;
    if cfg.hidden.contains(&a.id) {
        return true;
    }
    if !cfg.useful || cfg.shown.contains(&a.id) {
        return false;
    }
    let secs = |k: &str| if k.is_empty() { 0 } else { used.1.get(&k.to_lowercase()).copied().unwrap_or(0) };
    if secs(&a.id) + secs(&a.target) > 0 || st.pins().contains(&a.id) || st.start_pins().contains(&a.id) {
        return false;
    }
    // Before two weeks have gone by, nobody knows what is used. Of apps from the Store the age is unknown.
    let old = a.since > 0 && a.since < smooth_platform::util::now() - UNUSED * 86400;
    a.rare || old && used.0 >= 14
}
fn used(st: &State) -> (usize, BTreeMap<String, i64>) {
    st.screen.since(st.today().add(-UNUSED))
}
pub fn away(st: &State, id: &str) -> bool {
    st.app(id).is_some_and(|a| hides(st, a, &used(st)))
}

enum Row<'a> {
    Letter(char),
    App(&'a App, bool),
    /// Its name, how many apps are in it, and whether it is open.
    Folder(&'a str, usize, bool),
    Tiles(Vec<&'a App>),
    More(usize, bool),
}
impl Row<'_> {
    fn height(&self) -> f32 {
        match self {
            Row::Letter(_) => LETTER,
            Row::App(..) | Row::Folder(..) => APP,
            Row::Tiles(_) => TILE,
            Row::More(..) => 48.0,
        }
    }
}
const MORE: &str = "\n";
fn letter(name: &str) -> char {
    let c = name.chars().next().and_then(|c| smooth_core::search::fold(c).to_uppercase().next()).unwrap_or('#');
    if c.is_alphabetic() {
        c
    } else {
        '#'
    }
}
/// Everything below "All apps", from top to bottom.
fn rows(st: &State) -> Vec<Row<'_>> {
    let mut out = vec![];
    if !st.cfg.search.all_apps || st.apps.is_empty() {
        return out;
    }
    let used = used(st);
    let (rest, shown): (Vec<&App>, Vec<&App>) = st.apps.iter().partition(|a| hides(st, a, &used));
    lay(st, shown, &mut out);
    if !rest.is_empty() {
        let open = st.open_folders.contains(MORE);
        out.push(Row::More(rest.len(), open));
        if open {
            // Without their folders: it is a list to look something up in.
            match st.cfg.search.list {
                true => out.extend(rest.into_iter().map(|a| Row::App(a, false))),
                false => out.extend(rest.chunks(shape(st).0).map(|r| Row::Tiles(r.to_vec()))),
            }
        }
    }
    out
}
fn lay<'a>(st: &State, apps: Vec<&'a App>, out: &mut Vec<Row<'a>>) {
    if !st.cfg.search.list {
        return out.extend(apps.chunks(shape(st).0).map(|r| Row::Tiles(r.to_vec())));
    }
    let mut folders: BTreeMap<&str, Vec<&App>> = BTreeMap::new();
    for a in apps.iter().filter(|a| !a.folder.is_empty()) {
        folders.entry(&a.folder).or_default().push(a);
    }
    // One thing alone needs no folder.
    folders.retain(|_, v| v.len() > 1);
    let mut all: Vec<(&str, Option<&App>)> = folders.keys().map(|f| (*f, None)).collect();
    all.extend(apps.iter().filter(|a| !folders.contains_key(a.folder.as_str())).map(|a| (a.name.as_str(), Some(*a))));
    let sign = |n: &str| (letter(n) != '#', n.chars().flat_map(|c| smooth_core::search::fold(c).to_lowercase()).collect::<String>());
    all.sort_by_cached_key(|x| sign(x.0));
    let mut last = None;
    for (name, app) in all {
        let l = letter(name);
        if last.replace(l) != Some(l) {
            out.push(Row::Letter(l));
        }
        let Some(a) = app else {
            let open = st.open_folders.contains(name);
            out.push(Row::Folder(name, folders[name].len(), open));
            if open {
                out.extend(folders[name].iter().map(|a| Row::App(a, true)));
            }
            continue;
        };
        out.push(Row::App(a, false));
    }
}
/// The letters all apps begin with, and how far down each of them is.
pub fn letters(st: &State) -> Vec<(char, f32)> {
    let mut y = above(st) + HEADING;
    let mut out: Vec<(char, f32)> = vec![];
    for r in rows(st) {
        match &r {
            Row::Letter(l) => out.push((*l, y)),
            Row::Tiles(apps) => {
                for l in apps.iter().map(|a| letter(&a.name)) {
                    if !out.iter().any(|o| o.0 == l) {
                        out.push((l, y));
                    }
                }
            }
            // What is put away follows no order of its own.
            Row::More(..) => break,
            _ => {}
        }
        y += r.height();
    }
    out
}
fn searching(st: &State) -> bool {
    !st.draft(Field::Search).trim().is_empty()
}

/// Of the pins with their heading, up to that many rows of them.
fn pins_height(st: &State, most: usize) -> f32 {
    if !st.cfg.search.pinned {
        return 0.0;
    }
    HEADER + pinned(st).div_ceil(cols(st, false)).clamp(1, most) as f32 * TILE
}
fn pinned(st: &State) -> usize {
    st.cfg.bar.start_pins.as_ref().map_or_else(|| st.pins().len(), |p| p.0.len())
}
/// What stands above all apps.
fn above(st: &State) -> f32 {
    if beside(st) {
        0.0
    } else {
        pins_height(st, usize::MAX) + files_height(st)
    }
}
/// How high a tile is on the card, that wide.
fn tile_height(shelf: Shelf, w: f32) -> f32 {
    shelf.icon + if w / f32::from(shelf.columns) < NARROW { BARE } else { NAMED }
}
fn file_height(shelf: Shelf) -> f32 {
    (shelf.icon + 14.0).max(34.0)
}
/// How many pins are on show there, of how many.
fn on_show(st: &State, open: bool) -> (usize, usize) {
    let (n, s) = (pinned(st), st.cfg.search.side.pins);
    (if open { n } else { n.min(s.rows as usize * s.columns as usize) }, n)
}
/// Everything on the card, `w` wide. `open`: with all the pins.
fn side_height(st: &State, w: f32, open: bool) -> f32 {
    let cfg = &st.cfg.search;
    let pins = if cfg.pinned { HEADER + on_show(st, open).0.div_ceil(cfg.side.pins.columns.into()).max(1) as f32 * tile_height(cfg.side.pins, w) } else { 0.0 };
    let files = match recent(st) {
        0 => 0.0,
        n => HEADING + n.div_ceil(cfg.side.files.columns.into()) as f32 * file_height(cfg.side.files),
    };
    pins + files
}
fn files_height(st: &State) -> f32 {
    match recent(st) {
        0 => 0.0,
        n => HEADING + n.div_ceil(2) as f32 * FILE,
    }
}
fn apps_height(st: &State) -> f32 {
    let rows = rows(st);
    if rows.is_empty() {
        0.0
    } else {
        HEADING + rows.iter().map(Row::height).sum::<f32>()
    }
}
fn list_height(st: &State) -> f32 {
    above(st) + apps_height(st)
}
/// The first rows of pins, the recent files, and enough of all apps to see that there is more below.
fn shown_height(st: &State) -> f32 {
    let (_, pins, apps) = shape(st);
    if beside(st) {
        // As high as it is with everything in one list.
        return HEADER + HEADING + (pins as f32 + apps) * TILE;
    }
    pins_height(st, pins) + files_height(st) + if !st.cfg.search.all_apps || st.apps.is_empty() { 0.0 } else { HEADING + apps * TILE }
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    if searching(st) {
        let list = (st.results.len().min(ROWS) as f32 * ROW).max(CARD + 3.0 * LINE);
        // Enough for any of them, so that it stays as it is while going through the list.
        let list = st.results.iter().take(ROWS).map(|h| CARD + h.more.len() as f32 * LINE).fold(list, f32::max);
        return (800.0f32.min(ctx.w - 24.0), PAD + 48.0 + 12.0 + list + 12.0 + 20.0 + PAD);
    }
    rest(st, ctx)
}
/// While nothing is looked for.
fn rest(st: &State, ctx: Ctx) -> (f32, f32) {
    let side = beside(st).then(|| widths(st, ctx));
    let w = 2.0 * PAD + side.map_or(shape(st).0 as f32 * COLUMN, |(list, card)| list + GAP + card);
    // In the middle of the screen it leaves the bar alone.
    let room = ctx.h - if st.cfg.search.start_at == StartAt::Middle { (2.0 * crate::layout::strip(st)).max(120.0) } else { 24.0 };
    let list = PAD + 48.0 + 12.0 + shown_height(st) + 10.0 + 40.0 + PAD;
    let card = side.map_or(0.0, |(_, card)| 2.0 * (PAD + EDGE) + side_height(st, card - 2.0 * EDGE, false));
    (w.min(ctx.w - 24.0), list.max(card).min(room))
}
/// Where it is in the middle of the screen. The field stays where it is when typing turns Start into search.
pub fn middle(st: &State, ctx: Ctx, s: (f32, f32)) -> Rect {
    let (m, top) = (crate::layout::middle(ctx, s), crate::layout::middle(ctx, rest(st, ctx)).y);
    rect(m.x, top.min(ctx.h - s.1 - 12.0).max(12.0), s.0, s.1)
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    if beside(st) && !searching(st) {
        let card = a.cut_right(widths(st, ui.ctx).1);
        a.cut_right(GAP);
        ui.card(card);
        let q = card.inset(EDGE, EDGE);
        ui.out.day = Some((q, side_height(st, q.w, st.open_folders.contains(PINS))));
    }
    ui.field(a.cut_top(48.0), Field::Search, tr("Search apps, files and the web"), Some(g::SEARCH), 15.0);
    a.cut_top(12.0);
    if searching(st) {
        return results(ui, a);
    }
    let mut foot = a.cut_bottom(40.0);
    a.cut_bottom(10.0);
    ui.out.body = Some((a, list_height(st)));

    // From the right. The first one behind a menu, so that no single click turns the computer off.
    let mut buttons =
        vec![(g::POWER, tr("Power"), Act::Open(What::Menu(Menu::Power))), (g::LOCK, tr("Lock"), Act::Session(Session::Lock)), (g::SETTINGS, tr("Windows settings"), Act::Url("ms-settings:".into()))];
    if st.cfg.search.places {
        // By the names Windows has for them, wherever they are.
        buttons.extend(
            [(g::PICTURE, tr("Pictures"), "shell:My Pictures"), (g::DOWNLOAD, tr("Downloads"), "shell:Downloads"), (g::FILE, tr("Documents"), "shell:Personal")]
                .map(|(gl, l, at)| (gl, l, Act::Url(at.into()))),
        );
    }
    let me = foot.cut_left((foot.w - 40.0 * buttons.len() as f32).min(260.0));
    let pic = rect(me.x, me.cy() - 15.0, 30.0, 30.0);
    let name = Some(st.cfg.general.name.trim()).filter(|n| !n.is_empty()).unwrap_or(&st.user);
    match st.user_picture.as_ref().and_then(|p| st.icon(p)) {
        Some(b) => ui.p.image(&b, pic, 15.0, 1.0),
        None => {
            ui.p.fill(pic, 15.0, c.accent);
            let initial: String = name.chars().next().unwrap_or('S').to_uppercase().collect();
            ui.center(&initial, pic, 13.5, 600, c.on_accent);
        }
    }
    ui.text(name, rect(pic.right() + 10.0, me.y, me.w - 40.0, me.h), 13.0, 600, c.text);
    ui.spot(me.inset(-4.0, 1.0), tr("Account settings"), 16.0, Act::Url("ms-settings:yourinfo".into()));
    for (gl, l, act) in buttons {
        let b = foot.cut_right(40.0);
        ui.icon_button(b.center(36.0, 36.0), gl, l, act).tip = Some(l.into());
    }
}
fn recent(st: &State) -> usize {
    let most = match st.cfg.search.side.files {
        _ if !st.cfg.search.recent => 0,
        s if beside(st) => s.rows as usize * s.columns as usize,
        _ => 6,
    };
    st.recent.len().min(most)
}

fn app_icon(ui: &Ui, r: Rect, id: &str) {
    ui.picture(&IconRef::App(id.into()), r);
}

/// Centre incomplete rows and let a single row use slightly larger icons.
fn miniature(r: Rect, count: usize, i: usize) -> Rect {
    let size = if count <= 2 { 16.0 } else { 14.0 };
    let x = match (count, i) {
        (1, _) | (3, 2) => 0.0,
        (_, 0 | 2) => -8.0,
        _ => 8.0,
    };
    let y = if count <= 2 {
        0.0
    } else if i < 2 {
        -8.0
    } else {
        8.0
    };
    let k = r.w / ICON_SIZE;
    r.center(size * k, size * k).offset(x * k, y * k)
}

fn folder_icon<'a>(ui: &Ui, r: Rect, apps: impl Iterator<Item = &'a str> + Clone) {
    if !ui.p.sees(r.inset(-4.0, -4.0)) {
        return;
    }
    let q = FOLDER_RADIUS * r.w / ICON_SIZE;
    if ui.c.edge.is_some() {
        ui.plate(r, q, ui.c.card);
    }
    let (shadow, top, bottom, rim) = if ui.c.edge.is_some() {
        (0.0, Color::WHITE.alpha(0.0), Color::WHITE.alpha(0.0), 0.0)
    } else if ui.c.dark {
        (0.24, Color::WHITE.alpha(0.33), rgb(0xb9c9ec).alpha(0.18), 0.26)
    } else {
        (0.115, Color::WHITE.alpha(0.90), rgb(0xfafcff).alpha(0.46), 0.84)
    };
    for i in (0..5).rev() {
        let spread = i as f32 * 0.42;
        let shade = rgb(0x02091b).alpha(shadow * (5 - i) as f32 / 15.0);
        ui.p.fill(r.inset(-spread, -spread).offset(0.0, 1.35), q + spread, shade);
    }
    ui.p.fill_gradient(r, q, &[(0.0, top), (1.0, bottom)], false);
    ui.p.stroke(r, q, 0.9, Color::WHITE.alpha(rim));
    ui.p.stroke(r.inset(1.0, 1.0), q - 1.0, 0.5, Color::WHITE.alpha(0.08));
    let preview = apps.take(4);
    let count = preview.clone().count();
    for (i, id) in preview.enumerate() {
        app_icon(ui, miniature(r, count, i), id);
    }
}

pub fn drag_icon(ui: &Ui, tile: &Tile, size: f32) {
    let r = ui.p.area().center(size, size);
    match tile {
        Tile::App(id) => app_icon(ui, r, id),
        Tile::Folder(id) => {
            if let Some(f) = ui.st.cfg.bar.start_pins.as_ref().and_then(|p| p.folder(*id)) {
                folder_icon(ui, r, f.apps.iter().map(String::as_str));
            }
        }
    }
}

pub fn folder_size(st: &State, ctx: Ctx) -> (f32, f32) {
    let count = st.start_folder().map_or(0, |f| f.apps.len());
    let rows = count.div_ceil(FOLDER_COLS).clamp(1, 3);
    let height = 80.0 + TILE * rows as f32;
    (436.0, height.min(size(st, ctx).1 - 32.0))
}

pub fn folder(ui: &mut Ui) {
    let Some(f) = ui.st.start_folder() else { return };
    let mut a = ui.p.area().inset(PAD, PAD);
    let header = a.cut_top(38.0);
    if ui.st.field == Some(Field::FolderName) {
        ui.field(header.inset(24.0, 0.0), Field::FolderName, tr("Folder name"), None, 16.0);
    } else {
        let width = (ui.p.measure(&f.name, 16.0, 600) + 32.0).clamp(72.0, header.w);
        let title = header.center(width, header.h);
        let s = ui.spot(title, &f.name, 12.0, Act::EditFolder(f.id));
        s.tip = Some(tr("Rename").into());
        ui.center(&f.name, title.inset(8.0, 0.0), 16.0, 600, ui.c.text);
    }
    a.cut_top(6.0);
    ui.out.body = Some((a, TILE * f.apps.len().div_ceil(FOLDER_COLS).max(1) as f32));
}

pub fn folder_body(ui: &mut Ui) {
    let Some(f) = ui.st.start_folder() else { return };
    let mut a = ui.p.area();
    grid(ui, &mut a, Some(f.id), TILE, usize::MAX);
}

/// The icon inside the shortcut's clickable area, also the origin of a folder opening.
pub fn tile_icon(spot: Rect, size: f32) -> Rect {
    if spot.w + 8.0 < NARROW {
        return spot.center(size, size);
    }
    rect(spot.cx() - size / 2.0, spot.y + 12.0, size, size)
}

fn tile_name(ui: &Ui, r: Rect, name: &str) {
    if r.w < NARROW {
        return;
    }
    ui.center(name, rect(r.x + 5.0, r.bottom() - 31.0, r.w - 10.0, 20.0), 12.0, 400, ui.c.text);
}

/// Draw both the static tiles and their individual layers during a drag.
pub fn paint_tile(ui: &Ui, r: Rect, tile: &Tile, size: f32, group: Option<&str>) {
    let q = r.inset(4.0, 3.0);
    let icon = tile_icon(q, size);
    let pins = ui.st.cfg.bar.start_pins.as_ref();
    match (tile, group) {
        (Tile::App(id), None) => {
            app_icon(ui, icon, id);
            tile_name(ui, r, &ui.st.app_name(id));
        }
        (Tile::App(id), Some(held)) => {
            folder_icon(ui, icon, [id.as_str(), held].into_iter());
            let base = tr("New folder");
            let name = pins.map_or_else(|| base.to_owned(), |p| p.folder_name(base));
            tile_name(ui, r, &name);
        }
        (Tile::Folder(id), _) => {
            let Some(f) = pins.and_then(|p| p.folder(*id)) else { return };
            folder_icon(ui, icon, f.apps.iter().map(String::as_str).chain(group));
            tile_name(ui, r, &f.name);
        }
    }
    if group.is_some() {
        ui.p.stroke(q.inset(1.0, 1.0), 15.0, 2.0, ui.c.accent);
    }
}

/// `tall`: how high a row is. `most`: how many are on show.
fn grid(ui: &mut Ui, a: &mut Rect, folder: Option<u32>, tall: f32, most: usize) {
    let st = ui.st;
    let (cols, size) = (cols(st, folder.is_some()), icon_size(st, folder.is_some()));
    let drag = st.pin_drag.as_ref().filter(|d| d.folder == folder);
    let tiles = st.start_pins().tiles(folder).unwrap_or_default();
    if tiles.is_empty() && folder.is_none() {
        ui.text(tr("Right-click an app to pin it here"), a.cut_top(tall).inset(6.0, 0.0), 13.0, 400, ui.c.faint);
    }
    for row in tiles[..tiles.len().min(most)].chunks(cols) {
        for (i, r) in a.cut_top(tall).columns(cols, 0.0).into_iter().enumerate() {
            ui.out.pin_cells.push(r);
            let Some(tile) = row.get(i) else { continue };
            if drag.is_some() {
                continue;
            }
            let q = r.inset(4.0, 3.0);
            let act = Act::StartTile(tile.clone());
            match tile {
                Tile::App(id) => {
                    let name = st.app_name(id);
                    let s = ui.spot(q, &name, 16.0, act);
                    s.alt = Act::Open(What::Menu(Menu::StartApp(id.clone())));
                    // Where there is no room for the name.
                    s.tip = (r.w < NARROW).then_some(name);
                }
                Tile::Folder(id) => {
                    let Some(f) = st.cfg.bar.start_pins.as_ref().and_then(|p| p.folder(*id)) else { continue };
                    let s = ui.spot(q, &f.name, 16.0, act);
                    s.alt = Act::Open(What::Menu(Menu::StartFolder(*id)));
                    s.detail = tr("Folder").into();
                    s.tip = Some(f.name.clone());
                }
            }
            paint_tile(ui, r, tile, size, None);
        }
    }
    if let Some(d) = drag {
        if let Some(r) = ui.out.pin_cells.get(d.gap).filter(|_| d.target == smooth_core::start::Target::Insert) {
            ui.chosen(r.inset(5.0, 4.0), 16.0, 0.13);
        }
    }
}

/// One of the recent files.
fn file(ui: &mut Ui, r: Rect, (name, path): &(String, String), size: f32) {
    let mut r = r.inset(2.0, 2.0);
    ui.spot(r, name, 12.0, Act::Url(path.clone())).alt = Act::Open(What::Menu(Menu::File(path.clone())));
    r.cut_left(8.0);
    ui.picture(&IconRef::File(path.clone()), r.cut_left(size + 2.0).center(size, size));
    r.cut_left(10.0);
    ui.text(name, r, 12.5, 400, ui.c.text);
}

/// The card next to all apps: the pins, and the recent files below them.
pub fn side(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let cfg = &st.cfg.search.side;
    let mut a = ui.p.area();
    if st.cfg.search.pinned {
        let mut top = a.cut_top(HEADER).inset(6.0, 0.0);
        let open = st.open_folders.contains(PINS);
        let most = on_show(st, false);
        let more = (most.0 < most.1).then(|| top.cut_right(28.0).center(26.0, 26.0));
        ui.text(tr("Pinned"), top, 13.0, 600, c.dim);
        let tall = tile_height(cfg.pins, a.w);
        grid(ui, &mut a, None, tall, on_show(st, open).0);
        // After the pins, so that each of them has the number it has in the list.
        if let Some(r) = more {
            let label = if open { tr("Show less") } else { tr("Show all") };
            ui.icon_button(r, if open { g::UP } else { g::DOWN }, label, Act::AppFolder(PINS.into())).tip = Some(label.into());
        }
    }
    if recent(st) > 0 {
        ui.text(tr("Recent"), a.cut_top(HEADING).inset(6.0, 0.0), 13.0, 600, c.dim);
        let cols = cfg.files.columns.into();
        for row in st.recent[..recent(st)].chunks(cols) {
            for (f, r) in row.iter().zip(a.cut_top(file_height(cfg.files)).columns(cols, 6.0)) {
                file(ui, r, f, cfg.files.icon);
            }
        }
    }
}
/// The pin with this number is out of sight unless all of them are on show.
pub fn uncover(st: &mut State, i: usize) {
    if beside(st) && i >= on_show(st, false).0 {
        st.open_folders.insert(PINS.into());
    }
}

pub fn body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    if st.cfg.search.pinned && !beside(st) {
        ui.text(tr("Pinned"), a.cut_top(HEADER).inset(6.0, 0.0), 13.0, 600, c.dim);
        grid(ui, &mut a, None, TILE, usize::MAX);
    }
    if recent(st) > 0 && !beside(st) {
        ui.text(tr("Recent"), a.cut_top(HEADING).inset(6.0, 0.0), 13.0, 600, c.dim);
        for row in st.recent[..recent(st)].chunks(2) {
            for (f, r) in row.iter().zip(a.cut_top(FILE).columns(2, 6.0)) {
                file(ui, r, f, 26.0);
            }
        }
    }
    // The list takes a moment after the start.
    let rows = rows(st);
    if rows.is_empty() {
        return;
    }
    let mut top = a.cut_top(HEADING).inset(6.0, 0.0);
    let w = ui.p.measure(AZ, 12.0, 600) + 20.0;
    let az = top.cut_right(w).center(w, 24.0);
    ui.spot(az, tr("Go to a letter"), 9.0, Act::Open(What::Menu(Menu::Letters))).tip = Some(tr("Go to a letter").into());
    ui.center(AZ, az, 12.0, 600, c.dim);
    ui.text(tr("All apps"), top, 13.0, 600, c.dim);
    let cols = shape(st).0;
    for row in &rows {
        let mut r = a.cut_top(row.height());
        match row {
            Row::Letter(l) => {
                ui.spot(rect(r.x + 6.0, r.y, 36.0, r.h), &l.to_string(), 9.0, Act::Open(What::Menu(Menu::Letters))).detail = tr("Go to a letter").into();
                ui.text(&l.to_string(), r.inset(18.0, 0.0), 12.5, 600, c.dim);
            }
            Row::App(app, inside) => {
                if *inside {
                    let edge = r.cut_left(30.0);
                    ui.p.fill(rect(edge.x + 20.0, edge.y, 2.0, edge.h), 0.0, c.track);
                }
                line(ui, r, app);
            }
            Row::Folder(name, n, open) => {
                let q = r.inset(2.0, 1.0);
                ui.spot(q, name, 12.0, Act::AppFolder(name.to_string())).role = Role::Toggle(*open);
                let mut q = q.inset(10.0, 0.0);
                ui.p.icon(g::FOLDER, q.cut_left(28.0), 17.0, c.accent);
                q.cut_left(12.0);
                ui.p.icon(if *open { g::UP } else { g::DOWN }, q.cut_right(24.0), 10.0, c.dim);
                ui.right(&n.to_string(), q.cut_right(40.0), 12.0, 400, c.faint);
                ui.text(name, q, 13.0, 400, c.text);
            }
            Row::Tiles(apps) => {
                for (app, r) in apps.iter().zip(r.columns(cols, 0.0)) {
                    let q = r.inset(4.0, 3.0);
                    let name = st.app_name(&app.id);
                    ui.spot(q, &name, 16.0, Act::Launch(app.id.clone())).alt = Act::Open(What::Menu(Menu::StartApp(app.id.clone())));
                    app_icon(ui, tile_icon(q, ICON_SIZE), &app.id);
                    tile_name(ui, r, &name);
                }
            }
            Row::More(n, open) => {
                let q = r.inset(2.0, 5.0);
                let title = format!("{} ({n})", tr("Tools and rarely used"));
                ui.spot(q, &title, 12.0, Act::AppFolder(MORE.into()));
                let mut q = q.inset(10.0, 0.0);
                ui.p.icon(if *open { g::UP } else { g::DOWN }, q.cut_left(28.0), 11.0, c.dim);
                q.cut_left(12.0);
                ui.text(&title, q, 13.0, 600, c.dim);
            }
        }
    }
}
fn line(ui: &mut Ui, r: Rect, app: &App) {
    let name = ui.st.app_name(&app.id);
    let q = r.inset(2.0, 1.0);
    ui.spot(q, &name, 12.0, Act::Launch(app.id.clone())).alt = Act::Open(What::Menu(Menu::StartApp(app.id.clone())));
    let key = ui.st.cfg.bar.icons.get(&app.id).map_or(app.id.as_str(), |s| s.as_str());
    let mut q = q.inset(10.0, 0.0);
    app_icon(ui, q.cut_left(28.0).center(26.0, 26.0), key);
    q.cut_left(12.0);
    ui.text(&name, q, 13.0, 400, ui.c.text);
}

fn results(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut foot = a.cut_bottom(20.0);
    for (key, what) in [("Enter", tr("Open")), ("Ctrl + Enter", tr("As administrator")), ("↑ ↓", tr("Choose")), ("Esc", tr("Close"))] {
        let w = ui.p.measure(key, 11.0, 600) + 12.0;
        let k = foot.cut_left(w);
        ui.plate(k, 6.0, c.track);
        ui.center(key, k, 11.0, 600, c.dim);
        foot.cut_left(7.0);
        let w = ui.p.measure(what, 11.5, 400) + 18.0;
        ui.text(what, foot.cut_left(w), 11.5, 400, c.faint);
    }
    a.cut_bottom(12.0);
    let mut side = a.cut_right(a.w * 0.4);
    a.cut_right(14.0);
    if st.results.is_empty() {
        ui.empty(a, g::SEARCH, tr("Nothing found"), st.draft(Field::Search));
        return;
    }
    for (i, h) in st.results.iter().take(ROWS).enumerate() {
        let r = a.cut_top(ROW);
        let q = r.inset(0.0, 1.5);
        if i == st.selected {
            ui.out.ring = Some((q, 13.0));
        }
        let s = ui.spot(q, &format!("{}. {}", h.title, h.kind), 13.0, Act::Result(i));
        s.role = Role::Radio(i == st.selected);
        s.alt = match (&h.act, &h.icon) {
            (Act::Launch(id), _) => Act::Open(What::Menu(Menu::StartApp(id.clone()))),
            (_, IconRef::File(p)) => Act::Open(What::Menu(Menu::File(p.clone()))),
            _ => Act::None,
        };
        let mut r = q.inset(10.0, 0.0);
        ui.picture(&h.icon, r.cut_left(30.0).center(28.0, 28.0));
        r.cut_left(12.0);
        let w = ui.p.measure(h.kind, 11.5, 400) + 4.0;
        ui.right(h.kind, r.cut_right(w), 11.5, 400, c.faint);
        r.cut_right(8.0);
        if h.sub.is_empty() {
            ui.text(&h.title, r, 13.5, 600, c.text);
        } else {
            ui.text(&h.title, rect(r.x, r.y + 5.0, r.w, 20.0), 13.5, 600, c.text);
            ui.text(&h.sub, rect(r.x, r.y + 24.0, r.w, 17.0), 11.5, 400, c.dim);
        }
    }
    let Some(h) = st.results.get(st.selected) else { return };
    ui.card(side);
    side = side.inset(14.0, 16.0);
    let file = matches!(h.icon, IconRef::File(_));
    let pic = side.cut_top(if file { 76.0 } else { 62.0 });
    match &h.icon {
        IconRef::File(p) => ui.picture(&IconRef::File(format!("preview:{p}")), pic.center(110.0, 72.0)),
        i => ui.picture(i, pic.center(58.0, 58.0)),
    }
    side.cut_top(10.0);
    ui.center(&h.title, side.cut_top(24.0), 16.0, 600, c.text);
    ui.center(if h.sub.is_empty() { h.kind } else { &h.sub }, side.cut_top(20.0), 12.0, 400, c.dim);
    side.cut_top(12.0);
    ui.button(side.cut_top(36.0), None, tr("Open"), Kind::Primary, Act::Result(st.selected));
    for (gl, l, act) in &h.more {
        if side.h < LINE {
            break;
        }
        side.cut_top(2.0);
        let mut r = side.cut_top(32.0);
        let bad = *gl == g::DELETE;
        ui.spot(r, l, 10.0, act.clone());
        r.cut_left(10.0);
        ui.p.icon(*gl, r.cut_left(18.0), 14.0, if bad { c.bad } else { c.dim });
        r.cut_left(10.0);
        ui.text(l, r, 13.0, 400, if bad { c.bad } else { c.text });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_core::config::Config;

    fn state(cfg: Config) -> State {
        State::new(cfg, smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None })
    }

    #[test]
    fn start_in_the_middle_keeps_its_field_in_place_and_off_the_bar() {
        let mut cfg = Config::default();
        cfg.search.start_at = StartAt::Middle;
        let mut st = state(cfg);
        st.taskbar_pins = (0..20).map(|i| i.to_string()).collect();
        for size in [StartSize::Small, StartSize::Normal, StartSize::Large] {
            st.cfg.search.start_size = size;
            for (w, h) in [(1920.0, 1080.0), (1366.0, 768.0), (960.0, 540.0)] {
                let ctx = Ctx { apps: 0, monitor: 0, w, h };
                st.drafts.clear();
                let start = middle(&st, ctx, super::size(&st, ctx));
                st.drafts.insert(Field::Search, smooth_core::edit::TextBox::new("notes"));
                let search = middle(&st, ctx, super::size(&st, ctx));
                assert!(start.x >= 0.0 && start.right() <= w && start.bottom() <= h - 60.0, "{start:?} on {w}x{h}");
                assert!(search.bottom() <= h && search.y <= start.y, "{search:?} on {w}x{h}");
                assert!(h < 600.0 || search.y == start.y);
            }
        }
    }
    #[test]
    fn the_side_panel_gives_way_on_a_small_screen() {
        let mut st = state(Config::default());
        st.cfg.search.side.on = true;
        st.cfg.search.side.width = Beside::WIDTHS.1;
        for size in [StartSize::Small, StartSize::Normal, StartSize::Large] {
            st.cfg.search.start_size = size;
            for (w, h) in [(1920.0, 1080.0), (1366.0, 768.0), (960.0, 540.0)] {
                let ctx = Ctx { apps: 0, monitor: 0, w, h };
                let (list, side) = widths(&st, ctx);
                assert!(list >= 300.0 && (Beside::WIDTHS.0..=Beside::WIDTHS.1).contains(&side), "{list} and {side} on {w}");
                let (wide, high) = super::size(&st, ctx);
                assert!(wide <= w && high <= h, "{wide}x{high} on {w}x{h}");
            }
        }
        st.cfg.search.side.width = 320.0;
        assert_eq!(widths(&st, Ctx { apps: 0, monitor: 0, w: 1920.0, h: 1080.0 }).1, 320.0);
    }
    #[test]
    fn a_letter_leads_to_where_its_apps_are() {
        let mut st = state(Config::default());
        (st.cfg.search.useful, st.cfg.search.list) = (false, false);
        st.apps = ["Alpha", "Beta", "Bravo", "Calc", "Delta", "Echo", "Fax", "Golf"].map(|n| smooth_platform::apps::App { id: n.into(), name: n.into(), ..Default::default() }).into();
        let top = pins_height(&st, usize::MAX) + HEADING;
        assert_eq!(letters(&st).iter().find(|l| l.0 == 'G'), Some(&('G', top + TILE)));
        st.cfg.search.list = true;
        assert_eq!(letters(&st)[1], ('B', top + LETTER + APP));
        assert_eq!(list_height(&st), top + 7.0 * LETTER + 8.0 * APP);
        st.cfg.search.hidden = vec!["Alpha".into()];
        assert_eq!(letters(&st)[0], ('B', top), "it is put away, below the others");
        (st.cfg.search.pinned, st.cfg.search.all_apps) = (false, false);
        assert_eq!(list_height(&st), 0.0);
    }

    #[test]
    fn folder_previews_centre_each_row_inside_the_tile() {
        let r = rect(31.5, 72.0, ICON_SIZE, ICON_SIZE);
        for count in 1..=4 {
            let icons: Vec<_> = (0..count).map(|i| miniature(r, count, i)).collect();
            for row in icons.chunks(2) {
                assert_eq!((row[0].x + row.last().unwrap().right()) / 2.0, r.cx());
                if row.len() == 2 {
                    assert!(row[0].right() <= row[1].x);
                }
            }
            assert_eq!((icons[0].y + icons.last().unwrap().bottom()) / 2.0, r.cy());
            if count > 2 {
                assert!(icons[0].bottom() < icons[2].y);
            }
        }
    }
}
