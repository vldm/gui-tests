#![allow(non_snake_case)]
use dioxus::prelude::*;

const CSS: &str = r#"
    body { margin: 0; padding: 20px; background-color: #e5e5e5; display: flex; justify-content: center; align-items: center; height: 100vh; font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif; }
    .window { width: 640px; background: #ffffff; border-radius: 8px; box-shadow: 0 10px 30px rgba(0,0,0,0.2); display: flex; flex-direction: column; overflow: hidden; border: 1px solid #ccc; }
    .header { display: flex; justify-content: space-between; align-items: center; padding: 12px 20px; background: #f3f4f6; border-bottom: 1px solid #e5e7eb; }
    .header h1 { font-size: 15px; font-weight: 500; color: #374151; margin: 0; text-align: center; flex: 1; }
    .close-btn { background: none; border: none; font-size: 16px; color: #6b7280; cursor: pointer; }
    .body-area { display: flex; height: 360px; }
    .sidebar { width: 160px; background: #f9fafb; border-right: 1px solid #e5e7eb; padding-top: 10px; }
    .nav-item { display: flex; align-items: center; padding: 10px 15px; font-size: 14px; color: #4b5563; cursor: pointer; gap: 12px; }
    .nav-item.active { background: #3b82f6; color: white; }
    .nav-item.active .nav-icon { color: white; }
    .nav-icon { font-size: 16px; color: #6b7280; }
    .file-area { flex: 1; padding: 20px; overflow-y: auto; display: grid; grid-template-columns: repeat(3, 1fr); grid-auto-rows: min-content; gap: 20px; }
    .file-item { display: flex; flex-direction: column; align-items: center; gap: 8px; cursor: pointer; }
    .file-name { font-size: 13px; color: #374151; text-align: center; }
    .icon-box { width: 48px; height: 48px; border-radius: 4px; display: flex; justify-content: center; align-items: center; font-size: 24px; font-weight: bold; }
    .icon-word { background: #2b579a; color: white; }
    .icon-pdf { background: #cb2d2e; color: white; font-size: 14px; }
    .icon-image { background: #f3f4f6; border: 1px solid #e5e7eb; }
    .icon-ppt { background: #d24726; color: white; font-size: 20px;}
    .icon-excel { background: #217346; color: white; font-size: 20px;}
    .icon-music { background: #f3f4f6; border: 1px solid #e5e7eb; color: #3b82f6; }
    .icon-video { background: #5c2d91; color: white; }
    .icon-zip { background: #fbbf24; color: white; }
    .icon-txt { background: #f3f4f6; border: 1px solid #e5e7eb; color: #9ca3af; }
    .footer { display: flex; align-items: center; padding: 15px 20px; background: #f3f4f6; border-top: 1px solid #e5e7eb; gap: 12px; }
    .footer label { font-size: 14px; color: #374151; }
    .footer input { flex: 1; padding: 6px 10px; border: 1px solid #d1d5db; border-radius: 4px; font-size: 14px; outline: none; }
    .btn { padding: 8px 24px; border-radius: 4px; font-size: 14px; cursor: pointer; border: 1px solid transparent; font-weight: 500; }
    .btn-primary { background: #3b82f6; color: white; }
    .btn-primary:hover { background: #2563eb; }
    .btn-secondary { background: white; border-color: #d1d5db; color: #374151; }
    .btn-secondary:hover { background: #f9fafb; }
"#;

fn main() {
    launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        style { "{CSS}" }
        div { class: "window",
            // Заголовок окна
            div { class: "header",
                div { width: "16px" } // Placeholder for centering h1
                h1 { "Open File" }
                button { class: "close-btn", "✕" }
            }

            // Основная рабочая область
            div { class: "body-area",
                // Боковая панель
                div { class: "sidebar",
                    SidebarItem { icon: "🕒", label: "Recent", active: false }
                    SidebarItem { icon: "💻", label: "Desktop", active: false }
                    SidebarItem { icon: "📁", label: "Documents", active: true }
                    SidebarItem { icon: "⬇️", label: "Downloads", active: false }
                    SidebarItem { icon: "🖼️", label: "Pictures", active: false }
                }

                // Сетка файлов
                div { class: "file-area",
                    FileItem { icon_class: "icon-word", icon_text: "W", name: "Document1.docx" }
                    FileItem { icon_class: "icon-pdf", icon_text: "PDF", name: "Report.pdf" }
                    FileItem { icon_class: "icon-image", icon_text: "🌄", name: "Image1.jpg" }
                    FileItem { icon_class: "icon-ppt", icon_text: "P", name: "Presentation.pptx" }
                    FileItem { icon_class: "icon-excel", icon_text: "X", name: "Spreadsheet.xlsx" }
                    FileItem { icon_class: "icon-music", icon_text: "🎵", name: "Music.mp3" }
                    FileItem { icon_class: "icon-video", icon_text: "▶", name: "Video.mp4" }
                    FileItem { icon_class: "icon-zip", icon_text: "🗜", name: "Archive.zip" }
                    FileItem { icon_class: "icon-txt", icon_text: "📄", name: "Readme.txt" }
                }
            }

            // Нижняя панель (Футер)
            div { class: "footer",
                label { "File name:" }
                input {
                    r#type: "text",
                    value: "Document1.docx"
                }
                button { class: "btn btn-primary", "OK" }
                button { class: "btn btn-secondary", "Cancel" }
            }
        }
    }
}

// Компонент элемента боковой панели
#[derive(Props, Clone, PartialEq)]
struct SidebarItemProps {
    icon: String,
    label: String,
    active: bool,
}

#[component]
fn SidebarItem(props: SidebarItemProps) -> Element {
    let active_class = if props.active { "active" } else { "" };

    rsx! {
        div { class: "nav-item {active_class}",
            span { class: "nav-icon", "{props.icon}" }
            span { "{props.label}" }
        }
    }
}

// Компонент файла в сетке
#[derive(Props, Clone, PartialEq)]
struct FileItemProps {
    icon_class: String,
    icon_text: String,
    name: String,
}

#[component]
fn FileItem(props: FileItemProps) -> Element {
    rsx! {
        div { class: "file-item",
            div { class: "icon-box {props.icon_class}",
                "{props.icon_text}"
            }
            span { class: "file-name", "{props.name}" }
        }
    }
}
