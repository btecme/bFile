//! bFile Commander: temporary normal folder models; never mutate the underlying tab.
use super::*;
use crate::prompt::{self, Button, Kind};
use rf_win::fileops::Transfer;
use std::time::{Duration, Instant};
mod model;
use model::{BAR, Key, List, Stamp, Ticket};
mod view;

pub(super) struct Mode {
    pub(super) focus: FocusHandle,
    pub(super) views: [Entity<FolderView>; 2],
    dates: view::DateColumns,
    lists: [List; 2],
    scroll: [UniformListScrollHandle; 2],
    side: usize,
    session: u64,
    action: u64,
    search: (String, Instant),
    _subs: Vec<Subscription>,
}

fn local(path: &Path) -> bool {
    path.is_absolute()
        && !rf_core::hyperdrive::is_cloud(path)
        && !rf_win::ftp::is_remote(path)
        && rf_win::network::server_root(path).is_none()
        && !crate::archive_view::is_browsable_path_by_name(path)
}

fn dir(v: &FolderView) -> Option<PathBuf> {
    match v.location() {
        Location::Path(p) if local(p) => Some(p.clone()),
        _ => None,
    }
}

impl Mode {
    fn live(&self, i: usize, cx: &App) -> Option<Stamp> {
        let v = self.views[i].read(cx);
        dir(v)?;
        v.commander_stamp()
    }
    fn ticket(&self, transfer: bool, cx: &App) -> Option<Ticket> {
        model::ticket(
            self.side,
            self.session,
            self.action,
            [self.lists[0].stamp, self.lists[1].stamp],
            [self.live(0, cx), self.live(1, cx)],
            transfer,
        )
    }
    fn selected(&self, cx: &App) -> Option<Vec<(u32, PathBuf)>> {
        let i = self.side;
        let v = self.views[i].read(cx);
        let root = dir(v)?;
        self.lists[i]
            .targets(self.live(i, cx), v.visible.len())?
            .into_iter()
            .map(|row| {
                let ei = *v.visible.get(row)?;
                let path = v.path_of(ei)?;
                (path.parent() == Some(root.as_path())
                    && path.file_name()
                        == Some(std::ffi::OsStr::new(
                            v.entries.get(ei as usize)?.name.as_ref(),
                        )))
                .then_some((ei, path))
            })
            .collect()
    }
    fn reveal(&self) {
        if let Some(row) = self.lists[self.side].cursor {
            self.scroll[self.side].scroll_to_item(row, ScrollStrategy::Center);
        }
    }
    fn navigate(&mut self, to: PathBuf, cx: &mut App) {
        if !local(&to) {
            return;
        }
        let i = self.side;
        self.lists[i] = List::default();
        self.scroll[i] = UniformListScrollHandle::new();
        self.views[i].update(cx, |v, cx| v.navigate(Location::Path(to), cx));
    }
}

impl Workspace {
    pub(super) fn toggle_commander(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.picker.is_some() || self.tabs.is_empty() {
            return;
        }
        if self.commander.take().is_some() {
            crate::settings::update(cx, |s| s.commander_mode = false);
            self.focus_active(window, cx);
            cx.notify();
            return;
        }
        view::register(cx);
        static SESSION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let tab = &self.tabs[self.active];
        let Some(left) = dir(tab.left.read(cx)).or_else(|| {
            std::env::var_os("USERPROFILE")
                .map(PathBuf::from)
                .filter(|p| local(p))
        }) else {
            return;
        };
        let right = tab
            .right
            .as_ref()
            .and_then(|v| dir(v.read(cx)))
            .unwrap_or_else(|| left.clone());
        let side = usize::from(tab.right_active);
        let views = [left, right].map(|path| {
            cx.new(|cx| {
                FolderView::new(
                    Location::Path(path),
                    self.places.clone(),
                    self.images.clone(),
                    cx,
                )
            })
        });
        let focus = cx.focus_handle();
        let mut subs = Vec::new();
        for view in &views {
            subs.push(cx.observe(view, |_, _, cx| cx.notify()));
        }
        let owner = cx.entity().downgrade();
        let id = window.window_handle().window_id();
        let keys = focus.clone();
        // Intercept before GPUI actions only while these panes actually own focus.
        subs.push(cx.intercept_keystrokes(move |ev, w, cx| {
            if id != w.window_handle().window_id() || !keys.is_focused(w) {
                return;
            }
            let k = &ev.keystroke;
            let m = &k.modifiers;
            if m.alt && k.key == "f4" {
                return;
            }
            // Never allow a binding to operate on a hidden tab.
            cx.stop_propagation();
            if let Some(ws) = owner.upgrade() {
                ws.update(cx, |ws, cx| {
                    // bFile: Tab stays pane switching; Shift+Tab reaches the caption.
                    if ws.built_visible
                        && k.key == "tab"
                        && m.shift
                        && !m.control
                        && !m.alt
                        && !m.platform
                    {
                        // All GPUI interceptors observe the same key before dispatch ends.
                        let target = ws.built_focus.clone();
                        w.defer(cx, move |w, cx| w.focus(&target, cx));
                        return;
                    }
                    let symbol = k
                        .key_char
                        .as_deref()
                        .filter(|c| matches!(*c, "+" | "-" | "*"))
                        .unwrap_or(&k.key);
                    if let Some(key) = model::key(symbol, m.control, m.shift, m.alt || m.platform) {
                        ws.command(key, w, cx);
                    } else if !m.control && !m.platform && !m.alt {
                        let c = k.key_char.as_deref().unwrap_or(&k.key);
                        if c.chars().count() == 1 {
                            ws.jump(c, cx);
                        }
                    }
                });
            }
        }));
        window.focus(&focus, cx);
        self.commander = Some(Box::new(Mode {
            views,
            focus,
            side,
            session: SESSION.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            action: 0,
            dates: view::DateColumns::new(window),
            lists: Default::default(),
            scroll: std::array::from_fn(|_| UniformListScrollHandle::new()),
            search: (String::new(), Instant::now()),
            _subs: subs,
        }));
        if !cx.global::<crate::settings::Settings>().commander_mode {
            crate::settings::update(cx, |s| s.commander_mode = true);
        }
        cx.notify();
    }

