use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([420.0, 780.0])
            .with_min_inner_size([360.0, 520.0])
            .with_title("Zenvi"),
        ..Default::default()
    };
    eframe::run_native("Zenvi", options, Box::new(|_cc| Ok(Box::new(App::new()))))
}

struct App {
    tab: Tab,
}

#[derive(PartialEq, Eq)]
enum Tab {
    Chat,
    Memory,
    Tasks,
    Ledger,
    Settings,
}

impl App {
    fn new() -> Self {
        Self { tab: Tab::Chat }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::bottom("nav").show(ctx, |ui| {
            ui.horizontal(|ui| {
                for (tab, label) in [
                    (Tab::Chat, "Chat"),
                    (Tab::Memory, "Memory"),
                    (Tab::Tasks, "Tasks"),
                    (Tab::Ledger, "Ledger"),
                    (Tab::Settings, "Settings"),
                ] {
                    if ui.selectable_label(self.tab == tab, label).clicked() {
                        self.tab = tab;
                    }
                }
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| match self.tab {
            Tab::Chat => ui.label("Chat"),
            Tab::Memory => ui.label("Memory"),
            Tab::Tasks => ui.label("Tasks"),
            Tab::Ledger => ui.label("Green Ledger"),
            Tab::Settings => ui.label("Settings"),
        });
    }
}
