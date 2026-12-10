use gpui_kit::base::StyledExt;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{
    ActiveTheme as _, Theme, ThemeMode,
    button::{Button, ButtonVariants as _},
};
use gpui_kit::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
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

struct Dashboard {
    page: Page,
}

impl Dashboard {
    fn new() -> Self {
        Self {
            page: Page::Dashboard,
        }
    }

    fn card(&self, title: &'static str, subtitle: &'static str, cx: &Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap_2()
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
                    .child(subtitle),
            )
    }

    fn page_content(&self, cx: &Context<Self>) -> Div {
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
                content = content.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_4()
                        .child(self.card("Görevler", "Bugünkü işlerini buradan takip et.", cx))
                        .child(self.card("Hızlı not", "Aklına gelenleri hemen kaydet.", cx))
                        .child(self.card("Ajanda", "Günün planını gözden geçir.", cx))
                        .child(self.card("Odak oturumu", "Kısa bir mola ver, sonra devam et.", cx))
                        .child(self.card(
                            "Sistem durumu",
                            "Temel sistem bilgileri burada yer alacak.",
                            cx,
                        )),
                );
            }
            Page::Tasks => {
                content = content.child(self.card(
                    "Görev listesi",
                    "Görev ekleme, tamamlama ve saklama prototipin sonraki adımında etkinleştirilecek.",
                    cx,
                ));
            }
            Page::Notes => {
                content = content.child(self.card(
                    "Not defteri",
                    "Hızlı not oluşturma ve düzenleme prototipin sonraki adımında etkinleştirilecek.",
                    cx,
                ));
            }
            Page::Agenda => {
                content = content.child(self.card(
                    "Bugünün planı",
                    "Ajanda kayıtları ve zaman blokları prototipin sonraki adımında eklenecek.",
                    cx,
                ));
            }
            Page::Focus => {
                content = content.child(self.card(
                    "Odak sayacı",
                    "Odak oturumu kontrolleri ve sayaç prototipin sonraki adımında eklenecek.",
                    cx,
                ));
            }
            Page::System => {
                content = content.child(self.card(
                    "Sistem özeti",
                    "Gerçek sistem ölçümleri doğrulanmadan örnek değer gösterilmeyecek.",
                    cx,
                ));
            }
            Page::Settings => {
                content = content.child(self.card(
                    "Kişiselleştirme",
                    "Tema, ana sayfa widget'ları ve görünüm ayarları burada toplanacak.",
                    cx,
                ));
            }
        }

        content
    }
}

impl Render for Dashboard {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sidebar = div()
            .flex()
            .flex_col()
            .gap_1()
            .w(px(232.))
            .h_full()
            .p_4()
            .border_r_1()
            .border_color(cx.theme().border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .px_3()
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
                    .child(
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
                    ),
            )
            .child(div().h(px(14.)))
            .children(Page::ALL.into_iter().map(|page| {
                let selected = self.page == page;
                let button = Button::new(format!("nav-{:?}", page))
                    .label(format!("{}   {}", page.icon(), page.title()))
                    .w_full()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.page = page;
                        cx.notify();
                    }));

                if selected {
                    button.primary().into_any_element()
                } else {
                    button.ghost().into_any_element()
                }
            }));

        let page_content = self.page_content(cx);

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
                    .h_full()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .px_8()
                            .py_5()
                            .border_b_1()
                            .border_color(cx.theme().border)
                            .child(
                                div()
                                    .text_size(px(14.))
                                    .text_color(cx.theme().muted_foreground)
                                    .child("Kişisel çalışma alanın"),
                            )
                            .child(
                                Button::new("toggle-theme")
                                    .secondary()
                                    .label("◐  Tema")
                                    .on_click(cx.listener(|_this, _, _, cx| {
                                        let next = if Theme::global(cx).mode.is_dark() {
                                            ThemeMode::Light
                                        } else {
                                            ThemeMode::Dark
                                        };
                                        Theme::change(next, None, cx);
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .overflow_y_scrollbar()
                            .p_8()
                            .child(page_content),
                    ),
            )
    }
}

fn main() {
    application().with_assets(assets::Assets).run(|cx| {
        init(cx);
        Theme::change(ThemeMode::Dark, None, cx);

        open_window(WindowOptions::default(), cx, |_, cx| {
            cx.new(|_| Dashboard::new())
        })
        .detach_and_log_err(cx);
    });
}
