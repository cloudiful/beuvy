#[allow(dead_code)]
mod support;

use bevy::prelude::*;

fn main() {
    let mut app = App::new();
    support::add_demo_plugins(&mut app, "Beuvy TSX controls");
    support::react::add_controls(&mut app);
    app.run();
}
