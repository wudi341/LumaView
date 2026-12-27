//! A single command catalogue for keystrokes, menus and preferences.
use std::collections::BTreeMap;

macro_rules! commands {
    ($($name:ident,$en:literal,$zh:literal,[$($key:literal),*];)*)=>{
        #[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
        pub enum Command {$($name,)*}
        impl Command {
            pub const ALL:&'static [Self]=&[$(Self::$name,)*];
            pub fn id(self)->&'static str{match self{$(Self::$name=>stringify!($name),)*}}
            pub fn label(self,zh:bool)->&'static str{match self{$(Self::$name=>if zh {$zh}else{$en},)*}}
            pub fn defaults(self)->&'static [&'static str]{match self{$(Self::$name=>&[$($key),*],)*}}
        }
    };
}

commands! {
    Open,"Open image","打开图片",["mod-o"];
    Folder,"Open folder","打开文件夹",["mod-shift-o"];
    Recent,"Open recent","最近打开",["mod-shift-r"];
    NewWindow,"New window","新建窗口",["mod-n"];
    ContextMenu,"Context menu","快捷菜单",["shift-f10","menu"];
    Preferences,"Settings","设置",["mod-,"];
    Previous,"Previous image","上一张",["left","pageup"];
    Next,"Next image","下一张",["right","space","pagedown"];
    First,"First image","第一张",["home"];
    Last,"Last image","最后一张",["end"];
    Fit,"Fit to window","适应窗口",["0","mod-0"];
    Original,"Actual size","原始尺寸",["o","1","mod-1"];
    Enlarge,"Zoom in","放大",["=","+","shift-=","shift-+","mod-=","mod-+","mod-shift-=","mod-shift-+"];
    Reduce,"Zoom out","缩小",["-","mod--"];
    Right,"Rotate clockwise","顺时针旋转",["up"];
    Left,"Rotate counterclockwise","逆时针旋转",["down"];
    Mirror,"Flip horizontally","水平翻转",["f"];
    Flip,"Flip vertically","垂直翻转",["mod-f"];
    Fullscreen,"Full screen","全屏",["f11","alt-enter","ctrl-mod-f"];
    Info,"Image information","图片信息",["i"];
    Checker,"Transparency grid","透明棋盘格",["g"];
    Strip,"Thumbnails","缩略图",["t"];
    Compare,"Compare images","图片对比",["c"];
    Slide,"Slideshow","幻灯片",["s"];
    Play,"Play or pause","播放或暂停",["p"];
    PreviousFrame,"Previous frame","上一帧",["b"];
    NextFrame,"Next frame","下一帧",["n"];
    CopyImage,"Copy image","复制图片",["mod-c"];
    CopyPath,"Copy path","复制路径",["mod-shift-c"];
    Reveal,"Show in folder","在文件夹中显示",["mod-e"];
    Reload,"Reload","重新载入",["f5","mod-r"];
    Close,"Close window","关闭窗口",["mod-w"];
    Quit,"Quit LumaView","退出 LumaView",["mod-q"];
    Escape,"Dismiss","返回",["escape"];
}

pub type Overrides = BTreeMap<String, String>;

/// Keys handled by focus navigation and the native application menu
/// cannot reliably invoke a viewer assignment.
pub fn reserved(key: &str, mac: bool) -> bool {
    matches!(key, "tab" | "shift-tab") || (mac && matches!(key, "mod-h" | "mod-alt-h" | "mod-m"))
}

impl Command {
    pub fn shortcut(self, overrides: &Overrides) -> &str {
        overrides
            .get(self.id())
            .map(String::as_str)
            .unwrap_or(self.defaults()[0])
    }

    pub fn resolve(key: &str, overrides: &Overrides) -> Option<Self> {
        if key == "escape" {
            return Some(Self::Escape);
        }
        Self::ALL
            .iter()
            .copied()
            .find(|&cmd| overrides.get(cmd.id()).is_some_and(|k| k == key))
            .or_else(|| {
                Self::ALL
                    .iter()
                    .copied()
                    .find(|&cmd| !overrides.contains_key(cmd.id()) && cmd.defaults().contains(&key))
            })
    }

    pub fn bind(self, key: &str, overrides: &mut Overrides) -> Result<(), Self> {
        if let Some(other) = Self::resolve(key, overrides)
            && other != self
        {
            return Err(other);
        }
        overrides.insert(self.id().to_owned(), key.to_owned());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn system_and_focus_shortcuts_stay_available() {
        for mac in [true, false] {
            assert!(reserved("tab", mac));
            assert!(reserved("shift-tab", mac));
            assert!(!reserved("mod-j", mac));
            assert!(!reserved("m", mac));
            for key in ["mod-h", "mod-alt-h", "mod-m"] {
                assert_eq!(reserved(key, mac), mac);
            }
        }
    }

    #[test]
    fn no_duplicate_defaults_and_custom_keys_do_not_steal_actions() {
        let mut keys = Overrides::new();
        for &command in Command::ALL {
            for &key in command.defaults() {
                assert_eq!(Command::resolve(key, &keys), Some(command));
            }
        }
        assert_eq!(Command::Open.bind("right", &mut keys), Err(Command::Next));
        assert!(Command::Open.bind("mod-k", &mut keys).is_ok());
        assert_eq!(Command::resolve("mod-o", &keys), None);
        assert_eq!(Command::resolve("mod-k", &keys), Some(Command::Open));
        assert_eq!(
            Command::Open.bind("escape", &mut keys),
            Err(Command::Escape)
        );
    }
}
