use eframe::egui;

fn main() -> eframe::Result<()> {
    // Настройки нативного окна (размер, чтобы вместить макет)
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([650.0, 450.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Open File Mockup",
        options,
        Box::new(|cc| {
            // Устанавливаем светлую тему, чтобы соответствовать макету
            cc.egui_ctx.set_visuals(egui::Visuals::light());
            Box::new(FileDialogApp::default())
        }),
    )
}

struct FileDialogApp {
    selected_sidebar: String,
    file_name: String,
}

impl Default for FileDialogApp {
    fn default() -> Self {
        Self {
            selected_sidebar: "Documents".to_owned(),
            file_name: "Document1.docx".to_owned(),
        }
    }
}

impl eframe::App for FileDialogApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Оборачиваем всё в окно, чтобы сымитировать диалоговое окно поверх интерфейса
        egui::Window::new("Open File")
            .collapsible(false)
            .resizable(true)
            .default_width(600.0)
            .default_height(400.0)
            .show(ctx, |ui| {
                // --- НИЖНЯЯ ПАНЕЛЬ (Поле ввода и кнопки) ---
                egui::TopBottomPanel::bottom("bottom_panel")
                    .frame(egui::Frame::default().inner_margin(12.0))
                    .show_inside(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label("File name:");

                            // Поле ввода
                            ui.add_sized(
                                [280.0, 24.0],
                                egui::TextEdit::singleline(&mut self.file_name),
                            );

                            // Кнопки OK и Cancel с выравниванием по правому краю
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    // Кнопка Cancel
                                    if ui
                                        .add_sized([80.0, 28.0], egui::Button::new("Cancel"))
                                        .clicked()
                                    {
                                        // Логика отмены
                                    }

                                    // Синяя кнопка OK
                                    let ok_btn = egui::Button::new(
                                        egui::RichText::new("OK").color(egui::Color32::WHITE),
                                    )
                                    .fill(egui::Color32::from_rgb(45, 115, 245)); // Цвет как на макете

                                    ui.add_space(8.0); // Отступ между кнопками

                                    if ui.add_sized([80.0, 28.0], ok_btn).clicked() {
                                        // Логика подтверждения
                                    }
                                },
                            );
                        });
                    });

                // --- ЛЕВАЯ ПАНЕЛЬ (Сайдбар) ---
                egui::SidePanel::left("left_panel")
                    .resizable(false)
                    .exact_width(140.0)
                    .frame(
                        egui::Frame::default()
                            .inner_margin(8.0)
                            .fill(egui::Color32::from_gray(245)),
                    )
                    .show_inside(ui, |ui| {
                        ui.add_space(8.0);
                        let nav_items = [
                            ("🕒", "Recent"),
                            ("💻", "Desktop"),
                            ("📁", "Documents"),
                            ("⬇", "Downloads"),
                            ("🖼", "Pictures"),
                        ];

                        for (icon, name) in nav_items {
                            let is_selected = self.selected_sidebar == name;
                            let text = format!(" {}   {}", icon, name);

                            // Стилизация выбранного элемента
                            if ui
                                .add_sized(
                                    [124.0, 30.0],
                                    egui::SelectableLabel::new(is_selected, text),
                                )
                                .clicked()
                            {
                                self.selected_sidebar = name.to_string();
                            }
                            ui.add_space(4.0);
                        }
                    });

                // --- ЦЕНТРАЛЬНАЯ ПАНЕЛЬ (Сетка файлов) ---
                egui::CentralPanel::default()
                    .frame(
                        egui::Frame::default()
                            .fill(egui::Color32::WHITE)
                            .inner_margin(16.0),
                    )
                    .show_inside(ui, |ui| {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            // Файлы для отображения (Иконка, Имя)
                            let files = [
                                ("📘", "Document1.docx"), // Заглушка под Word
                                ("📕", "Report.pdf"),     // Заглушка под PDF
                                ("🌄", "Image1.jpg"),     // Заглушка под Картинку
                                ("📙", "Presentation.pptx"),
                                ("📗", "Spreadsheet.xlsx"),
                                ("🎵", "Music.mp3"),
                                ("🎬", "Video.mp4"),
                                ("🗂", "Archive.zip"),
                                ("📄", "Readme.txt"),
                            ];

                            // Настройка отступов для сетки
                            ui.spacing_mut().item_spacing = egui::vec2(24.0, 32.0);

                            // Отрисовка элементов файлов с переносом на новую строку
                            ui.horizontal_wrapped(|ui| {
                                for (icon, name) in files {
                                    ui.allocate_ui(egui::vec2(100.0, 80.0), |ui| {
                                        ui.vertical_centered(|ui| {
                                            ui.label(egui::RichText::new(icon).size(50.0));
                                            ui.add_space(8.0);
                                            ui.label(name);
                                        });
                                    });
                                }
                            });
                        });
                    });
            });
    }
}
