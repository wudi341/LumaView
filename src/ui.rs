//! Shared visual vocabulary. All line artwork is original to LumaView.
use crate::preferences::Preferences;
use gpui::{
    App, Context, Div, FontWeight, Stateful, Svg, Window, WindowAppearance, div, prelude::*, px,
    rgb, rgba, svg,
};
use lumaview::config::Theme;

#[derive(Clone, Copy)]
pub struct Ui {
    pub zh: bool,
    pub dark: bool,
    pub bg: u32,
    pub panel: u32,
    pub ink: u32,
    pub muted: u32,
    pub edge: u32,
    pub hover: u32,
    pub accent: u32,
    pub contrast: u32,
    pub selection: u32,
    pub error: u32,
}

impl Ui {
    pub fn get(window: &Window, cx: &App) -> Self {
        let prefs = Preferences::get(cx);
        let zh = prefs.language.chinese();
        let dark = match prefs.theme {
            Theme::Light => false,
            Theme::Dark => true,
            Theme::System => matches!(
                window.appearance(),
                WindowAppearance::Dark | WindowAppearance::VibrantDark
            ),
        };
        if dark {
            Self {
                zh,
                dark,
                bg: 0x15161a,
                panel: 0x23242a,
                ink: 0xf3f3f7,
                muted: 0xabadbb,
                edge: 0x3b3c46,
                hover: 0x33343e,
                accent: 0xb4adff,
                contrast: 0x1b1739,
                selection: 0x373452,
                error: 0xffaa98,
            }
        } else {
            Self {
                zh,
                dark,
                bg: 0xf5f6f9,
                panel: 0xffffff,
                ink: 0x222333,
                muted: 0x64677a,
                edge: 0xdedfe7,
                hover: 0xecedf3,
                accent: 0x5446cb,
                contrast: 0xffffff,
                selection: 0xeceaff,
                error: 0xb2372d,
            }
        }
    }

    pub fn t(self, en: &'static str, zh: &'static str) -> &'static str {
        if self.zh { zh } else { en }
    }

    pub fn surface(self) -> Div {
        div()
            .bg(rgba((self.panel << 8) | 0xf9))
            .border_1()
            .border_color(rgb(self.edge))
            .rounded(px(13.))
            .shadow_lg()
            .text_sm()
            .text_color(rgb(self.ink))
    }

    /// A shadow keeps keyboard focus visible without changing control sizes.
    pub fn focus_ring(self) -> impl FnOnce(gpui::StyleRefinement) -> gpui::StyleRefinement {
        move |style| {
            style.shadow(vec![
                gpui::BoxShadow::new(px(0.), px(0.), rgb(self.accent).into())
                    .spread_radius(px(2.))
                    .inset(),
            ])
        }
    }

    pub fn tool(
        self,
        id: &'static str,
        icon: Icon,
        label: impl Into<String>,
        active: bool,
    ) -> Stateful<Div> {
        let label = label.into();
        div()
            .id(id)
            .role(gpui::Role::Button)
            .aria_label(label.clone())
            .accessibility_id(id)
            .size(px(32.))
            .flex_none()
            .rounded(px(8.))
            .flex()
            .justify_center()
            .items_center()
            .cursor_pointer()
            .when(active, |s| s.bg(rgb(self.selection)))
            .hover(move |s| s.bg(rgb(self.hover)))
            .active(move |s| s.bg(rgb(self.edge)))
            .child(icon.draw(if active { self.accent } else { self.ink }, 18.))
            .tooltip(move |_, cx| {
                cx.new(|_| Tip {
                    label: label.clone(),
                    ui: self,
                })
                .into()
            })
            .tooltip_show_delay(std::time::Duration::from_millis(400))
    }
}

struct Tip {
    label: String,
    ui: Ui,
}
impl Render for Tip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.ui
            .surface()
            .rounded(px(7.))
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .px(px(10.))
            .py(px(5.))
            .child(self.label.clone())
    }
}

macro_rules! icons {
    ($($name:ident => $body:literal;)*)=>{
        #[derive(Clone,Copy)]
        pub enum Icon {$($name,)*}
        impl Icon {
            pub fn draw(self,color:u32,side:f32)->Svg {
                let file=match self {$(Self::$name=> concat!(
                    r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linejoin="round" stroke-linecap="round">"#,
                    $body,"</svg>"),)*};
                svg().data(file.as_bytes()).size(px(side)).flex_none().text_color(rgb(color))
            }
        }
    };
}

