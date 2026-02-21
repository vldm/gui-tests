use iced::alignment::{self, Alignment};
use iced::widget::{button, column, container, row, text, text_input, Rule, Space};
use iced::{Element, Length, Sandbox, Settings, Theme};

pub fn main() -> iced::Result {
    FileDialog::run(Settings {
        window: iced::window::Settings {
            size: iced::Size::new(750.0, 500.0),
            ..Default::default()
        },
        ..Default::default()
    })
}

struct FileDialog {
    selected_tab: Tab,
    file_name: String,
    files: Vec<FileItem>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Recent,
    Desktop,
    Documents,
    Downloads,
    Pictures,
}

#[derive(Debug, Clone)]
struct FileItem {
    name: String,
    icon: String,
}

#[derive(Debug, Clone)]
enum Message {
    TabSelected(Tab),
    FileSelected(String),
    FileNameChanged(String),
    OkPressed,
    CancelPressed,
}

impl Sandbox for FileDialog {
    type Message = Message;

    fn new() -> Self {
        Self {
            selected_tab: Tab::Documents,
            file_name: "Document1.docx".to_string(),
            files: vec![
                FileItem {
                    name: "Document1.docx".to_string(),
                    icon: "📘".to_string(),
                },
                FileItem {
                    name: "Report.pdf".to_string(),
                    icon: "📕".to_string(),
                },
                FileItem {
                    name: "Image1.jpg".to_string(),
                    icon: "🌄".to_string(),
                },
                FileItem {
                    name: "Presentation.pptx".to_string(),
                    icon: "🟧".to_string(),
                },
                FileItem {
                    name: "Spreadsheet.xlsx".to_string(),
                    icon: "🟩".to_string(),
                },
                FileItem {
                    name: "Music.mp3".to_string(),
                    icon: "🎵".to_string(),
                },
                FileItem {
                    name: "Video.mp4".to_string(),
                    icon: "🎬".to_string(),
                },
                FileItem {
                    name: "wamex-object.rs".to_string(),
                    icon: "🦀".to_string(),
                }, // Немного zero-copy магии
                FileItem {
                    name: "Readme.txt".to_string(),
                    icon: "📝".to_string(),
                },
            ],
        }
    }

    fn title(&self) -> String {
        String::from("Open File")
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::TabSelected(tab) => {
                self.selected_tab = tab;
            }
            Message::FileSelected(name) => {
                self.file_name = name;
            }
            Message::FileNameChanged(name) => {
                self.file_name = name;
            }
            Message::OkPressed => {
                println!("Opening: {}", self.file_name);
            }
            Message::CancelPressed => {
                println!("Cancelled");
            }
        }
    }

    fn view(&self) -> Element<Message> {
        // --- Боковая панель ---
        let sidebar = column![
            sidebar_item("🕒  Recent", Tab::Recent, self.selected_tab),
            sidebar_item("🖥️  Desktop", Tab::Desktop, self.selected_tab),
            sidebar_item("📁  Documents", Tab::Documents, self.selected_tab),
            sidebar_item("⬇️  Downloads", Tab::Downloads, self.selected_tab),
            sidebar_item("🖼️  Pictures", Tab::Pictures, self.selected_tab),
        ]
        .spacing(5)
        .padding(10)
        .width(Length::Fixed(180.0));

        // --- Основная область с файлами (Сетка 3x3) ---
        let mut grid = column![].spacing(30);
        for chunk in self.files.chunks(3) {
            let mut grid_row = row![].spacing(40);
            for file in chunk {
                grid_row = grid_row.push(file_view(file));
            }
            grid = grid.push(grid_row);
        }

        let content = container(grid)
            .padding(30)
            .width(Length::Fill)
            .height(Length::Fill);

        // Объединяем боковую панель и контент, добавляем разделитель
        let main_area = row![sidebar, Rule::vertical(1), content].height(Length::Fill);

        // --- Нижняя панель ---
        let bottom_bar = container(
            row![
                text("File name:").size(16),
                text_input("", &self.file_name)
                    .on_input(Message::FileNameChanged)
                    .padding(8)
                    .width(Length::Fill),
                button(text("OK").horizontal_alignment(alignment::Horizontal::Center))
                    .on_press(Message::OkPressed)
                    .padding([8, 20])
                    .width(Length::Fixed(90.0))
                    .style(iced::theme::Button::Primary), // Синяя кнопка
                button(text("Cancel").horizontal_alignment(alignment::Horizontal::Center))
                    .on_press(Message::CancelPressed)
                    .padding([8, 20])
                    .width(Length::Fixed(90.0))
                    .style(iced::theme::Button::Secondary), // Серая кнопка
            ]
            .spacing(15)
            .align_items(Alignment::Center),
        )
        .padding(15)
        // Имитируем серый фон нижней панели, как на макете
        .style(iced::theme::Container::Box);

        // Итоговая компоновка
        column![main_area, Rule::horizontal(1), bottom_bar].into()
    }

    fn theme(&self) -> Theme {
        Theme::Light
    }
}

// Вспомогательная функция для элементов боковой панели
fn sidebar_item(label: &str, tab: Tab, selected: Tab) -> Element<Message> {
    let is_selected = tab == selected;

    // Если вкладка выбрана, делаем кнопку Primary (синей), иначе Text (прозрачной)
    let style = if is_selected {
        iced::theme::Button::Primary
    } else {
        iced::theme::Button::Text
    };

    button(text(label).size(15).width(Length::Fill))
        .width(Length::Fill)
        .padding([10, 15])
        .style(style)
        .on_press(Message::TabSelected(tab))
        .into()
}

// Вспомогательная функция для отрисовки отдельного файла/иконки
fn file_view(file: &FileItem) -> Element<Message> {
    let content = column![
        text(&file.icon).size(50),
        Space::with_height(Length::Fixed(10.0)),
        text(&file.name).size(14),
    ]
    .align_items(Alignment::Center);

    button(content)
        .padding(10)
        .style(iced::theme::Button::Text) // Плоская кнопка без фона
        .on_press(Message::FileSelected(file.name.clone()))
        .width(Length::Fixed(110.0))
        .into()
}
