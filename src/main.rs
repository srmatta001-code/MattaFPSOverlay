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

struct FpsReader {
    child: Option<Child>,
    csv_path: PathBuf,
    last_read: Instant,
    fps: Option<u32>,
    game: String,
    status: String,
}

impl FpsReader {
    fn new() -> Self {
        Self {
            csv_path: std::env::temp_dir().join("mattafps_presentmon.csv"),
            child: None,
            last_read: Instant::now() - Duration::from_secs(5),
            fps: None,
            game: String::new(),
            status: "Aguardando jogos".into(),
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
            self.status = "PresentMon.exe não encontrado".into();
            return;
        }

        let _ = fs::remove_file(&self.csv_path);
        match Command::new(presentmon)
            .args([
                "--captureall",
                "--no_console_stats",
                "--output_file",
                self.csv_path.to_string_lossy().as_ref(),
                "--timed",
                "86400",
                "--v1_metrics",
            ])
            .spawn()
        {
            Ok(child) => {
                self.child = Some(child);
                self.status = "Detectando jogos automaticamente".into();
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
        let find_col = |names: &[&str]| {
            headers.iter().position(|h| names.iter().any(|n| h.eq_ignore_ascii_case(n)))
        };
        let Some(frametime_col) = find_col(&["MsBetweenPresents", "MsBetweenDisplayChange"]) else {
            self.status = "Aguardando dados do PresentMon".into();
            return;
        };
        let pid_col = find_col(&["ProcessID", "ProcessId"]);
        let app_col = find_col(&["Application", "ProcessName"]);
        let time_col = find_col(&["CPUStartTime", "CPUStartQPC", "CPUStartQPCTime"]);

        let rows: Vec<_> = reader.records().flatten().collect();
        if rows.is_empty() {
            self.fps = None;
            self.status = "Abra um jogo para medir o FPS".into();
            return;
        }

        // Select the process that most recently presented a frame, then calculate
        // its FPS only. This avoids mixing frames from unrelated background apps.
        let mut latest: Option<(String, String, f64)> = None;
        for row in &rows {
            let pid = pid_col.and_then(|i| row.get(i)).unwrap_or("").to_owned();
            let app = app_col.and_then(|i| row.get(i)).unwrap_or("Jogo").to_owned();
            let time = time_col
                .and_then(|i| row.get(i))
                .and_then(|v| v.parse::<f64>().ok())
                .unwrap_or(0.0);
            if !pid.is_empty() && latest.as_ref().is_none_or(|(_, _, t)| time >= *t) {
                latest = Some((pid, app, time));
            }
        }

        let Some((active_pid, active_app, _)) = latest else {
            self.fps = None;
            self.status = "Nenhum processo de jogo detectado".into();
            return;
        };

        let mut frame_times = Vec::with_capacity(120);
        for row in rows.iter().rev() {
            if pid_col.and_then(|i| row.get(i)) != Some(active_pid.as_str()) {
                continue;
            }
            if let Some(value) = row.get(frametime_col).and_then(|s| s.parse::<f64>().ok()) {
                if value.is_finite() && value > 0.0 && value < 1000.0 {
                    frame_times.push(value);
                    if frame_times.len() == 120 {
                        break;
                    }
                }
            }
        }

        if !frame_times.is_empty() {
            let avg = frame_times.iter().sum::<f64>() / frame_times.len() as f64;
            self.fps = Some((1000.0 / avg).round() as u32);
            self.game = active_app;
            self.status = format!("Monitorando {}", self.game);
        } else {
            self.fps = None;
            self.status = "Aguardando frames do jogo".into();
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

    fn begin_update(&mut self, ctx: &egui::Context) {
        let Ok(exe) = std::env::current_exe() else {
            self.reader.status = "Não foi possível localizar o MattaFPS.exe".into();
            return;
        };
        let exe_path = exe.to_string_lossy().replace("'", "''");
        let script = format!(
            "$ErrorActionPreference='Stop'; Start-Sleep -Seconds 2;              $installer=Join-Path $env:TEMP 'MattaFPS-Update.exe';              Invoke-WebRequest -Uri 'https://github.com/srmatta001-code/MattaFPSOverlay/releases/latest/download/MattaFPS-Setup-x64.exe' -OutFile $installer;              Start-Process -FilePath $installer -ArgumentList '/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART' -Wait;              Start-Process -FilePath '{}'",
            exe_path
        );
        match Command::new("powershell.exe")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-ExecutionPolicy", "Bypass", "-Command", &script])
            .spawn()
        {
            Ok(_) => {
                self.reader.stop();
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            Err(e) => self.reader.status = format!("Falha ao iniciar atualização: {e}"),
        }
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
        let mut request_update = false;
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
                        if ui.button("Atualizar").on_hover_text("Instalar a versão mais recente sem desinstalar").clicked() {
                            request_update = true;
                        }
                    });
                    ui.label(egui::RichText::new(&self.reader.status).color(egui::Color32::LIGHT_GRAY).size(10.0));
                });
        }
        if request_update {
            self.begin_update(ctx);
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
            .with_inner_size([250.0, 62.0])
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
