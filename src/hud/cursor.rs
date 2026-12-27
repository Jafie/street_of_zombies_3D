//! The mouse cursor: a red dot, to aim with. The cursor of the system is hidden in `main.rs`.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::game::GameSet;

const DOT_SIZE: f32 = 14.0;
const DOT_COLOR: Color = Color::srgb(1.0, 0.0, 0.0);
/// A thin dark edge, to see the dot over something red
const EDGE_WIDTH: f32 = 1.5;
const EDGE_COLOR: Color = Color::srgba(0.0, 0.0, 0.0, 0.7);
/// Over everything else, the controls of the sound included
const CURSOR_Z_INDEX: GlobalZIndex = GlobalZIndex(3);

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, spawn_cursor_system)
        .add_systems(Update, follow_mouse_system.in_set(GameSet::Presentation));
}

/// Marks the red dot
#[derive(Component)]
struct CursorDot;

fn spawn_cursor_system(mut commands: Commands) {
    commands.spawn((
        CursorDot,
        Node {
            position_type: PositionType::Absolute,
            width: Val::Px(DOT_SIZE),
            height: Val::Px(DOT_SIZE),
            border: UiRect::all(Val::Px(EDGE_WIDTH)),
            border_radius: BorderRadius::MAX,
            ..Default::default()
        },
        BackgroundColor(DOT_COLOR),
        BorderColor::all(EDGE_COLOR),
        CURSOR_Z_INDEX,
        // The clicks go to what is below
        Pickable::IGNORE,
        Visibility::Hidden,
    ));
}

/// Center the dot on the mouse, and hide it while the mouse is out of the window
fn follow_mouse_system(
    window: Query<&Window, With<PrimaryWindow>>,
    ui_scale: Res<UiScale>,
    dot: Single<(&mut Node, &mut Visibility), With<CursorDot>>,
) {
    let (mut node, mut visibility) = dot.into_inner();
    let mouse_position = window.single().ok().and_then(Window::cursor_position);

    if let Some(position) = mouse_position {
        let position = position / ui_scale.0;
        node.left = Val::Px(position.x - DOT_SIZE / 2.0);
        node.top = Val::Px(position.y - DOT_SIZE / 2.0);
    }
    visibility.set_if_neq(if mouse_position.is_some() {
        Visibility::Visible
    } else {
        Visibility::Hidden
    });
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;

    /// The dot, with the mouse at a position of a 200 x 100 window
    fn dot_with_mouse_at(position: Option<Vec2>) -> (Node, Visibility) {
        let mut world = World::new();
        world.init_resource::<UiScale>();
        let mut window = Window {
            resolution: (200, 100).into(),
            ..Default::default()
        };
        window.set_cursor_position(position);
        world.spawn((window, PrimaryWindow));
        world.run_system_once(spawn_cursor_system).unwrap();
        world.run_system_once(follow_mouse_system).unwrap();

        let (node, visibility) = world
            .query_filtered::<(&Node, &Visibility), With<CursorDot>>()
            .single(&world)
            .unwrap();
        (node.clone(), *visibility)
    }

    #[test]
    fn dot_is_centered_on_the_mouse() {
        let (node, visibility) = dot_with_mouse_at(Some(Vec2::new(50.0, 30.0)));

        assert_eq!(node.left, Val::Px(50.0 - DOT_SIZE / 2.0));
        assert_eq!(node.top, Val::Px(30.0 - DOT_SIZE / 2.0));
        assert_eq!(visibility, Visibility::Visible);
    }

    #[test]
    fn dot_is_hidden_without_mouse() {
        assert_eq!(dot_with_mouse_at(None).1, Visibility::Hidden);
    }
}
