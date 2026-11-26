//! Every component in every state, on one page. Run `app_desktop --gallery` and snapshot
//! it (`tools/snap.py gallery`) after changing a component: one picture reviews them all.
use gpui_kit::component::input::InputState;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::*;

use crate::IconName;
use crate::components::*;

pub struct Gallery {
    idle: Entity<InputState>,
    focused: Entity<InputState>,
    error: Entity<InputState>,
}

impl Gallery {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = |text: &str, window: &mut Window, cx: &mut Context<Self>| {
            let text = text.to_string();
            cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder("Thêm việc cần làm…")
                    .default_value(text)
            })
        };
        Self {
            idle: field("", window, cx),
            focused: field("Mua sữa", window, cx),
            error: field("", window, cx),
        }
    }
}

fn section(title: &'static str, body: impl IntoElement) -> impl IntoElement {
    v_flex().gap_3().child(Label::overline(title)).child(body)
}

fn row(id: u64, title: &'static str) -> ListRow {
    ListRow::new(id, title).checkbox(Checkbox::new(id, false))
}

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let star = |id: u64| {
            IconButton::new(("g-star", id), Glyph::new(IconName::Star)).tooltip("Gắn sao")
        };
        let starred =
            |id: u64| IconButton::new(("g-starred", id), Glyph::star_filled()).tooltip("Bỏ sao");
        let trash =
            |id: u64| IconButton::new(("g-trash", id), Glyph::new(IconName::Trash)).tooltip("Xoá");

        Page::new()
            .sidebar(
                Sidebar::new(Brand::new("Việc", "cần làm"))
                    .label("Danh sách")
                    .items([
                        NavItem::new("g-nav-1", IconName::Inbox, "Đang chọn").count(5).selected(true),
                        NavItem::new("g-nav-2", IconName::Circle, "Bình thường").count(3),
                        NavItem::new("g-nav-3", IconName::Star, "Không đếm"),
                    ])
                    .footer("Sidebar · NavItem"),
            )
            .child(PageHeader::new("Gallery", "Thành phần", "Mọi trạng thái trên một trang").aside(Progress::new("Tiến độ", 0.6)))
            .child(section(
                "Label",
                v_flex()
                    .gap_2()
                    .child(Label::display("Display 40"))
                    .child(Label::brand("Brand 22"))
                    .child(Label::title("Title 17"))
                    .child(Label::body("Body 16 — chữ chính"))
                    .child(Label::secondary("Secondary 15 — thông tin phụ"))
                    .child(Label::caption("Caption 13"))
                    .child(Label::body("Tertiary — chỉ placeholder").tone(Tone::Tertiary))
                    .child(Label::body("Accent — chữ lỗi").tone(Tone::Accent))
                    .child(Label::body("Đã xong").tone(Tone::Secondary).strike(true)),
            ))
            .child(section(
                "Button · IconButton · Checkbox",
                h_flex()
                    .gap_3()
                    .child(Button::primary("g-b1", "Thêm"))
                    .child(Button::primary("g-b2", "Thêm").disabled(true))
                    .child(Button::quiet("g-b3", "Xoá việc đã xong"))
                    .child(star(1))
                    .child(starred(1))
                    .child(trash(1))
                    .child(Checkbox::new(901, false))
                    .child(Checkbox::new(902, true)),
            ))
            .child(section(
                "ComposerField: idle · focused · error",
                v_flex()
                    .gap_3()
                    .child(ComposerField::new(&self.idle).trailing(Button::primary("g-f1", "Thêm").disabled(true)))
                    .child(ComposerField::new(&self.focused).state(FieldState::Focused).trailing(Button::primary("g-f2", "Thêm")))
                    .child(
                        ComposerField::new(&self.error)
                            .error(Some("Tên việc không được để trống".into()))
                            .trailing(Button::primary("g-f3", "Thêm").disabled(true)),
                    ),
            ))
            .child(section(
                "Card · ListRow · SectionHeader · ListFooter",
                Card::new()
                    .child(row(1, "Bình thường"))
                    .child(row(2, "Hover / chọn bằng bàn phím").selected(true).divider(true).actions(Some(star(2)), Some(trash(2))))
                    .child(row(3, "Quan trọng").divider(true).actions(Some(starred(3)), None))
                    .child(row(4, "Tiêu đề rất dài sẽ bị cắt bằng dấu ba chấm khi vượt quá chiều rộng của thẻ danh sách").divider(true))
                    .child(SectionHeader::new("g-sec", "ĐÃ XONG · 1").divider(true))
                    .child(ListRow::new(5, "Việc đã xong").checkbox(Checkbox::new(5, true)).done(true, None))
                    .child(SectionHeader::new("g-sec2", "THU GỌN · 3").open(false).divider(true))
                    .child(ListFooter::new("3 việc còn lại").action(Some(Button::quiet("g-ft", "Xoá việc đã xong")))),
            ))
            .child(section(
                "Card focused · EmptyState",
                Card::new().focused(true).child(EmptyState::new(IconName::Inbox, "Chưa có việc nào", "Thêm việc đầu tiên ở ô phía trên")),
            ))
            .child(section("Progress (full width)", Progress::new("Tiến độ", 0.25).full_width(true)))
            .child(section(
                "Toast: có hành động · chỉ thông báo",
                v_flex()
                    .gap_3()
                    .items_start()
                    .child(Toast::new(1, "Đã xoá “Mua sữa”").action("Hoàn tác", "Ctrl Z", |_, _, _| {}))
                    .child(Toast::new(2, "Đã lưu")),
            ))
    }
}
