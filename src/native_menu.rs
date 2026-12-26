//! AppKit menus share the command table with the GPUI context menu. Keep
//! this module type-checked on Linux and Windows as well.
use crate::preferences::Preferences;
use gpui::{Action, App, Global, KeyBinding, Menu, MenuItem, SystemMenuType, Window, actions};
use lumaview::command::{Command, Overrides};

#[derive(Clone, Debug, PartialEq, Eq, Action)]
#[action(namespace=lumaview,no_json)]
pub struct Invoke {
    pub command: Command,
}

actions!(lumaview, [Hide, HideOthers, ShowAll, Minimize]);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct State {
    pub settings: bool,
    pub capture: bool,
    pub image: bool,
    pub file: bool,
    pub previous: bool,
    pub next: bool,
    pub animated: bool,
    pub playing: bool,
    pub fullscreen: bool,
    pub info: bool,
    pub compare: bool,
    pub strip: bool,
    pub slideshow: bool,
}

impl State {
    fn enabled(self, cmd: Command) -> bool {
        use Command::*;
        if self.settings {
            return matches!(cmd, Close | Quit | NewWindow);
        }
        match cmd {
            Open | Folder | Recent | NewWindow | Close | Quit | Preferences | Fullscreen => true,
            First | Last | Slide | Strip => self.next || self.previous,
            Previous => self.previous,
            Next => self.next,
            Play | PreviousFrame | NextFrame => self.animated,
            CopyPath | Reveal | Reload => self.file,
            _ => self.image,
        }
    }
}

#[derive(PartialEq, Eq)]
struct Snapshot {
    state: State,
    shortcuts: Overrides,
    zh: bool,
    checker: bool,
}
impl Global for Snapshot {}

pub fn install(cx: &mut App) {
    if !cfg!(target_os = "macos") {
        return;
    }
    cx.on_action(|_: &Hide, cx| cx.hide());
    cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
    cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
}

pub fn update(state: State, window: &Window, cx: &mut App) {
    if !cfg!(target_os = "macos") || !window.is_window_active() {
        return;
    }
    let prefs = Preferences::get(cx);
    let zh = prefs.language.chinese();
    let checker = prefs.checker;
    if cx.try_global::<Snapshot>().is_some_and(|last| {
        last.state == state
            && last.zh == zh
            && last.checker == checker
            && last.shortcuts == prefs.shortcuts
    }) {
        return;
    }
    let shortcuts = prefs.shortcuts.clone();
    cx.clear_key_bindings();
    if !state.capture {
        let bindings: Vec<_> = Command::ALL
            .iter()
            .copied()
            .filter(|&cmd| state.enabled(cmd))
            .filter_map(|command| {
                let key = command.shortcut(&shortcuts);
                if !key.contains("mod-") {
                    return None;
                }
                KeyBinding::load(
                    &key.replace("mod-", "cmd-"),
                    Box::new(Invoke { command }),
                    None,
                    false,
                    None,
                    cx,
                )
                .ok()
            })
            .collect();
        cx.bind_keys(bindings);
        cx.bind_keys([
            KeyBinding::new("cmd-h", Hide, None),
            KeyBinding::new("cmd-alt-h", HideOthers, None),
            KeyBinding::new("cmd-m", Minimize, None),
        ]);
    }
    cx.set_global(Snapshot {
        state,
        shortcuts,
        zh,
        checker,
    });
    cx.set_menus(build(state, zh, checker));
}

fn build(state: State, zh: bool, checker: bool) -> [Menu; 5] {
    use Command::*;
    let t = |en: &'static str, cn: &'static str| if zh { cn } else { en };
    let action = |command: Command| {
        MenuItem::action(command.label(zh), Invoke { command }).disabled(!state.enabled(command))
    };
    let sep = MenuItem::separator;
    [
        Menu::new("LumaView").items([
            action(Preferences),
            sep(),
            MenuItem::os_submenu(t("Services", "服务"), SystemMenuType::Services),
            sep(),
            MenuItem::action(t("Hide LumaView", "隐藏 LumaView"), Hide),
            MenuItem::action(t("Hide Others", "隐藏其他应用"), HideOthers),
            MenuItem::action(t("Show All", "显示全部"), ShowAll),
            sep(),
            action(Quit),
        ]),
        Menu::new(t("File", "文件")).items([
            action(NewWindow),
            action(Open),
            action(Folder),
            action(Recent),
            sep(),
            action(Reload),
            action(Reveal),
            sep(),
            action(Close),
        ]),
        Menu::new(t("Image", "图片")).items([
            action(CopyImage),
            action(CopyPath),
            sep(),
            action(Left),
            action(Right),
            action(Mirror),
            action(Flip),
            sep(),
            action(Info).checked(state.info),
        ]),
        Menu::new(t("View", "显示")).items([
            action(Enlarge),
            action(Reduce),
            action(Fit),
            action(Original),
            sep(),
            action(Checker).checked(checker),
            action(Strip).checked(state.strip),
            action(Compare).checked(state.compare),
            sep(),
            MenuItem::action(t("Minimize", "最小化"), Minimize),
            action(Fullscreen).checked(state.fullscreen),
        ]),
        Menu::new(t("Navigate", "浏览")).items([
            action(Previous),
            action(Next),
            action(First),
            action(Last),
            sep(),
            action(Slide).checked(state.slideshow),
            action(Play).checked(state.playing),
            action(PreviousFrame),
            action(NextFrame),
        ]),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actions_require_relevant_content() {
        let welcome = State::default();
        assert!(welcome.enabled(Command::Open));
        assert!(!welcome.enabled(Command::CopyImage));
        let still = State {
            image: true,
            next: true,
            file: true,
            ..Default::default()
        };
        assert!(still.enabled(Command::Strip));
        assert!(!still.enabled(Command::Play));
        assert_eq!(build(still, true, false).len(), 5);
    }
}
