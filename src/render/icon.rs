//! A small set of original vector icons on a 24 unit grid.

use super::Shape;
use crate::color::Color;
use crate::geom::{vec2, Rect, Vec2};

/// Built in icons. They are drawn from vectors, so they stay sharp at any size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    ArrowUp,
    ArrowRight,
    Bell,
    Bolt,
    Check,
    ChevronDown,
    ChevronRight,
    Close,
    Copy,
    Heart,
    Home,
    Mic,
    Moon,
    Play,
    Plus,
    Search,
    Sliders,
    Stop,
    Sun,
    Terminal,
    User,
}

enum Part {
    Line(&'static [(f32, f32)]),
    /// Center, radius, start and sweep in turns.
    Arc((f32, f32), f32, f32, f32),
    Fill(&'static [(f32, f32)]),
}

use Part::{Arc, Fill, Line};

impl Icon {
    fn parts(self) -> &'static [Part] {
        match self {
            Icon::ArrowUp => &[
                Line(&[(12.0, 19.0), (12.0, 5.0)]),
                Line(&[(6.0, 11.0), (12.0, 5.0), (18.0, 11.0)]),
            ],
            Icon::ArrowRight => &[
                Line(&[(5.0, 12.0), (19.0, 12.0)]),
                Line(&[(13.0, 6.0), (19.0, 12.0), (13.0, 18.0)]),
            ],
            Icon::Bell => &[
                Line(&[(5.0, 17.0), (19.0, 17.0)]),
                Line(&[(6.5, 17.0), (6.5, 10.0)]),
                Line(&[(17.5, 10.0), (17.5, 17.0)]),
                Arc((12.0, 10.0), 5.5, 0.5, 0.5),
                Line(&[(10.0, 20.5), (14.0, 20.5)]),
            ],
            Icon::Bolt => &[Fill(&[
                (13.5, 2.0),
                (4.5, 13.5),
                (11.0, 13.5),
                (10.0, 22.0),
                (19.5, 10.0),
                (12.8, 10.0),
            ])],
            Icon::Check => &[Line(&[(4.5, 12.5), (9.5, 17.5), (19.5, 6.5)])],
            Icon::ChevronDown => &[Line(&[(6.0, 9.0), (12.0, 15.0), (18.0, 9.0)])],
            Icon::ChevronRight => &[Line(&[(9.0, 6.0), (15.0, 12.0), (9.0, 18.0)])],
            Icon::Close => &[
                Line(&[(6.0, 6.0), (18.0, 18.0)]),
                Line(&[(18.0, 6.0), (6.0, 18.0)]),
            ],
            Icon::Copy => &[
                Line(&[
                    (9.0, 9.0),
                    (20.0, 9.0),
                    (20.0, 20.0),
                    (9.0, 20.0),
                    (9.0, 9.0),
                ]),
                Line(&[
                    (5.0, 15.0),
                    (4.0, 15.0),
                    (4.0, 4.0),
                    (15.0, 4.0),
                    (15.0, 5.0),
                ]),
            ],
            Icon::Heart => &[Fill(&[
                (12.0, 20.5),
                (4.0, 12.8),
                (2.8, 9.0),
                (4.0, 5.6),
                (7.2, 4.0),
                (10.2, 4.9),
                (12.0, 7.2),
                (13.8, 4.9),
                (16.8, 4.0),
                (20.0, 5.6),
                (21.2, 9.0),
                (20.0, 12.8),
            ])],
            Icon::Home => &[
                Line(&[(3.5, 11.0), (12.0, 4.0), (20.5, 11.0)]),
                Line(&[(6.0, 10.0), (6.0, 20.0), (18.0, 20.0), (18.0, 10.0)]),
            ],
            Icon::Mic => &[
                Line(&[(9.0, 6.0), (9.0, 11.0)]),
                Line(&[(15.0, 6.0), (15.0, 11.0)]),
                Arc((12.0, 6.0), 3.0, 0.5, 0.5),
                Arc((12.0, 11.0), 3.0, 0.0, 0.5),
                Arc((12.0, 11.0), 6.5, 0.0, 0.5),
                Line(&[(12.0, 17.5), (12.0, 21.0)]),
            ],
            Icon::Moon => &[Line(&[
                (20.0, 14.5),
                (17.0, 15.5),
                (13.5, 14.8),
                (10.5, 12.5),
                (9.0, 9.0),
                (9.5, 4.0),
                (6.0, 6.0),
                (4.0, 10.5),
                (4.8, 15.0),
                (8.0, 18.8),
                (12.5, 20.2),
                (17.0, 18.8),
                (20.0, 14.5),
            ])],
            Icon::Play => &[Fill(&[(8.0, 5.0), (19.0, 12.0), (8.0, 19.0)])],
            Icon::Plus => &[
                Line(&[(12.0, 5.0), (12.0, 19.0)]),
                Line(&[(5.0, 12.0), (19.0, 12.0)]),
            ],
            Icon::Search => &[
                Arc((10.5, 10.5), 6.0, 0.0, 1.0),
                Line(&[(15.0, 15.0), (20.0, 20.0)]),
            ],
            Icon::Sliders => &[
                Line(&[(4.0, 7.0), (11.0, 7.0)]),
                Arc((14.0, 7.0), 2.5, 0.0, 1.0),
                Line(&[(17.0, 7.0), (20.0, 7.0)]),
                Line(&[(4.0, 17.0), (7.0, 17.0)]),
                Arc((10.0, 17.0), 2.5, 0.0, 1.0),
                Line(&[(13.0, 17.0), (20.0, 17.0)]),
            ],
            Icon::Stop => &[Fill(&[
                (7.0, 8.0),
                (8.0, 7.0),
                (16.0, 7.0),
                (17.0, 8.0),
                (17.0, 16.0),
                (16.0, 17.0),
                (8.0, 17.0),
                (7.0, 16.0),
            ])],
            Icon::Sun => &[
                Arc((12.0, 12.0), 4.0, 0.0, 1.0),
                Line(&[(12.0, 2.5), (12.0, 4.5)]),
                Line(&[(12.0, 19.5), (12.0, 21.5)]),
                Line(&[(2.5, 12.0), (4.5, 12.0)]),
                Line(&[(19.5, 12.0), (21.5, 12.0)]),
                Line(&[(5.3, 5.3), (6.7, 6.7)]),
                Line(&[(17.3, 17.3), (18.7, 18.7)]),
                Line(&[(5.3, 18.7), (6.7, 17.3)]),
                Line(&[(17.3, 6.7), (18.7, 5.3)]),
            ],
            Icon::Terminal => &[
                Line(&[(5.0, 7.0), (10.0, 12.0), (5.0, 17.0)]),
                Line(&[(12.0, 17.0), (19.0, 17.0)]),
            ],
            Icon::User => &[
                Arc((12.0, 8.0), 4.0, 0.0, 1.0),
                Arc((12.0, 21.0), 7.5, 0.5, 0.5),
            ],
        }
    }

    /// Shapes that draw the icon centered in `rect`.
    pub(crate) fn shapes(self, rect: Rect, color: Color) -> Vec<Shape> {
        let side = rect.w.min(rect.h);
        let unit = side / 24.0;
        let origin = rect.center() - vec2(side * 0.5, side * 0.5);
        let map = |&(x, y): &(f32, f32)| origin + vec2(x, y) * unit;
        let mut lines: Vec<Vec<Vec2>> = Vec::new();
        let mut out = Vec::new();
        for part in self.parts() {
            match part {
                Line(points) => lines.push(points.iter().map(map).collect()),
                Arc(center, radius, start, sweep) => {
                    lines.push(arc(map(center), radius * unit, *start, *sweep))
                }
                Fill(points) => out.push(Shape::Polygon {
                    points: points.iter().map(map).collect(),
                    paint: color.into(),
                }),
            }
        }
        if !lines.is_empty() {
            out.push(Shape::Path {
                lines,
                width: (1.9 * unit).max(1.2),
                color,
            });
        }
        out
    }
}

/// Points along a circular arc. Angles are in turns, clockwise from the x axis.
pub(crate) fn arc(center: Vec2, radius: f32, start: f32, sweep: f32) -> Vec<Vec2> {
    let steps = ((sweep.abs() * 40.0).ceil() as usize).max(2);
    (0..=steps)
        .map(|i| {
            let a = (start + sweep * i as f32 / steps as f32) * std::f32::consts::TAU;
            center + vec2(a.cos(), a.sin()) * radius
        })
        .collect()
}
