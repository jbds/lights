use crate::json_storage;
use crate::panels::central_panel;
use crate::panels::left_panel;
use crate::panels::right_panel;
use crate::panels::top_panel;
use crate::utilities;
use crate::utilities::add_after_selected;
use crate::utilities::{delete_selected, save_selected};
use dmx_serial::posix::TTYPort;
use egui::FontFamily::Proportional;
use egui::FontId;
use egui::TextStyle::*;
use std::time::{Duration, Instant};
use dmx::{self, DmxTransmitter};


// app state is only persisted for app lifetime
// light_records ONLY are read from json file during app initialisation
// light_records ONLY are written to a json file on click of Delete/Save/AddAfter_Selected
pub struct LightsApp {
    pub slider_count: usize,
    //stores the current array of light values including master dimmer, needs to use f64 resolution, u8 is too granular 
    pub values: Vec<f64>, 
    pub is_master_adjusteds: Vec<bool>,
    pub labels: Vec<String>,
    pub values_adjusted: Vec<f64>,
    pub instant: Instant,   // we need this to check timing
    pub duration: Duration, // ditto
    pub dmx_port: Option<dmx_serial::posix::TTYPort>, //dmx_serial::Result<dmx_serial::posix::TTYPort>, // valid for life of the app
    pub light_records: Vec<(String, Vec<f64>)>, // a list of scene names plus all the slider values before any adjustment by the master slider and master alaways zero
    pub light_records_index: usize,             // initialized to zero
    pub is_fade_up: bool,
    pub is_fade_down: bool,
    pub short_text: String,
    pub is_blackout: bool,
    pub is_shimmer: bool,
    pub shimmer_instant: Instant,
    pub shimmer_duration: Duration,
    pub shimmer_master_value: f64,
    pub shimmer_amplitude_percent: f64,
    pub shimmer_frequency_hertz: f64,
    pub show_confirmation_dialog: bool,
    pub show_confirmation_dialog_title: String,
    pub array_of_u8: [u8; 24],
    pub fader_speed: f64,
    pub is_ultra_violet: bool,
    pub is_strobe_a: bool,
    pub is_strobe_b: bool,
}

fn configure_text_styles(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.text_styles = [
        (Heading, FontId::new(30.0, Proportional)),
        (Body, FontId::new(14.0, Proportional)),
        (Monospace, FontId::new(12.0, Proportional)),
        (Button, FontId::new(16.0, Proportional)),
        (Small, FontId::new(14.0, Proportional)),
    ]
    .into();
    ctx.set_style(style);
}

impl Default for LightsApp {
    fn default() -> Self {
        let slider_count: usize = 25;
        Self {
            slider_count: slider_count,
            // set all sliders to zero
            values: vec![0.0; slider_count],
            // make sure list has length equal to slider_count
            is_master_adjusteds: vec![
                true, true, true, true, true, true, true, true, true, true, true, true, true,
                true, false, false, false, false, false, false, false, false, false, false, false,
            ],
            // make sure list has length equal to slider_count
            labels: vec![
                "P 1".to_string(),
                "P 2".to_string(),
                "P 3".to_string(),
                "P 4".to_string(),
                "F Red".to_string(),
                "F Grn".to_string(),
                "F Blu".to_string(),
                "F Wht".to_string(),
                "F Amb".to_string(),
                "F U/V".to_string(),
                "W Red".to_string(),
                "W Grn".to_string(),
                "W Blu".to_string(),
                "W Wht".to_string(),
                "S Amp".to_string(),
                "S Frq".to_string(),
                "Pan".to_string(),
                "Tilt".to_string(),
                "Zoom".to_string(),
                "Mstr".to_string(),
                "Red".to_string(),
                "Grn".to_string(),
                "Blu".to_string(),
                "Wht".to_string(),
                "Master".to_string(),
            ],
            values_adjusted: vec![0.0; slider_count],
            instant: Instant::now(), // func is only called once, so this value will be fixed
            duration: Duration::from_secs(0), // store elapsed time on each screen repaint
            //#[cfg(target_arch = "aarch64")]
            //dmx_port: dmx::open_serial("/dev/serial0").unwrap(), // create the serial port
            dmx_port: get_dmx_port(),
            // light_records: vec![
            //     vec![0; slider_count],
            //     vec![128; slider_count],
            //     vec![255; slider_count],
            // ],
            light_records: json_storage::read_from_file().unwrap(),
            light_records_index: 0,
            is_fade_up: false,
            is_fade_down: false,
            short_text: "".to_string(),
            //long_text: "Last Scene of Pantomime".to_string(),
            is_blackout: false,
            is_shimmer: false,
            shimmer_instant: Instant::now(),
            shimmer_duration: Duration::from_secs(0), //store elapsed time until time for repeat cycle
            shimmer_master_value: 0.0,
            shimmer_amplitude_percent: 13.0,
            shimmer_frequency_hertz: 0.8,
            show_confirmation_dialog: false,
            show_confirmation_dialog_title: String::from("CONFIRM"),
            array_of_u8: [0; 24],
            fader_speed: 2.0,
            is_ultra_violet: false,
            is_strobe_a: false,
            is_strobe_b: false,
        }
    }


}

