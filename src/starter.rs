//! Starter boards: ready-made layouts with labeled sections to fill in. Each section is a frame
//! with empty slots (drop a picture on one to fill it) and a note with what to collect.
//!
//! The labels inside a starter board are plain English. They become the board's own text, the
//! way a title typed by the artist would, so they stay as written.

use crate::board::{Board, Item, Kind};

/// Size of one section, in world units.
const W: f32 = 640.0;
const H: f32 = 420.0;
/// Space between sections.
const GAP: f32 = 40.0;
/// Inset of the slots and the note from the section's edge.
const INSET: f32 = 20.0;
/// Height of the empty slots inside a section.
const SLOT_H: f32 = 200.0;
/// Room under the slots for the note.
const NOTE_ROOM: f32 = 110.0;

/// The starter boards the Boards window can create.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Starter {
    Physics,
    Racing,
}

impl Starter {
    /// The name the board folder is made from.
    pub fn name(self) -> &'static str {
        match self {
            Starter::Physics => "Physics destruction",
            Starter::Racing => "Racing",
        }
    }

    /// The board this starter creates.
    pub fn board(self) -> Board {
        match self {
            Starter::Physics => physics(),
            Starter::Racing => racing(),
        }
    }
}

/// One section of a starter board: a title, the empty slots in it, and what to collect.
struct Section {
    title: &'static str,
    slots: &'static [&'static str],
    note: &'static str,
}

/// Lays sections out in rows of three and turns them into a board.
fn build(sections: &[Section]) -> Board {
    let mut board = Board {
        next_id: 1,
        ..Board::default()
    };
    for (n, section) in sections.iter().enumerate() {
        let col = (n % 3) as f32;
        let row = (n / 3) as f32;
        let origin = [col * (W + GAP), row * (H + GAP)];
        push(&mut board, origin, [W, H], Kind::Frame { title: section.title.into() });

        let count = section.slots.len().max(1) as f32;
        let slot_w = (W - 2.0 * INSET - (count - 1.0) * 10.0) / count;
        for (i, label) in section.slots.iter().enumerate() {
            let x = origin[0] + INSET + i as f32 * (slot_w + 10.0);
            push(
                &mut board,
                [x, origin[1] + INSET + 30.0],
                [slot_w, SLOT_H],
                Kind::Placeholder { label: (*label).into() },
            );
        }

        push(
            &mut board,
            [origin[0] + INSET, origin[1] + H - NOTE_ROOM],
            [W - 2.0 * INSET, NOTE_ROOM - INSET],
            Kind::Note { text: section.note.into(), color: 0 },
        );
    }
    board
}

fn push(board: &mut Board, pos: [f32; 2], size: [f32; 2], kind: Kind) {
    let id = board.next_id;
    board.next_id += 1;
    board.items.push(Item {
        id,
        pos,
        size,
        kind,
        ..Item::default()
    });
}

/// Physics destruction: a prop from intact to shattered, with the collisions that drive it.
pub fn physics() -> Board {
    build(&[
        Section {
            title: "1 · Intact prop",
            slots: &["Full-size reference", "Material close-up"],
            note: "What it's made of, its weight and size, and where it's joined or hinged.",
        },
        Section {
            title: "2 · Impact",
            slots: &["Hit from the side", "Hit from above"],
            note: "What hits it, how fast and from which direction, and where the force lands.",
        },
        Section {
            title: "3 · Fracture pattern",
            slots: &["Radial cracks", "Shatter", "Split along seams"],
            note: "Weak points, joints, and the grain or direction a break follows.",
        },
        Section {
            title: "4 · Collisions",
            slots: &["Simple shapes", "Shard colliders"],
            note: "Boxes, spheres or convex hulls for each piece, and how close pieces rest \
                   before they settle.",
        },
        Section {
            title: "5 · Debris",
            slots: &["Shard shapes", "Scatter distance"],
            note: "Piece sizes, how far they fly, what bounces, and what stays put.",
        },
        Section {
            title: "6 · Damage stages",
            slots: &["25% damage", "50% damage", "75% damage"],
            note: "The same prop at each stage, so the wear and breaking stay consistent.",
        },
        Section {
            title: "7 · Dust, sound and settle",
            slots: &["Dust cloud", "Final rest pose"],
            note: "Dust and smoke, sound cues, and how the pieces settle to rest.",
        },
    ])
}

/// Racing: a car, its track and the look of a race, from pit to crash.
pub fn racing() -> Board {
    build(&[
        Section {
            title: "1 · Car and livery",
            slots: &["Full-size reference", "Paint and sponsors"],
            note: "Body shape, number plates, sponsor graphics, and the paint finish.",
        },
        Section {
            title: "2 · Track and surface",
            slots: &["Aerial view", "Corners", "Surface texture"],
            note: "Asphalt, curbs, gravel runoff and the lines painted on the road.",
        },
        Section {
            title: "3 · Lighting and weather",
            slots: &["Time of day", "Rain or haze"],
            note: "Sun angle, shadows, wet reflections and the color of the sky.",
        },
        Section {
            title: "4 · Motion and camera",
            slots: &["Chase shot", "Low shot", "Pan shot"],
            note: "Speed lines, motion blur, dust and tire smoke, and camera framing.",
        },
        Section {
            title: "5 · Crash and damage",
            slots: &["Crumpled panels", "Glass and sparks"],
            note: "Damage stages, debris scatter and the sparks and smoke that follow.",
        },
        Section {
            title: "6 · Pit and crowd",
            slots: &["Pit lane", "Crew and stands"],
            note: "Context shots: the pit, the crew at work and the crowd in the stands.",
        },
    ])
}
