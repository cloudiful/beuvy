use bevy::{camera::CameraUpdateSystems, prelude::*, ui::UiSystems};

#[derive(Component, Clone, Copy, Debug)]
#[require(Node)]
pub struct WorldAnchor {
    pub target: Entity,
    pub camera: Entity,
    pub offset: Vec2,
}

impl WorldAnchor {
    pub const fn new(target: Entity, camera: Entity) -> Self {
        Self {
            target,
            camera,
            offset: Vec2::ZERO,
        }
    }

    pub const fn with_offset(mut self, offset: Vec2) -> Self {
        self.offset = offset;
        self
    }
}

pub(super) fn install(app: &mut App) {
    app.add_systems(
        PostUpdate,
        project
            .after(CameraUpdateSystems)
            .after(TransformSystems::Propagate)
            .before(UiSystems::Propagate),
    );
}

fn project(
    mut commands: Commands,
    scale: Option<Res<UiScale>>,
    transforms: Query<&GlobalTransform>,
    cameras: Query<(&Camera, &GlobalTransform)>,
    mut anchors: Query<(
        Entity,
        &WorldAnchor,
        Option<&UiTargetCamera>,
        &mut Node,
        &mut Visibility,
    )>,
) {
    let scale = scale.map_or(1., |s| s.0);
    for (entity, anchor, current, mut node, mut visibility) in &mut anchors {
        if current.is_none_or(|c| c.0 != anchor.camera) {
            commands
                .entity(entity)
                .insert(UiTargetCamera(anchor.camera));
        }
        let position = (|| {
            let (camera, transform) = cameras.get(anchor.camera).ok()?;
            let target = transforms.get(anchor.target).ok()?;
            let rect = camera.logical_viewport_rect()?;
            let point = camera
                .world_to_viewport(transform, target.translation())
                .ok()?;
            (camera.is_active && rect.contains(point) && scale > 0.)
                .then(|| (point - rect.min) / scale + anchor.offset)
        })();
        let Some(point) = position else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        if node.position_type != PositionType::Absolute
            || node.left != px(point.x)
            || node.top != px(point.y)
        {
            node.position_type = PositionType::Absolute;
            node.left = px(point.x);
            node.top = px(point.y);
        }
    }
}