fn get_dmx_port() -> Option<TTYPort> {
    #[cfg(target_arch = "x86_64")]
    let serial_port_name = "/dev/ttyUSB0";
    //#[cfg(target_arch = "aarch64")]
    //let serial_port_name = "/dev/serial0"; 
    #[cfg(target_arch = "aarch64")]
    let serial_port_name = "/dev/ttyUSB0"; 
    let serial_port_name_last_chance = "/dev/serial0";
    let result = dmx::open_serial(serial_port_name);
    match result {
        Ok(pn) => Some(pn),
        Err(e) => {
            println!("Serial port '{}' is returning an error: '{}'\nWill try alternative '{}'", serial_port_name, e, serial_port_name_last_chance);
            let result2 = dmx::open_serial(serial_port_name_last_chance);
            match result2 {
                Ok(pn) => {
                    println!("Alternative '{}' exists and will be used", serial_port_name_last_chance);
                    Some(pn)
                },
                Err(e) => {
                    println!("'{}' is returning an error: '{}' - giving up!", serial_port_name_last_chance, e);
                    None
                }
            }
        }
    }
}


impl LightsApp {
    /// Called once before the first frame.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // This is also where you can customize the look and feel of egui using
        // `cc.egui_ctx.set_visuals` and `cc.egui_ctx.set_fonts`.

        // Load previous app state (if any).
        // Note that you must enable the `persistence` feature for this to work.
        // if let Some(storage) = cc.storage {
        //     return eframe::get_value(storage, eframe::APP_KEY).unwrap_or_default();
        // }

        configure_text_styles(&cc.egui_ctx);

        let mut la: LightsApp = Default::default();

        // although light_records_index is defaulted to zero, we still need to mimic a clicked() event
        // set current values to this selected lights_record
        let temp = la.light_records[0].clone();
        la.values = temp.1;
        // set scene desc to this selected record
        la.short_text = temp.0;
        //qualify by master dimmer
        la.values_adjusted = utilities::recalculate_lights_adjusted_no_borrow(
            la.values.clone(),
            la.is_master_adjusteds.clone(),
            la.slider_count,
            la.is_blackout,
        );

        la
    }
}

impl eframe::App for LightsApp {
    /// Called by the frame work to save state before shutdown.
    fn save(&mut self, _storage: &mut dyn eframe::Storage) {
        // TURN THIS OFF - we want our own light state
        //eframe::set_value(storage, eframe::APP_KEY, self);
    }

    /// Called each time the UI needs repainting, which may be many times per second.
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Put your widgets into a `SidePanel`, `TopBottomPanel`, `CentralPanel`, `Window` or `Area`.
        // For inspiration and more examples, go to https://emilk.github.io/egui

        // we want to update continuously, so that we can fade by incrementing master slider value up and dowm
        ctx.request_repaint();

        top_panel::get_me(self, ctx);

        left_panel::get_me(self, ctx);

        right_panel::get_me(self, ctx);

        central_panel::get_me(self, ctx);

