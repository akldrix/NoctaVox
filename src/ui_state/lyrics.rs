use crate::key_handler::Incrementor;
use crate::{
    SimpleSong,
    library::{LongSong, SongDatabase, SongInfo},
    ui_state::UiState,
};
use std::{path::Path, sync::Arc};

#[derive(Default)]
pub struct LyricsState {
    pub song_id: Option<u64>,
    pub title: String,
    pub artist: String,
    pub text: Option<String>,
    pub scroll: u16,
}

impl LyricsState {
    pub fn set_lyrics(
        &mut self,
        song_id: u64,
        title: String,
        artist: String,
        text: Option<String>,
    ) {
        self.song_id = Some(song_id);
        self.title = title;
        self.artist = artist;

        self.text = text.and_then(|lyrics| {
            let lyrics = lyrics.trim();
            if lyrics.is_empty() {
                None
            } else {
                Some(lyrics.to_string())
            }
        });
        self.scroll = 0;
    }

    pub fn set_message(&mut self, message: String) {
        todo!()
    }
}

impl UiState {
    pub fn show_lyrics_popup(&mut self) -> anyhow::Result<()> {
        let Some(song) = self.get_now_playing().cloned() else {
            return Ok(());
        };
        let path = song.get_path()?;

        let lyrics = LongSong::extract_lyrics(Path::new(&path))?;

        self.popup.lyrics.set_lyrics(
            song.get_id(),
            song.get_title().to_string(),
            song.get_artist().to_string(),
            lyrics,
        );

        self.show_popup(super::PopupType::Lyrics);

        Ok(())
    }
}

impl UiState {
    pub fn scroll_lyrics(&mut self, direction: Incrementor) {
        match direction {
            Incrementor::Up => {
                self.popup.lyrics.scroll = self.popup.lyrics.scroll.saturating_sub(1);
            }

            Incrementor::Down => {
                self.popup.lyrics.scroll = self.popup.lyrics.scroll.saturating_add(1);
            }
        }
    }
}
