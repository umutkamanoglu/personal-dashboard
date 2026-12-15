mod data;

use data::{AgendaItem, ColorScheme, DashboardData, HomeWidget, TaskItem};
use gpui_kit::AppContext as _;
use gpui_kit::base::StyledExt;
use gpui_kit::component::{
    ActiveTheme as _, Theme, ThemeMode,
    button::{Button, ButtonVariants as _},
    input::{Input, InputEvent, InputState},
    scroll::ScrollableElement,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Page {
    Dashboard,
    Tasks,
    Notes,
    Agenda,
    Focus,
    System,
    Settings,
}

impl Page {
    fn title(self) -> &'static str {
        match self {
            Self::Dashboard => "Ana sayfa",
            Self::Tasks => "Görevler",
            Self::Notes => "Notlar",
            Self::Agenda => "Günlük ajanda",
            Self::Focus => "Odak",
            Self::System => "Sistem durumu",
            Self::Settings => "Ayarlar",
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::Dashboard => "Günün ve çalışma alanının tek bakışta görünümü.",
            Self::Tasks => "Yapılacaklarını yakala, sırala ve tamamla.",
            Self::Notes => "Hızlı notlarını tek bir yerde tut.",
            Self::Agenda => "Bugünkü planını ve yaklaşan zaman bloklarını gör.",
            Self::Focus => "Dikkatini topla ve odak oturumlarını takip et.",
            Self::System => "Bilgisayarın ve uygulamanın temel durumunu izle.",
            Self::Settings => "Görünümü ve çalışma alanını kendine göre düzenle.",
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Self::Dashboard => "⌂",
            Self::Tasks => "✓",
            Self::Notes => "▤",
            Self::Agenda => "▦",
            Self::Focus => "◷",
            Self::System => "◈",
            Self::Settings => "⚙",
        }
    }

    fn nav_group(self) -> usize {
        match self {
            Self::Dashboard | Self::Tasks | Self::Notes => 0,
            Self::Agenda | Self::Focus => 1,
            Self::System | Self::Settings => 2,
        }
    }
}

const NAV_GROUPS: [(&str, &[Page]); 3] = [
    (
        "ÇALIŞMA ALANI",
        &[Page::Dashboard, Page::Tasks, Page::Notes],
    ),
    ("PLANLAMA", &[Page::Agenda, Page::Focus]),
    ("SİSTEM", &[Page::System, Page::Settings]),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SettingsTab {
    General,
    Appearance,
    Home,
}

impl SettingsTab {
    const ALL: [Self; 3] = [Self::General, Self::Appearance, Self::Home];

    fn title(self) -> &'static str {
        match self {
            Self::General => "Genel",
            Self::Appearance => "Görünüm",
            Self::Home => "Ana sayfa",
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Self::General => "⚙",
            Self::Appearance => "◐",
            Self::Home => "▦",
        }
    }
}

fn action_button(id: impl Into<ElementId>) -> Button {
    Button::new(id).cursor_pointer()
}

trait EnterMotion: IntoElement + Styled + Sized + 'static {
    fn enter_motion(self, id: impl Into<ElementId>) -> impl IntoElement {
        self.with_animation(
            id,
            Animation::new(Duration::from_millis(220))
                .with_easing(gpui_kit::base::animation::ease_out_cubic),
            |element, progress| element.opacity(progress).top(px(8. * (1. - progress))),
        )
    }
}

impl<T: IntoElement + Styled + Sized + 'static> EnterMotion for T {}

#[derive(Clone, Copy)]
struct ThemePalette {
    background: u32,
    foreground: u32,
    surface: u32,
    muted: u32,
    muted_foreground: u32,
    border: u32,
    primary: u32,
    primary_foreground: u32,
    accent: u32,
}

fn theme_palette(scheme: ColorScheme, dark: bool) -> Option<ThemePalette> {
    match (scheme, dark) {
        (ColorScheme::Default, _) => None,
        (ColorScheme::Catppuccin, true) => Some(ThemePalette {
            background: 0x1e1e2e,
            foreground: 0xcdd6f4,
            surface: 0x181825,
            muted: 0x313244,
            muted_foreground: 0xa6adc8,
            border: 0x45475a,
            primary: 0xcba6f7,
            primary_foreground: 0x1e1e2e,
            accent: 0x89b4fa,
        }),
        (ColorScheme::Catppuccin, false) => Some(ThemePalette {
            background: 0xeff1f5,
            foreground: 0x4c4f69,
            surface: 0xe6e9ef,
            muted: 0xe6e9ef,
            muted_foreground: 0x6c6f85,
            border: 0xccd0da,
            primary: 0x8839ef,
            primary_foreground: 0xffffff,
            accent: 0x1e66f5,
        }),
        (ColorScheme::Dracula, true) => Some(ThemePalette {
            background: 0x282a36,
            foreground: 0xf8f8f2,
            surface: 0x343746,
            muted: 0x44475a,
            muted_foreground: 0xbfbfca,
            border: 0x44475a,
            primary: 0xbd93f9,
            primary_foreground: 0x282a36,
            accent: 0x8be9fd,
        }),
        (ColorScheme::Dracula, false) => Some(ThemePalette {
            background: 0xf8f8f2,
            foreground: 0x282a36,
            surface: 0xeeeeeb,
            muted: 0xe9e9f0,
            muted_foreground: 0x626477,
            border: 0xd2d3df,
            primary: 0x7c3aed,
            primary_foreground: 0xffffff,
            accent: 0x2d70b7,
        }),
        (ColorScheme::Nord, true) => Some(ThemePalette {
            background: 0x2e3440,
            foreground: 0xeceff4,
            surface: 0x3b4252,
            muted: 0x434c5e,
            muted_foreground: 0xd8dee9,
            border: 0x4c566a,
            primary: 0x88c0d0,
            primary_foreground: 0x2e3440,
            accent: 0x81a1c1,
        }),
        (ColorScheme::Nord, false) => Some(ThemePalette {
            background: 0xeceff4,
            foreground: 0x2e3440,
            surface: 0xe5e9f0,
            muted: 0xd8dee9,
            muted_foreground: 0x4c566a,
            border: 0xc8d0dc,
            primary: 0x5e81ac,
            primary_foreground: 0xffffff,
            accent: 0x81a1c1,
        }),
    }
}

