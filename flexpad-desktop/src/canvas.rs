use crate::profile::Tile;
use crate::ui::inspector::pin_summary;
use crate::{i18n, texts};
use iced::widget::canvas::{self, Action, Cache, Canvas, Frame, Geometry, Path, Program, Stroke};
use iced::{Color, Element, Length, Point, Rectangle, Renderer, Size, Theme, mouse};
use std::cell::Cell;

// Constants

const TILE_SIZE: Size = Size::new(100.0, 60.0);
const GRID_SPACING: f32 = 30.0;
const DOT_RADIUS: f32 = 1.5;

// Messages

#[derive(Debug, Clone)]
pub enum CanvasMessage {
    SelectAndDrag(Option<String>),
    DragPosition(f32, f32),
    EndDrag,
}

// Program

pub struct GridProgram<'a> {
    pub tiles: &'a [Tile],
    pub selected_tile_id: Option<&'a str>,
    pub dragging: bool,
    pub highlighted_tile_ids: Vec<String>,
}

#[derive(Default)]
pub struct GridState {
    dots: Cache,
    dots_color: Cell<Option<Color>>,
}

impl GridProgram<'_> {
    fn tile_at(&self, position: Point) -> Option<&Tile> {
        self.tiles
            .iter()
            .rev()
            .find(|tile| tile_bounds(tile).contains(position))
    }
}

impl Program<CanvasMessage> for GridProgram<'_> {
    type State = GridState;

    fn mouse_interaction(
        &self,
        _state: &Self::State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if cursor
            .position_in(bounds)
            .is_some_and(|position| self.tile_at(position).is_some())
        {
            return mouse::Interaction::Pointer;
        }
        if self.dragging {
            return mouse::Interaction::Grabbing;
        }
        mouse::Interaction::default()
    }

    fn update(
        &self,
        _state: &mut Self::State,
        event: &iced::Event,
        bounds: Rectangle,
        cursor: iced::mouse::Cursor,
    ) -> Option<Action<CanvasMessage>> {
        let cursor_pos = cursor.position_in(bounds);

        match event {
            iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if let Some(pos) = cursor_pos {
                    let clicked_id = self.tile_at(pos).map(|tile| tile.id.clone());
                    return Some(
                        Action::publish(CanvasMessage::SelectAndDrag(clicked_id)).and_capture(),
                    );
                }
            }
            iced::Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if self.dragging
                    && let Some(pos) = cursor_pos
                {
                    return Some(
                        Action::publish(CanvasMessage::DragPosition(
                            snap_to_grid(pos.x),
                            snap_to_grid(pos.y),
                        ))
                        .and_capture(),
                    );
                }
            }
            iced::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                if self.dragging =>
            {
                return Some(Action::publish(CanvasMessage::EndDrag).and_capture());
            }
            _ => {}
        }
        None
    }

    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<Geometry> {
        let colors = crate::theme::canvas_colors(theme);

        // The cache only notices size changes, so a theme switch has to clear it.
        if state.dots_color.replace(Some(colors.dots)) != Some(colors.dots) {
            state.dots.clear();
        }
        let grid = state.dots.draw(renderer, bounds.size(), |frame| {
            frame.fill_rectangle(Point::ORIGIN, bounds.size(), colors.background);
            for x in grid_lines(bounds.width) {
                for y in grid_lines(bounds.height) {
                    frame.fill(&Path::circle(Point::new(x, y), DOT_RADIUS), colors.dots);
                }
            }
        });

        let mut frame = Frame::new(renderer, bounds.size());
        for tile in self.tiles {
            let rect_pos = Point::new(tile.x, tile.y);

            let box_path = Path::rectangle(rect_pos, TILE_SIZE);

            let is_selected = self.selected_tile_id == Some(tile.id.as_str());
            let is_highlighted = self.highlighted_tile_ids.contains(&tile.id);
            let (box_color, border_color) = if is_highlighted {
                (colors.highlighted, colors.highlighted_border)
            } else if is_selected {
                (colors.selected, colors.selected_border)
            } else {
                (colors.tile, colors.tile_border)
            };
            frame.fill(&box_path, box_color);

            let border_stroke = Stroke {
                style: canvas::stroke::Style::Solid(border_color),
                width: if is_highlighted {
                    3.5
                } else if is_selected {
                    2.5
                } else {
                    1.5
                },
                ..Stroke::default()
            };
            frame.stroke(&box_path, border_stroke);

            let pins_summary = pin_summary(tile);

            let display_name = shorten(&tile.display_name);

            let text_content = format!(
                "{}\n{}",
                display_name,
                i18n::format_text(texts::TILES_CANVAS_PINS, &[("pins", &pins_summary)])
            );
            let text = canvas::Text {
                content: text_content,
                position: Point::new(rect_pos.x + 8.0, rect_pos.y + 10.0),
                color: colors.tile_text,
                size: iced::Pixels(12.0),
                ..canvas::Text::default()
            };
            frame.fill_text(text);
        }

        vec![grid, frame.into_geometry()]
    }
}

// View

pub fn view_canvas<'a>(
    tiles: &'a [Tile],
    selected_tile_id: Option<&'a str>,
    dragging: bool,
    highlighted_tile_ids: Vec<String>,
) -> Element<'a, CanvasMessage> {
    Canvas::new(GridProgram {
        tiles,
        selected_tile_id,
        dragging,
        highlighted_tile_ids,
    })
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

// Geometry

fn tile_bounds(tile: &Tile) -> Rectangle {
    Rectangle::new(Point::new(tile.x, tile.y), TILE_SIZE)
}

fn snap_to_grid(position: f32) -> f32 {
    ((position / GRID_SPACING).round() * GRID_SPACING).max(0.0)
}

fn grid_lines(length: f32) -> impl Iterator<Item = f32> {
    (1..=u16::MAX)
        .map(|index| f32::from(index) * GRID_SPACING)
        .take_while(move |&position| position < length)
}

// Names

fn shorten(name: &str) -> String {
    if name.chars().count() > 14 {
        let start: String = name.chars().take(12).collect();
        format!("{start}...")
    } else {
        name.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Geometry

    #[test]
    fn grid_lines_start_one_spacing_in_and_stop_before_the_edge() {
        assert_eq!(grid_lines(0.0).count(), 0);
        assert_eq!(grid_lines(30.0).count(), 0);
        assert_eq!(grid_lines(61.0).collect::<Vec<_>>(), [30.0, 60.0]);
        assert_eq!(grid_lines(90.0).collect::<Vec<_>>(), [30.0, 60.0]);
    }

    #[test]
    fn positions_snap_to_the_grid_and_stay_inside() {
        assert_eq!(snap_to_grid(44.0), 30.0);
        assert_eq!(snap_to_grid(46.0), 60.0);
        assert_eq!(snap_to_grid(-20.0), 0.0);
    }

    // Names

    #[test]
    fn shorten_keeps_short_names_and_cuts_on_characters() {
        assert_eq!(shorten("Button 1"), "Button 1");
        assert_eq!(shorten("Lautstärke links"), "Lautstärke l...");
        assert_eq!(shorten("ääääääääääääääää"), "ääääääääääää...");
    }
}
