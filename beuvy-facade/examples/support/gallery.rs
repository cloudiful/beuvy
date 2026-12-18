use bevy::{
    diagnostic::FrameCount,
    prelude::*,
    render::view::window::screenshot::{Screenshot, ScreenshotCaptured},
    time::TimeUpdateStrategy,
};
use std::{path::PathBuf, time::Duration};

pub fn install(app: &mut App) {
    let Some(path) = std::env::var_os("BEUVY_CAPTURE").map(PathBuf::from) else {
        return;
    };
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
        1.0 / 60.0,
    )))
    .add_systems(
        PostUpdate,
        move |mut commands: Commands, frame: Res<FrameCount>| {
            if frame.0 == 60 {
                let path = path.clone();
                commands.spawn(Screenshot::primary_window()).observe(
                    move |shot: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>| {
                        shot.image
                            .clone()
                            .try_into_dynamic()
                            .expect("convert gallery screenshot")
                            .to_rgb8()
                            .save(&path)
                            .expect("save gallery screenshot");
                        exit.write(AppExit::Success);
                    },
                );
            }
        },
    );
}