    fn jump(&mut self, c: &str, cx: &mut Context<Self>) {
        let Some(mode) = self.commander.as_mut() else {
            return;
        };
        if mode.ticket(false, cx).is_none() {
            return;
        }
        mode.action += 1;
        if mode.search.1.elapsed() > Duration::from_millis(900) {
            mode.search.0.clear()
        }
        mode.search.0.push_str(&c.to_lowercase());
        mode.search.1 = Instant::now();
        let i = mode.side;
        let v = mode.views[i].read(cx);
        if let Some(row) = v.visible.iter().position(|&e| {
            v.entries[e as usize]
                .name
                .to_lowercase()
                .starts_with(&mode.search.0)
        }) {
            mode.lists[i].point(row, v.visible.len());
            mode.reveal();
        }
        cx.notify();
    }

    fn command(&mut self, k: Key, w: &mut Window, cx: &mut Context<Self>) {
        use Key::*;
        let Some(mode) = self.commander.as_mut() else {
            return;
        };
        mode.action += 1;
        mode.search.0.clear();
        let i = mode.side;
        let v = mode.views[i].clone();
        let owner = cx.entity().downgrade();
        cx.notify();
        match k {
            Switch=>{mode.side=1-i;return}
            Help=>return prompt::notice("Commander mode","Tab switches panes. Insert marks and advances. + / − select or clear a pattern, * inverts. Type to jump. Enter opens; Backspace or Ctrl+PageUp goes up. Ctrl+R refreshes, Esc clears marks. F3 previews one file. F6 can rename one item or move to the other pane. F8 only recycles. Ctrl+Z undoes. F10 returns to your original tabs.".into(),w,cx),
            Quit=>{
                let session=mode.session;
                return prompt::show("Leave Commander mode?",Some("Return to your original tabs and layout.".into()),None,
                    vec![Button::new("Leave",Kind::Primary,move |_,window,cx|{
                        if let Some(ws)=owner.upgrade(){
                            ws.update(cx,|ws,cx|if ws.commander.as_ref().is_some_and(|m|m.session==session){ws.toggle_commander(window,cx)});
                        }
                        Ok(())
                    }),Button::cancel()],w,cx)
            }
            Refresh=>return v.update(cx,|v,cx|v.refresh(cx)),
            Undo=>return crate::undo::undo(cx),
            Redo=>return crate::undo::redo(cx),
            Parent=>{
                if let Some(p)=dir(v.read(cx)).and_then(|p|p.parent().map(Path::to_owned)){mode.navigate(p,cx);}
                return
            }
            _=>{}
        }
        let transfer = k.needs_destination();
        let Some(ticket) = mode.ticket(transfer, cx) else {
            return;
        };
        let n = v.read(cx).visible.len();
        match k {
            Mark | Down | Up | Home | End | PageUp | PageDown | Clear => {
                mode.lists[i].step(k, n);
                mode.reveal();
                return;
            }
            Invert => {
                let list = &mut mode.lists[i];
                list.marks = (0..n).filter(|j| !list.marks.contains(j)).collect();
                return;
            }
            MarkPattern(set) => {
                return prompt::show(
                    if set { "Mark files" } else { "Unmark files" },
                    Some("Use * and ? or separate patterns with semicolons.".into()),
                    Some(("*.txt;*.md".into(), "*.*".into())),
                    vec![
                        Button::new("Apply", Kind::Primary, move |s, _, cx| {
                            let pattern = s.unwrap_or_default();
                            guarded(&owner, ticket, cx, |m, cx| {
                                let view = m.views[i].read(cx);
                                for (row, &e) in view.visible.iter().enumerate() {
                                    if rf_core::entry::matches_patterns(
                                        &pattern,
                                        &view.entries[e as usize].name,
                                    ) {
                                        if set {
                                            m.lists[i].marks.insert(row);
                                        } else {
                                            m.lists[i].marks.remove(&row);
                                        }
                                    }
                                }
                                Ok(())
                            })
                        }),
                        Button::cancel(),
                    ],
                    w,
                    cx,
                );
            }
            MkDir => return v.update(cx, |v, cx| v.create_many_folders(w, cx)),
            _ => {}
        }
        let Some(selected) = mode.selected(cx) else {
            return;
        };
        let paths: Vec<_> = selected.iter().map(|(_, p)| p.clone()).collect();
        if matches!(k, Enter | View | Edit) {
            if selected.len() != 1 {
                return prompt::notice(
                    "Commander mode",
                    "Choose one item to open, view or edit.".into(),
                    w,
                    cx,
                );
            }
            let (ei, path) = &selected[0];
            let e = &v.read(cx).entries[*ei as usize];
            if e.is_dir() {
                if k == Enter {
                    mode.navigate(path.clone(), cx);
                }
            } else if k == View {
                crate::archive_view::look_send(path.clone(), e.size, false);
            } else if k == Edit {
                edit_in_text_editor(
                    paths,
                    cx.global::<crate::settings::Settings>()
                        .text_editor_path
                        .clone(),
                );
            } else {
                crate::folder_view::open_file_or_link(path.clone(), cx, move |p, cx| {
                    let _ = owner.update(cx, |ws, cx| {
                        if let Some(m) = ws
                            .commander
                            .as_mut()
                            .filter(|m| m.ticket(false, cx) == Some(ticket))
                        {
                            m.navigate(p, cx);
                            cx.notify();
                        }
                    });
                });
            }
            return;
        }
        let Some(source) = dir(v.read(cx)) else {
            return;
        };
        let names = crate::tc_confirm::item_names(&paths);
        let count = paths.len();
        if k == Delete {
            return crate::tc_confirm::checked_delete(
                names,
                false,
                move |cx| {
                    guarded(&owner, ticket, cx, |_, cx| {
                        crate::status_center::commander_recycle(
                            cx,
                            paths.clone(),
                            crate::status_center::DeleteHistory::Record,
                        );
                        Ok(())
                    })
                },
                w,
                cx,
            );
        }
        if !transfer {
            return;
        }
        let Some(dest) = dir(mode.views[1 - i].read(cx)) else {
            return;
        };
        let verb = if k == Copy { "Copy" } else { "Move" };
        let message = format!(
            "{count} item(s) from {}\nTo: {}\n{}",
            source.display(),
            dest.display(),
            names.iter().take(5).cloned().collect::<Vec<_>>().join("\n")
        );
        let mut buttons = vec![];
        if k == Move && count == 1 {
            let owner = owner.clone();
            let (ei, path) = selected[0].clone();
            buttons.push(Button::new(
                "Rename here…",
                Kind::Normal,
                move |_, window, cx| {
                    let owner = owner.clone();
                    let name = path.file_name().unwrap().to_string_lossy().into_owned();
                    let here = path.clone();
                    window.defer(cx, move |w, cx| {
                        prompt::show(
                            "Rename one item",
                            Some(format!(
                                "From: {}\nIn: {}",
                                here.display(),
                                here.parent().unwrap().display()
                            )),
                            Some(("New name".into(), name)),
                            vec![
                                Button::new("Rename", Kind::Primary, move |input, w, cx| {
                                    let value = input.unwrap_or_default();
                                    rf_core::rename::validate(&value).map_err(|e| e.to_string())?;
                                    guarded(&owner, ticket, cx, |m, cx| {
                                        m.views[i].update(cx, |v, cx| {
                                            v.rename_entry(ei, value, w, cx);
                                        });
                                        Ok(())
                                    })
                                }),
                                Button::cancel(),
                            ],
                            w,
                            cx,
                        );
                    });
                    Ok(())
                },
            ));
        }
        if dest != source {
            buttons.insert(
                0,
                Button::new(verb, Kind::Primary, move |_, _, cx| {
                    guarded(&owner, ticket, cx, |_, cx| {
                        let kind = if k == Copy {
                            Transfer::Copy
                        } else {
                            Transfer::Move
                        };
                        crate::status_center::transfer(cx, kind, paths.clone(), dest.clone());
                        Ok(())
                    })
                }),
            );
        }
        if buttons.is_empty() {
            return prompt::notice(
                "Same folder",
                "Choose a different destination in the other pane.".into(),
                w,
                cx,
            );
        }
        buttons.push(Button::cancel());
        prompt::show(verb, Some(message), None, buttons, w, cx)
    }
}

fn guarded(
    owner: &WeakEntity<Workspace>,
    ticket: Ticket,
    cx: &mut App,
    run: impl FnOnce(&mut Mode, &mut App) -> Result<(), String>,
) -> Result<(), String> {
    let error = || "The listing or selection changed. Select again.".to_owned();
    owner.upgrade().ok_or_else(error)?.update(cx, |ws, cx| {
        let m = ws.commander.as_mut().ok_or_else(error)?;
        if m.ticket(ticket.dest.is_some(), cx) != Some(ticket) {
            return Err(error());
        }
        m.action += 1;
        cx.notify();
        run(m, cx)
    })
}
