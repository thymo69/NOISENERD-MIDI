//! One MIDI file per part, parts with no notes skipped.

use noisenerd::analysis::bass::{BassCell, BassPattern};
use noisenerd::analysis::drums::{DrumPattern, LANE_COUNT};
use noisenerd::analysis::melody::MelodyPattern;
use noisenerd::midi;

#[test]
fn writes_one_file_per_part_with_notes() {
    let dir = std::env::temp_dir().join(format!("nn-midi-parts-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut cells = vec![[None; LANE_COUNT]; 16];
    cells[0][0] = Some(100);
    cells[4][1] = Some(90);
    let drums = DrumPattern { cells, counts: vec![[1; LANE_COUNT]; 16] };
    let mut bass_cells = vec![BassCell::Empty; 16];
    bass_cells[0] = BassCell::Note { midi: 36, velocity: 100, slide: false, ticks: None };
    bass_cells[1] = BassCell::Off;
    let bass = BassPattern { cells: bass_cells };
    let melody = MelodyPattern::empty(16);

    let files = midi::write_parts(&dir, "song: a/b", &drums, &bass, &melody, 120.0, &[0.0, 0.25, 0.5, 0.75]).unwrap();
    let names: Vec<_> = files.iter().map(|f| f.file_name().unwrap().to_string_lossy().into_owned()).collect();
    assert_eq!(names, ["song_ a_b-drums.mid", "song_ a_b-bass.mid"]);
    for f in &files {
        let bytes = std::fs::read(f).unwrap();
        let smf = midly::Smf::parse(&bytes).expect("valid MIDI file");
        let notes = smf.tracks[0]
            .iter()
            .filter(|e| matches!(e.kind, midly::TrackEventKind::Midi { message: midly::MidiMessage::NoteOn { .. }, .. }))
            .count();
        assert!(notes > 0, "{} has notes", f.display());
    }
    std::fs::remove_dir_all(&dir).ok();
}
