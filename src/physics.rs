use crate::constants::*;
use crate::components::*;
use bevy::prelude::*;

pub fn get_density_soundVel(height: f32, env: &Environment) -> (f32, f32) {

    if height > 40000.0 { 
        return (0.0, 340.0); 
    }

    let temp: f32;
    let pressure: f32;

    if height <= TROPOPAUSE_HEIGHT {
        temp = env.base_temp_k + (TEMP_LAPSE_RATE * height);
        let exponent = -GRAVITY / (R_GAS * TEMP_LAPSE_RATE);
        pressure = env.base_pressure_pa * (temp / env.base_temp_k).powf(exponent);
    } else {
        let temp_at_tropo = env.base_temp_k + (TEMP_LAPSE_RATE * TROPOPAUSE_HEIGHT);
        let exponent_tropo = -GRAVITY / (R_GAS * TEMP_LAPSE_RATE);
        let pressure_at_tropo = env.base_pressure_pa * (temp_at_tropo / env.base_temp_k).powf(exponent_tropo);
        
        temp = temp_at_tropo; 
        let exponent = -GRAVITY * (height - TROPOPAUSE_HEIGHT) / (R_GAS * temp);
        pressure = pressure_at_tropo * exponent.exp();
    }

    let density = pressure / (R_GAS * temp);
    let speed_of_sound = (GAMMA * R_GAS * temp).sqrt();

    (density, speed_of_sound)
}

pub fn calculate_a(state: &ProjectileState, ammo: &AmmoParam, env: &Environment) -> Vec3 {
    let (density, speed_of_sound) = get_density_soundVel(state.position.y, env);  

    let pom = (EARTH_RADIUS / (EARTH_RADIUS + state.position.y)).powi(2);
    let gravity_vec = Vec3::new(0.0, -GRAVITY * pom, 0.0);  

    let true_velocity = state.velocity - env.wind;
    let speed = true_velocity.length();

    let drag_acc = if speed > 0.001 {
        let mach = speed / speed_of_sound;
        let cod = ammo.get_cod(mach);
        let drag_force_magnitude = 0.5 * density * speed.powi(2) * cod * ammo.cross_surface;
        let drag_force_vec = -true_velocity.normalize() * drag_force_magnitude;
        drag_force_vec / ammo.mass
    } else {
        Vec3::ZERO
    };
    let coriolis = -2.0 * env.omega.cross(state.velocity);

    let drift_vec = if speed > 0.001 {
        let right_vector = true_velocity.cross(Vec3::Y).normalize_or_zero();
        (right_vector * ammo.spin_drift * speed) / ammo.mass
    } else {
        Vec3::ZERO
    };

    gravity_vec + drag_acc + coriolis + drift_vec
}

//Runge Kutty 4
pub fn rk4_step(state: &ProjectileState, ammo: &AmmoParam, env: &Environment, dt: f32) -> ProjectileState {
    let a1 = calculate_a(state, ammo, env);
    let v1 = state.velocity;
    
    let s2 = ProjectileState::new(state.position + v1 * dt * 0.5, state.velocity + a1 * dt * 0.5);
    let a2 = calculate_a(&s2, ammo, env);
    let v2 = s2.velocity;
    
    let s3 = ProjectileState::new(state.position + v2 * dt * 0.5, state.velocity + a2 * dt * 0.5);
    let a3 = calculate_a(&s3, ammo, env);
    let v3 = s3.velocity;
    
    let s4 = ProjectileState::new(state.position + v3 * dt, state.velocity + a3 * dt);
    let a4 = calculate_a(&s4, ammo, env);
    let v4 = s4.velocity;

    let dxdt = (v1 + 2.0 * v2 + 2.0 * v3 + v4) * (1.0 / 6.0);
    let dvdt = (a1 + 2.0 * a2 + 2.0 * a3 + a4) * (1.0 / 6.0);

    ProjectileState {
        position: state.position + dxdt * dt,
        velocity: state.velocity + dvdt * dt,
        time: state.time + dt,
    }
}

pub fn get_impactXYZ(ammo: &AmmoParam, env: &Environment, v0: f32, azimuth: f32, elevation: f32) -> Vec3 {
    let velocity = Vec3::new( v0 * elevation.cos() * azimuth.cos(), v0 * elevation.sin(), v0 * elevation.cos() * azimuth.sin(),);   //rzut v0 na 3 wymiary w zaleznosci od ustawienia działa

    let mut curr_state = ProjectileState::new(Vec3::ZERO, velocity);    //inicjalizacja

    let mut i =0;
    while curr_state.position.y>=0.0 && i < MAX_SIM_ITERATIONS {
       curr_state = rk4_step(&curr_state, ammo, env, SIMULATION_DT);
       i += 1;
    }
    curr_state.position 
}

type FireResult = Result<(f32, f32, f32, f32), String>;

pub fn get_firing_solution(target: Vec3, ammo: &AmmoParam, env: &Environment) -> FireResult {  

    let dist_target = (target.x.powi(2) + target.z.powi(2)).sqrt();
    let mut charges = ammo.charges.clone(); 
    charges.sort_by_key(|a| a.to_bits());


    for &v0 in &charges {
        let mut curr_azimuth = target.z.atan2(target.x);
        let mut curr_elev = 0.0;
        let mut found = false;

        for _ in 0..AZIMUTH_CORRECTION_N {
            let mut min_el = 0.0;
            let mut max_el = MAX_ELEVATION.to_radians();
            
            let mut test_xyz = get_impactXYZ(ammo, env, v0, curr_azimuth, max_el);
            let mut test_dist = (test_xyz.x.powi(2) + test_xyz.z.powi(2)).sqrt();
            if test_dist < dist_target { break; }
            
            found = true;

            for _ in 0..ELEVATION_SEARCH_N {
                let mid = (min_el + max_el) / 2.0;
                test_xyz = get_impactXYZ(ammo, env, v0, curr_azimuth, mid);
                test_dist = (test_xyz.x.powi(2) + test_xyz.z.powi(2)).sqrt();
                
                if test_dist < dist_target {
                    min_el = mid;
                } 
                else {
                    max_el = mid;
                }
                curr_elev = mid;
            }
                    
            let impact = get_impactXYZ(ammo, env, v0, curr_azimuth, curr_elev);
            let actual_angle = impact.z.atan2(impact.x);
            let target_angle = target.z.atan2(target.x);
            curr_azimuth -= actual_angle - target_angle;
        }

        if found {
            let final_XYZ = get_impactXYZ(ammo, env, v0, curr_azimuth, curr_elev);

            let error = ((target.x - final_XYZ.x).powi(2) + (target.z - final_XYZ.z).powi(2)).sqrt();
            
            return Ok((curr_azimuth, curr_elev, v0, error));
        }
    }

    Err("Target out of range".to_string())
}