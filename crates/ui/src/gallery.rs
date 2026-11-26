//! Every component in every state, on one page: `app_desktop --gallery [--theme dark]`,
//! snapshot with `tools/snap.py gallery`. Change a component → look here first.
use gpui_kit::component::input::InputState;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::*;

use crate::IconName;
use crate::components::*;

pub struct Gallery {
    /// The app's name, for the wordmark (the design system does not know the app).
    brand: SharedString,
    idle: Entity<InputState>,
    focused: Entity<InputState>,
    error: Entity<InputState>,
    editing: Entity<InputState>,
    query: Entity<InputState>,
    _appearance: Subscription,
}

impl Gallery {
    pub fn new(
        brand: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let field = |text: &str, placeholder: &str, window: &mut Window, cx: &mut Context<Self>| {
            let (text, placeholder) = (text.to_string(), placeholder.to_string());
            cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder(placeholder)
                    .default_value(text)
            })
        };
        Self {
            brand: brand.into(),
            idle: field("", "Thêm việc mới…", window, cx),
            focused: field("Mua sữa", "", window, cx),
            error: field("", "Thêm việc mới…", window, cx),
            editing: field("Đang sửa tên việc", "", window, cx),
            query: field("", "Tìm lệnh…", window, cx),
            _appearance: crate::attach_window(window, cx),
        }
    }
}