fn theme_preview_color(scheme: ColorScheme) -> u32 {
    match scheme {
        ColorScheme::Default => 0x6750a4,
        ColorScheme::Catppuccin => 0xcba6f7,
        ColorScheme::Dracula => 0xbd93f9,
        ColorScheme::Nord => 0x88c0d0,
    }
}

fn apply_appearance(data: &DashboardData, cx: &mut App) {
    Theme::change(
        if data.dark_theme {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        },
        None,
        cx,
    );

    let Some(palette) = theme_palette(data.color_scheme, data.dark_theme) else {
        return;
    };
    let background = rgb(palette.background).into();
    let foreground = rgb(palette.foreground).into();
    let surface = rgb(palette.surface).into();
    let muted = rgb(palette.muted).into();
    let muted_foreground = rgb(palette.muted_foreground).into();
    let border = rgb(palette.border).into();
    let primary = rgb(palette.primary).into();
    let primary_foreground = rgb(palette.primary_foreground).into();
    let accent = rgb(palette.accent).into();

    Theme::update(cx, |theme| {
        let colors = &mut theme.colors;
        colors.background = background;
        colors.foreground = foreground;
        colors.border = border;
        colors.button = surface;
        colors.button_active = muted;
        colors.button_foreground = foreground;
        colors.button_hover = muted;
        colors.button_primary = primary;
        colors.button_primary_active = primary;
        colors.button_primary_foreground = primary_foreground;
        colors.button_primary_hover = accent;
        colors.accent = accent;
        colors.accent_foreground = foreground;
        colors.primary = primary;
        colors.primary_active = primary;
        colors.primary_foreground = primary_foreground;
        colors.primary_hover = accent;
        colors.secondary = surface;
        colors.secondary_active = muted;
        colors.secondary_foreground = foreground;
        colors.secondary_hover = muted;
        colors.muted = muted;
        colors.muted_foreground = muted_foreground;
        colors.input = border;
        colors.popover = surface;
        colors.popover_foreground = foreground;
        colors.sidebar = surface;
        colors.sidebar_foreground = foreground;
        colors.sidebar_border = border;
        colors.sidebar_accent = muted;
        colors.sidebar_accent_foreground = foreground;
        colors.sidebar_primary = primary;
        colors.sidebar_primary_foreground = primary_foreground;
        colors.list = surface;
        colors.list_active = muted;
        colors.list_active_border = primary;
        colors.list_even = background;
        colors.list_head = surface;
        colors.list_hover = muted;
        colors.scrollbar = background;
        colors.scrollbar_thumb = border;
        colors.scrollbar_thumb_hover = muted_foreground;
        colors.ring = primary;
        colors.selection = primary;
        colors.skeleton = muted;
        colors.slider_bar = muted;
        colors.slider_thumb = primary;
        colors.switch = muted;
        colors.switch_thumb = primary;
        colors.table = surface;
        colors.table_active = muted;
        colors.table_active_border = primary;
        colors.table_even = background;
        colors.table_head = surface;
        colors.table_head_foreground = foreground;
        colors.table_hover = muted;
        colors.tab = surface;
        colors.tab_active = background;
        colors.tab_active_foreground = foreground;
        colors.tab_bar = background;
        colors.tab_foreground = muted_foreground;
    });
}

struct Dashboard {
    page: Page,
    data: DashboardData,
    task_input: Entity<InputState>,
    note_input: Entity<InputState>,
    agenda_input: Entity<InputState>,
    agenda_time_input: Entity<InputState>,
    _subscriptions: Vec<Subscription>,
    focus_seconds_left: u32,
    focus_running: bool,
    focus_generation: u64,
    sidebar_collapsed: bool,
    nav_group_expanded: [bool; 3],
    settings_tab: SettingsTab,
    settings_search: Entity<InputState>,
}

