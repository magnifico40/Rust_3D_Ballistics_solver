use bevy::prelude::*;
use bevy_panorbit_camera::{PanOrbitCamera, PanOrbitCameraPlugin};
use bevy_egui::EguiPlugin;
use std::fs;
use std::path::Path;
use serde::Deserialize;
use rand::Rng;

mod constants;
mod components;
mod physics;
mod gui;

use components::*;
use constants::*;
use gui::*;
use physics::*;

fn main() {
    let available_ammo = load_available_ammo();
    

    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(PanOrbitCameraPlugin)
        .add_plugins(EguiPlugin)
        .insert_resource(ClearColor(Color::rgb(0.4, 0.7, 1.0)))  //tło
        .insert_resource(Environment::new(0.0, 0.0, 52.0, 15.0, 1013.0))
        .insert_resource(AmmoStorage(available_ammo))
        .init_resource::<GuiState>()
        .insert_resource(AmbientLight {
            color: Color::WHITE,
            brightness: 500.0,
        }) 
        .add_systems(Startup, setup_scene)
        .add_systems(Update, (draw_gui, draw_gizmos))
        .add_systems(FixedUpdate, move_projectiles)
        .run();
}

fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    asset_server: Res<AssetServer>,
) {
    commands.spawn(PbrBundle {
        mesh: meshes.add(Plane3d::default().mesh().size(50000.0, 50000.0)),
        material: materials.add(Color::rgb(0.3, 0.7, 0.3)),
        ..default()
    });

    let tree_handle = asset_server.load("tree.glb#Scene0");
    let mut rng = rand::thread_rng();

    for _ in 0..100 {
        let x: f32 = rng.gen_range(-22000.0..22000.0);
        let z: f32 = rng.gen_range(-22000.0..22000.0);
        
        if x.abs() < 2000.0 && z.abs() < 2000.0 { continue; }

        let scale = 500.0; 
        let rotation = rng.gen_range(0.0..std::f32::consts::TAU);

        commands.spawn(SceneBundle {
            scene: tree_handle.clone(),
            transform: Transform::from_xyz(x, 1500.0, z)
                .with_rotation(Quat::from_rotation_y(rotation))
                .with_scale(Vec3::splat(scale)),
            ..default()
        });
    }

    commands.spawn((
        Camera3dBundle {
            transform: Transform::from_xyz(-35000.0, 35000.0, 0.0).looking_at(Vec3::ZERO, Vec3::Y),
            ..default()
        },
        PanOrbitCamera::default(),
    ));
}

fn move_projectiles(
    mut commands: Commands,
    mut query: Query<(Entity, &mut Transform, &mut ProjectileState, &mut PathTrail, &ActiveAmmo, &Environment)>,
) {
    let dt = SIMULATION_DT;
    let simulation_speed = 10; 

    for (entity, mut transform, mut state, mut trail, active_ammo, env) in query.iter_mut() {
        if state.position.y >= 0.0 {
            for _ in 0..simulation_speed {
                if state.position.y < 0.0 { break; }
                let next_state = rk4_step(&state, &active_ammo.0, env, dt);
                *state = next_state;
            }

            trail.points.push(state.position);
            transform.translation = state.position;

            if state.velocity.length_squared() > 1.0 {
                transform.look_to(state.velocity.normalize(), Vec3::Y);
            }
        } else {
            commands.entity(entity).despawn();
        }
    }
}
fn draw_gizmos(mut gizmos: Gizmos, query: Query<&PathTrail>, gui_state: Res<GuiState>) {
    let target = Vec3::new(gui_state.target_x, 0.0, gui_state.target_z);
    let x_size = 500.0; 
    let red = Color::RED;
    
    //X-end
    gizmos.line(
        target + Vec3::new(-x_size, 0.1, -x_size),
        target + Vec3::new(x_size, 0.1, x_size),
        red,
    );
    gizmos.line(
        target + Vec3::new(x_size, 0.1, -x_size),
        target + Vec3::new(-x_size, 0.1, x_size),
        red,
    );
    
    //X-start
    let start_pos = Vec3::ZERO;
    gizmos.line(
        start_pos + Vec3::new(-x_size, 0.1, -x_size),
        start_pos + Vec3::new(x_size, 0.1, x_size),
        Color::WHITE,
    );
    gizmos.line(
        start_pos + Vec3::new(x_size, 0.1, -x_size),
        start_pos + Vec3::new(-x_size, 0.1, x_size),
        Color::WHITE,
    );
    //slad
    for trail in query.iter() {
        if trail.points.len() > 1 {
            gizmos.linestrip(trail.points.clone(), Color::YELLOW);
        }
    }
}


fn load_available_ammo() -> Vec<(String, AmmoParam)> {
    let mut ammo_list = Vec::new();
    let ammo_dir = Path::new("ammo");
    
    if !ammo_dir.exists() {
        let _ = fs::create_dir("ammo");
    }
    
    let Ok(files) = fs::read_dir(ammo_dir) else {
        return ammo_list;
    };
    
    for entry in files.flatten() {
        let path = entry.path();
        
        if path.extension().and_then(|s| s.to_str()) != Some("json") {
            continue;
        }

        let Ok(content) = fs::read_to_string(&path) else {
            continue;
        };
        
        let Ok(config) = serde_json::from_str::<AmmoConfig>(&content) else {
            continue;
        };

        let name = path.file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "unknown".to_string());

        ammo_list.push((name, AmmoParam::new(config)));
    }
    
    ammo_list 
}