icons! {
    Step=>r#"<path d="m5 5 10 7-10 7zm14 0v14"/>"#;
    Strip=>r#"<rect x="2" y="6" width="20" height="12" rx="2"/><path d="M8 6v12M16 6v12"/>"#;
    Compare=>r#"<path d="M12 3v18M8 5H4a1 1 0 0 0-1 1v12a1 1 0 0 0 1 1h4M16 5h4a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1h-4"/>"#;
    Image=>r#"<rect x="3" y="4" width="18" height="16" rx="3"/><circle cx="9" cy="9.5" r="1.6"/><path d="m4 17 4-4 3 3 5-6 5 5"/>"#;
    Folder=>r#"<path d="M3 7a2 2 0 0 1 2-2h5l2 2h7a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2ZM3 10h18"/>"#;
    Clock=>r#"<path d="M3 5v5h5M3.7 10a8.6 8.6 0 1 1 1 6.5M12 7.5V12l3.5 2"/>"#;
    Settings=>r#"<path d="m10 2.5 4 0 .6 2.2 2 .9 2.1-1 2.5 3.6-1.6 1.9.2 2.3 1.7 1.6-1.8 3.9-2.4-.3-1.9 1.4-.2 2.3H9l-.3-2.3-2-1.4-2.4.3L2.5 14l1.7-1.6.2-2.3-1.6-1.9 2.5-3.6 2.1 1 2-.9Z"/><circle cx="12" cy="12" r="3.3"/>"#;
    Close=>r#"<path d="m6 6 12 12M6 18 18 6"/>"#;
    Back=>r#"<path d="m15 5-7 7 7 7"/>"#;
    Next=>r#"<path d="m9 5 7 7-7 7"/>"#;
    Down=>r#"<path d="m6 9 6 6 6-6"/>"#;
    Plus=>r#"<path d="M5 12h14M12 5v14"/>"#;
    Minus=>r#"<path d="M5 12h14"/>"#;
    Fit=>r#"<path d="M9 3H4v5M15 3h5v5M9 21H4v-5M15 21h5v-5"/><rect x="7" y="8" width="10" height="8" rx="1"/>"#;
    Actual=>r#"<path d="m3 9 3-2v10m-2 0h4m7-8 3-2v10m-2 0h4M12 10v.2m0 4v.2"/>"#;
    RotateR=>r#"<path d="M20 4v5h-5m4.7-.6a8.2 8.2 0 1 0 0 7.4"/>"#;
    RotateL=>r#"<path d="M4 4v5h5m-4.7-.6a8.2 8.2 0 1 1 0 7.4"/>"#;
    Mirror=>r#"<path d="M12 3v18M8 6v12H2ZM16 6v12h6Z"/>"#;
    Flip=>r#"<path d="M3 12h18M6 8h12L6 2ZM6 16h12l-12 6Z"/>"#;
    Full=>r#"<path d="M3.5 9V3.5H9M15 3.5h5.5V9M3.5 15v5.5H9M15 20.5h5.5V15"/>"#;
    Restore=>r#"<path d="M3 9h6V3m6 0v6h6M3 15h6v6m6 0v-6h6"/>"#;
    Info=>r#"<circle cx="12" cy="12" r="9"/><path d="M11 11h1v5m-1 0h2m-1-9v.3"/>"#;
    More=>r#"<path stroke-width="3" d="M5 12h.2M12 12h.2M19 12h.2"/>"#;
    Play=>r#"<path d="m7 4 13 8-13 8Z"/>"#;
    Pause=>r#"<path stroke-width="3.5" d="M8 5v14m8-14v14"/>"#;
    Slide=>r#"<path d="M3 4h18M5 4v13h14V4m-7 13v4m-4 0h8M10 7l5 3.5-5 3.5Z"/>"#;
    Copy=>r#"<rect x="8" y="8" width="12" height="13" rx="2"/><path d="M15 5V4a1 1 0 0 0-1-1H5a2 2 0 0 0-2 2v10a1 1 0 0 0 1 1h1"/>"#;
    Link=>r#"<path d="m8 10-3 3a4 4 0 0 0 6 6l3-3m2-2 3-3a4 4 0 0 0-6-6l-3 3m-2 8 8-8"/>"#;
    Window=>r#"<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M3 8h18m-9 3v6m-3-3h6"/>"#;
    Grid=>r#"<rect x="4" y="4" width="16" height="16" rx="2"/><path d="M4 12h16M12 4v16"/><path fill="black" d="M5 5h6v6H5Zm8 8h6v6h-6Z"/>"#;
    Check=>r#"<path d="m4.5 12 5 5 10-11"/>"#;
    Key=>r#"<rect x="2" y="5" width="20" height="14" rx="2"/><path d="M6 9h.1M10 9h.1M14 9h.1M18 9h.1M6 12h.1M10 12h.1M14 12h.1M18 12h.1M8 15h8"/>"#;
    Reload=>r#"<path d="M20 4v5h-5m4.7-.6a8 8 0 0 0-14.9 0M4 20v-5h5m-4.7.6a8 8 0 0 0 14.9 0"/>"#;
}
