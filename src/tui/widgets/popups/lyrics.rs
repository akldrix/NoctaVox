use ratatui::{
    layout::{Alignment, Constraint, Layout, Rect},
    style::Stylize,
    text::{Line, Text},
    widgets::{Block, Padding, Paragraph, StatefulWidget, Widget, Wrap},
};

use crate::{tui::widgets::POPUP_PADDING, ui_state::UiState};
pub struct LyricsPopup;

impl StatefulWidget for LyricsPopup {
    type State = UiState;
    fn render(
        self,
        area: ratatui::prelude::Rect,
        buf: &mut ratatui::prelude::Buffer,
        state: &mut Self::State,
    ) {
        let theme = state.theme.get_display_theme(true);
        let block = Block::bordered()
            .border_type(theme.border_type)
            .border_style(theme.border)
            .title(" Lyrics ")
            .title_bottom(" [↑/↓] Scroll  [Esc] Close ")
            .title_alignment(Alignment::Center)
            .padding(POPUP_PADDING)
            .bg(theme.bg);
        let inner = block.inner(area);
        block.render(area, buf);

        let [header, lyrics_area] =
            Layout::vertical([Constraint::Length(3), Constraint::Fill(1)]).areas(inner);

        let heading = Text::from(vec![
            Line::from(state.popup.lyrics.title.as_str())
                .fg(theme.text_primary)
                .bold(),
            Line::from(state.popup.lyrics.artist.as_str()).fg(theme.text_muted),
        ]);

        Paragraph::new(heading)
            .alignment(Alignment::Center)
            .render(header, buf);

        let lyrics = state
            .popup
            .lyrics
            .text
            .as_deref()
            .unwrap_or("No embedded lyrics found.");

        Paragraph::new(lyrics)
            .fg(theme.text_primary)
            .wrap(Wrap { trim: false })
            .scroll((state.popup.lyrics.scroll, 0))
            .render(lyrics_area, buf);
    }
}
