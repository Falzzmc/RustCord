use eframe::egui;
use std::time::Duration;

#[derive(Clone)]
struct ChatMessage {
    author: &'static str,
    body: String,
}

struct NopalCordApp {
    selected_server: usize,
    selected_channel: &'static str,
    draft: String,
    messages: Vec<ChatMessage>,
}

impl Default for NopalCordApp {
    fn default() -> Self {
        Self {
            selected_server: 0,
            selected_channel: "general",
            draft: String::new(),
            messages: vec![
                ChatMessage {
                    author: "NopalCord",
                    body: "Welcome! This is the Android UI prototype.".into(),
                },
                ChatMessage {
                    author: "System",
                    body: "Chat backend is not connected yet.".into(),
                },
            ],
        }
    }
}

impl eframe::App for NopalCordApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(egui::Visuals::dark());

        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.heading("NopalCord");
                ui.separator();
                ui.label("Android preview");
                ui.with_layout(
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| { ui.label(format!("# {}", self.selected_channel)); },
                );
            });
        });

        egui::SidePanel::left("server_rail")
            .resizable(false)
            .default_width(58.0)
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.heading("Servers");
                    for (index, label) in ["N", "G", "D"].iter().enumerate() {
                        if ui.selectable_label(self.selected_server == index, *label).clicked() {
                            self.selected_server = index;
                        }
                    }
                    ui.separator();
                    ui.label("+");
                });
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            let server_name = match self.selected_server {
                0 => "Nopal Community",
                1 => "Gaming",
                _ => "Developers",
            };
            ui.heading(server_name);
            ui.label(format!("Channel: #{}", self.selected_channel));
            ui.separator();

            egui::ScrollArea::vertical()
                .stick_to_bottom(true)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for message in &self.messages {
                        ui.group(|ui| {
                            ui.strong(message.author);
                            ui.label(&message.body);
                        });
                        ui.add_space(4.0);
                    }
                });

            ui.separator();
            ui.horizontal(|ui| {
                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.draft)
                        .hint_text("Write a message…")
                        .desired_width(ui.available_width() - 58.0),
                );
                let send = ui.button("Send");
                if send.clicked()
                    || (response.lost_focus()
                        && ui.input(|input| input.key_pressed(egui::Key::Enter)))
                {
                    let body = self.draft.trim().to_owned();
                    if !body.is_empty() {
                        self.messages.push(ChatMessage { author: "You", body });
                        self.draft.clear();
                    }
                }
            });
            ui.small("Prototype only · messages are stored locally in memory.");
        });

        ctx.request_repaint_after(Duration::from_millis(250));
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );

    let options = eframe::NativeOptions {
        android_app: Some(app),
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };

    if let Err(error) = eframe::run_native(
        "NopalCord",
        options,
        Box::new(|_creation_context| Ok(Box::<NopalCordApp>::default())),
    ) {
        log::error!("NopalCord startup failed: {error}");
    }
}
