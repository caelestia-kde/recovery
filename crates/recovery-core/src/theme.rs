use std::collections::HashSet;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use serde::Deserialize;
use tokio::sync::mpsc;

use crate::context::{MAX_STATE_BYTES, read_bounded};

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct Scheme {
    pub name: String,
    pub mode: String,
    pub colours: M3Palette,
}

impl Default for Scheme {
    fn default() -> Self {
        Self::fallback_dark()
    }
}

impl Scheme {
    #[must_use]
    pub fn fallback_dark() -> Self {
        Self {
            name: "caelestia-fallback".into(),
            mode: "dark".into(),
            colours: M3Palette::default(),
        }
    }

    #[must_use]
    pub fn load_or_default(path: &Path) -> Self {
        let Ok(raw) = read_bounded(path, MAX_STATE_BYTES) else {
            return Self::fallback_dark();
        };
        serde_json::from_str(&raw).unwrap_or_else(|_| Self::fallback_dark())
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct M3Palette {
    pub background: String,
    #[serde(rename = "onBackground")]
    pub on_background: String,
    pub surface: String,
    #[serde(rename = "surfaceDim")]
    pub surface_dim: String,
    #[serde(rename = "surfaceBright")]
    pub surface_bright: String,
    #[serde(rename = "surfaceContainerLowest")]
    pub surface_container_lowest: String,
    #[serde(rename = "surfaceContainerLow")]
    pub surface_container_low: String,
    #[serde(rename = "surfaceContainer")]
    pub surface_container: String,
    #[serde(rename = "surfaceContainerHigh")]
    pub surface_container_high: String,
    #[serde(rename = "surfaceContainerHighest")]
    pub surface_container_highest: String,
    #[serde(rename = "onSurface")]
    pub on_surface: String,
    #[serde(rename = "surfaceVariant")]
    pub surface_variant: String,
    #[serde(rename = "onSurfaceVariant")]
    pub on_surface_variant: String,
    #[serde(rename = "inverseSurface")]
    pub inverse_surface: String,
    #[serde(rename = "inverseOnSurface")]
    pub inverse_on_surface: String,
    pub outline: String,
    #[serde(rename = "outlineVariant")]
    pub outline_variant: String,
    pub shadow: String,
    pub scrim: String,
    #[serde(rename = "surfaceTint")]
    pub surface_tint: String,
    pub primary: String,
    #[serde(rename = "onPrimary")]
    pub on_primary: String,
    #[serde(rename = "primaryContainer")]
    pub primary_container: String,
    #[serde(rename = "onPrimaryContainer")]
    pub on_primary_container: String,
    #[serde(rename = "inversePrimary")]
    pub inverse_primary: String,
    pub secondary: String,
    #[serde(rename = "onSecondary")]
    pub on_secondary: String,
    #[serde(rename = "secondaryContainer")]
    pub secondary_container: String,
    #[serde(rename = "onSecondaryContainer")]
    pub on_secondary_container: String,
    pub tertiary: String,
    #[serde(rename = "onTertiary")]
    pub on_tertiary: String,
    #[serde(rename = "tertiaryContainer")]
    pub tertiary_container: String,
    #[serde(rename = "onTertiaryContainer")]
    pub on_tertiary_container: String,
    pub error: String,
    #[serde(rename = "onError")]
    pub on_error: String,
    #[serde(rename = "errorContainer")]
    pub error_container: String,
    #[serde(rename = "onErrorContainer")]
    pub on_error_container: String,
    pub success: String,
    #[serde(rename = "onSuccess")]
    pub on_success: String,
    #[serde(rename = "successContainer")]
    pub success_container: String,
    #[serde(rename = "onSuccessContainer")]
    pub on_success_container: String,
    #[serde(rename = "primaryFixed")]
    pub primary_fixed: String,
    #[serde(rename = "primaryFixedDim")]
    pub primary_fixed_dim: String,
    #[serde(rename = "onPrimaryFixed")]
    pub on_primary_fixed: String,
    #[serde(rename = "onPrimaryFixedVariant")]
    pub on_primary_fixed_variant: String,
    #[serde(rename = "secondaryFixed")]
    pub secondary_fixed: String,
    #[serde(rename = "secondaryFixedDim")]
    pub secondary_fixed_dim: String,
    #[serde(rename = "onSecondaryFixed")]
    pub on_secondary_fixed: String,
    #[serde(rename = "onSecondaryFixedVariant")]
    pub on_secondary_fixed_variant: String,
    #[serde(rename = "tertiaryFixed")]
    pub tertiary_fixed: String,
    #[serde(rename = "tertiaryFixedDim")]
    pub tertiary_fixed_dim: String,
    #[serde(rename = "onTertiaryFixed")]
    pub on_tertiary_fixed: String,
    #[serde(rename = "onTertiaryFixedVariant")]
    pub on_tertiary_fixed_variant: String,
}

impl Default for M3Palette {
    fn default() -> Self {
        Self {
            background: "131313".into(),
            on_background: "e4e2e1".into(),
            surface: "131313".into(),
            surface_dim: "131313".into(),
            surface_bright: "393939".into(),
            surface_container_lowest: "0d0e0e".into(),
            surface_container_low: "1b1c1c".into(),
            surface_container: "1f2020".into(),
            surface_container_high: "292a2a".into(),
            surface_container_highest: "343535".into(),
            on_surface: "e4e2e1".into(),
            surface_variant: "424848".into(),
            on_surface_variant: "c2c8c7".into(),
            inverse_surface: "e4e2e1".into(),
            inverse_on_surface: "303030".into(),
            outline: "8c9292".into(),
            outline_variant: "424848".into(),
            shadow: "000000".into(),
            scrim: "000000".into(),
            surface_tint: "b6cacb".into(),
            primary: "b6cacb".into(),
            on_primary: "213435".into(),
            primary_container: "829697".into(),
            on_primary_container: "000000".into(),
            inverse_primary: "4f6263".into(),
            secondary: "c1c8c8".into(),
            on_secondary: "2a3232".into(),
            secondary_container: "434a4b".into(),
            on_secondary_container: "dee5e5".into(),
            tertiary: "ccc3d7".into(),
            on_tertiary: "332e3d".into(),
            tertiary_container: "978fa2".into(),
            on_tertiary_container: "000000".into(),
            error: "ffb4ab".into(),
            on_error: "690005".into(),
            error_container: "93000a".into(),
            on_error_container: "ffdad6".into(),
            success: "b5ccba".into(),
            on_success: "213528".into(),
            success_container: "374b3e".into(),
            on_success_container: "d1e9d6".into(),
            primary_fixed: "d2e7e7".into(),
            primary_fixed_dim: "b6cacb".into(),
            on_primary_fixed: "0b1e20".into(),
            on_primary_fixed_variant: "374a4b".into(),
            secondary_fixed: "dde4e4".into(),
            secondary_fixed_dim: "c1c8c8".into(),
            on_secondary_fixed: "161d1d".into(),
            on_secondary_fixed_variant: "414848".into(),
            tertiary_fixed: "e8dff4".into(),
            tertiary_fixed_dim: "ccc3d7".into(),
            on_tertiary_fixed: "1e1928".into(),
            on_tertiary_fixed_variant: "4a4455".into(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FontHints {
    pub body: Option<String>,
    pub title: Option<String>,
    pub mono: Option<String>,
    pub body_size_pt: Option<f32>,
    pub mono_size_pt: Option<f32>,
    pub scale: f32,
    pub follow_system_scale: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BezierCurve {
    // Up to two cubic segments matching Qt's QEasingCurve::addCubicBezierSegment list.
    segments: [[f32; 6]; 2],
    count: u8,
}

impl BezierCurve {
    #[must_use]
    pub const fn new(cx1: f32, cy1: f32, cx2: f32, cy2: f32) -> Self {
        Self {
            segments: [[cx1, cy1, cx2, cy2, 1.0, 1.0], [0.0; 6]],
            count: 1,
        }
    }

    #[must_use]
    pub const fn two_segment(first: [f32; 6], second: [f32; 6]) -> Self {
        Self {
            segments: [first, second],
            count: 2,
        }
    }

    #[must_use]
    pub fn from_qt_array(raw: &[f32]) -> Option<Self> {
        if raw.len() == 12 {
            if raw.iter().any(|v| !v.is_finite()) {
                return None;
            }
            let clamp_seg = |s: &[f32], end_x: f32, end_y: f32| {
                [
                    s[0].clamp(0.0, 1.0),
                    s[1].clamp(-0.5, 2.0),
                    s[2].clamp(0.0, 1.0),
                    s[3].clamp(-0.5, 2.0),
                    end_x,
                    end_y,
                ]
            };
            let mx = raw[4];
            let my = raw[5].clamp(-0.5, 2.0);
            let ex = raw[10];
            let ey = raw[11].clamp(-0.5, 2.0);
            if mx <= 0.0 || mx >= ex || (ex - 1.0).abs() > 1e-3 {
                return None;
            }
            return Some(Self::two_segment(
                clamp_seg(&raw[..6], mx, my),
                clamp_seg(&raw[6..12], 1.0, ey),
            ));
        }
        if raw.len() > 6 {
            return None;
        }
        let [cx1, cy1, cx2, cy2, ..] = raw else {
            return None;
        };
        if !cx1.is_finite() || !cy1.is_finite() || !cx2.is_finite() || !cy2.is_finite() {
            return None;
        }
        Some(Self::new(
            cx1.clamp(0.0, 1.0),
            cy1.clamp(-0.5, 2.0),
            cx2.clamp(0.0, 1.0),
            cy2.clamp(-0.5, 2.0),
        ))
    }

    fn sample_segment(start: (f32, f32), seg: [f32; 6], t: f32) -> f32 {
        let (x0, y0) = start;
        let [cx1, cy1, cx2, cy2, x3, y3] = seg;
        let bezier = |u: f32, p0: f32, p1: f32, p2: f32, p3: f32| {
            let inv = 1.0 - u;
            inv * inv * inv * p0
                + 3.0 * inv * inv * u * p1
                + 3.0 * inv * u * u * p2
                + u * u * u * p3
        };
        let bezier_dx = |u: f32| {
            let inv = 1.0 - u;
            3.0 * inv * inv * (cx1 - x0) + 6.0 * inv * u * (cx2 - cx1) + 3.0 * u * u * (x3 - cx2)
        };

        let span = (x3 - x0).max(1e-5);
        let mut u = ((t - x0) / span).clamp(0.0, 1.0);
        for _ in 0..8 {
            let err = bezier(u, x0, cx1, cx2, x3) - t;
            if err.abs() < 1e-5 {
                return bezier(u, y0, cy1, cy2, y3).clamp(-0.5, 2.0);
            }
            let dx = bezier_dx(u);
            if dx.abs() < 1e-5 {
                break;
            }
            u = (u - err / dx).clamp(0.0, 1.0);
        }

        let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
        for _ in 0..12 {
            let x = bezier(u, x0, cx1, cx2, x3);
            if (x - t).abs() < 1e-5 {
                break;
            }
            if x < t {
                lo = u;
            } else {
                hi = u;
            }
            u = 0.5 * (lo + hi);
        }
        bezier(u, y0, cy1, cy2, y3).clamp(-0.5, 2.0)
    }

    #[must_use]
    pub fn sample(&self, t: f32) -> f32 {
        if !t.is_finite() || t <= 0.0 {
            return 0.0;
        }
        if t >= 1.0 {
            return 1.0;
        }
        if self.count == 2 && t > self.segments[0][4] {
            let start = (self.segments[0][4], self.segments[0][5]);
            return Self::sample_segment(start, self.segments[1], t);
        }
        Self::sample_segment((0.0, 0.0), self.segments[0], t)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimType {
    StandardSmall,
    Standard,
    StandardLarge,
    StandardExtraLarge,
    EmphasizedSmall,
    Emphasized,
    EmphasizedLarge,
    EmphasizedExtraLarge,
    FastSpatial,
    DefaultSpatial,
    SlowSpatial,
    FastEffects,
    DefaultEffects,
    SlowEffects,
    Color,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionCurves {
    pub emphasized: BezierCurve,
    pub emphasized_accel: BezierCurve,
    pub emphasized_decel: BezierCurve,
    pub standard: BezierCurve,
    pub standard_accel: BezierCurve,
    pub standard_decel: BezierCurve,
    pub expressive_default_spatial: BezierCurve,
    pub expressive_fast_spatial: BezierCurve,
    pub expressive_slow_spatial: BezierCurve,
    pub expressive_default_effects: BezierCurve,
    pub expressive_fast_effects: BezierCurve,
    pub expressive_slow_effects: BezierCurve,
}

impl Default for MotionCurves {
    fn default() -> Self {
        Self {
            emphasized: BezierCurve::two_segment(
                [0.05, 0.0, 2.0 / 15.0, 0.06, 1.0 / 6.0, 0.4],
                [5.0 / 24.0, 0.82, 0.25, 1.0, 1.0, 1.0],
            ),
            emphasized_accel: BezierCurve::new(0.3, 0.0, 0.8, 0.15),
            emphasized_decel: BezierCurve::new(0.05, 0.7, 0.1, 1.0),
            standard: BezierCurve::new(0.2, 0.0, 0.0, 1.0),
            standard_accel: BezierCurve::new(0.3, 0.0, 1.0, 1.0),
            standard_decel: BezierCurve::new(0.0, 0.0, 0.0, 1.0),
            expressive_fast_spatial: BezierCurve::new(0.42, 1.67, 0.21, 0.9),
            expressive_default_spatial: BezierCurve::new(0.38, 1.21, 0.22, 1.0),
            expressive_slow_spatial: BezierCurve::new(0.39, 1.29, 0.35, 0.98),
            expressive_fast_effects: BezierCurve::new(0.31, 0.94, 0.34, 1.0),
            expressive_default_effects: BezierCurve::new(0.34, 0.8, 0.34, 1.0),
            expressive_slow_effects: BezierCurve::new(0.34, 0.88, 0.34, 1.0),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotionDurations {
    pub small: u32,
    pub normal: u32,
    pub large: u32,
    pub extra_large: u32,
    pub expressive_default_spatial: u32,
    pub expressive_fast_spatial: u32,
    pub expressive_slow_spatial: u32,
    pub expressive_default_effects: u32,
    pub expressive_fast_effects: u32,
    pub expressive_slow_effects: u32,
}

impl Default for MotionDurations {
    fn default() -> Self {
        Self {
            small: 200,
            normal: 400,
            large: 600,
            extra_large: 1000,
            expressive_fast_spatial: 350,
            expressive_default_spatial: 500,
            expressive_slow_spatial: 650,
            expressive_fast_effects: 150,
            expressive_default_effects: 200,
            expressive_slow_effects: 300,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoundingTokens {
    pub extra_small: f32,
    pub small: f32,
    pub medium: f32,
    pub large: f32,
    pub large_increased: f32,
    pub extra_large: f32,
    pub extra_large_increased: f32,
    pub extra_extra_large: f32,
    pub full: f32,
}

impl Default for RoundingTokens {
    fn default() -> Self {
        Self {
            extra_small: 4.0,
            small: 8.0,
            medium: 12.0,
            large: 16.0,
            large_increased: 20.0,
            extra_large: 28.0,
            extra_large_increased: 32.0,
            extra_extra_large: 48.0,
            full: 999.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpacingTokens {
    pub extra_small: f32,
    pub small: f32,
    pub medium: f32,
    pub large: f32,
    pub large_increased: f32,
    pub extra_large: f32,
    pub extra_large_increased: f32,
    pub extra_extra_large: f32,
}

impl Default for SpacingTokens {
    fn default() -> Self {
        Self {
            extra_small: 4.0,
            small: 8.0,
            medium: 12.0,
            large: 16.0,
            large_increased: 20.0,
            extra_large: 28.0,
            extra_large_increased: 32.0,
            extra_extra_large: 48.0,
        }
    }
}

pub type PaddingTokens = SpacingTokens;

#[derive(Debug, Clone, PartialEq)]
pub struct AnimHints {
    pub enabled: bool,
    pub scale: f32,
    pub curves: MotionCurves,
    pub durations: MotionDurations,
}

impl Default for AnimHints {
    fn default() -> Self {
        Self {
            enabled: true,
            scale: 1.0,
            curves: MotionCurves::default(),
            durations: MotionDurations::default(),
        }
    }
}

impl AnimHints {
    #[must_use]
    pub fn effective_duration_s(&self, base_ms: u32) -> f32 {
        if !self.enabled || base_ms == 0 {
            return 0.0;
        }
        (base_ms as f32 / 1000.0) * self.scale.clamp(0.1, 3.0)
    }

    #[must_use]
    pub fn spec(&self, anim_type: AnimType) -> (f32, BezierCurve) {
        let (ms, curve) = match anim_type {
            AnimType::StandardSmall => (self.durations.small, self.curves.standard),
            AnimType::Standard => (self.durations.normal, self.curves.standard),
            AnimType::StandardLarge => (self.durations.large, self.curves.standard),
            AnimType::StandardExtraLarge => (self.durations.extra_large, self.curves.standard),
            AnimType::EmphasizedSmall => (self.durations.small, self.curves.emphasized),
            AnimType::Emphasized => (self.durations.normal, self.curves.emphasized),
            AnimType::EmphasizedLarge => (self.durations.large, self.curves.emphasized),
            AnimType::EmphasizedExtraLarge => (self.durations.extra_large, self.curves.emphasized),
            AnimType::FastSpatial => (
                self.durations.expressive_fast_spatial,
                self.curves.expressive_fast_spatial,
            ),
            AnimType::DefaultSpatial => (
                self.durations.expressive_default_spatial,
                self.curves.expressive_default_spatial,
            ),
            AnimType::SlowSpatial => (
                self.durations.expressive_slow_spatial,
                self.curves.expressive_slow_spatial,
            ),
            AnimType::FastEffects => (
                self.durations.expressive_fast_effects,
                self.curves.expressive_fast_effects,
            ),
            AnimType::DefaultEffects => (
                self.durations.expressive_default_effects,
                self.curves.expressive_default_effects,
            ),
            AnimType::SlowEffects | AnimType::Color => (
                self.durations.expressive_slow_effects,
                self.curves.expressive_slow_effects,
            ),
        };
        (self.effective_duration_s(ms), curve)
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct AppearanceHints {
    pub fonts: FontHints,
    pub anim: AnimHints,
    pub rounding: RoundingTokens,
    pub spacing: SpacingTokens,
    pub padding: PaddingTokens,
}

fn deserialize_opt<'de, D, T>(d: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::de::DeserializeOwned,
{
    let value = serde_json::Value::deserialize(d)?;
    Ok(serde_json::from_value(value).ok())
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawShellConfig {
    #[serde(deserialize_with = "deserialize_opt")]
    appearance: Option<RawAppearance>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawAppearance {
    #[serde(deserialize_with = "deserialize_opt")]
    font: Option<RawAppearanceFont>,
    #[serde(deserialize_with = "deserialize_opt")]
    anim: Option<RawAppearanceAnim>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawAppearanceAnim {
    #[serde(deserialize_with = "deserialize_opt")]
    enabled: Option<bool>,
    #[serde(deserialize_with = "deserialize_opt")]
    durations: Option<RawAnimDurations>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawAnimDurations {
    #[serde(deserialize_with = "deserialize_opt")]
    scale: Option<f32>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawAppearanceFont {
    #[serde(deserialize_with = "deserialize_opt")]
    body: Option<RawFontFamily>,
    #[serde(deserialize_with = "deserialize_opt")]
    title: Option<RawFontFamily>,
    #[serde(deserialize_with = "deserialize_opt")]
    mono: Option<RawFontFamily>,
    #[serde(deserialize_with = "deserialize_opt")]
    scale: Option<f32>,
    #[serde(rename = "followSystemScale", deserialize_with = "deserialize_opt")]
    follow_system_scale: Option<bool>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawFontFamily {
    #[serde(deserialize_with = "deserialize_opt")]
    family: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawTokens {
    #[serde(deserialize_with = "deserialize_opt")]
    font: Option<RawFontSection>,
    #[serde(deserialize_with = "deserialize_opt")]
    appearance: Option<RawTokensAppearance>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawTokensAppearance {
    #[serde(deserialize_with = "deserialize_opt")]
    curves: Option<RawTokenCurves>,
    #[serde(rename = "animDurations", deserialize_with = "deserialize_opt")]
    anim_durations: Option<RawTokenDurations>,
    #[serde(deserialize_with = "deserialize_opt")]
    rounding: Option<RawTokenMetrics>,
    #[serde(deserialize_with = "deserialize_opt")]
    spacing: Option<RawTokenMetrics>,
    #[serde(deserialize_with = "deserialize_opt")]
    padding: Option<RawTokenMetrics>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawTokenCurves {
    #[serde(deserialize_with = "deserialize_opt")]
    emphasized: Option<Vec<f32>>,
    #[serde(rename = "emphasizedAccel", deserialize_with = "deserialize_opt")]
    emphasized_accel: Option<Vec<f32>>,
    #[serde(rename = "emphasizedDecel", deserialize_with = "deserialize_opt")]
    emphasized_decel: Option<Vec<f32>>,
    #[serde(deserialize_with = "deserialize_opt")]
    standard: Option<Vec<f32>>,
    #[serde(rename = "standardAccel", deserialize_with = "deserialize_opt")]
    standard_accel: Option<Vec<f32>>,
    #[serde(rename = "standardDecel", deserialize_with = "deserialize_opt")]
    standard_decel: Option<Vec<f32>>,
    #[serde(
        rename = "expressiveDefaultSpatial",
        deserialize_with = "deserialize_opt"
    )]
    expressive_default_spatial: Option<Vec<f32>>,
    #[serde(rename = "expressiveFastSpatial", deserialize_with = "deserialize_opt")]
    expressive_fast_spatial: Option<Vec<f32>>,
    #[serde(rename = "expressiveSlowSpatial", deserialize_with = "deserialize_opt")]
    expressive_slow_spatial: Option<Vec<f32>>,
    #[serde(
        rename = "expressiveDefaultEffects",
        deserialize_with = "deserialize_opt"
    )]
    expressive_default_effects: Option<Vec<f32>>,
    #[serde(rename = "expressiveFastEffects", deserialize_with = "deserialize_opt")]
    expressive_fast_effects: Option<Vec<f32>>,
    #[serde(rename = "expressiveSlowEffects", deserialize_with = "deserialize_opt")]
    expressive_slow_effects: Option<Vec<f32>>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawTokenDurations {
    #[serde(deserialize_with = "deserialize_opt")]
    small: Option<f32>,
    #[serde(deserialize_with = "deserialize_opt")]
    normal: Option<f32>,
    #[serde(deserialize_with = "deserialize_opt")]
    large: Option<f32>,
    #[serde(rename = "extraLarge", deserialize_with = "deserialize_opt")]
    extra_large: Option<f32>,
    #[serde(
        rename = "expressiveDefaultSpatial",
        deserialize_with = "deserialize_opt"
    )]
    expressive_default_spatial: Option<f32>,
    #[serde(rename = "expressiveFastSpatial", deserialize_with = "deserialize_opt")]
    expressive_fast_spatial: Option<f32>,
    #[serde(rename = "expressiveSlowSpatial", deserialize_with = "deserialize_opt")]
    expressive_slow_spatial: Option<f32>,
    #[serde(
        rename = "expressiveDefaultEffects",
        deserialize_with = "deserialize_opt"
    )]
    expressive_default_effects: Option<f32>,
    #[serde(rename = "expressiveFastEffects", deserialize_with = "deserialize_opt")]
    expressive_fast_effects: Option<f32>,
    #[serde(rename = "expressiveSlowEffects", deserialize_with = "deserialize_opt")]
    expressive_slow_effects: Option<f32>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawTokenMetrics {
    #[serde(rename = "extraSmall", deserialize_with = "deserialize_opt")]
    extra_small: Option<f32>,
    #[serde(deserialize_with = "deserialize_opt")]
    small: Option<f32>,
    #[serde(deserialize_with = "deserialize_opt")]
    medium: Option<f32>,
    #[serde(deserialize_with = "deserialize_opt")]
    large: Option<f32>,
    #[serde(rename = "largeIncreased", deserialize_with = "deserialize_opt")]
    large_increased: Option<f32>,
    #[serde(rename = "extraLarge", deserialize_with = "deserialize_opt")]
    extra_large: Option<f32>,
    #[serde(rename = "extraLargeIncreased", deserialize_with = "deserialize_opt")]
    extra_large_increased: Option<f32>,
    #[serde(rename = "extraExtraLarge", deserialize_with = "deserialize_opt")]
    extra_extra_large: Option<f32>,
    #[serde(deserialize_with = "deserialize_opt")]
    full: Option<f32>,
}

fn clamp_metric_px(raw: Option<f32>, fallback: f32, max: f32) -> f32 {
    raw.filter(|v| v.is_finite() && *v >= 0.0)
        .map_or(fallback, |v| v.clamp(0.0, max))
}

fn apply_spacing_tokens(slot: &mut SpacingTokens, raw: RawTokenMetrics) {
    slot.extra_small = clamp_metric_px(raw.extra_small, slot.extra_small, 256.0);
    slot.small = clamp_metric_px(raw.small, slot.small, 256.0);
    slot.medium = clamp_metric_px(raw.medium, slot.medium, 256.0);
    slot.large = clamp_metric_px(raw.large, slot.large, 256.0);
    slot.large_increased = clamp_metric_px(raw.large_increased, slot.large_increased, 256.0);
    slot.extra_large = clamp_metric_px(raw.extra_large, slot.extra_large, 256.0);
    slot.extra_large_increased =
        clamp_metric_px(raw.extra_large_increased, slot.extra_large_increased, 256.0);
    slot.extra_extra_large = clamp_metric_px(raw.extra_extra_large, slot.extra_extra_large, 256.0);
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawFontSection {
    #[serde(deserialize_with = "deserialize_opt")]
    family: Option<RawFontFamilies>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawFontFamilies {
    #[serde(deserialize_with = "deserialize_opt")]
    sans: Option<String>,
    #[serde(deserialize_with = "deserialize_opt")]
    mono: Option<String>,
}

fn clamp_duration_ms(raw: Option<f32>, fallback: u32) -> u32 {
    raw.filter(|v| v.is_finite() && *v >= 0.0)
        .map_or(fallback, |v| v.clamp(0.0, 2000.0).round() as u32)
}

fn apply_curve(slot: &mut BezierCurve, raw: Option<Vec<f32>>) {
    if let Some(curve) = raw.as_deref().and_then(BezierCurve::from_qt_array) {
        *slot = curve;
    }
}

impl FontHints {
    #[must_use]
    pub fn load_or_default(path: &Path) -> Self {
        let mut hints = Self {
            scale: 1.0,
            follow_system_scale: true,
            ..Default::default()
        };
        let Ok(raw) = read_bounded(path, MAX_STATE_BYTES) else {
            return hints;
        };
        let Ok(parsed) = serde_json::from_str::<RawTokens>(&raw) else {
            return hints;
        };
        hints.body = parsed
            .font
            .as_ref()
            .and_then(|f| f.family.as_ref())
            .and_then(|fam| fam.sans.as_deref())
            .and_then(sanitize_font_name);
        hints.mono = parsed
            .font
            .and_then(|f| f.family)
            .and_then(|fam| fam.mono)
            .and_then(|s| sanitize_font_name(&s));
        hints
    }

    #[must_use]
    pub fn load_system_or_default(
        kdeglobals_path: &Path,
        shell_json_path: &Path,
        tokens_path: &Path,
    ) -> Self {
        AppearanceHints::load_system_or_default(kdeglobals_path, shell_json_path, tokens_path).fonts
    }
}

impl AppearanceHints {
    #[must_use]
    pub fn load_system_or_default(
        kdeglobals_path: &Path,
        shell_json_path: &Path,
        tokens_path: &Path,
    ) -> Self {
        let mut fonts = FontHints {
            scale: 1.0,
            follow_system_scale: true,
            ..Default::default()
        };
        let mut anim = AnimHints::default();
        let mut rounding = RoundingTokens::default();
        let mut spacing = SpacingTokens::default();
        let mut padding = PaddingTokens::default();

        if let Ok(raw) = read_bounded(kdeglobals_path, MAX_STATE_BYTES) {
            let mut in_general = false;
            for line in raw.lines() {
                let trimmed = line.trim();
                if trimmed.starts_with('[') && trimmed.ends_with(']') {
                    in_general = trimmed == "[General]";
                    continue;
                }
                if !in_general {
                    continue;
                }
                if let Some(val) = trimmed.strip_prefix("font=")
                    && let Some((family, pt)) = parse_kde_font(val)
                {
                    fonts.body = Some(family);
                    fonts.body_size_pt = pt;
                } else if let Some(val) = trimmed.strip_prefix("fixed=")
                    && let Some((family, pt)) = parse_kde_font(val)
                {
                    fonts.mono = Some(family);
                    fonts.mono_size_pt = pt;
                }
            }
        }

        if let Ok(raw) = read_bounded(tokens_path, MAX_STATE_BYTES)
            && let Ok(parsed) = serde_json::from_str::<RawTokens>(&raw)
        {
            if let Some(fam) = parsed.font.and_then(|f| f.family) {
                if let Some(body) = fam.sans.and_then(|s| sanitize_font_name(&s)) {
                    fonts.body = Some(body);
                }
                if let Some(mono) = fam.mono.and_then(|s| sanitize_font_name(&s)) {
                    fonts.mono = Some(mono);
                }
            }
            if let Some(app_tok) = parsed.appearance {
                if let Some(c) = app_tok.curves {
                    apply_curve(&mut anim.curves.emphasized, c.emphasized);
                    apply_curve(&mut anim.curves.emphasized_accel, c.emphasized_accel);
                    apply_curve(&mut anim.curves.emphasized_decel, c.emphasized_decel);
                    apply_curve(&mut anim.curves.standard, c.standard);
                    apply_curve(&mut anim.curves.standard_accel, c.standard_accel);
                    apply_curve(&mut anim.curves.standard_decel, c.standard_decel);
                    apply_curve(
                        &mut anim.curves.expressive_default_spatial,
                        c.expressive_default_spatial,
                    );
                    apply_curve(
                        &mut anim.curves.expressive_fast_spatial,
                        c.expressive_fast_spatial,
                    );
                    apply_curve(
                        &mut anim.curves.expressive_slow_spatial,
                        c.expressive_slow_spatial,
                    );
                    apply_curve(
                        &mut anim.curves.expressive_default_effects,
                        c.expressive_default_effects,
                    );
                    apply_curve(
                        &mut anim.curves.expressive_fast_effects,
                        c.expressive_fast_effects,
                    );
                    apply_curve(
                        &mut anim.curves.expressive_slow_effects,
                        c.expressive_slow_effects,
                    );
                }
                if let Some(d) = app_tok.anim_durations {
                    anim.durations.small = clamp_duration_ms(d.small, anim.durations.small);
                    anim.durations.normal = clamp_duration_ms(d.normal, anim.durations.normal);
                    anim.durations.large = clamp_duration_ms(d.large, anim.durations.large);
                    anim.durations.extra_large =
                        clamp_duration_ms(d.extra_large, anim.durations.extra_large);
                    anim.durations.expressive_default_spatial = clamp_duration_ms(
                        d.expressive_default_spatial,
                        anim.durations.expressive_default_spatial,
                    );
                    anim.durations.expressive_fast_spatial = clamp_duration_ms(
                        d.expressive_fast_spatial,
                        anim.durations.expressive_fast_spatial,
                    );
                    anim.durations.expressive_slow_spatial = clamp_duration_ms(
                        d.expressive_slow_spatial,
                        anim.durations.expressive_slow_spatial,
                    );
                    anim.durations.expressive_default_effects = clamp_duration_ms(
                        d.expressive_default_effects,
                        anim.durations.expressive_default_effects,
                    );
                    anim.durations.expressive_fast_effects = clamp_duration_ms(
                        d.expressive_fast_effects,
                        anim.durations.expressive_fast_effects,
                    );
                    anim.durations.expressive_slow_effects = clamp_duration_ms(
                        d.expressive_slow_effects,
                        anim.durations.expressive_slow_effects,
                    );
                }
                if let Some(r) = app_tok.rounding {
                    rounding.extra_small =
                        clamp_metric_px(r.extra_small, rounding.extra_small, 256.0);
                    rounding.small = clamp_metric_px(r.small, rounding.small, 256.0);
                    rounding.medium = clamp_metric_px(r.medium, rounding.medium, 256.0);
                    rounding.large = clamp_metric_px(r.large, rounding.large, 256.0);
                    rounding.large_increased =
                        clamp_metric_px(r.large_increased, rounding.large_increased, 256.0);
                    rounding.extra_large =
                        clamp_metric_px(r.extra_large, rounding.extra_large, 256.0);
                    rounding.extra_large_increased = clamp_metric_px(
                        r.extra_large_increased,
                        rounding.extra_large_increased,
                        256.0,
                    );
                    rounding.extra_extra_large =
                        clamp_metric_px(r.extra_extra_large, rounding.extra_extra_large, 256.0);
                    rounding.full = clamp_metric_px(r.full, rounding.full, 9999.0);
                }
                if let Some(s) = app_tok.spacing {
                    apply_spacing_tokens(&mut spacing, s);
                }
                if let Some(p) = app_tok.padding {
                    apply_spacing_tokens(&mut padding, p);
                }
            }
        }

        // Only deserialize appearance.{font,anim} from shell.json so no other keys or secrets are retained.
        if let Ok(raw) = read_bounded(shell_json_path, MAX_STATE_BYTES)
            && let Ok(parsed) = serde_json::from_str::<RawShellConfig>(&raw)
            && let Some(appearance) = parsed.appearance
        {
            if let Some(font) = appearance.font {
                if let Some(body) = font
                    .body
                    .and_then(|f| f.family)
                    .and_then(|s| sanitize_font_name(&s))
                {
                    fonts.body = Some(body);
                }
                if let Some(title) = font
                    .title
                    .and_then(|f| f.family)
                    .and_then(|s| sanitize_font_name(&s))
                {
                    fonts.title = Some(title);
                }
                if let Some(mono) = font
                    .mono
                    .and_then(|f| f.family)
                    .and_then(|s| sanitize_font_name(&s))
                {
                    fonts.mono = Some(mono);
                }
                if let Some(follow) = font.follow_system_scale {
                    fonts.follow_system_scale = follow;
                }
                if let Some(scale) = font.scale.filter(|v| v.is_finite() && *v > 0.0) {
                    fonts.scale = scale.clamp(0.5, 2.5);
                }
            }
            if let Some(anim_cfg) = appearance.anim {
                if let Some(enabled) = anim_cfg.enabled {
                    anim.enabled = enabled;
                }
                if let Some(scale) = anim_cfg
                    .durations
                    .and_then(|d| d.scale)
                    .filter(|v| v.is_finite() && *v > 0.0)
                {
                    anim.scale = scale.clamp(0.1, 3.0);
                }
            }
        }
        Self {
            fonts,
            anim,
            rounding,
            spacing,
            padding,
        }
    }
}

fn sanitize_font_name(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 128 || trimmed.chars().any(char::is_control) {
        return None;
    }
    Some(trimmed.to_string())
}

#[must_use]
pub fn parse_kde_font(value: &str) -> Option<(String, Option<f32>)> {
    let mut parts = value.split(',');
    let family = sanitize_font_name(parts.next()?)?;
    let pt = parts
        .next()
        .and_then(|s| s.trim().parse::<f32>().ok())
        .filter(|v| v.is_finite() && *v >= 8.0)
        .map(|v| v.clamp(8.0, 32.0));
    Some((family, pt))
}

#[must_use]
pub fn parse_hex_rgba(raw: &str) -> Option<[f32; 4]> {
    let hex = raw.trim().strip_prefix('#').unwrap_or_else(|| raw.trim());
    let byte = |slice: &str| {
        u8::from_str_radix(slice, 16)
            .ok()
            .map(|v| f32::from(v) / 255.0)
    };
    match hex.len() {
        6 => Some([
            byte(hex.get(0..2)?)?,
            byte(hex.get(2..4)?)?,
            byte(hex.get(4..6)?)?,
            1.0,
        ]),
        8 => Some([
            byte(hex.get(0..2)?)?,
            byte(hex.get(2..4)?)?,
            byte(hex.get(4..6)?)?,
            byte(hex.get(6..8)?)?,
        ]),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FileStamp {
    pub modified: Option<SystemTime>,
    pub len: u64,
    pub ino: u64,
}

impl FileStamp {
    #[must_use]
    pub fn of(path: &Path) -> Self {
        match fs::metadata(path) {
            Ok(meta) => Self {
                modified: meta.modified().ok(),
                len: meta.len(),
                ino: meta.ino(),
            },
            Err(_) => Self::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ThemeStamp {
    pub scheme: FileStamp,
    pub kdeglobals: FileStamp,
    pub shell_json: FileStamp,
    pub tokens_json: FileStamp,
}

impl ThemeStamp {
    #[must_use]
    pub fn capture(
        scheme: &Path,
        kdeglobals: &Path,
        shell_json: &Path,
        tokens_json: &Path,
    ) -> Self {
        Self {
            scheme: FileStamp::of(scheme),
            kdeglobals: FileStamp::of(kdeglobals),
            shell_json: FileStamp::of(shell_json),
            tokens_json: FileStamp::of(tokens_json),
        }
    }
}

pub async fn reload_if_changed(
    prev: ThemeStamp,
    scheme: PathBuf,
    kdeglobals: PathBuf,
    shell_json: PathBuf,
    tokens_json: PathBuf,
) -> Option<(ThemeStamp, Scheme, AppearanceHints)> {
    tokio::task::spawn_blocking(move || {
        let next = ThemeStamp::capture(&scheme, &kdeglobals, &shell_json, &tokens_json);
        if next == prev {
            return None;
        }
        let loaded_scheme = Scheme::load_or_default(&scheme);
        let loaded_appearance =
            AppearanceHints::load_system_or_default(&kdeglobals, &shell_json, &tokens_json);
        Some((next, loaded_scheme, loaded_appearance))
    })
    .await
    .ok()
    .flatten()
}

pub struct ThemeWatcher {
    _watcher: RecommendedWatcher,
}

const THEME_DEBOUNCE: Duration = Duration::from_millis(80);

pub fn start_theme_watcher(
    paths: &[PathBuf],
) -> Result<(ThemeWatcher, mpsc::Receiver<()>), notify::Error> {
    let mut watched_dirs = HashSet::new();
    let mut target_files = HashSet::new();
    for path in paths {
        if let (Some(parent), Some(name)) = (path.parent(), path.file_name()) {
            target_files.insert((parent.to_path_buf(), name.to_os_string()));
            if parent.is_dir() {
                watched_dirs.insert(parent.to_path_buf());
            }
        }
    }

    let (tx, rx) = mpsc::channel(4);
    let mut watcher = notify::recommended_watcher(move |res: Result<Event, notify::Error>| {
        let Ok(event) = res else {
            return;
        };
        if matches!(event.kind, EventKind::Access(_)) {
            return;
        }
        let matches = event.paths.iter().any(|p| {
            matches!(
                (p.parent(), p.file_name()),
                (Some(parent), Some(name))
                    if target_files.contains(&(parent.to_path_buf(), name.to_os_string()))
            )
        });
        if matches {
            let _ = tx.try_send(());
        }
    })?;

    for dir in watched_dirs {
        // Skip individual unreadable directories so one missing path never disables live theme updates.
        let _ = watcher.watch(&dir, RecursiveMode::NonRecursive);
    }

    Ok((ThemeWatcher { _watcher: watcher }, rx))
}

pub async fn next_theme_change(rx: &mut mpsc::Receiver<()>) -> bool {
    if rx.recv().await.is_none() {
        return false;
    }
    tokio::time::sleep(THEME_DEBOUNCE).await;
    while rx.try_recv().is_ok() {}
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_stamp_detects_change_and_handles_missing_files() {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        struct TempDir(PathBuf);
        impl Drop for TempDir {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = TempDir(
            std::env::temp_dir().join(format!("caelestia-rec-stamp-{}-{id}", std::process::id())),
        );
        let _ = fs::create_dir_all(&dir.0);
        let scheme = dir.0.join("scheme.json");
        let missing = dir.0.join("missing.json");

        let before = ThemeStamp::capture(&scheme, &missing, &missing, &missing);
        assert_eq!(before.scheme, FileStamp::default());

        let _ = fs::write(&scheme, r#"{"mode":"dark"}"#);
        let after = ThemeStamp::capture(&scheme, &missing, &missing, &missing);
        assert_ne!(before, after);
        assert_eq!(after.kdeglobals, FileStamp::default());

        let tmp = dir.0.join("scheme.tmp");
        let _ = fs::write(&tmp, r#"{"mode":"lite"}"#);
        let _ = fs::rename(&tmp, &scheme);
        let renamed = ThemeStamp::capture(&scheme, &missing, &missing, &missing);
        assert_ne!(after, renamed);
    }

    #[test]
    fn parses_hex_with_and_without_hash() {
        assert_eq!(
            parse_hex_rgba("#ff0080"),
            Some([1.0, 0.0, 128.0 / 255.0, 1.0])
        );
        assert_eq!(
            parse_hex_rgba("00ff0080"),
            Some([0.0, 1.0, 0.0, 128.0 / 255.0])
        );
        assert_eq!(parse_hex_rgba("bad"), None);
        assert_eq!(parse_hex_rgba("zzzzzz"), None);
    }

    #[test]
    fn falls_back_on_missing_scheme() {
        let scheme = Scheme::load_or_default(Path::new("/nonexistent/caelestia-scheme.json"));
        assert_eq!(scheme.name, "caelestia-fallback");
        assert_eq!(scheme.mode, "dark");
    }

    #[test]
    fn parses_corrupt_scheme_as_fallback() {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        struct TempDir(std::path::PathBuf);
        impl Drop for TempDir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = TempDir(
            std::env::temp_dir().join(format!("caelestia-rec-theme-{}-{id}", std::process::id())),
        );
        let _ = std::fs::create_dir_all(&dir.0);
        let path = dir.0.join("scheme.json");
        let _ = std::fs::write(&path, "{not-valid-json");
        let scheme = Scheme::load_or_default(&path);
        assert_eq!(scheme.name, "caelestia-fallback");
    }

    #[test]
    fn parses_kde_font_safely() {
        assert_eq!(
            parse_kde_font("Adwaita Sans,13,-1,5,400,0,0,0"),
            Some(("Adwaita Sans".into(), Some(13.0)))
        );
        assert_eq!(
            parse_kde_font("Hack,-1,-1,5,400"),
            Some(("Hack".into(), None))
        );
        assert_eq!(
            parse_kde_font("BigFont,99,-1"),
            Some(("BigFont".into(), Some(32.0)))
        );
        assert_eq!(parse_kde_font("Bad\nName,12"), None);
        assert_eq!(parse_kde_font(",12"), None);
    }

    #[test]
    fn loads_system_font_with_shell_json_override_and_fallback() {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        struct TempDir(std::path::PathBuf);
        impl Drop for TempDir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = TempDir(
            std::env::temp_dir().join(format!("caelestia-rec-fonts-{}-{id}", std::process::id())),
        );
        let _ = std::fs::create_dir_all(&dir.0);
        let kde = dir.0.join("kdeglobals");
        let shell = dir.0.join("shell.json");
        let tokens = dir.0.join("shell-tokens.json");
        let _ = std::fs::write(
            &kde,
            "[General]\nfont=Adwaita Sans,13,-1,5,400\nfixed=Hack,11,-1,5,400\n",
        );
        let _ = std::fs::write(&tokens, r#"{"font":{"family":{"sans":"TokenDefault"}}}"#);
        let _ = std::fs::write(
            &shell,
            r#"{"appearance":{"font":{"body":{"family":"Google Sans Flex"},"followSystemScale":false,"scale":1.15},"anim":{"enabled":false,"durations":{"scale":0.5}}},"unrelatedSecret":"ignore"}"#,
        );
        let appearance = AppearanceHints::load_system_or_default(&kde, &shell, &tokens);
        assert_eq!(appearance.fonts.body.as_deref(), Some("Google Sans Flex"));
        assert_eq!(appearance.fonts.mono.as_deref(), Some("Hack"));
        assert_eq!(appearance.fonts.body_size_pt, Some(13.0));
        assert!(!appearance.fonts.follow_system_scale);
        assert!((appearance.fonts.scale - 1.15).abs() < 0.001);
        assert!(!appearance.anim.enabled);
        assert!((appearance.anim.scale - 0.5).abs() < 0.001);

        let _ = std::fs::write(
            &shell,
            r#"{"appearance":{"font":{"body":{"family":"KeptFont"},"scale":"bad"},"anim":{"enabled":false}}}"#,
        );
        let partial = AppearanceHints::load_system_or_default(&kde, &shell, &tokens);
        assert_eq!(partial.fonts.body.as_deref(), Some("KeptFont"));
        assert!((partial.fonts.scale - 1.0).abs() < 0.001);
        assert!(!partial.anim.enabled);

        let fallback = AppearanceHints::load_system_or_default(
            Path::new("/nonexistent/kdeglobals"),
            Path::new("/nonexistent/shell.json"),
            Path::new("/nonexistent/tokens.json"),
        );
        assert_eq!(fallback.fonts.body, None);
        assert!(fallback.fonts.follow_system_scale);
        assert!(fallback.anim.enabled);
    }

    #[test]
    fn parses_motion_tokens_failsafely_and_samples_bezier_with_overshoot() {
        let curve = BezierCurve::from_qt_array(&[0.10, 0.95, 0.15, 1.08, 1.0, 1.0]);
        assert!(curve.is_some());
        if let Some(c) = curve {
            assert_eq!(c.sample(0.0), 0.0);
            assert_eq!(c.sample(1.0), 1.0);
            assert_eq!(c.sample(f32::NAN), 0.0);
            assert!(c.sample(0.6) > 0.9);
        }
        assert!(BezierCurve::from_qt_array(&[0.1, 0.2, 0.3]).is_none());
        assert!(BezierCurve::from_qt_array(&[f32::NAN, 0.2, 0.3, 1.0]).is_none());
        assert!(
            BezierCurve::from_qt_array(&[
                0.1, 0.2, 0.3, 0.4, 0.8, 0.5, 0.5, 0.6, 0.7, 0.8, 0.5, 1.0
            ])
            .is_none()
        );
        assert!(
            BezierCurve::from_qt_array(&[
                0.1, 0.2, 0.3, 0.4, 0.5, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0, 1.0, 0.1, 0.2, 0.3, 0.4,
                1.0, 1.0
            ])
            .is_none()
        );

        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        struct TempDir(std::path::PathBuf);
        impl Drop for TempDir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = TempDir(
            std::env::temp_dir().join(format!("caelestia-rec-motion-{}-{id}", std::process::id())),
        );
        let _ = std::fs::create_dir_all(&dir.0);
        let tokens = dir.0.join("shell-tokens.json");
        let _ = std::fs::write(
            &tokens,
            r#"{"appearance":{"curves":{"expressiveFastSpatial":"bad","expressiveDefaultEffects":[0.2,0.9,0.3,1.0,1.0,1.0],"emphasized":[0.05,0,0.133,0.06,0.167,0.4,0.208,0.82,0.25,1,1,1]},"animDurations":{"small":180,"expressiveFastSpatial":400,"expressiveSlowSpatial":99999},"rounding":{"small":10,"full":500},"padding":{"extraExtraLarge":30}}}"#,
        );
        let app = AppearanceHints::load_system_or_default(
            Path::new("/nonexistent/kde"),
            Path::new("/nonexistent/shell.json"),
            &tokens,
        );
        assert_eq!(
            app.anim.curves.expressive_fast_spatial,
            MotionCurves::default().expressive_fast_spatial
        );
        assert_eq!(
            app.anim.curves.expressive_default_effects,
            BezierCurve::new(0.2, 0.9, 0.3, 1.0)
        );
        assert!((app.anim.curves.emphasized.sample(0.167) - 0.4).abs() < 0.01);
        assert!(app.anim.curves.emphasized.sample(0.5) > 0.85);
        assert_eq!(app.anim.durations.small, 180);
        assert_eq!(app.anim.durations.expressive_fast_spatial, 400);
        assert_eq!(app.anim.durations.expressive_slow_spatial, 2000);
        assert_eq!(app.rounding.small, 10.0);
        assert_eq!(app.rounding.full, 500.0);
        assert_eq!(app.padding.extra_extra_large, 30.0);
        let (spec_dur, spec_curve) = app.anim.spec(AnimType::StandardSmall);
        assert!((spec_dur - 0.18).abs() < 0.001);
        assert_eq!(spec_curve, app.anim.curves.standard);
        assert!((app.anim.effective_duration_s(400) - 0.4).abs() < 0.001);
        let mut disabled = app.anim;
        disabled.enabled = false;
        assert_eq!(disabled.effective_duration_s(400), 0.0);
        assert_eq!(disabled.spec(AnimType::FastSpatial).0, 0.0);
    }
}
