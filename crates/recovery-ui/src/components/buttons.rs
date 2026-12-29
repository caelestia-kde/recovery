use iced::widget::{Column, Row, button, text};
use iced::{Alignment, Border, Color, Element, Length, Padding};

use crate::components::icons::{IconKind, icon};
use crate::components::motion::lerp_color;
use crate::components::rows::connected_slot_radius;
use crate::components::sidebar::ROW_HORIZONTAL_PADDING;
use crate::theme::UiTheme;

pub struct NavItemRow {
    pub kind: IconKind,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub active_t: f32,
    pub first: bool,
    pub last: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    Tonal,
    Text,
    Danger,
}

pub fn text_button<'a, M: Clone + 'a>(
    theme: &UiTheme,
    variant: ButtonVariant,
    label: &'a str,
    on_press: Option<M>,
) -> Element<'a, M> {
    pill_button_inner(theme, variant, None, label, on_press)
}

pub fn icon_text_button<'a, M: Clone + 'a>(
    theme: &UiTheme,
    variant: ButtonVariant,
    kind: IconKind,
    label: &'a str,
    on_press: Option<M>,
) -> Element<'a, M> {
    pill_button_inner(theme, variant, Some(kind), label, on_press)
}

fn pill_button_inner<'a, M: Clone + 'a>(
    theme: &UiTheme,
    variant: ButtonVariant,
    kind: Option<IconKind>,
    label: &'a str,
    on_press: Option<M>,
) -> Element<'a, M> {
    let (bg, fg) = match variant {
        ButtonVariant::Primary => (Some(theme.primary()), theme.on_primary()),
        ButtonVariant::Tonal => (
            Some(theme.secondary_container()),
            theme.on_secondary_container(),
        ),
        ButtonVariant::Text => (None, theme.primary()),
        ButtonVariant::Danger => (Some(theme.error_container()), theme.on_error_container()),
    };
    let text_el = text(label)
        .font(theme.sans_font())
        .size(theme.small_size_px())
        .color(fg);
    let content: Element<'a, M> = if let Some(icon_kind) = kind {
        Row::new()
            .spacing(8)
            .align_y(Alignment::Center)
            .push(icon(icon_kind, 15.0, fg))
            .push(text_el)
            .into()
    } else {
        text_el.into()
    };
    let is_text = matches!(variant, ButtonVariant::Text);
    let motion = theme.motion();
    let mut btn = button(content)
        .padding(Padding::from([10.0, 18.0]))
        .style(move |_, status| {
            let pressed = matches!(status, button::Status::Pressed);
            let hover = matches!(status, button::Status::Hovered | button::Status::Pressed);
            let eff_bg = match (bg, hover, pressed) {
                (Some(base), true, true) => Some(lerp_color(base, fg, motion.press_tint)),
                (Some(base), true, false) => Some(lerp_color(base, fg, motion.hover_tint)),
                (Some(base), false, _) => Some(base),
                (None, true, true) => Some(Color {
                    a: motion.press_tint,
                    ..fg
                }),
                (None, true, false) => Some(Color {
                    a: motion.hover_tint,
                    ..fg
                }),
                (None, false, _) => None,
            };
            let radius = if !is_text && pressed {
                motion.pressed_radius
            } else {
                motion.full_radius
            };
            button::Style {
                background: eff_bg.map(Into::into),
                text_color: fg,
                border: Border {
                    radius: radius.into(),
                    ..Default::default()
                },
                ..Default::default()
            }
        });
    if let Some(msg) = on_press {
        btn = btn.on_press(msg);
    }
    btn.into()
}

pub fn filter_chip<'a, M: Clone + 'a>(
    theme: &UiTheme,
    label: String,
    active: bool,
    accent: Color,
    on_press: M,
) -> Element<'a, M> {
    let bg = if active {
        Color { a: 0.20, ..accent }
    } else {
        theme.surface_container()
    };
    let fg = if active {
        accent
    } else {
        theme.on_surface_variant()
    };
    let border_color = if active {
        accent
    } else {
        Color {
            a: 0.35,
            ..theme.outline_variant()
        }
    };
    button(
        text(label)
            .font(theme.sans_font())
            .size(theme.small_size_px())
            .color(fg),
    )
    .padding(Padding::from([8.0, 16.0]))
    .on_press(on_press)
    .style(move |_, status| {
        let hover = matches!(status, button::Status::Hovered | button::Status::Pressed);
        let eff_bg = if hover {
            Color { a: 0.26, ..accent }
        } else {
            bg
        };
        button::Style {
            background: Some(eff_bg.into()),
            text_color: fg,
            border: Border {
                color: border_color,
                width: 1.0,
                radius: 999.0.into(),
            },
            ..Default::default()
        }
    })
    .into()
}

pub fn nexus_nav_item<'a, M: Clone + 'a>(
    theme: &UiTheme,
    item: NavItemRow,
    on_press: M,
) -> Element<'a, M> {
    let NavItemRow {
        kind,
        title,
        subtitle,
        active_t,
        first,
        last,
    } = item;
    let k = active_t.clamp(0.0, 1.0);
    let bg = lerp_color(
        theme.surface_container_high(),
        theme.secondary_container(),
        k,
    );
    let hover_bg = lerp_color(
        theme.surface_container_highest(),
        theme.secondary_container(),
        k,
    );
    let fg = lerp_color(
        theme.on_surface_variant(),
        theme.on_secondary_container(),
        k,
    );
    let title_fg = lerp_color(theme.on_surface(), theme.on_secondary_container(), k);
    let sub_fg = lerp_color(
        theme.on_surface_variant(),
        Color {
            a: 0.85,
            ..theme.on_secondary_container()
        },
        k,
    );

    let radius = connected_slot_radius(first, last);

    let labels = Column::new()
        .spacing(0)
        .width(Length::Fill)
        .push(
            text(title)
                .font(theme.sans_font())
                .size(theme.body_size_px() * 0.96)
                .color(title_fg),
        )
        .push(
            text(subtitle)
                .font(theme.sans_font())
                .size(theme.small_size_px() * 0.92)
                .color(sub_fg),
        );

    let content = Row::new()
        .spacing(12)
        .align_y(Alignment::Center)
        .push(icon(kind, 18.0, fg))
        .push(labels)
        .push(icon(IconKind::ChevronRight, 14.0, sub_fg));

    button(content)
        .width(Length::Fill)
        .padding(Padding::from([12.0, ROW_HORIZONTAL_PADDING]))
        .on_press(on_press)
        .style(move |_, status| {
            let hover = matches!(status, button::Status::Hovered | button::Status::Pressed);
            let eff_bg = if hover { hover_bg } else { bg };
            button::Style {
                background: Some(eff_bg.into()),
                text_color: title_fg,
                border: Border {
                    radius,
                    ..Default::default()
                },
                ..Default::default()
            }
        })
        .into()
}
