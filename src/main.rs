#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use std::{
    fs,
    path::PathBuf,
    process::{Child, Command},
    time::{Duration, Instant},
};
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem},
    Icon, TrayIcon, TrayIconBuilder,
};

const TARGET_PROCESS: &str = "League of Legends.exe";

struct FpsReader {
    child: Option<Child>,
    csv_path: PathBuf,
    last_read: Instant,
    fps: Option<u32>,
    status: String,
}

impl FpsReader {
    fn new() -> Self {
        let csv_path = std::env::temp_dir().join("mattafps_presentmon.csv");
        Self {
            child: None,
            csv_path,
            last_read: Instant::now() - Duration::from_secs(5),
            fps: None,
            status: "Aguardando PresentMon".into(),
        }
    }

    fn start_if_needed(&mut self) {
        if self.child.as_mut().is_some_and(|p| p.try_wait().ok().flatten().is_none()) {
            return;
        }

        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(PathBuf::from))
            .unwrap_or_else(|| PathBuf::from("."));
        let presentmon = exe_dir.join("PresentMon.exe");

        if !presentmon.exists() {
            self.status = "Coloque PresentMon.exe na pasta do MattaFPS".into();
            return;
        }

        let _ = fs::remove_file(&self.csv_path);
        match Command::new(presentmon)
            .args([
                "--process_name",
                TARGET_PROCESS,
                "--output_file",
                self.csv_path.to_string_lossy().as_ref(),
                "--timed",
                "86400",
            ])
            .spawn()
        {
            Ok(child) => {
                self.child = Some(child);
                self.status = format!("Monitorando {TARGET_PROCESS}");
            }
            Err(e) => self.status = format!("Falha ao iniciar PresentMon: {e}"),
        }
    }

    fn update(&mut self) {
        if self.last_read.elapsed() < Duration::from_millis(500) {
            return;
        }
        self.last_read = Instant::now();
        self.start_if_needed();

        let Ok(mut reader) = csv::ReaderBuilder::new()
            .has_headers(true)
            .flexible(true)
            .from_path(&self.csv_path)
        else {
            self.fps = None;
            return;
        };

        let headers = match reader.headers() {
            Ok(h) => h.clone(),
            Err(_) => return,
        };
        let Some(index) = headers.iter().position(|h| {
            h.eq_ignore_ascii_case("MsBetweenPresents")
                || h.eq_ignore_ascii_case("MsBetweenDisplayChange")
        }) else {
            self.status = "CSV do PresentMon sem coluna de frametime reconhecida".into();
            return;
        };

        let rows: Vec<_> = reader.records().flatten().collect();
        let mut frame_times = Vec::new();
        for row in rows.into_iter().rev().take(120) {
            if let Some(value) = row.get(index).and_then(|s| s.parse::<f64>().ok()) {
                if value.is_finite() && value > 0.0 && value < 1000.0 {
                    frame_times.push(value);
                }
            }
        }

        if !frame_times.is_empty() {
            let avg = frame_times.iter().sum::<f64>() / frame_times.len() as f64;
            self.fps = Some((1000.0 / avg).round() as u32);
            self.status = format!("Monitorando {TARGET_PROCESS}");
        }
    }

    fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

struct MattaOverlay {
    _tray: TrayIcon,
    hide_id: tray_icon::menu::MenuId,
    show_id: tray_icon::menu::MenuId,
    quit_id: tray_icon::menu::MenuId,
    reader: FpsReader,
    visible: bool,
}

impl MattaOverlay {
    fn new(tray: TrayIcon, hide_id: tray_icon::menu::MenuId,
           show_id: tray_icon::menu::MenuId, quit_id: tray_icon::menu::MenuId) -> Self {
        Self { _tray: tray, hide_id, show_id, quit_id, reader: FpsReader::new(), visible: true }
    }
}

impl eframe::App for MattaOverlay {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        while let Ok(event) = MenuEvent::receiver().try_recv() {
            if event.id == self.hide_id {
                self.visible = false;
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            } else if event.id == self.show_id {
                self.visible = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            } else if event.id == self.quit_id {
                self.reader.stop();
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }

        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.visible = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }

        self.reader.update();
        if self.visible {
            egui::CentralPanel::default()
                .frame(egui::Frame::new()
                    .fill(egui::Color32::from_black_alpha(190))
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(12, 7)))
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("MATTA").color(egui::Color32::from_rgb(90, 190, 255)).strong());
                        ui.label(egui::RichText::new(
                            self.reader.fps.map(|v| format!("{v} FPS")).unwrap_or_else(|| "-- FPS".into())
                        ).color(egui::Color32::WHITE).size(23.0).strong());
                    });
                    if self.reader.fps.is_none() {
                        ui.label(egui::RichText::new(&self.reader.status).color(egui::Color32::LIGHT_GRAY).size(10.0));
                    }
                });
        }
        ctx.request_repaint_after(Duration::from_millis(250));
    }
}

fn main() -> eframe::Result<()> {
    let menu = Menu::new();
    let show = MenuItem::new("Mostrar overlay", true, None);
    let hide = MenuItem::new("Ocultar overlay", true, None);
    let quit = MenuItem::new("Fechar MattaFPS", true, None);
    let show_id = show.id().clone();
    let hide_id = hide.id().clone();
    let quit_id = quit.id().clone();
    menu.append(&show).ok();
    menu.append(&hide).ok();
    menu.append(&quit).ok();

    let rgba = vec![
        20, 150, 240, 255, 20, 150, 240, 255, 20, 150, 240, 255,
        20, 150, 240, 255, 20, 150, 240, 255, 20, 150, 240, 255,
        20, 150, 240, 255, 20, 150, 240, 255, 20, 150, 240, 255,
    ];
    let icon = Icon::from_rgba(rgba, 3, 3).expect("ícone inválido");
    let tray = TrayIconBuilder::new()
        .with_tooltip("MattaFPS")
        .with_icon(icon)
        .with_menu(Box::new(menu))
        .build()
        .expect("não foi possível criar o ícone na bandeja");

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("MattaFPS")
            .with_inner_size([190.0, 62.0])
            .with_position([18.0, 18.0])
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_resizable(false),
        ..Default::default()
    };

    eframe::run_native(
        "MattaFPS",
        options,
        Box::new(move |_cc| Ok(Box::new(MattaOverlay::new(tray, hide_id, show_id, quit_id)))),
    )
}
