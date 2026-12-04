use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([800.0, 500.0]),
        ..Default::default()
    };

    eframe::run_native(
        "MC Server Manager",
        options,
        Box::new(|_cc| Ok(Box::new(ServerApp::default()))),
    )
}

struct ServerApp {
    server_name: String,
    ram_mb: u32,
    is_running: bool,
    logs: Vec<String>,
}

impl Default for ServerApp {
    fn default() -> Self {
        Self {
            server_name: "Survival Server".to_string(),
            ram_mb: 2048,
            is_running: false,
            logs: vec!["[System] Ready to launch.".to_string()],
        }
    }
}

impl eframe::App for ServerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Top bar for controls
        egui::Panel::top("top_bar").show_inside(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Name:");
                ui.text_edit_singleline(&mut self.server_name);

                ui.label("RAM (MB):");
                ui.add(egui::Slider::new(&mut self.ram_mb, 512..=8192).step_by(512.0));

                if !self.is_running {
                    if ui.button("▶ Start").clicked() {
                        self.is_running = true;
                        self.logs.push(format!(
                            "Starting '{}' with {}MB RAM...",
                            self.server_name, self.ram_mb
                        ));
                    }
                } else if ui.button("⏹ Stop").clicked() {
                    self.is_running = false;
                    self.logs.push("Stopping server...".to_string());
                }
            });
        });

        // Main center area for the console log
        egui::CentralPanel::default().show_inside(ui, |ui| {
            ui.heading(&self.server_name);
            ui.separator();

            egui::ScrollArea::vertical().show(ui, |ui| {
                for line in &self.logs {
                    ui.monospace(line);
                }
            });
        });
    }
}