        if (self.instant.elapsed() - self.duration) > Duration::from_millis(50) {
            // println!(
            //     ">50 ms elapsed since last repaint at {:?}",
            //     &self.instant.elapsed()
            // );
            //println!("light_records: {:?}", &self.light_records);
            // for vals in self.light_records.iter() {
            //     println!("vals: {:?}", &vals);
            // }
            //const LENGTH_OF_U8: usize = 20;
            //let mut array_of_u8 = [0; LENGTH_OF_U8];
            for i in 0..self.slider_count - 1 {
                self.array_of_u8[i] = self.values_adjusted[i] as u8;
            }
            // send a dmx packet, &Vec<u8> can be coerced to &[u8]
            //#[cfg(target_arch = "aarch64")]
            //let _ = self.dmx_port.send_dmx_packet(&self.array_of_u8);
            //let _ = self.dmx_port.as_mut().unwrap().send_dmx_packet(&self.array_of_u8);
            let _ = match self.dmx_port.as_mut() {
                Some(pn) => {
                    println!(
                        "dmx u8 {:?} {:?}",
                        &self.array_of_u8,
                        &self.instant.elapsed()
                    );
                    pn.send_dmx_packet(&self.array_of_u8)
                },
                None => Ok(())
            };
            self.duration = self.instant.elapsed();
        } else {
            // leave duration as is to accumulate time
        }

        // increment the master dimmer, beware of overflow, clamp to 255 max
        if (self.values[self.slider_count - 1] < 255.0) && (self.is_fade_up == true) {
            utilities::increment_master(self);
            self.values_adjusted = utilities::recalculate_lights_adjusted_no_borrow(
                self.values.clone(),
                self.is_master_adjusteds.clone(),
                self.slider_count,
                self.is_blackout,
            )
        } else {
            self.is_fade_up = false;
        }

        // decrement the master dimmer, clamp to zero minimum
        if self.values[self.slider_count - 1] > 0.0 && self.is_fade_down == true {
            utilities::decrement_master(self);
            self.values_adjusted = utilities::recalculate_lights_adjusted_no_borrow(
                self.values.clone(),
                self.is_master_adjusteds.clone(),
                self.slider_count,
                self.is_blackout,
            )
        } else {
            self.is_fade_down = false;
        }

        // shimmer
        if self.is_shimmer == true {
            utilities::shimmer_master(self);
            self.values_adjusted = utilities::recalculate_lights_adjusted_no_borrow(
                self.values.clone(),
                self.is_master_adjusteds.clone(),
                self.slider_count,
                self.is_blackout,
            )
        }

        // increment strobe_a
        if self.is_strobe_a == true && self.values[14] >= 254.25 {
            // start the dark phase
            self.values[14] = 0.0;
            self.values[15] = 255.0;
        } else if self.is_strobe_a == true && self.values[14] >= 0.5 && self.values[14] < 105.0 {
            // start next lightning flash
            // lesser amplitude, higher frequency
            self.values[14] = 190.0;
            //self.values[15] = 225.0;
        } else if self.is_strobe_a == true && self.values[14] >= 190.25 && self.values[14] < 220.0{
            // finish
            self.is_strobe_a = false;
            self.values[14] = 0.0;
            self.values[15] = 0.0;
            // need to update!
            self.values_adjusted = utilities::recalculate_lights_adjusted_no_borrow(
                self.values.clone(),
                self.is_master_adjusteds.clone(),
                self.slider_count,
                self.is_blackout,
            )
        } else if self.is_strobe_a == true {
            // default case is to increment
            utilities::increment_strobe_a(self);
            self.values_adjusted = utilities::recalculate_lights_adjusted_no_borrow(
                self.values.clone(),
                self.is_master_adjusteds.clone(),
                self.slider_count,
                self.is_blackout,
            )
        } else {
            // do nothing
        }

        // dialog confirmation
        if self.show_confirmation_dialog {
            egui::Window::new(format!(
                "Do you want to {}?",
                self.show_confirmation_dialog_title
            ))
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.button("No").clicked() {
                        self.show_confirmation_dialog = false;
                    }

                    if ui.button("Yes").clicked() {
                        self.show_confirmation_dialog = false;
                        // if self.show_confirmation_dialog_title == "DELETE SELECTED" {
                        //     delete_selected(self);
                        // }
                        match self.show_confirmation_dialog_title.as_str() {
                            "DELETE SELECTED" => delete_selected(self),
                            "SAVE SELECTED" => save_selected(self),
                            "ADD AFTER SELECTED" => add_after_selected(self),
                            _ => (),
                        }
                    }
                });
            });
        }
    }
}
