use bevy::prelude::*; 
use serde::Deserialize; 
use crate::constants::*;

#[derive(Debug, Clone, Copy, Component)]
pub struct ProjectileState {
    pub position: Vec3,
    pub velocity: Vec3,
    pub time: f32,
}

impl ProjectileState {
    pub fn new(position: Vec3, velocity: Vec3) -> Self {
        Self {
            position, 
            velocity, 
            time: 0.0
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct AmmoConfig {
    pub name: String,
    pub mass: f32,
    pub caliber: f32,
    pub drag_table: Vec<(f32, f32)>,
    pub spin_drift: f32,
    pub charges: Vec<f32>,
}

#[derive(Clone, Resource)]
pub struct AmmoParam {
    pub name: String,
    pub mass: f32,
    pub caliber: f32,
    pub cross_surface: f32,
    pub drag_table: Vec<(f32, f32)>,
    pub spin_drift: f32,
    pub charges: Vec<f32>,
}

#[derive(Resource)]
pub struct AmmoStorage(pub Vec<(String, AmmoParam)>);

#[derive(Component)]
pub struct ActiveAmmo(pub AmmoParam);

impl AmmoParam{
    pub fn new(ammoParam: AmmoConfig) -> Self {
        let radius = ammoParam.caliber / 2.0;
        let area = 3.14159 * radius * radius;
        Self {
            name: ammoParam.name,
            mass: ammoParam.mass,
            caliber: ammoParam.caliber,
            cross_surface: area,
            drag_table: ammoParam.drag_table,
            spin_drift: ammoParam.spin_drift,
            charges: ammoParam.charges, 
        }
    }
    pub fn get_cod(&self, mach: f32) -> f32 {
        if self.drag_table.is_empty() { 
            return 0.0; 
        }

        if mach <= self.drag_table.first().unwrap().0 { 
            return self.drag_table.first().unwrap().1; 
        }
        if mach >= self.drag_table.last().unwrap().0 { 
            return self.drag_table.last().unwrap().1; 
        }

        let idx = self.drag_table.partition_point(|&(mach_val, _drag)| mach_val <= mach);
        
        let (m0, cd0) = self.drag_table[idx - 1];
        let (m1, cd1) = self.drag_table[idx];

        let t = (mach - m0) / (m1 - m0);
        cd0 + t * (cd1 - cd0)
    }
}

#[derive(Resource, Component, Clone)]
pub struct Environment {
    pub wind: Vec3,         
    pub omega: Vec3,        
    pub base_temp_k: f32,   
    pub base_pressure_pa: f32,
}

impl Environment {
    pub fn new(wind_speed: f32, wind_azimuth_deg: f32, lat_deg: f32, temp_c: f32, pressure_hpa: f32) -> Self {
        let wind_rad = wind_azimuth_deg.to_radians();
        let wind_vec = Vec3::new(wind_speed * wind_rad.sin(), 0.0, wind_speed * wind_rad.cos());

        let lat_rad = lat_deg.to_radians();
        let omega_vec = Vec3::new(0.0,EARTH_OMEGA * lat_rad.sin(),EARTH_OMEGA * lat_rad.cos());

        Self {
            wind: wind_vec,
            omega: omega_vec,
            base_temp_k: temp_c + 273.15,
            base_pressure_pa: pressure_hpa * 100.0,
        }
    }
}

#[derive(Component)]
pub struct PathTrail {
    pub points: Vec<Vec3>,
}