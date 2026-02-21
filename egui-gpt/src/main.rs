use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([980.0, 650.0])
            .with_min_inner_size([760.0, 520.0]),
        ..Default::default()
    };
    eframe::run_native(
        "egui file dialog mock",
        options,
        Box::new(|_cc| Box::<App>::default()),
    )
}

#[derive(Default)]
struct App {
    dialog: FileDialogState,
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Для демо — просто всегда открыто
        self.dialog.open = true;

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Demo background");
            ui.label("Диалог ниже — кастомная отрисовка макета.");
        });

        self.dialog.show(ctx);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SidebarItem {
    Recent,
    Desktop,
    Documents,
    Downloads,
    Pictures,
}

impl SidebarItem {
    fn all() -> &'static [(SidebarItem, &'static str, &'static str)] {
        &[
            (SidebarItem::Recent, "🕘", "Recent"),
            (SidebarItem::Desktop, "🖥", "Desktop"),
            (SidebarItem::Documents, "📁", "Documents"),
            (SidebarItem::Downloads, "⬇", "Downloads"),
            (SidebarItem::Pictures, "🖼", "Pictures"),
        ]
    }
}

#[derive(Clone)]
struct FileItem {
    label: String,
    kind: FileKind,
}

#[derive(Clone, Copy)]
enum FileKind {
    Docx,
    Pdf,
    Jpg,
    Pptx,
    Xlsx,
    Mp3,
    Mp4,
    Zip,
    Txt,
}

impl FileKind {
    fn tag(self) -> &'static str {
        match self {
            FileKind::Docx => "W",
            FileKind::Pdf => "PDF",
            FileKind::Jpg => "IMG",
            FileKind::Pptx => "P",
            FileKind::Xlsx => "X",
            FileKind::Mp3 => "♪",
            FileKind::Mp4 => "▶",
            FileKind::Zip => "ZIP",
            FileKind::Txt => "TXT",
        }
    }

    fn color(self) -> egui::Color32 {
        match self {
            FileKind::Docx => egui::Color32::from_rgb(45, 112, 255),
            FileKind::Pdf => egui::Color32::from_rgb(230, 66, 66),
            FileKind::Jpg => egui::Color32::from_rgb(120, 190, 90),
            FileKind::Pptx => egui::Color32::from_rgb(240, 140, 60),
            FileKind::Xlsx => egui::Color32::from_rgb(60, 170, 90),
            FileKind::Mp3 => egui::Color32::from_rgb(90, 140, 220),
            FileKind::Mp4 => egui::Color32::from_rgb(160, 120, 220),
            FileKind::Zip => egui::Color32::from_rgb(245, 200, 60),
            FileKind::Txt => egui::Color32::from_rgb(150, 150, 150),
        }
    }
}

struct FileDialogState {
    open: bool,
    sidebar: SidebarItem,
    files: Vec<FileItem>,
    selected: Option<usize>,
    filename: String,
}

impl Default for FileDialogState {
    fn default() -> Self {
        let files = vec![
            FileItem {
                label: "Document1.docx".into(),
                kind: FileKind::Docx,
            },
            FileItem {
                label: "Report.pdf".into(),
                kind: FileKind::Pdf,
            },
            FileItem {
                label: "Image1.jpg".into(),
                kind: FileKind::Jpg,
            },
            FileItem {
                label: "Presentation.pptx".into(),
                kind: FileKind::Pptx,
            },
            FileItem {
                label: "Spreadsheet.xlsx".into(),
                kind: FileKind::Xlsx,
            },
            FileItem {
                label: "Music.mp3".into(),
                kind: FileKind::Mp3,
            },
            FileItem {
                label: "Video.mp4".into(),
                kind: FileKind::Mp4,
            },
            FileItem {
                label: "Archive.zip".into(),
                kind: FileKind::Zip,
            },
            FileItem {
                label: "Readme.txt".into(),
                kind: FileKind::Txt,
            },
        ];

        Self {
            open: true,
            sidebar: SidebarItem::Documents,
            selected: Some(0),
            filename: "Document1.docx".into(),
            files,
        }
    }
}

