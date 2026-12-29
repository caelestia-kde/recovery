use iced::Color;
use recovery_core::theme::{AnimHints, AnimType, AppearanceHints, BezierCurve};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionTokens {
    pub page_slide_px: f32,
    pub page_veil_alpha: f32,
    pub modal_slide_px: f32,
    pub modal_scrim_alpha: f32,
    pub pressed_radius: f32,
    pub full_radius: f32,
    pub hover_tint: f32,
    pub press_tint: f32,
    pub badge_pop_scale: f32,
    pub bg_shape_speed: f32,
    pub spinner_speed: f32,
    pub spinner_min_sweep: f32,
    pub spinner_max_sweep: f32,
    pub spinner_size_hero: f32,
    pub spinner_size_loading: f32,
    pub spinner_stroke: f32,
}

impl MotionTokens {
    #[must_use]
    pub fn from_appearance(appearance: &AppearanceHints) -> Self {
        let p = &appearance.padding;
        let r = &appearance.rounding;
        Self {
            // Matches Pages.qml: Tokens.padding.extraExtraLarge * 2.
            page_slide_px: p.extra_extra_large * 2.0,
            page_veil_alpha: 0.65,
            modal_slide_px: p.large_increased,
            modal_scrim_alpha: 0.55,
            // Matches ButtonBase.qml: pressedRadius = Tokens.rounding.small.
            pressed_radius: r.small,
            full_radius: r.full,
            // Matches StateLayer.qml: hover = 0.08, press = 0.16.
            hover_tint: 0.08,
            press_tint: 0.16,
            badge_pop_scale: 0.84,
            bg_shape_speed: 0.22,
            spinner_speed: 0.85,
            spinner_min_sweep: 0.16,
            spinner_max_sweep: 0.50,
            spinner_size_hero: 22.0,
            spinner_size_loading: 26.0,
            spinner_stroke: 3.0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct AnimValue {
    from: f32,
    to: f32,
    progress: f32,
    duration_s: f32,
    curve: BezierCurve,
    active: bool,
}

impl AnimValue {
    #[must_use]
    pub const fn snapped(value: f32) -> Self {
        Self {
            from: value,
            to: value,
            progress: 1.0,
            duration_s: 0.0,
            curve: BezierCurve::new(0.0, 0.0, 1.0, 1.0),
            active: false,
        }
    }

    pub fn start(&mut self, target: f32, duration_s: f32, curve: BezierCurve) {
        if !duration_s.is_finite() || duration_s <= 0.0 || (self.value() - target).abs() < 1e-4 {
            *self = Self::snapped(target);
            return;
        }
        self.from = self.value();
        self.to = target;
        self.progress = 0.0;
        self.duration_s = duration_s;
        self.curve = curve;
        self.active = true;
    }

    pub fn start_typed(&mut self, target: f32, hints: &AnimHints, anim_type: AnimType) {
        let (duration_s, curve) = hints.spec(anim_type);
        self.start(target, duration_s, curve);
    }

    pub fn tick(&mut self, dt: f32) -> bool {
        if !self.active {
            return false;
        }
        if !dt.is_finite() || dt <= 0.0 {
            return true;
        }
        self.progress = (self.progress + dt / self.duration_s).clamp(0.0, 1.0);
        if self.progress >= 1.0 {
            self.from = self.to;
            self.active = false;
            return false;
        }
        true
    }

    #[must_use]
    pub fn value(&self) -> f32 {
        if !self.active {
            return self.to;
        }
        let eased = self.curve.sample(self.progress);
        self.from + (self.to - self.from) * eased
    }

    #[must_use]
    pub const fn is_active(&self) -> bool {
        self.active
    }
}

#[must_use]
pub fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    let k = t.clamp(0.0, 1.0);
    Color::from_rgba(
        a.r + (b.r - a.r) * k,
        a.g + (b.g - a.g) * k,
        a.b + (b.b - a.b) * k,
        a.a + (b.a - a.a) * k,
    )
}
