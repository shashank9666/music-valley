use std::collections::HashSet;

const NOTE_NAMES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScaleKind {
    None,
    Major,
    Minor,
    Pentatonic,
    Blues,
    Dorian,
}

impl ScaleKind {
    pub fn label(self) -> &'static str {
        match self {
            ScaleKind::None => "Off",
            ScaleKind::Major => "Major",
            ScaleKind::Minor => "Natural Minor",
            ScaleKind::Pentatonic => "Pentatonic",
            ScaleKind::Blues => "Blues",
            ScaleKind::Dorian => "Dorian",
        }
    }

    pub fn all() -> [ScaleKind; 6] {
        [
            ScaleKind::None,
            ScaleKind::Major,
            ScaleKind::Minor,
            ScaleKind::Pentatonic,
            ScaleKind::Blues,
            ScaleKind::Dorian,
        ]
    }

    pub fn intervals(self) -> &'static [u8] {
        match self {
            ScaleKind::None => &[],
            ScaleKind::Major => &[0, 2, 4, 5, 7, 9, 11],
            ScaleKind::Minor => &[0, 2, 3, 5, 7, 8, 10],
            ScaleKind::Pentatonic => &[0, 2, 4, 7, 9],
            ScaleKind::Blues => &[0, 3, 5, 6, 7, 10],
            ScaleKind::Dorian => &[0, 2, 3, 5, 7, 9, 10],
        }
    }

    pub fn contains(self, midi: u8, root_pc: u8) -> bool {
        if self == ScaleKind::None {
            return false;
        }
        let interval = (midi % 12 + 12 - (root_pc % 12)) % 12;
        self.intervals().contains(&interval)
    }
}

pub fn detect_chord(active_notes: &HashSet<u8>) -> Option<String> {
    if active_notes.len() < 3 {
        return None;
    }
    let mut pcs: Vec<u8> = active_notes.iter().map(|&n| n % 12).collect();
    pcs.sort_unstable();
    pcs.dedup();
    if pcs.len() < 3 {
        return None;
    }

    for &root in &pcs {
        let mut intervals: Vec<u8> = pcs.iter().map(|&p| (p + 12 - root) % 12).collect();
        intervals.sort_unstable();
        let name = NOTE_NAMES[root as usize];
        let quality = match intervals.as_slice() {
            [0, 4, 7] => Some("Maj"),
            [0, 3, 7] => Some("Min"),
            [0, 3, 6] => Some("Dim"),
            [0, 4, 8] => Some("Aug"),
            [0, 2, 7] => Some("Sus2"),
            [0, 5, 7] => Some("Sus4"),
            [0, 4, 7, 10] => Some("7"),
            [0, 4, 7, 11] => Some("Maj7"),
            [0, 3, 7, 10] => Some("Min7"),
            _ => None,
        };
        if let Some(q) = quality {
            return Some(format!("{name} {q}"));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_c_major_and_a_minor() {
        let c_maj: HashSet<u8> = [60, 64, 67].into_iter().collect();
        assert_eq!(detect_chord(&c_maj).as_deref(), Some("C Maj"));

        let a_min: HashSet<u8> = [57, 60, 64].into_iter().collect();
        assert_eq!(detect_chord(&a_min).as_deref(), Some("A Min"));
    }

    #[test]
    fn scale_contains_expected_notes() {
        assert!(ScaleKind::Major.contains(60, 0)); // C in C Major
        assert!(ScaleKind::Major.contains(64, 0)); // E in C Major
        assert!(!ScaleKind::Major.contains(61, 0)); // C# not in C Major
    }
}
