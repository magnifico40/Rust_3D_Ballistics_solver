pub const GRAVITY: f32 = 9.80665;
pub const EARTH_RADIUS: f32 = 6371000.0;
pub const R_GAS: f32 = 287.05;      
pub const GAMMA: f32 = 1.402;       


pub const SIMULATION_DT: f32 = 0.05; 
pub const MAX_SIM_ITERATIONS: usize = 10_000; 

pub const MAX_ELEVATION: f32 = 45.0; 
pub const AZIMUTH_CORRECTION_N: i32 = 5; 
pub const ELEVATION_SEARCH_N: i32 = 20; 


pub const TEMP_LAPSE_RATE: f32 = -0.0065;       
pub const TROPOPAUSE_HEIGHT: f32 = 11_000.0;    
pub const EARTH_OMEGA: f32 = 0.000072921;