impl Dashboard {
    fn new(data: DashboardData, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let task_input = cx.new(|cx| InputState::new(window, cx).placeholder("Yeni görev ekle…"));
        let note_input = cx.new(|cx| InputState::new(window, cx).placeholder("Kısa bir not yaz…"));
        let agenda_input = cx.new(|cx| InputState::new(window, cx).placeholder("Etkinlik başlığı"));
        let agenda_time_input = cx.new(|cx| InputState::new(window, cx).placeholder("09:30"));
        let settings_search =
            cx.new(|cx| InputState::new(window, cx).placeholder("Ayarlarda ara…"));

        let subscriptions = vec![
            cx.subscribe_in(&task_input, window, |this, state, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.add_task(state.read(cx).value().to_string(), window, cx);
                }
            }),
            cx.subscribe_in(&note_input, window, |this, state, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.add_note(state.read(cx).value().to_string(), window, cx);
                }
            }),
            cx.subscribe_in(&agenda_input, window, |this, state, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    let title = state.read(cx).value().to_string();
                    let time = this.agenda_time_input.read(cx).value().to_string();
                    this.add_agenda_item(time, title, window, cx);
                }
            }),
            cx.subscribe_in(&settings_search, window, |_, _, event, _, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            }),
        ];

        Self {
            page: Page::Dashboard,
            data,
            task_input,
            note_input,
            agenda_input,
            agenda_time_input,
            _subscriptions: subscriptions,
            focus_seconds_left: 25 * 60,
            focus_running: false,
            focus_generation: 0,
            sidebar_collapsed: false,
            nav_group_expanded: [true; 3],
            settings_tab: SettingsTab::General,
            settings_search,
        }
    }

    fn persist(&self) {
        if let Err(error) = self.data.save() {
            eprintln!("Dashboard verisi kaydedilemedi: {error}");
        }
    }

    fn set_color_scheme(&mut self, scheme: ColorScheme, cx: &mut Context<Self>) {
        self.data.color_scheme = scheme;
        apply_appearance(&self.data, cx);
        self.persist();
        cx.notify();
    }

    fn toggle_theme_mode(&mut self, cx: &mut Context<Self>) {
        self.data.dark_theme = !self.data.dark_theme;
        apply_appearance(&self.data, cx);
        self.persist();
        cx.notify();
    }

    fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.sidebar_collapsed = !self.sidebar_collapsed;
        cx.notify();
    }

    fn toggle_nav_group(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(expanded) = self.nav_group_expanded.get_mut(index) {
            *expanded = !*expanded;
            cx.notify();
        }
    }

    fn set_page(&mut self, page: Page, cx: &mut Context<Self>) {
        self.page = page;
        self.nav_group_expanded[page.nav_group()] = true;
        cx.notify();
    }

    fn set_settings_tab(&mut self, tab: SettingsTab, cx: &mut Context<Self>) {
        self.settings_tab = tab;
        cx.notify();
    }

    fn add_task(&mut self, title: String, window: &mut Window, cx: &mut Context<Self>) {
        let title = title.trim();
        if title.is_empty() {
            return;
        }
        self.data.tasks.push(TaskItem {
            title: title.to_string(),
            done: false,
        });
        self.task_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.persist();
        cx.notify();
    }

    fn add_note(&mut self, note: String, window: &mut Window, cx: &mut Context<Self>) {
        let note = note.trim();
        if note.is_empty() {
            return;
        }
        self.data.notes.push(note.to_string());
        self.note_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.persist();
        cx.notify();
    }

    fn add_agenda_item(
        &mut self,
        time: String,
        title: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let time = time.trim();
        let title = title.trim();
        if title.is_empty() {
            return;
        }
        self.data.agenda.push(AgendaItem {
            time: if time.is_empty() {
                "—".to_string()
            } else {
                time.to_string()
            },
            title: title.to_string(),
        });
        self.data
            .agenda
            .sort_by(|left, right| left.time.cmp(&right.time));
        self.agenda_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.agenda_time_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.persist();
        cx.notify();
    }

    fn toggle_task(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(task) = self.data.tasks.get_mut(index) {
            task.done = !task.done;
            self.persist();
            cx.notify();
        }
    }

    fn remove_task(&mut self, index: usize, cx: &mut Context<Self>) {
        if index < self.data.tasks.len() {
            self.data.tasks.remove(index);
            self.persist();
            cx.notify();
        }
    }

    fn remove_note(&mut self, index: usize, cx: &mut Context<Self>) {
        if index < self.data.notes.len() {
            self.data.notes.remove(index);
            self.persist();
            cx.notify();
        }
    }

    fn remove_agenda_item(&mut self, index: usize, cx: &mut Context<Self>) {
        if index < self.data.agenda.len() {
            self.data.agenda.remove(index);
            self.persist();
            cx.notify();
        }
    }

    fn toggle_widget(&mut self, widget: HomeWidget, cx: &mut Context<Self>) {
        if let Some(index) = self.data.widgets.iter().position(|item| *item == widget) {
            self.data.widgets.remove(index);
        } else {
            self.data.widgets.push(widget);
        }
        self.persist();
        cx.notify();
    }

    fn move_widget(&mut self, index: usize, offset: isize, cx: &mut Context<Self>) {
        let Some(target) = index.checked_add_signed(offset) else {
            return;
        };
        if target < self.data.widgets.len() {
            self.data.widgets.swap(index, target);
            self.persist();
            cx.notify();
        }
    }

    fn toggle_focus(&mut self, cx: &mut Context<Self>) {
        self.focus_running = !self.focus_running;
        self.focus_generation = self.focus_generation.wrapping_add(1);
        let generation = self.focus_generation;

        if self.focus_running {
            let weak = cx.entity().downgrade();
            cx.spawn(async move |_, cx| {
                loop {
                    cx.background_executor().timer(Duration::from_secs(1)).await;
                    let updated = weak.update(cx, |this, cx| {
                        if !this.focus_running || this.focus_generation != generation {
                            return false;
                        }
                        if this.focus_seconds_left > 0 {
                            this.focus_seconds_left -= 1;
                        }
                        if this.focus_seconds_left == 0 {
                            this.focus_running = false;
                        }
                        cx.notify();
                        this.focus_running
                    });
                    if !matches!(updated, Ok(true)) {
                        break;
                    }
                }
            })
            .detach();
        }
        self.persist();
        cx.notify();
    }

    fn reset_focus(&mut self, cx: &mut Context<Self>) {
        self.focus_running = false;
        self.focus_generation = self.focus_generation.wrapping_add(1);
        self.focus_seconds_left = 25 * 60;
        cx.notify();
    }

    fn format_focus_time(&self) -> String {
        format!(
            "{:02}:{:02}",
            self.focus_seconds_left / 60,
            self.focus_seconds_left % 60
        )
    }

    fn card(&self, title: &str, subtitle: &str, cx: &Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .w(px(280.))
            .max_w_full()
            .flex_grow(1.)
            .p_5()
            .rounded(px(14.))
            .border_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().background)
            .child(
                div()
                    .text_size(px(16.))
                    .font_semibold()
                    .child(title.to_string()),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(cx.theme().muted_foreground)
                    .child(subtitle.to_string()),
            )
            .enter_motion(format!("status-card-{title}"))
    }

    fn settings_content(&self, cx: &Context<Self>) -> impl IntoElement {
        let query = self.settings_search.read(cx).value().trim().to_lowercase();
        let searching = !query.is_empty();
        let theme_words = ["görünüm", "tema", "renk şeması", "dark", "light"];
        let home_words = ["ana sayfa", "widget", "kart"];
        let general_words = ["genel", "karanlık", "aydınlık", "yerel", "hakkında"];
        let show_general = if searching {
            query_matches(&query, &general_words)
        } else {
            self.settings_tab == SettingsTab::General
        };
        let show_appearance = if searching {
            query_matches(&query, &theme_words)
                || ColorScheme::ALL
                    .iter()
                    .any(|scheme| query_matches(&query, &[scheme.title()]))
        } else {
            self.settings_tab == SettingsTab::Appearance
        };
        let show_home = if searching {
            query_matches(&query, &home_words)
                || HomeWidget::ALL
                    .iter()
                    .any(|widget| query_matches(&query, &[widget.title(), widget.description()]))
        } else {
            self.settings_tab == SettingsTab::Home
        };
        let no_results = !show_general && !show_appearance && !show_home;

        let search_bar = div()
            .flex()
            .items_center()
            .gap_3()
            .p_3()
            .rounded(px(14.))
            .border_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().background)
            .child(
                div()
                    .text_size(px(18.))
                    .text_color(cx.theme().muted_foreground)
                    .child("⌕"),
            )
            .child(
                div().flex_1().min_w_0().child(
                    Input::new(&self.settings_search)
                        .id("settings-search")
                        .aria_label("Ayarlarda ara"),
                ),
            )
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(cx.theme().muted_foreground)
                    .child("ARA"),
            );

        let tabs = SettingsTab::ALL.into_iter().map(|tab| {
            let selected = !searching && self.settings_tab == tab;
            action_button(format!("settings-tab-{tab:?}"))
                .when(selected, |this| this.primary())
                .when(!selected, |this| this.ghost())
                .label(format!("{}  {}", tab.icon(), tab.title()))
                .on_click(cx.listener(move |this, _, _, cx| this.set_settings_tab(tab, cx)))
        });
        let tab_bar = div()
            .flex()
            .flex_wrap()
            .gap_1()
            .p_2()
            .rounded(px(14.))
            .bg(cx.theme().muted)
            .children(tabs);

        let mut sections = div().flex().flex_col().gap_4().w_full();
        if show_general {
            sections = sections.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .p_5()
                    .rounded(px(16.))
                    .border_1()
                    .border_color(cx.theme().border)
                    .bg(cx.theme().background)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(div().text_size(px(18.)).font_semibold().child("Genel"))
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .text_color(cx.theme().muted_foreground)
                                    .child("Uygulama ve çalışma alanı tercihlerini buradan yönet."),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_3()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_3()
                                    .flex_grow(1.)
                                    .min_w(px(240.))
                                    .p_4()
                                    .rounded(px(13.))
                                    .bg(cx.theme().muted)
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_3()
                                            .child(
                                                div()
                                                    .size(px(36.))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .rounded(px(11.))
                                                    .bg(cx.theme().background)
                                                    .text_color(cx.theme().primary)
                                                    .child("◐"),
                                            )
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .flex_col()
                                                    .gap_1()
                                                    .child(div().font_semibold().child("Renk modu"))
                                                    .child(
                                                        div()
                                                            .text_size(px(12.))
                                                            .text_color(cx.theme().muted_foreground)
                                                            .child(if self.data.dark_theme {
                                                                "Koyu görünüm açık"
                                                            } else {
                                                                "Açık görünüm açık"
                                                            }),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        action_button("settings-toggle-theme")
                                            .secondary()
                                            .label(if self.data.dark_theme {
                                                "Açık temaya geç"
                                            } else {
                                                "Koyu temaya geç"
                                            })
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.toggle_theme_mode(cx)
                                            })),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_3()
                                    .flex_grow(1.)
                                    .min_w(px(240.))
                                    .p_4()
                                    .rounded(px(13.))
                                    .bg(cx.theme().muted)
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_3()
                                            .child(
                                                div()
                                                    .size(px(36.))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .rounded(px(11.))
                                                    .bg(cx.theme().background)
                                                    .text_color(cx.theme().primary)
                                                    .child("⌂"),
                                            )
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_col()
                                                    .gap_1()
                                                    .child(div().font_semibold().child("Yerel çalışma alanı"))
                                                    .child(
                                                        div()
                                                            .text_size(px(12.))
                                                            .text_color(cx.theme().muted_foreground)
                                                            .child("Görevler, notlar ve ajanda cihazında saklanır."),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .p_3()
                                            .rounded(px(10.))
                                            .bg(cx.theme().background)
                                            .child(div().text_size(px(12.)).child("Sürüm"))
                                            .child(
                                                div()
                                                    .text_size(px(12.))
                                                    .text_color(cx.theme().muted_foreground)
                                                    .child("0.1.0 · Yerel prototip"),
                                            ),
                                    ),
                            ),
                    ),
            );
        }

        if show_appearance {
            let show_all_schemes = query_matches(&query, &theme_words);
            let schemes = ColorScheme::ALL
                .into_iter()
                .filter(|scheme| {
                    !searching || show_all_schemes || query_matches(&query, &[scheme.title()])
                })
                .map(|scheme| {
                    let selected = self.data.color_scheme == scheme;
                    let primary = theme_preview_color(scheme);
                    let border = if selected {
                        cx.theme().primary
                    } else {
                        cx.theme().border
                    };
                    div()
                        .id(format!("theme-card-{scheme:?}"))
                        .flex()
                        .flex_col()
                        .gap_3()
                        .flex_grow(1.)
                        .w(px(185.))
                        .max_w_full()
                        .p_4()
                        .rounded(px(14.))
                        .border_1()
                        .border_color(border)
                        .bg(cx.theme().muted)
                        .cursor_pointer()
                        .hover(|style| style.bg(cx.theme().background))
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.set_color_scheme(scheme, cx)),
                        )
                        .child(
                            div()
                                .flex()
                                .gap_1()
                                .h(px(38.))
                                .p_1()
                                .rounded(px(10.))
                                .bg(cx.theme().background)
                                .child(div().w(px(28.)).rounded(px(7.)).bg(rgb(primary)))
                                .child(div().flex_1().rounded(px(7.)).bg(cx.theme().muted))
                                .child(div().w(px(34.)).rounded(px(7.)).bg(cx.theme().border)),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(div().font_semibold().child(scheme.title()))
                                        .child(
                                            div()
                                                .text_size(px(12.))
                                                .text_color(cx.theme().muted_foreground)
                                                .child(if selected {
                                                    "Şu an kullanılıyor"
                                                } else {
                                                    "Seçmek için tıkla"
                                                }),
                                        ),
                                )
                                .when(selected, |this| {
                                    this.child(
                                        div()
                                            .size(px(22.))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .rounded_full()
                                            .bg(cx.theme().primary)
                                            .text_color(cx.theme().primary_foreground)
                                            .child("✓"),
                                    )
                                }),
                        )
                });
            sections = sections.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .p_5()
                    .rounded(px(16.))
                    .border_1()
                    .border_color(cx.theme().border)
                    .bg(cx.theme().background)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(div().text_size(px(18.)).font_semibold().child("Görünüm"))
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .text_color(cx.theme().muted_foreground)
                                    .child("Renk paletini seç. Açık ve koyu mod seçili palete uyarlanır."),
                            ),
                    )
                    .child(div().flex().flex_wrap().gap_3().children(schemes)),
            );
        }

        if show_home {
            let show_all_widgets = query_matches(&query, &home_words);
            let widgets = HomeWidget::ALL
                .into_iter()
                .filter(|widget| {
                    !searching
                        || show_all_widgets
                        || query_matches(&query, &[widget.title(), widget.description()])
                })
                .map(|widget| {
                    let position = self.data.widgets.iter().position(|item| *item == widget);
                    let enabled = position.is_some();
                    let mut tile = div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .flex_grow(1.)
                        .w(px(270.))
                        .max_w_full()
                        .p_4()
                        .rounded(px(14.))
                        .border_1()
                        .border_color(if enabled {
                            cx.theme().primary
                        } else {
                            cx.theme().border
                        })
                        .bg(cx.theme().muted)
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_3()
                                .child(
                                    div()
                                        .size(px(38.))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .rounded(px(12.))
                                        .bg(cx.theme().background)
                                        .text_color(cx.theme().primary)
                                        .text_size(px(17.))
                                        .child(widget.icon()),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .flex_col()
                                        .gap_1()
                                        .child(div().font_semibold().child(widget.title()))
                                        .child(
                                            div()
                                                .text_size(px(12.))
                                                .text_color(cx.theme().muted_foreground)
                                                .child(widget.description()),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .child(
                                    action_button(format!("settings-widget-toggle-{widget:?}"))
                                        .when(enabled, |this| this.primary())
                                        .when(!enabled, |this| this.secondary())
                                        .label(if enabled { "Ana sayfada" } else { "Ekle" })
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.toggle_widget(widget, cx)
                                        })),
                                ),
                        );
                    if let Some(index) = position {
                        tile = tile.child(
                            div()
                                .flex()
                                .items_center()
                                .gap_1()
                                .child(
                                    action_button(format!("settings-widget-up-{widget:?}"))
                                        .ghost()
                                        .label("↑")
                                        .accessibility_label(format!(
                                            "{} öğesini yukarı taşı",
                                            widget.title()
                                        ))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.move_widget(index, -1, cx)
                                        })),
                                )
                                .child(
                                    action_button(format!("settings-widget-down-{widget:?}"))
                                        .ghost()
                                        .label("↓")
                                        .accessibility_label(format!(
                                            "{} öğesini aşağı taşı",
                                            widget.title()
                                        ))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.move_widget(index, 1, cx)
                                        })),
                                )
                                .child(
                                    div()
                                        .ml_auto()
                                        .text_size(px(12.))
                                        .text_color(cx.theme().muted_foreground)
                                        .child(format!("Sıra {}", index + 1)),
                                ),
                        );
                    }
                    tile.enter_motion(format!("settings-widget-{widget:?}"))
                });
            let active_widgets = self.data.widgets.len();
            sections = sections.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .p_5()
                    .rounded(px(16.))
                    .border_1()
                    .border_color(cx.theme().border)
                    .bg(cx.theme().background)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(px(18.))
                                    .font_semibold()
                                    .child("Ana sayfa widget’ları"),
                            )
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .text_color(cx.theme().muted_foreground)
                                    .child("Gösterilecek kartları ve sıralarını buradan düzenle."),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .p_3()
                            .rounded(px(12.))
                            .bg(cx.theme().muted)
                            .child(
                                div()
                                    .size(px(34.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(px(10.))
                                    .bg(cx.theme().background)
                                    .text_color(cx.theme().primary)
                                    .child("▦"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(div().font_semibold().child(format!(
                                        "{active_widgets} / {} etkin",
                                        HomeWidget::ALL.len()
                                    )))
                                    .child(
                                        div()
                                            .text_size(px(12.))
                                            .text_color(cx.theme().muted_foreground)
                                            .child("Değişiklikler otomatik kaydedilir."),
                                    ),
                            ),
                    )
                    .child(div().flex().flex_wrap().gap_3().children(widgets)),
            );
        }

        let result = div()
            .flex()
            .flex_col()
            .gap_4()
            .w_full()
            .child(search_bar)
            .child(tab_bar)
            .when(no_results, |this| {
                this.child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_2()
                        .p_8()
                        .rounded(px(16.))
                        .border_1()
                        .border_color(cx.theme().border)
                        .bg(cx.theme().muted)
                        .child(div().text_size(px(28.)).child("⌕"))
                        .child(div().font_semibold().child("Sonuç bulunamadı"))
                        .child(
                            div()
                                .text_size(px(13.))
                                .text_color(cx.theme().muted_foreground)
                                .child("Arama ifadesini değiştirip yeniden deneyebilirsin."),
                        ),
                )
            })
            .child(sections);

        result.enter_motion("settings-content")
    }

    fn page_content(&self, cx: &Context<Self>) -> impl IntoElement {
        let title = self.page.title();
        let description = self.page.description();

        let page_icon = self.page.icon();
        let mut content = div().flex().flex_col().gap_6().w_full().child(
            div()
                .flex()
                .items_center()
                .gap_4()
                .child(
                    div()
                        .size(px(48.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(15.))
                        .bg(cx.theme().muted)
                        .text_color(cx.theme().primary)
                        .text_size(px(22.))
                        .child(page_icon),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(div().text_size(px(28.)).font_semibold().child(title))
                        .child(
                            div()
                                .text_size(px(14.))
                                .text_color(cx.theme().muted_foreground)
                                .child(description),
                        ),
                ),
        );

        match self.page {
            Page::Dashboard => {
                let metrics = [
                    (
                        "✓",
                        self.data
                            .tasks
                            .iter()
                            .filter(|task| !task.done)
                            .count()
                            .to_string(),
                        "Açık görev",
                    ),
                    ("▤", self.data.notes.len().to_string(), "Not"),
                    ("▦", self.data.agenda.len().to_string(), "Ajanda kaydı"),
                    ("◷", self.format_focus_time(), "Odak süresi"),
                ];
                content = content.child(div().flex().flex_wrap().gap_3().children(
                    metrics.into_iter().map(|(icon, value, label)| {
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .flex_grow(1.)
                            .min_w(px(145.))
                            .p_4()
                            .rounded(px(14.))
                            .border_1()
                            .border_color(cx.theme().border)
                            .bg(cx.theme().muted)
                            .child(
                                div()
                                    .size(px(36.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(px(11.))
                                    .bg(cx.theme().background)
                                    .text_color(cx.theme().primary)
                                    .child(icon),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(div().font_semibold().child(value))
                                    .child(
                                        div()
                                            .text_size(px(12.))
                                            .text_color(cx.theme().muted_foreground)
                                            .child(label),
                                    ),
                            )
                    }),
                ));
                content = content.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(18.))
                                .font_semibold()
                                .child("Çalışma alanın"),
                        )
                        .child(
                            action_button("open-settings-widgets")
                                .ghost()
                                .label("Widget’ları düzenle  →")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.set_page(Page::Settings, cx);
                                    this.set_settings_tab(SettingsTab::Home, cx);
                                })),
                        ),
                );
                let widgets =
                    self.data
                        .widgets
                        .iter()
                        .copied()
                        .enumerate()
                        .map(|(index, widget)| {
                            let (title, detail) = match widget {
                                HomeWidget::Tasks => (
                                    "Görev özeti",
                                    format!(
                                        "{} görev · {} tamamlandı",
                                        self.data.tasks.len(),
                                        self.data.tasks.iter().filter(|task| task.done).count()
                                    ),
                                ),
                                HomeWidget::QuickNote => (
                                    "Hızlı not",
                                    "Notlarını tek tıkla aç ve düzenle.".to_string(),
                                ),
                                HomeWidget::Agenda => (
                                    "Ajanda",
                                    self.data.agenda.first().map_or_else(
                                        || "Bugün için kayıt yok.".to_string(),
                                        |item| format!("{} · {}", item.time, item.title),
                                    ),
                                ),
                                HomeWidget::Focus => (
                                    "Odak oturumu",
                                    format!(
                                        "{} · {}",
                                        self.format_focus_time(),
                                        if self.focus_running {
                                            "devam ediyor"
                                        } else {
                                            "hazır"
                                        }
                                    ),
                                ),
                                HomeWidget::System => (
                                    "Sistem durumu",
                                    "Yerel çalışma alanı · bağlantı gerekmiyor".to_string(),
                                ),
                            };
                            let remove =
                                cx.listener(move |this, _, _, cx| this.toggle_widget(widget, cx));
                            let destination = match widget {
                                HomeWidget::Tasks => Page::Tasks,
                                HomeWidget::QuickNote => Page::Notes,
                                HomeWidget::Agenda => Page::Agenda,
                                HomeWidget::Focus => Page::Focus,
                                HomeWidget::System => Page::System,
                            };
                            let open = cx.listener(move |this, _, _, cx| {
                                this.set_page(destination, cx);
                            });
                            let up =
                                cx.listener(move |this, _, _, cx| this.move_widget(index, -1, cx));
                            let down =
                                cx.listener(move |this, _, _, cx| this.move_widget(index, 1, cx));

                            div()
                                .flex()
                                .flex_col()
                                .gap_3()
                                .flex_grow(1.)
                                .w(px(260.))
                                .max_w_full()
                                .p_5()
                                .rounded(px(14.))
                                .border_1()
                                .border_color(cx.theme().border)
                                .bg(cx.theme().muted)
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_3()
                                        .child(
                                            div()
                                                .size(px(34.))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .rounded(px(10.))
                                                .bg(cx.theme().background)
                                                .text_color(cx.theme().primary)
                                                .child(widget.icon()),
                                        )
                                        .child(
                                            div()
                                                .flex_1()
                                                .text_size(px(16.))
                                                .font_semibold()
                                                .child(title),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_size(px(13.))
                                        .text_color(cx.theme().muted_foreground)
                                        .child(detail),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .gap_1()
                                        .child(
                                            action_button(format!("widget-up-{index}"))
                                                .ghost()
                                                .label("↑")
                                                .on_click(up),
                                        )
                                        .child(
                                            action_button(format!("widget-down-{index}"))
                                                .ghost()
                                                .label("↓")
                                                .on_click(down),
                                        )
                                        .child(
                                            action_button(format!("widget-open-{index}"))
                                                .primary()
                                                .label("Aç")
                                                .on_click(open),
                                        )
                                        .child(
                                            action_button(format!("widget-remove-{index}"))
                                                .ghost()
                                                .label("Kaldır")
                                                .on_click(remove),
                                        ),
                                )
                                .enter_motion(format!("home-widget-{widget:?}"))
                        });
                content = content.child(if self.data.widgets.is_empty() {
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_3()
                        .w_full()
                        .p_8()
                        .rounded(px(14.))
                        .border_1()
                        .border_color(cx.theme().border)
                        .bg(cx.theme().muted)
                        .child(
                            div()
                                .text_size(px(28.))
                                .text_color(cx.theme().primary)
                                .child("▦"),
                        )
                        .child(div().font_semibold().child("Ana sayfan henüz boş"))
                        .child(
                            div()
                                .text_size(px(13.))
                                .text_color(cx.theme().muted_foreground)
                                .child(
                                    "İhtiyacın olan kartları widget ayarlarından ekleyebilirsin.",
                                ),
                        )
                        .child(
                            action_button("empty-home-add-widget")
                                .primary()
                                .label("Widget ekle")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.set_page(Page::Settings, cx);
                                    this.set_settings_tab(SettingsTab::Home, cx);
                                })),
                        )
                } else {
                    div().flex().flex_wrap().gap_4().children(widgets)
                });
            }
            Page::Tasks => {
                let rows = self.data.tasks.iter().enumerate().map(|(index, task)| {
                    let title = task.title.clone();
                    let done = task.done;
                    let toggle = cx.listener(move |this, _, _, cx| this.toggle_task(index, cx));
                    let remove = cx.listener(move |this, _, _, cx| this.remove_task(index, cx));
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .p_3()
                        .rounded(px(11.))
                        .border_1()
                        .border_color(cx.theme().border)
                        .bg(cx.theme().muted)
                        .child(
                            action_button(format!("task-toggle-{index}"))
                                .ghost()
                                .label(format!("{}  {title}", if done { "✓" } else { "○" }))
                                .on_click(toggle),
                        )
                        .child(
                            action_button(format!("task-remove-{index}"))
                                .ghost()
                                .label("Sil")
                                .on_click(remove),
                        )
                        .enter_motion(format!("task-row-{index}"))
                });
                content = content.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .p_5()
                        .rounded(px(14.))
                        .border_1()
                        .border_color(cx.theme().border)
                        .bg(cx.theme().muted)
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap_3()
                                .child(
                                    Input::new(&self.task_input)
                                        .flex_1()
                                        .min_w_0()
                                        .id("new-task")
                                        .aria_label("Yeni görev"),
                                )
                                .child(action_button("add-task").primary().label("Ekle").on_click(
                                    cx.listener(|this, _, window, cx| {
                                        let title = this.task_input.read(cx).value().to_string();
                                        this.add_task(title, window, cx);
                                    }),
                                )),
                        )
                        .child(if self.data.tasks.is_empty() {
                            div()
                                .text_color(cx.theme().muted_foreground)
                                .child("Henüz görev yok. Yeni bir görev ekleyerek başla.")
                        } else {
                            div().flex().flex_col().gap_2().children(rows)
                        }),
                );
            }
            Page::Notes => {
                let rows = self.data.notes.iter().enumerate().map(|(index, note)| {
                    let note = note.clone();
                    let remove = cx.listener(move |this, _, _, cx| this.remove_note(index, cx));
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .p_3()
                        .rounded(px(11.))
                        .border_1()
                        .border_color(cx.theme().border)
                        .bg(cx.theme().muted)
                        .child(div().flex_1().min_w_0().child(note))
                        .child(
                            action_button(format!("note-remove-{index}"))
                                .ghost()
                                .label("Sil")
                                .on_click(remove),
                        )
                        .enter_motion(format!("note-row-{index}"))
                });
                content = content.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .p_5()
                        .rounded(px(14.))
                        .border_1()
                        .border_color(cx.theme().border)
                        .bg(cx.theme().muted)
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap_3()
                                .child(
                                    Input::new(&self.note_input)
                                        .flex_1()
                                        .min_w_0()
                                        .id("new-note")
                                        .aria_label("Yeni not"),
                                )
                                .child(
                                    action_button("add-note")
                                        .primary()
                                        .label("Kaydet")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            let note = this.note_input.read(cx).value().to_string();
                                            this.add_note(note, window, cx);
                                        })),
                                ),
                        )
                        .child(if self.data.notes.is_empty() {
                            div()
                                .text_color(cx.theme().muted_foreground)
                                .child("Henüz not yok. Kısa bir not ekleyebilirsin.")
                        } else {
                            div().flex().flex_col().gap_2().children(rows)
                        }),
                );
            }
            Page::Agenda => {
                let rows = self.data.agenda.iter().enumerate().map(|(index, item)| {
                    let time = item.time.clone();
                    let title = item.title.clone();
                    let remove =
                        cx.listener(move |this, _, _, cx| this.remove_agenda_item(index, cx));
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .p_3()
                        .rounded(px(11.))
                        .border_1()
                        .border_color(cx.theme().border)
                        .bg(cx.theme().muted)
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_4()
                                .child(
                                    div()
                                        .px_2()
                                        .py_1()
                                        .rounded(px(7.))
                                        .bg(cx.theme().background)
                                        .text_color(cx.theme().primary)
                                        .font_semibold()
                                        .child(time),
                                )
                                .child(title),
                        )
                        .child(
                            action_button(format!("agenda-remove-{index}"))
                                .ghost()
                                .label("Sil")
                                .on_click(remove),
                        )
                        .enter_motion(format!("agenda-row-{index}"))
                });
                content = content.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .p_5()
                        .rounded(px(14.))
                        .border_1()
                        .border_color(cx.theme().border)
                        .bg(cx.theme().muted)
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap_3()
                                .child(
                                    Input::new(&self.agenda_time_input)
                                        .id("agenda-time")
                                        .aria_label("Saat")
                                        .w(px(100.)),
                                )
                                .child(
                                    Input::new(&self.agenda_input)
                                        .id("agenda-title")
                                        .aria_label("Etkinlik")
                                        .flex_1()
                                        .min_w_0(),
                                )
                                .child(
                                    action_button("add-agenda")
                                        .primary()
                                        .label("Ekle")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            let time =
                                                this.agenda_time_input.read(cx).value().to_string();
                                            let title =
                                                this.agenda_input.read(cx).value().to_string();
                                            this.add_agenda_item(time, title, window, cx);
                                        })),
                                ),
                        )
                        .child(if self.data.agenda.is_empty() {
                            div()
                                .text_color(cx.theme().muted_foreground)
                                .child("Bugün için planlı etkinlik yok.")
                        } else {
                            div().flex().flex_col().gap_2().children(rows)
                        }),
                );
            }
            Page::Focus => {
                let start_label = if self.focus_running {
                    "Duraklat"
                } else {
                    "Başlat"
                };
                let time = self.format_focus_time();
                content = content.child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_4()
                        .w_full()
                        .p_6()
                        .rounded(px(16.))
                        .border_1()
                        .border_color(cx.theme().border)
                        .bg(cx.theme().muted)
                        .child(
                            div()
                                .size(px(52.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(16.))
                                .bg(cx.theme().background)
                                .text_color(cx.theme().primary)
                                .text_size(px(22.))
                                .child("◷"),
                        )
                        .child(div().text_size(px(52.)).font_semibold().child(time))
                        .child(
                            div()
                                .text_color(cx.theme().muted_foreground)
                                .child("25 dakikalık odak oturumu"),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    action_button("focus-toggle")
                                        .primary()
                                        .label(start_label)
                                        .on_click(
                                            cx.listener(|this, _, _, cx| this.toggle_focus(cx)),
                                        ),
                                )
                                .child(
                                    action_button("focus-reset")
                                        .secondary()
                                        .label("Sıfırla")
                                        .on_click(
                                            cx.listener(|this, _, _, cx| this.reset_focus(cx)),
                                        ),
                                ),
                        ),
                );
            }
            Page::System => {
                content = content.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_4()
                        .child(self.card(
                            "Çalışma alanı",
                            "Veriler cihazında yerel olarak saklanır.",
                            cx,
                        ))
                        .child(self.card(
                            "Kayıtlar",
                            &format!(
                                "{} görev · {} not · {} ajanda öğesi",
                                self.data.tasks.len(),
                                self.data.notes.len(),
                                self.data.agenda.len()
                            ),
                            cx,
                        ))
                        .child(self.card(
                            "Bağlantı",
                            "Prototip harici bir servise bağlanmıyor.",
                            cx,
                        ))
                        .child(self.card(
                            "Performans",
                            "Ölçüm verisi olmadığı için örnek değer gösterilmiyor.",
                            cx,
                        )),
                );
            }
            Page::Settings => content = content.child(self.settings_content(cx)),
        }

        content.enter_motion(format!("page-content-{:?}", self.page))
    }
}

