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
    const ALL: [Self; 7] = [
        Self::Dashboard,
        Self::Tasks,
        Self::Notes,
        Self::Agenda,
        Self::Focus,
        Self::System,
        Self::Settings,
    ];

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
}

impl Dashboard {
    fn new(data: DashboardData, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let task_input = cx.new(|cx| InputState::new(window, cx).placeholder("Yeni görev ekle…"));
        let note_input = cx.new(|cx| InputState::new(window, cx).placeholder("Kısa bir not yaz…"));
        let agenda_input = cx.new(|cx| InputState::new(window, cx).placeholder("Etkinlik başlığı"));
        let agenda_time_input = cx.new(|cx| InputState::new(window, cx).placeholder("09:30"));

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

    fn page_content(&self, cx: &Context<Self>) -> impl IntoElement {
        let title = self.page.title();
        let description = self.page.description();

        let mut content = div().flex().flex_col().gap_6().w_full().child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(div().text_size(px(28.)).font_semibold().child(title))
                .child(
                    div()
                        .text_size(px(14.))
                        .text_color(cx.theme().muted_foreground)
                        .child(description),
                ),
        );

        match self.page {
            Page::Dashboard => {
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
                                this.page = destination;
                                cx.notify();
                            });
                            let up =
                                cx.listener(move |this, _, _, cx| this.move_widget(index, -1, cx));
                            let down =
                                cx.listener(move |this, _, _, cx| this.move_widget(index, 1, cx));

                            div()
                                .flex()
                                .flex_col()
                                .gap_3()
                                .w(px(280.))
                                .max_w_full()
                                .p_5()
                                .rounded(px(14.))
                                .border_1()
                                .border_color(cx.theme().border)
                                .bg(cx.theme().background)
                                .child(div().text_size(px(16.)).font_semibold().child(title))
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
                                            Button::new(format!("widget-up-{index}"))
                                                .ghost()
                                                .label("↑")
                                                .on_click(up),
                                        )
                                        .child(
                                            Button::new(format!("widget-down-{index}"))
                                                .ghost()
                                                .label("↓")
                                                .on_click(down),
                                        )
                                        .child(
                                            Button::new(format!("widget-open-{index}"))
                                                .primary()
                                                .label("Aç")
                                                .on_click(open),
                                        )
                                        .child(
                                            Button::new(format!("widget-remove-{index}"))
                                                .ghost()
                                                .label("Kaldır")
                                                .on_click(remove),
                                        ),
                                )
                                .enter_motion(format!("home-widget-{widget:?}"))
                        });
                content = content.child(div().flex().flex_wrap().gap_4().children(widgets));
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
                        .rounded(px(10.))
                        .bg(cx.theme().muted)
                        .child(
                            Button::new(format!("task-toggle-{index}"))
                                .ghost()
                                .label(format!("{}  {title}", if done { "✓" } else { "○" }))
                                .on_click(toggle),
                        )
                        .child(
                            Button::new(format!("task-remove-{index}"))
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
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_3()
                                .child(
                                    Input::new(&self.task_input)
                                        .id("new-task")
                                        .aria_label("Yeni görev"),
                                )
                                .child(Button::new("add-task").primary().label("Ekle").on_click(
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
                        .rounded(px(10.))
                        .bg(cx.theme().muted)
                        .child(div().flex_1().child(note))
                        .child(
                            Button::new(format!("note-remove-{index}"))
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
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_3()
                                .child(
                                    Input::new(&self.note_input)
                                        .id("new-note")
                                        .aria_label("Yeni not"),
                                )
                                .child(Button::new("add-note").primary().label("Kaydet").on_click(
                                    cx.listener(|this, _, window, cx| {
                                        let note = this.note_input.read(cx).value().to_string();
                                        this.add_note(note, window, cx);
                                    }),
                                )),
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
                        .rounded(px(10.))
                        .bg(cx.theme().muted)
                        .child(
                            div()
                                .flex()
                                .gap_4()
                                .child(div().font_semibold().child(time))
                                .child(title),
                        )
                        .child(
                            Button::new(format!("agenda-remove-{index}"))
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
                        .child(
                            div()
                                .flex()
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
                                        .aria_label("Etkinlik"),
                                )
                                .child(Button::new("add-agenda").primary().label("Ekle").on_click(
                                    cx.listener(|this, _, window, cx| {
                                        let time =
                                            this.agenda_time_input.read(cx).value().to_string();
                                        let title = this.agenda_input.read(cx).value().to_string();
                                        this.add_agenda_item(time, title, window, cx);
                                    }),
                                )),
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
                        .items_start()
                        .gap_4()
                        .p_6()
                        .rounded(px(14.))
                        .border_1()
                        .border_color(cx.theme().border)
                        .child(div().text_size(px(52.)).font_semibold().child(time))
                        .child(
                            div()
                                .text_color(cx.theme().muted_foreground)
                                .child("25 dakikalık odak oturumu"),
                        )
                        .child(
                            div()
                                .flex()
                                .gap_2()
                                .child(
                                    Button::new("focus-toggle")
                                        .primary()
                                        .label(start_label)
                                        .on_click(
                                            cx.listener(|this, _, _, cx| this.toggle_focus(cx)),
                                        ),
                                )
                                .child(
                                    Button::new("focus-reset")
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
            Page::Settings => {
                let schemes = ColorScheme::ALL.into_iter().map(|scheme| {
                    let selected = self.data.color_scheme == scheme;
                    let border = if selected {
                        cx.theme().primary
                    } else {
                        cx.theme().border
                    };
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .w(px(250.))
                        .max_w_full()
                        .p_3()
                        .rounded(px(10.))
                        .border_1()
                        .border_color(border)
                        .bg(cx.theme().muted)
                        .child(
                            div()
                                .size(px(20.))
                                .rounded(px(6.))
                                .bg(rgb(theme_preview_color(scheme))),
                        )
                        .child(div().flex_1().child(scheme.title()))
                        .child(
                            Button::new(format!("scheme-{scheme:?}"))
                                .secondary()
                                .label(if selected { "Etkin" } else { "Seç" })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.set_color_scheme(scheme, cx)
                                })),
                        )
                });
                let widgets = HomeWidget::ALL.into_iter().map(|widget| {
                    let enabled = self.data.widgets.contains(&widget);
                    let label = if enabled {
                        format!("✓  {}", widget.title())
                    } else {
                        format!("＋  {}", widget.title())
                    };
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_4()
                        .p_3()
                        .rounded(px(10.))
                        .bg(cx.theme().muted)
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
                        )
                        .child(
                            Button::new(format!("setting-widget-{widget:?}"))
                                .secondary()
                                .label(label)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.toggle_widget(widget, cx)
                                })),
                        )
                        .enter_motion(format!("settings-widget-{widget:?}"))
                });
                content = content
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_4()
                            .p_5()
                            .rounded(px(14.))
                            .border_1()
                            .border_color(cx.theme().border)
                            .child(div().text_size(px(16.)).font_semibold().child("Renk şeması"))
                            .child(
                                div()
                                    .text_color(cx.theme().muted_foreground)
                                    .child("Varsayılan, Catppuccin, Dracula veya Nord paletini seç. Tema düğmesi seçili paletin açık/koyu sürümünü değiştirir."),
                            )
                            .child(div().flex().flex_wrap().gap_2().children(schemes)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_4()
                            .p_5()
                            .rounded(px(14.))
                            .border_1()
                            .border_color(cx.theme().border)
                            .child(div().text_size(px(16.)).font_semibold().child("Ana sayfa widget’ları"))
                            .child(div().text_color(cx.theme().muted_foreground).child("Widget eklemek veya kaldırmak için seç. Ana sayfada oklarla sıralarını değiştirebilirsin."))
                            .child(div().flex().flex_wrap().gap_2().children(widgets)),
                    );
            }
        }

        content.enter_motion(format!("page-content-{:?}", self.page))
    }
}