fn section(title: &'static str, body: impl IntoElement) -> impl IntoElement {
    v_flex()
        .gap(px(crate::layout::STACK))
        .child(Label::caption_strong(title))
        .child(body)
}

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let star =
            |id: u64| IconButton::new(("g-star", id), Icon::new(IconName::Star)).tooltip("Gắn sao");
        let starred =
            |id: u64| IconButton::new(("g-starred", id), Icon::star_filled()).tooltip("Bỏ sao");
        let trash =
            |id: u64| IconButton::new(("g-trash", id), Icon::new(IconName::Trash)).tooltip("Xoá");
        let row = |id: u64, title: &'static str| {
            ListRow::new(id, title).checkbox(Checkbox::new(id, false))
        };

        AppShell::new()
            .sidebar(
                Sidebar::new(AppBrand::new(self.brand.clone()))
                    .search(Button::ghost("g-search", "Tìm việc hoặc lệnh").icon(IconName::Search).kbd("Ctrl K").full_width(true))
                    .label("Danh sách")
                    .items([
                        NavItem::new("g-nav-1", IconName::Inbox, "Đang chọn").count(5).selected(true),
                        NavItem::new("g-nav-2", IconName::Circle, "Thường").count(3),
                        NavItem::new("g-nav-3", IconName::Star, "Không đếm"),
                    ])
                    .footer(
                        h_flex()
                            .justify_between()
                            .child(IconButton::new("g-theme", Icon::new(IconName::SunMoon)).tooltip("Giao diện"))
                            .child(Label::caption("v0.1.0").tone(Tone::Tertiary)),
                    ),
            )
            .header(PageHeader::new("Thành phần", "Mọi trạng thái trên một trang").meta(Some(ProgressRing::new(0.6))))
            .child(section(
                "Label",
                v_flex()
                    .gap(px(4.))
                    .child(Label::display("Display 28"))
                    .child(Label::headline("Headline 17"))
                    .child(Label::body("Body 15 — tên việc"))
                    .child(Label::callout("Callout 14 — giao diện"))
                    .child(Label::callout_strong("Callout strong 14"))
                    .child(Label::caption("Caption 12 — số đếm"))
                    .child(Label::caption_strong("Caption strong 12 — nhãn nhóm"))
                    .child(Label::callout("Tertiary — gợi ý").tone(Tone::Tertiary))
                    .child(Label::callout("Danger — lỗi").tone(Tone::Danger)),
            ))
            .child(section(
                "Button · IconButton · Kbd · Checkbox · BrandMark · ProgressRing · Segmented",
                v_flex()
                    .gap(px(12.))
                    .child(
                        h_flex()
                            .gap(px(8.))
                            .child(Button::primary("g-b1", "Thêm việc").icon(IconName::Plus).kbd("Ctrl N"))
                            .child(Button::primary("g-b2", "Thêm việc").disabled(true))
                            .child(Button::new("g-b3", "Phụ"))
                            .child(Button::ghost("g-b4", "Xoá hết").size(ButtonSize::Sm))
                            .child(Button::new("g-b5", "Xoá").variant(ButtonVariant::Danger).icon(IconName::Trash)),
                    )
                    .child(
                        h_flex()
                            .gap(px(8.))
                            .child(star(1))
                            .child(starred(1))
                            .child(trash(1))
                            .child(IconButton::new("g-send", Icon::new(IconName::ArrowUp)).filled())
                            .child(Kbd::new("Ctrl K"))
                            .child(SearchField::new("g-searchfield", "Tìm việc hoặc lệnh").kbd("Ctrl K"))
                            .child(Checkbox::new(901, false))
                            .child(Checkbox::new(902, true))
                            .child(BrandMark::new(20.))
                            .child(BrandMark::new(32.))
                            .child(ProgressRing::new(0.))
                            .child(ProgressRing::new(0.33))
                            .child(ProgressRing::new(0.75))
                            .child(ProgressRing::new(1.))
                            .child(
                                Segmented::new("g-seg")
                                    .option(IconName::Monitor, "Theo hệ thống", false, |_, _, _| {})
                                    .option(IconName::Sun, "Sáng", true, |_, _, _| {})
                                    .option(IconName::Moon, "Tối", false, |_, _, _| {}),
                            ),
                    ),
            ))
            .child(section(
                "Icon (bộ xong: một cỡ, một độ dày nét)",
                h_flex().flex_wrap().gap(px(12.)).children(IconName::ALL.iter().map(|n| Icon::new(*n).tone(Tone::Primary))),
            ))
            .child(section(
                "Chip",
                h_flex()
                    .gap(px(4.))
                    .child(Chip::new("g-chip-1", IconName::Inbox, "Tất cả").count(4).selected(true))
                    .child(Chip::new("g-chip-2", IconName::Circle, "Đang làm").count(3))
                    .child(Chip::new("g-chip-3", IconName::Star, "Quan trọng").count(1))
                    .child(Chip::new("g-chip-4", IconName::CircleCheck, "Đã xong")),
            ))
            .child(section(
                "TextField: filled idle · focused · error · boxed",
                v_flex()
                    .gap(px(16.))
                    .child(TextField::filled(&self.idle).leading(Icon::new(IconName::Plus)))
                    .child(
                        TextField::filled(&self.focused)
                            .leading(Icon::new(IconName::Plus))
                            .state(FieldState::Focused)
                            .trailing(IconButton::new("g-f2", Icon::new(IconName::ArrowUp)).filled()),
                    )
                    .child(
                        TextField::filled(&self.error)
                            .leading(Icon::new(IconName::Plus))
                            .error(Some("Hãy nhập nội dung công việc.".into())),
                    )
                    .child(TextField::boxed(&self.idle).leading(Icon::new(IconName::Search))),
            ))
            .child(section(
                "ListRow · GroupHeader",
                v_flex()
                    .child(row(1, "Bình thường"))
                    .child(row(2, "Đang chọn — hiện hành động").selected(true).action(Some(star(2))).action(Some(trash(2))))
                    .child(row(3, "Quan trọng").action(Some(starred(3))))
                    .child(row(4, "").editor(Some(TextField::inline(&self.editing))))
                    .child(row(5, "Tiêu đề rất dài sẽ bị cắt bằng dấu ba chấm khi vượt quá chiều rộng của cột danh sách công việc"))
                    .child(div().h(px(8.)))
                    .child(GroupHeader::new("g-group", "Đã xong", 1).action(Some(Button::ghost("g-clear", "Xoá hết").size(ButtonSize::Sm))))
                    .child(ListRow::new(6, "Việc đã xong").checkbox(Checkbox::new(6, true)).done(true, None))
                    .child(GroupHeader::new("g-group2", "Thu gọn", 3).open(false)),
            ))
            .child(section(
                "EmptyState · celebrate",
                h_flex()
                    .child(div().flex_1().child(EmptyState::new(IconName::Sparkles, "Bắt đầu từ một việc nhỏ", "Gõ vào ô phía trên rồi nhấn Enter.")))
                    .child(div().flex_1().child(EmptyState::new(IconName::Inbox, "Xong hết rồi", "Nghỉ tay chút đi.").celebrate(true))),
            ))
            .child(section(
                "Toast",
                v_flex()
                    .gap(px(12.))
                    .items_start()
                    .child(Toast::new(1, "Đã xoá “Mua sữa”").icon(IconName::Trash).action("Hoàn tác", "Ctrl Z", |_, _, _| {}))
                    .child(Toast::new(2, "Đã chuyển sang giao diện tối").icon(IconName::Moon)),
            ))
            .child(section(
                "CommandPalette",
                CommandPalette::new(&self.query).items([
                    PaletteItem::new("Danh sách", IconName::Inbox, "Mở “Tất cả”").keys(Some("Ctrl 1")).selected(true),
                    PaletteItem::new("Danh sách", IconName::Star, "Mở “Quan trọng”").keys(Some("Ctrl 3")),
                    PaletteItem::new("Việc", IconName::Pencil, "Sửa tên việc").keys(Some("Enter")),
                    PaletteItem::new("Giao diện", IconName::Moon, "Giao diện tối").keys(None::<&str>),
                ]),
            ))
    }
}
