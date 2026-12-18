use crate::keymap::note_name;

#[derive(Debug, Clone)]
pub struct SongLesson {
    pub title: &'static str,
    pub difficulty: &'static str,
    pub notes: &'static [u8],
}

pub const SONGS: &[SongLesson] = &[
    SongLesson {
        title: "Mary Had a Little Lamb",
        difficulty: "Beginner",
        notes: &[64, 62, 60, 62, 64, 64, 64, 62, 62, 62, 64, 67, 67, 64, 62, 60, 62, 64, 64, 64, 64, 62, 62, 64, 62, 60],
    },
    SongLesson {
        title: "Twinkle Twinkle Little Star",
        difficulty: "Beginner",
        notes: &[60, 60, 67, 67, 69, 69, 67, 65, 65, 64, 64, 62, 62, 60],
    },
    SongLesson {
        title: "Ode to Joy",
        difficulty: "Beginner",
        notes: &[64, 64, 65, 67, 67, 65, 64, 62, 60, 60, 62, 64, 64, 62, 62],
    },
    SongLesson {
        title: "Jingle Bells (Chorus)",
        difficulty: "Intermediate",
        notes: &[64, 64, 64, 64, 64, 64, 64, 67, 60, 62, 64, 65, 65, 65, 65, 65, 64, 64, 64, 64, 62, 62, 64, 62, 67],
    },
    SongLesson {
        title: "Happy Birthday",
        difficulty: "Intermediate",
        notes: &[60, 60, 62, 60, 65, 64, 60, 60, 62, 60, 67, 65, 60, 60, 72, 69, 65, 64, 62, 70, 70, 69, 65, 67, 65],
    },
];

pub struct PracticeState {
    pub open: bool,
    pub selected_song: usize,
    pub step_index: usize,
    pub hits: u32,
    pub misses: u32,
    pub streak: u32,
    pub xp: u32,
}

impl Default for PracticeState {
    fn default() -> Self {
        Self {
            open: false,
            selected_song: 0,
            step_index: 0,
            hits: 0,
            misses: 0,
            streak: 0,
            xp: 0,
        }
    }
}

impl PracticeState {
    pub fn current_song(&self) -> &'static SongLesson {
        &SONGS[self.selected_song.min(SONGS.len() - 1)]
    }

    pub fn target_note(&self) -> Option<u8> {
        let song = self.current_song();
        song.notes.get(self.step_index).copied()
    }

    pub fn on_note_played(&mut self, midi: u8) {
        if !self.open {
            return;
        }
        if let Some(target) = self.target_note() {
            if midi == target {
                self.hits += 1;
                self.streak += 1;
                self.xp += 10;
                self.step_index += 1;
                if self.step_index >= self.current_song().notes.len() {
                    self.step_index = 0;
                    self.xp += 50; // Song completion bonus
                }
            } else {
                self.misses += 1;
                self.streak = 0;
            }
        }
    }

    pub fn accuracy(&self) -> f32 {
        let total = self.hits + self.misses;
        if total == 0 {
            100.0
        } else {
            (self.hits as f32 / total as f32) * 100.0
        }
    }

    pub fn reset_song(&mut self) {
        self.step_index = 0;
    }

    pub fn target_label(&self) -> String {
        self.target_note()
            .map(note_name)
            .unwrap_or_else(|| "Done!".to_string())
    }
}
