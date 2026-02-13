use ratatui::{
    layout::Rect,
    style::{Color, Style},
    widgets::{Block, Borders, List, ListItem},
    Frame,
};

use crate::models::lesson::Lesson;

pub struct LessonSelection {
    lessons: Vec<Lesson>,
    selected: usize,
}

#[allow(dead_code)]
impl LessonSelection {
    pub fn new(lessons: Vec<Lesson>) -> Self {
        Self {
            lessons,
            selected: 0,
        }
    }

    pub fn render(&self, frame: &mut Frame, area: Rect) {
        let block = Block::default()
            .title("Select a Lesson")
            .borders(Borders::ALL);

        let items: Vec<ListItem> = self
            .lessons
            .iter()
            .enumerate()
            .map(|(i, lesson)| {
                let style = if i == self.selected {
                    Style::default().bg(Color::Blue).fg(Color::White)
                } else {
                    Style::default()
                };

                ListItem::new(format!(
                    "{:2}. {} - {}",
                    lesson.level, lesson.title, lesson.description
                ))
                .style(style)
            })
            .collect();

        let list = List::new(items).block(block);
        frame.render_widget(list, area);
    }

    pub fn next(&mut self) {
        if !self.lessons.is_empty() {
            self.selected = (self.selected + 1) % self.lessons.len();
        }
    }

    pub fn previous(&mut self) {
        if !self.lessons.is_empty() {
            if self.selected == 0 {
                self.selected = self.lessons.len() - 1;
            } else {
                self.selected -= 1;
            }
        }
    }

    pub fn selected_lesson(&self) -> Option<&Lesson> {
        self.lessons.get(self.selected)
    }

    pub fn lessons(&self) -> &Vec<Lesson> {
        &self.lessons
    }

    pub fn selected(&self) -> usize {
        self.selected
    }
}
