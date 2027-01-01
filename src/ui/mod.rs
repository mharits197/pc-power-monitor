pub mod chart;
pub mod theme;

use iced::{
    mouse,
    widget::canvas::{self, Action, Event, Frame, Geometry, Path, Program},
    Color, Point, Rectangle, Size,
};

/// Scalloped receipt edge: paper strip with circular notches along top or bottom.
pub struct Scallop {
    pub top: bool,
}

impl<Message> Program<Message, iced::Theme> for Scallop {
    type State = ();

    fn update(
        &self,
        _state: &mut Self::State,
        _event: &Event,
        _bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        None
    }

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let w = bounds.width;
        let h = bounds.height;
        frame.fill_rectangle(Point::ORIGIN, bounds.size(), theme::surface());
        let cy = if self.top { 0.0 } else { h };
        let mut x = 5.0;
        while x < w + 5.0 {
            frame.fill(&Path::circle(Point::new(x, cy), 4.5), theme::bg());
            x += 10.0;
        }
        vec![frame.into_geometry()]
    }
}

/// Horizontal dashed rule (receipt separator).
pub struct Dashed {
    pub color: Color,
    pub thickness: f32,
    pub dash: f32,
    pub gap: f32,
}

impl<Message> Program<Message, iced::Theme> for Dashed {
    type State = ();

    fn update(
        &self,
        _state: &mut Self::State,
        _event: &Event,
        _bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        None
    }

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let mut x = 0.0;
        let step = (self.dash + self.gap).max(1.0);
        while x < bounds.width {
            frame.fill_rectangle(
                Point::new(x, 0.0),
                Size::new(self.dash.min(bounds.width - x), self.thickness),
                self.color,
            );
            x += step;
        }
        vec![frame.into_geometry()]
    }
}

/// Dotted leader between a receipt line label and its value.
pub struct Dots {
    pub color: Color,
}

impl<Message> Program<Message, iced::Theme> for Dots {
    type State = ();

    fn update(
        &self,
        _state: &mut Self::State,
        _event: &Event,
        _bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        None
    }

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let mut x = 0.0;
        while x < bounds.width {
            frame.fill_rectangle(Point::new(x, 0.0), Size::new(1.5, 1.5), self.color);
            x += 4.0;
        }
        vec![frame.into_geometry()]
    }
}

pub fn scallop<Message>(
    top: bool,
) -> canvas::Canvas<Scallop, Message, iced::Theme, iced::Renderer> {
    canvas::Canvas::new(Scallop { top })
}

pub fn dashed<Message>(
    color: Color,
    thickness: f32,
) -> canvas::Canvas<Dashed, Message, iced::Theme, iced::Renderer> {
    canvas::Canvas::new(Dashed {
        color,
        thickness,
        dash: 4.0,
        gap: 4.0,
    })
}

pub fn dashed_custom<Message>(
    color: Color,
    thickness: f32,
    dash: f32,
    gap: f32,
) -> canvas::Canvas<Dashed, Message, iced::Theme, iced::Renderer> {
    canvas::Canvas::new(Dashed {
        color,
        thickness,
        dash,
        gap,
    })
}

pub fn dots<Message>(color: Color) -> canvas::Canvas<Dots, Message, iced::Theme, iced::Renderer> {
    canvas::Canvas::new(Dots { color })
}
