use std::f32::consts::{FRAC_PI_2, TAU};

use iced::widget::canvas::{self, Canvas, Frame, Geometry, Path, Stroke, path};
use iced::widget::{container, stack, text};
use iced::{Alignment, Color, Element, Font, Length, Point, Rectangle, Renderer, Theme};

pub fn health_ring_diameter(size_px: f32) -> f32 {
    (size_px * 6.2).clamp(112.0, 148.0)
}

pub fn health_ring<'a, M: 'a>(
    ratio: f32,
    label: String,
    accent: Color,
    track: Color,
    text_color: Color,
    font: Font,
    size_px: f32,
) -> Element<'a, M> {
    let diameter = health_ring_diameter(size_px);
    let ring = Canvas::new(RingProgram {
        ratio: ratio.clamp(0.0, 1.0),
        accent,
        track,
    })
    .width(Length::Fixed(diameter))
    .height(Length::Fixed(diameter));

    let caption = container(
        text(label)
            .font(font)
            .size(size_px * 1.25)
            .color(text_color),
    )
    .width(Length::Fixed(diameter))
    .height(Length::Fixed(diameter))
    .align_x(Alignment::Center)
    .align_y(Alignment::Center);

    stack![ring, caption].into()
}

struct RingProgram {
    ratio: f32,
    accent: Color,
    track: Color,
}

impl<M> canvas::Program<M> for RingProgram {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let center = Point::new(bounds.width * 0.5, bounds.height * 0.5);
        let stroke_w = 10.0;
        let radius = (bounds.width.min(bounds.height) - stroke_w) * 0.5;
        if radius <= 4.0 {
            return vec![frame.into_geometry()];
        }

        let track_path = Path::circle(center, radius);
        frame.stroke(
            &track_path,
            Stroke::default()
                .with_width(stroke_w)
                .with_color(self.track),
        );

        if self.ratio >= 0.995 {
            frame.stroke(
                &track_path,
                Stroke::default()
                    .with_width(stroke_w)
                    .with_color(self.accent),
            );
        } else if self.ratio > 0.005 {
            let start = -FRAC_PI_2;
            let sweep = TAU * self.ratio;
            let arc = Path::new(|b| {
                b.arc(path::Arc {
                    center,
                    radius,
                    start_angle: iced::Radians(start),
                    end_angle: iced::Radians(start + sweep),
                });
            });
            frame.stroke(
                &arc,
                Stroke::default()
                    .with_width(stroke_w)
                    .with_line_cap(canvas::LineCap::Round)
                    .with_color(self.accent),
            );
        }

        vec![frame.into_geometry()]
    }
}

use crate::components::motion::MotionTokens;

pub fn spinner<'a, M: 'a>(
    diameter: f32,
    stroke_w: f32,
    accent: Color,
    track: Color,
    phase: f32,
    motion: MotionTokens,
) -> Element<'a, M> {
    Canvas::new(SpinnerProgram {
        stroke_w,
        accent,
        track,
        phase,
        min_sweep: motion.spinner_min_sweep,
        max_sweep: motion.spinner_max_sweep,
    })
    .width(Length::Fixed(diameter))
    .height(Length::Fixed(diameter))
    .into()
}

pub fn spinner_angles(phase: f32, min_sweep: f32, max_sweep: f32) -> (f32, f32) {
    let p = if phase.is_finite() {
        phase.rem_euclid(1.0)
    } else {
        0.0
    };
    let base = -FRAC_PI_2 + p * TAU;
    let wave = 0.5 - 0.5 * (p * TAU).cos();
    let sweep = TAU * (min_sweep + max_sweep * wave);
    (base, base + sweep)
}

struct SpinnerProgram {
    stroke_w: f32,
    accent: Color,
    track: Color,
    phase: f32,
    min_sweep: f32,
    max_sweep: f32,
}

impl<M> canvas::Program<M> for SpinnerProgram {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let center = Point::new(bounds.width * 0.5, bounds.height * 0.5);
        let radius = (bounds.width.min(bounds.height) - self.stroke_w) * 0.5;
        if radius <= 1.0 {
            return vec![frame.into_geometry()];
        }

        let track_path = Path::circle(center, radius);
        frame.stroke(
            &track_path,
            Stroke::default()
                .with_width(self.stroke_w)
                .with_color(self.track),
        );

        let (start, end) = spinner_angles(self.phase, self.min_sweep, self.max_sweep);
        let arc = Path::new(|b| {
            b.arc(path::Arc {
                center,
                radius,
                start_angle: iced::Radians(start),
                end_angle: iced::Radians(end),
            });
        });
        frame.stroke(
            &arc,
            Stroke::default()
                .with_width(self.stroke_w)
                .with_line_cap(canvas::LineCap::Round)
                .with_color(self.accent),
        );

        vec![frame.into_geometry()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spinner_angles_handle_nan_and_wrap() {
        let (s_nan, e_nan) = spinner_angles(f32::NAN, 0.16, 0.50);
        assert!((s_nan + FRAC_PI_2).abs() < 1e-5);
        assert!(e_nan > s_nan);

        let (s0, e0) = spinner_angles(0.0, 0.16, 0.50);
        let (s1, e1) = spinner_angles(1.0, 0.16, 0.50);
        assert!((s0 - s1).abs() < 1e-5);
        assert!((e0 - e1).abs() < 1e-5);
    }
}
