use crate::system::DESKTOP;
use crate::ui::text;
use crate::ui::tokens::{number, size};

pub const BAR_HEIGHT: f64 = if DESKTOP { size::TABS_HEIGHT } else { size::TABS_L_HEIGHT };
pub const RAIL_WIDTH: f64 = if DESKTOP { size::SIDEBAR_RAIL_WIDTH } else { size::SIDEBAR_RAIL_L_WIDTH };

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ControlSize {
    L,
    M,
    S,
    Xs,
}

impl ControlSize {
    pub const fn fit(self) -> Self {
        self.touch(ControlSize::L)
    }

    pub const fn touch(self, mobile: ControlSize) -> Self {
        if DESKTOP { self } else { mobile }
    }

    /// Minimum interaction box: keeps `desktop` on desktop, and promotes it
    /// to at least the touch control height on mobile.
    pub fn touch_target(self, desktop: f64) -> f64 {
        if DESKTOP { desktop } else { desktop.max(self.fit().height()) }
    }

    fn line_token(self) -> f64 {
        match self {
            ControlSize::L => size::BUTTON_L_LINE_HEIGHT,
            ControlSize::M => size::BUTTON_LINE_HEIGHT,
            ControlSize::S => size::BUTTON_S_LINE_HEIGHT,
            ControlSize::Xs => size::BUTTON_XS_LINE_HEIGHT,
        }
    }

    fn height_token(self) -> f64 {
        match self {
            ControlSize::L => size::BUTTON_L_HEIGHT,
            ControlSize::M => size::BUTTON_HEIGHT,
            ControlSize::S => size::BUTTON_S_HEIGHT,
            ControlSize::Xs => size::BUTTON_XS_HEIGHT,
        }
    }

    pub fn height(self) -> f64 {
        let token = self.height_token();
        token.max(self.text().line_height + (token - self.line_token()))
    }

    pub fn padding(self) -> f64 {
        match self {
            ControlSize::L => size::BUTTON_L_PADDING_X,
            ControlSize::M => size::BUTTON_PADDING_X,
            ControlSize::S => size::BUTTON_S_PADDING_X,
            ControlSize::Xs => size::BUTTON_XS_PADDING_X,
        }
    }

    pub fn radius(self) -> f64 {
        match self {
            ControlSize::L => size::BUTTON_L_RADIUS,
            ControlSize::M => size::BUTTON_RADIUS,
            ControlSize::S => size::BUTTON_S_RADIUS,
            ControlSize::Xs => size::BUTTON_XS_RADIUS,
        }
    }

    pub fn icon(self) -> f64 {
        if self == ControlSize::L { size::BUTTON_L_ICON_SIZE } else { size::BUTTON_ICON_SIZE }
    }

    pub fn text(self) -> text::Style {
        text::Style::ui(self.line_token())
    }

    pub fn chrome(self, icons: usize) -> f64 {
        (self.padding() + size::BUTTON_LABEL_PADDING_X) * 2.0 + icons as f64 * self.icon()
    }

    pub fn glyph(self, mode: bool) -> (f64, f64) {
        if mode || matches!(self, ControlSize::L | ControlSize::M) {
            (self.icon(), number::BUTTON_ICON_STROKE)
        } else {
            (size::ICON_BUTTON_ICON_SIZE, number::ICON_BUTTON_ICON_STROKE)
        }
    }

    pub fn field_padding(self) -> (f64, f64) {
        match self {
            ControlSize::L => (size::INPUT_L_PADDING_X, size::INPUT_L_PADDING_Y),
            ControlSize::M | ControlSize::S => (size::INPUT_PADDING_X, size::INPUT_PADDING_Y),
            ControlSize::Xs => (size::INPUT_XS_PADDING_X, size::INPUT_XS_PADDING_Y),
        }
    }

    pub fn field_content(self) -> f64 {
        text::control_line_height(if self == ControlSize::L { size::INPUT_L_CONTENT_HEIGHT } else { size::INPUT_CONTENT_HEIGHT })
    }

    pub fn field_icon(self) -> f64 {
        if self == ControlSize::L { size::INPUT_L_ICON_SIZE } else { size::INPUT_ICON_SIZE }
    }
}

#[cfg(test)]
mod tests {
    use super::ControlSize::{L, M, S, Xs};
    use super::*;

    #[test]
    fn size_l_follows_the_mobile_layout() {
        assert_eq!((L.height(), L.padding(), L.icon(), L.text().line_height), (40.0, 8.0, 24.0, 24.0), "кнопка с текстом");
        assert_eq!((L.glyph(false).0, M.glyph(false).0), (24.0, 20.0), "иконка в кнопке-иконке L и M");
        let (x, y) = L.field_padding();
        assert_eq!((x, y * 2.0 + L.field_content(), L.field_icon()), (8.0, 40.0, 24.0), "поле и список");
    }

    #[test]
    fn the_desktop_keeps_its_sizes() {
        assert_eq!([L, M, S, Xs].map(ControlSize::fit), [L, M, S, Xs]);
        assert_eq!([M, S, Xs].map(ControlSize::height), [36.0, 32.0, 24.0]);
        assert_eq!((S.glyph(false), S.glyph(true).0, M.field_content()), ((16.0, 1.6), 20.0, 20.0));
        assert_eq!([M, Xs].map(|s| s.field_padding().1 * 2.0 + s.field_content()), [32.0, 28.0]);
        assert_eq!((BAR_HEIGHT, RAIL_WIDTH), (40.0, 40.0));
        assert_eq!(Xs.touch_target(28.0), 28.0, "desktop keeps its explicit touch-target size");
        assert_eq!(
            (
                (size::ICON_XS_SIZE, number::ICON_XS_STROKE),
                (size::ICON_S_SIZE, number::ICON_S_STROKE),
                (size::ICON_M_SIZE, number::ICON_M_STROKE),
                (size::ICON_M_SIZE, number::ICON_M_STRONG_STROKE),
                (size::ICON_L_SIZE, number::ICON_L_STROKE),
                (size::ICON_XL_SIZE, number::ICON_XL_STROKE),
                (number::FIELD_ICON_STROKE, number::EMPTY_STATE_ICON_STROKE),
            ),
            (
                (12.0, 1.2),
                (16.0, 1.6),
                (20.0, 1.2),
                (20.0, 1.6),
                (24.0, 2.0),
                (48.0, 1.4),
                (1.4, 1.4),
            )
        );
        assert_eq!(
            (
                (size::TAB_ICON_SIZE, number::TAB_ICON_STROKE),
                (size::WINDOW_ICON_SIZE, number::WINDOW_ICON_STROKE),
                (size::READER_PAGE_ICON_SIZE, number::READER_PAGE_ICON_STROKE),
                (size::GRAPH_NOTICE_ICON_SIZE, number::GRAPH_NOTICE_ICON_STROKE),
                (size::DICTATION_ICON_SIZE, number::DICTATION_ICON_STROKE),
                (size::CHIP_HEIGHT, size::CHIP_PADDING_X, size::CHIP_ICON_SIZE, number::CHIP_ICON_STROKE),
            ),
            (
                (16.0, 1.6),
                (12.0, 1.2),
                (24.0, 2.0),
                (24.0, 2.0),
                (16.0, 2.0),
                (24.0, 8.0, 16.0, 1.6),
            )
        );
    }
}