fn query_matches(query: &str, values: &[&str]) -> bool {
    values
        .iter()
        .any(|value| value.to_lowercase().contains(query))
}

impl Render for Dashboard {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut nav_items = Vec::new();
        for (group_index, (title, pages)) in NAV_GROUPS.iter().enumerate() {
            let expanded = self.nav_group_expanded[group_index];
            let collapsed = self.sidebar_collapsed;
            nav_items.push(
                div()
                    .id(format!("nav-group-{group_index}"))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .w_full()
                    .mt_3()
                    .px_3()
                    .py_2()
                    .rounded(px(9.))
                    .text_color(cx.theme().muted_foreground)
                    .cursor_pointer()
                    .hover(|style| style.bg(cx.theme().muted))
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.toggle_nav_group(group_index, cx)),
                    )
                    .child(
                        div()
                            .text_size(if collapsed { px(14.) } else { px(10.) })
                            .font_semibold()
                            .child(if collapsed { "⋯" } else { title }),
                    )
                    .when(!collapsed, |this| {
                        this.child(div().text_size(px(11.)).child(if expanded {
                            "⌄"
                        } else {
                            "›"
                        }))
                    })
                    .into_any_element(),
            );

            if expanded {
                for page in pages.iter().copied() {
                    let selected = self.page == page;
                    let primary = cx.theme().primary;
                    let primary_foreground = cx.theme().primary_foreground;
                    let muted = cx.theme().muted;
                    let foreground = cx.theme().foreground;
                    let select_page = cx.listener(move |this, _, _, cx| this.set_page(page, cx));
                    nav_items.push(
                        div()
                            .id(format!("nav-{page:?}"))
                            .flex()
                            .items_center()
                            .justify_start()
                            .when(collapsed, |this| this.justify_center())
                            .gap_3()
                            .w_full()
                            .px_3()
                            .py_2p5()
                            .rounded(px(10.))
                            .when(selected, |this| {
                                this.bg(primary).text_color(primary_foreground)
                            })
                            .when(!selected, |this| this.text_color(foreground))
                            .hover(move |style| {
                                if selected {
                                    style.bg(primary)
                                } else {
                                    style.bg(muted)
                                }
                            })
                            .cursor_pointer()
                            .on_click(select_page)
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .w(px(20.))
                                    .child(page.icon()),
                            )
                            .when(!collapsed, |this| {
                                this.child(div().text_size(px(14.)).child(page.title()))
                            })
                            .enter_motion(format!("nav-{page:?}-{selected}-{collapsed}"))
                            .into_any_element(),
                    );
                }
            }
        }
        let sidebar = div()
            .flex()
            .flex_col()
            .gap_1()
            .w(if self.sidebar_collapsed {
                px(68.)
            } else {
                px(232.)
            })
            .h_full()
            .p_2()
            .when(!self.sidebar_collapsed, |this| this.p_4())
            .border_r_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().sidebar)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(!self.sidebar_collapsed, |this| {
                        this.justify_start().gap_3().px_3()
                    })
                    .when(self.sidebar_collapsed, |this| this.px_2())
                    .py_4()
                    .child(
                        div()
                            .size(px(36.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(12.))
                            .bg(cx.theme().primary)
                            .text_color(cx.theme().primary_foreground)
                            .font_semibold()
                            .child("P"),
                    )
                    .when(!self.sidebar_collapsed, |this| {
                        this.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(div().font_semibold().child("Personal"))
                                .child(
                                    div()
                                        .text_size(px(12.))
                                        .text_color(cx.theme().muted_foreground)
                                        .child("Kişisel çalışma alanı"),
                                ),
                        )
                    }),
            )
            .child(div().h(px(8.)))
            .children(nav_items);

        let page_content = self.page_content(cx);
        let theme_label = if Theme::global(cx).mode.is_dark() {
            "☼  Aydınlık tema"
        } else {
            "◐  Karanlık tema"
        };

        div()
            .flex()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(sidebar)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .px_8()
                            .py_5()
                            .border_b_1()
                            .border_color(cx.theme().border)
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_3()
                                    .child(
                                        action_button("toggle-sidebar")
                                            .ghost()
                                            .label(if self.sidebar_collapsed {
                                                "»"
                                            } else {
                                                "☰"
                                            })
                                            .accessibility_label(if self.sidebar_collapsed {
                                                "Kenar çubuğunu genişlet"
                                            } else {
                                                "Kenar çubuğunu daralt"
                                            })
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.toggle_sidebar(cx)
                                            })),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(14.))
                                            .text_color(cx.theme().muted_foreground)
                                            .child("Kişisel çalışma alanın"),
                                    ),
                            )
                            .child(
                                action_button("toggle-theme")
                                    .secondary()
                                    .label(theme_label)
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.toggle_theme_mode(cx)),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_y_scrollbar()
                            .p_8()
                            .child(page_content),
                    ),
            )
            .enter_motion("dashboard-root")
    }
}

fn main() {
    application().with_assets(assets::Assets).run(|cx| {
        init(cx);
        let data = DashboardData::load();
        apply_appearance(&data, cx);

        let display_id = cx.displays().get(1).map(|display| display.id());
        let window_options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                display_id,
                size(px(980.), px(640.)),
                cx,
            ))),
            titlebar: Some(TitlebarOptions {
                title: Some("Personal Dashboard".into()),
                ..TitlebarOptions::default()
            }),
            window_min_size: Some(size(px(720.), px(520.))),
            ..WindowOptions::default()
        };

        open_window(window_options, cx, move |window, cx| {
            cx.new(|cx| Dashboard::new(data, window, cx))
        })
        .detach_and_log_err(cx);
    });
}