impl FileDialogState {
    fn show(&mut self, ctx: &egui::Context) {
        if !self.open {
            return;
        }

        // Лёгкое затемнение фона (модалка)
        let screen = ctx.screen_rect();
        let layer_id = egui::LayerId::new(egui::Order::Foreground, egui::Id::new("modal_dim"));
        let painter = egui::Painter::new(ctx.clone(), layer_id, screen);
        painter.rect_filled(screen, 0.0, egui::Color32::from_black_alpha(90));

        let mut close = false;

        egui::Window::new("Open File")
            .collapsible(false)
            .resizable(false)
            .title_bar(true)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .default_size(egui::vec2(860.0, 520.0))
            .show(ctx, |ui| {
                // Общий фрейм как у системного диалога
                let frame = egui::Frame::none()
                    .fill(ui.visuals().panel_fill)
                    .stroke(egui::Stroke::new(
                        1.0,
                        ui.visuals().widgets.noninteractive.bg_stroke.color,
                    ))
                    .rounding(egui::Rounding::same(10.0))
                    .inner_margin(egui::Margin::same(12.0));

                frame.show(ui, |ui| {
                    ui.set_min_height(480.0);

                    // Верхняя часть: сайдбар + контент
                    ui.horizontal(|ui| {
                        self.sidebar_panel(ui);
                        ui.add_space(10.0);
                        self.files_panel(ui);
                    });

                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(10.0);

                    // Низ: "File name:" + поле + OK/Cancel
                    ui.horizontal(|ui| {
                        ui.label("File name:");
                        let edit = egui::TextEdit::singleline(&mut self.filename)
                            .desired_width(ui.available_width() - 220.0);
                        ui.add(edit);

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let ok = ui.add_sized([110.0, 34.0], egui::Button::new("OK"));
                            let cancel = ui.add_sized([110.0, 34.0], egui::Button::new("Cancel"));

                            if cancel.clicked() {
                                close = true;
                            }
                            if ok.clicked() {
                                // тут обычно вернуть выбранный путь наружу
                                close = true;
                            }
                        });
                    });
                });
            });

        if close {
            self.open = false;
        }
    }

    fn sidebar_panel(&mut self, ui: &mut egui::Ui) {
        let sidebar_w = 190.0;

        let frame = egui::Frame::none()
            .fill(egui::Color32::from_gray(245))
            .rounding(egui::Rounding {
                nw: 10.0,
                sw: 10.0,
                ne: 0.0,
                se: 0.0,
            })
            .inner_margin(egui::Margin::same(10.0));

        frame.show(ui, |ui| {
            ui.set_min_width(sidebar_w);
            ui.set_max_width(sidebar_w);

            ui.vertical(|ui| {
                for (item, icon, label) in SidebarItem::all() {
                    let selected = *item == self.sidebar;
                    let text = format!("{icon}  {label}");
                    let resp = ui.add_sized(
                        [sidebar_w - 8.0, 34.0],
                        egui::SelectableLabel::new(selected, text),
                    );
                    if resp.clicked() {
                        self.sidebar = *item;
                        // В реальном диалоге тут бы подгрузились файлы из каталога
                    }
                }
            });
        });
    }

    fn files_panel(&mut self, ui: &mut egui::Ui) {
        let frame = egui::Frame::none()
            .fill(egui::Color32::WHITE)
            .rounding(egui::Rounding {
                nw: 0.0,
                sw: 0.0,
                ne: 10.0,
                se: 10.0,
            })
            .inner_margin(egui::Margin::same(10.0));

        frame.show(ui, |ui| {
            ui.set_min_height(390.0);

            // Сетка как в макете: 3 колонки
            let cols = 3usize;
            let tile_w = (ui.available_width() - 2.0 * 14.0) / cols as f32; // грубо
            let tile_h = 120.0;

            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let mut i = 0usize;
                    while i < self.files.len() {
                        ui.horizontal(|ui| {
                            for c in 0..cols {
                                if i + c >= self.files.len() {
                                    // заполнить пустотой, чтобы выровнять ряд
                                    ui.add_space(tile_w);
                                    continue;
                                }
                                let idx = i + c;
                                let selected = self.selected == Some(idx);
                                let clicked =
                                    file_tile(ui, tile_w, tile_h, &self.files[idx], selected);

                                if clicked {
                                    self.selected = Some(idx);
                                    self.filename = self.files[idx].label.clone();
                                }
                            }
                        });
                        ui.add_space(12.0);
                        i += cols;
                    }
                });
        });
    }
}

fn file_tile(ui: &mut egui::Ui, w: f32, h: f32, item: &FileItem, selected: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::click());
    let rounding = egui::Rounding::same(10.0);

    let bg = if selected {
        egui::Color32::from_rgb(220, 235, 255)
    } else if resp.hovered() {
        egui::Color32::from_gray(245)
    } else {
        egui::Color32::from_gray(252)
    };

    let stroke = if selected {
        egui::Stroke::new(1.5, egui::Color32::from_rgb(60, 130, 250))
    } else {
        egui::Stroke::new(1.0, egui::Color32::from_gray(210))
    };

    ui.painter().rect(rect, rounding, bg, stroke);

    // Иконка: цветной квадрат + надпись (W/PDF/…)
    let icon_size = 58.0;
    let icon_rect = egui::Rect::from_min_size(
        egui::pos2(rect.center().x - icon_size / 2.0, rect.top() + 16.0),
        egui::vec2(icon_size, icon_size),
    );
    ui.painter()
        .rect_filled(icon_rect, egui::Rounding::same(12.0), item.kind.color());
    ui.painter().text(
        icon_rect.center(),
        egui::Align2::CENTER_CENTER,
        item.kind.tag(),
        egui::FontId::proportional(18.0),
        egui::Color32::WHITE,
    );

    // Подпись файла
    let text_rect = egui::Rect::from_min_max(
        egui::pos2(rect.left() + 8.0, rect.bottom() - 40.0),
        egui::pos2(rect.right() - 8.0, rect.bottom() - 10.0),
    );
    ui.painter().text(
        text_rect.center_top(),
        egui::Align2::CENTER_TOP,
        &item.label,
        egui::FontId::proportional(15.0),
        egui::Color32::from_gray(40),
    );

    resp.double_clicked() // как в файловом диалоге: двойной клик можно трактовать как OK
        || resp.clicked()
}
