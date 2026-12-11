// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

use super::{Renderer, Spot};

#[path = "../../../capsule_terminal/src/world/click.rs"]
mod click;

pub(super) struct World {
    dmg: Damage,
    scene: Option<Renderer>,
    held: Held,
    used: Option<Spot>,
}

struct Held {
    bits: u8,
    goal: Option<(f32, Option<Spot>, bool)>,
}

struct Damage {
    cell: (u32, u32),
}

impl World {
    pub(super) fn painted() -> Self {
        Self {
            dmg: Damage { cell: (5, 10) },
            scene: Some(Renderer::new(243, 66)),
            held: Held { bits: 0, goal: None },
            used: None,
        }
    }

    pub(super) fn press(&mut self, event: &super::InputEvent) -> bool {
        self.click(event)
    }

    pub(super) fn destination(&mut self) -> Option<(f32, Option<Spot>)> {
        self.follow_goal();
        self.held.goal.map(|(x, spot, _)| (x, spot))
    }

    fn overlaid(&self) -> bool {
        self.used.is_some()
    }

    fn use_spot(&mut self, spot: Spot) {
        self.used = Some(spot);
    }
}
