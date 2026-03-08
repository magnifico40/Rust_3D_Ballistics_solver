use bevy::prelude::*; 
use bevy_egui::{egui, EguiContexts};  
use crate::components::*;
use crate::physics::*;

#[derive(Resource)]
pub struct GuiState {
    pub target_x: f32,
    pub target_z: f32,
    pub wind_speed: f32,
    pub wind_azimuth: f32,
    pub latitude: f32,
    pub temperature: f32,
    pub pressure: f32,
    pub selected_ammo_index: usize,
    pub solution: Option<(f32, f32, f32, f32)>, 
    pub error_msg: Option<String>,
}

impl Default for GuiState {
    fn default() -> Self {
        Self {
            target_x: 15000.0,
            target_z: 0.0,
            wind_speed: 0.0,
            wind_azimuth: 0.0,
            latitude: 52.0,
            temperature: 15.0,
            pressure: 1013.0,
            selected_ammo_index: 0,
            solution: None, 
            error_msg: None,
        }
    }
}


pub fn draw_gui(
    mut contexts: EguiContexts,
    mut gui: ResMut<GuiState>,
    mut env: ResMut<Environment>,
    ammo_storage: Res<AmmoStorage>, 
    mut commands: Commands, 
    mut meshes: ResMut<Assets<Mesh>>,   
    mut materials: ResMut<Assets<StandardMaterial>>,
) 
{
    egui::Window::new("Shooting Details: ").show(contexts.ctx_mut(), |ui| {
        ui.heading("Target Coordinates: ");
        ui.horizontal(|ui| {
            ui.label("X:");
            ui.add(egui::DragValue::new(&mut gui.target_x).speed(10.0));
        });
        ui.horizontal(|ui| {
            ui.label("Z:");
            ui.add(egui::DragValue::new(&mut gui.target_z).speed(10.0));
        });

        ui.separator();
        
        ui.heading("Weather: ");
        ui.add(egui::Slider::new(&mut gui.wind_speed, 0.0..=100.0).text("Wind [m/s]"));
        ui.add(egui::Slider::new(&mut gui.wind_azimuth, 0.0..=360.0).text("Wind Direction [deg]"));
        ui.add(egui::Slider::new(&mut gui.latitude, -90.0..=90.0).text("Latitude"));
        ui.add(egui::Slider::new(&mut gui.temperature, -50.0..=50.0).text("Temperature [C]"));
        ui.add(egui::Slider::new(&mut gui.pressure, 900.0..=1100.0).text("Pressure [hPa]"));

        ui.separator();

        if !ammo_storage.0.is_empty() {
            let current_ammo_name = &ammo_storage.0[gui.selected_ammo_index].0;
            
            egui::ComboBox::from_label("Choose ammunition: ")
                .selected_text(current_ammo_name)
                .show_ui(ui, |ui| {
                    for (index, (name, _)) in ammo_storage.0.iter().enumerate() {
                        ui.selectable_value(&mut gui.selected_ammo_index, index, name);
                    }
                });
        }

        ui.add_space(10.0);
        ui.separator();
        ui.add_space(10.0);

        if ui.button("Calculate Firing Solution: ").clicked() {
            if let Some((_name, ammo_data)) = ammo_storage.0.get(gui.selected_ammo_index) {
                

                *env = Environment::new(
                    gui.wind_speed, 
                    gui.wind_azimuth, 
                    gui.latitude, 
                    gui.temperature, 
                    gui.pressure
                );

                let target = Vec3::new(gui.target_x, 0.0, gui.target_z);

                match get_firing_solution(target, ammo_data, &env) {
                    Ok(solution) => {
                        gui.solution = Some(solution);
                        gui.error_msg = None;
                    },
                    Err(error_msg) => {
                        gui.solution = None;
                        gui.error_msg = Some(error_msg);
                    }
                }
            } else {

                gui.error_msg = Some("No ammunition loaded!".to_string());
                gui.solution = None;
            }
        }

        ui.separator();

        if let Some((azymut, elewacja, v0, error)) = gui.solution {
            ui.label(format!("Azimuth: {:.2}", azymut.to_degrees()));
            ui.label(format!("Elevation: {:.2}", elewacja.to_degrees()));
            ui.label(format!("Velocity: {:.2} m/s", v0));
            ui.label(format!("Error: : {:.2} m", error));

            //ui.add_space(5.0);

            if ui.button("Fire!").clicked() {
                spawn_projectile(
                    azymut, 
                    elewacja, 
                    v0, 
                    &mut commands, 
                    &mut meshes, 
                    &mut materials, 
                    &ammo_storage.0[gui.selected_ammo_index].1,
                    &env                 );
            }
        }

        if let Some(msg) = &gui.error_msg {
            ui.colored_label(egui::Color32::RED, msg);
        }
    });
}

fn spawn_projectile(
    az: f32, 
    el: f32, 
    v0: f32,
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    ammo_data: &AmmoParam,
    env: &Environment,
) {
    let velocity = Vec3::new(
        v0 * el.cos() * az.cos(),
        v0 * el.sin(),
        v0 * el.cos() * az.sin(),
    );

    commands.spawn((
        PbrBundle {
            mesh: meshes.add(Sphere::new(5.0)), 
            material: materials.add(Color::RED),
            transform: Transform::from_translation(Vec3::ZERO), 
            ..default()
        },

        ProjectileState::new(Vec3::ZERO, velocity),
        ActiveAmmo(ammo_data.clone()),
        PathTrail { points: Vec::new() },
        env.clone(),
    ));
}