impl Render for Dashboard {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
                            .size(px(34.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(10.))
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
                                        .child("Dashboard"),
                                ),
                        )
                    }),
            )
            .child(div().h(px(14.)))
            .children(Page::ALL.into_iter().map(|page| {
                let selected = self.page == page;
                let primary = cx.theme().primary;
                let primary_foreground = cx.theme().primary_foreground;
                let muted = cx.theme().muted;
                let foreground = cx.theme().foreground;

                div()
                    .id(format!("nav-{page:?}"))
                    .flex()
                    .items_center()
                    .justify_start()
                    .when(self.sidebar_collapsed, |this| this.justify_center())
                    .gap_3()
                    .w_full()
                    .px_3()
                    .py_2()
                    .rounded(px(8.))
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
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.page = page;
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(20.))
                            .child(page.icon()),
                    )
                    .when(!self.sidebar_collapsed, |this| {
                        this.child(div().text_size(px(14.)).child(page.title()))
                    })
                    .enter_motion(format!(
                        "nav-{page:?}-{selected}-{}",
                        self.sidebar_collapsed
                    ))
            }));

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
                                        Button::new("toggle-sidebar")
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
                                Button::new("toggle-theme")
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
            window_bounds: Some(WindowBounds::centered(
                display_id,
                size(px(1100.), px(720.)),
                cx,
            )),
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
