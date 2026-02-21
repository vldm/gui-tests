use leptos::*;

/// Главный компонент приложения
#[component]
pub fn App() -> impl IntoView {
    view! {
        // Контейнер на весь экран с серым фоном для центрирования окна
        <div class="min-h-screen bg-gray-200 flex items-center justify-center p-4 font-sans text-sm text-gray-800">
            <OpenFileDialog />
        </div>
    }
}

/// Компонент диалогового окна
#[component]
pub fn OpenFileDialog() -> impl IntoView {
    // Реактивное состояние
    let (selected_file, set_selected_file) = create_signal(String::from("Document1.docx"));
    let (active_tab, set_active_tab) = create_signal(String::from("Documents"));

    // Список файлов для отображения
    let files = vec![
        ("Document1.docx", "word"),
        ("Report.pdf", "pdf"),
        ("Image1.jpg", "image"),
        ("Presentation.pptx", "powerpoint"),
        ("Spreadsheet.xlsx", "excel"),
        ("Music.mp3", "audio"),
        ("Video.mp4", "video"),
        ("Archive.zip", "zip"),
        ("Readme.txt", "text"),
    ];

    view! {
        <div class="w-[640px] bg-white rounded-lg shadow-2xl flex flex-col overflow-hidden border border-gray-300 select-none">

            // --- Header ---
            <div class="relative flex items-center justify-center px-4 py-2 bg-[#f3f4f6] border-b border-gray-200 rounded-t-lg">
                <span class="font-medium text-gray-700">"Open File"</span>
                <button class="absolute right-3 text-gray-500 hover:text-gray-800 transition-colors">
                    <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12"></path>
                    </svg>
                </button>
            </div>

            // --- Body ---
            <div class="flex h-[360px]">

                // Sidebar (Left Menu)
                <div class="w-[160px] bg-[#f9fafb] border-r border-gray-200 flex flex-col py-2">
                    <SidebarItem icon="🕒" label="Recent" active=active_tab set_active=set_active_tab />
                    <SidebarItem icon="💻" label="Desktop" active=active_tab set_active=set_active_tab />
                    <SidebarItem icon="📁" label="Documents" active=active_tab set_active=set_active_tab />
                    <SidebarItem icon="⬇️" label="Downloads" active=active_tab set_active=set_active_tab />
                    <SidebarItem icon="🖼️" label="Pictures" active=active_tab set_active=set_active_tab />
                </div>

                // Main Content (File Grid)
                <div class="flex-1 p-6 bg-white overflow-y-auto">
                    <div class="grid grid-cols-3 gap-y-6 gap-x-4">
                        {files.into_iter().map(|(name, f_type)| {
                            view! {
                                <FileIcon
                                    name=name.to_string()
                                    file_type=f_type.to_string()
                                    selected_file=selected_file
                                    set_selected_file=set_selected_file
                                />
                            }
                        }).collect_view()}
                    </div>
                </div>
            </div>

            // --- Footer ---
            <div class="flex items-center justify-between px-4 py-3 bg-[#f3f4f6] border-t border-gray-200 rounded-b-lg">
                <div class="flex items-center flex-1 mr-4">
                    <label class="mr-2 text-gray-700">"File name:"</label>
                    <input
                        type="text"
                        class="flex-1 border border-gray-300 rounded px-2 py-1 focus:outline-none focus:border-blue-500 focus:ring-1 focus:ring-blue-500 bg-white"
                        prop:value=selected_file
                        on:input=move |ev| set_selected_file.set(event_target_value(&ev))
                    />
                </div>
                <div class="flex space-x-2">
                    <button class="px-6 py-1.5 bg-[#3b82f6] text-white rounded font-medium hover:bg-blue-600 focus:outline-none transition-colors">
                        "OK"
                    </button>
                    <button class="px-4 py-1.5 bg-gray-100 border border-gray-300 text-gray-700 rounded hover:bg-gray-200 focus:outline-none transition-colors">
                        "Cancel"
                    </button>
                </div>
            </div>
        </div>
    }
}

/// Компонент пункта бокового меню
#[component]
fn SidebarItem(
    icon: &'static str,
    label: &'static str,
    active: ReadSignal<String>,
    set_active: WriteSignal<String>,
) -> impl IntoView {
    let is_active = move || active.get() == label;

    view! {
        <div
            class=move || format!(
                "flex items-center w-full px-4 py-2 cursor-pointer transition-colors {}",
                if is_active() { "bg-[#3b82f6] text-white" } else { "text-gray-600 hover:bg-gray-200" }
            )
            on:click=move |_| set_active.set(label.to_string())
        >
            <span class="mr-3 text-lg opacity-80">{icon}</span>
            <span class=move || format!("text-sm {}", if is_active() { "font-medium" } else { "" })>
                {label}
            </span>
        </div>
    }
}

/// Компонент иконки файла в сетке
#[component]
fn FileIcon(
    name: String,
    file_type: String,
    selected_file: ReadSignal<String>,
    set_selected_file: WriteSignal<String>,
) -> impl IntoView {
    let name_clone = name.clone();
    let is_selected = move || selected_file.get() == name_clone;

    let name_clone = name.clone();
    view! {
        <div
            class=move || format!(
                "flex flex-col items-center justify-start p-2 rounded cursor-pointer border-2 transition-all {}",
                if is_selected() { "border-blue-200 bg-blue-50" } else { "border-transparent hover:bg-gray-50" }
            )
            on:click= move |_| set_selected_file.set(name_clone.clone())
        >
            // Визуализация иконки в зависимости от типа (упрощенная имитация графики из макета)
            <div class="w-14 h-14 mb-2 flex items-center justify-center relative">
                {match file_type.as_str() {
                    "word" => view! {
                        <div class="w-10 h-12 bg-white border border-gray-200 rounded shadow-sm flex items-center justify-center relative">
                           <div class="absolute -left-2 top-2 w-6 h-6 bg-blue-600 text-white font-bold flex items-center justify-center rounded-sm text-xs">"W"</div>
                        </div>
                    }.into_view(),
                    "pdf" => view! {
                        <div class="w-10 h-12 bg-white border border-gray-200 rounded shadow-sm flex items-center justify-center relative">
                           <div class="absolute -left-2 top-2 w-8 h-6 bg-red-600 text-white font-bold flex items-center justify-center rounded-sm text-[10px]">"PDF"</div>
                        </div>
                    }.into_view(),
                    "image" => view! { <span class="text-4xl">"🖼️"</span> }.into_view(),
                    "powerpoint" => view! {
                        <div class="w-10 h-12 bg-white border border-gray-200 rounded shadow-sm flex items-center justify-center relative">
                           <div class="absolute -left-2 top-2 w-6 h-6 bg-orange-500 text-white font-bold flex items-center justify-center rounded-sm text-xs">"P"</div>
                        </div>
                    }.into_view(),
                    "excel" => view! {
                        <div class="w-10 h-12 bg-white border border-gray-200 rounded shadow-sm flex items-center justify-center relative">
                           <div class="absolute -left-2 top-2 w-6 h-6 bg-green-500 text-white font-bold flex items-center justify-center rounded-sm text-xs">"X"</div>
                        </div>
                    }.into_view(),
                    "audio" => view! { <span class="text-4xl">"🎵"</span> }.into_view(),
                    "video" => view! { <span class="text-4xl">"🎬"</span> }.into_view(),
                    "zip" => view! { <span class="text-4xl">"🗂️"</span> }.into_view(),
                    "text" => view! {
                        <div class="w-10 h-12 bg-white border border-gray-200 rounded shadow-sm flex items-center justify-center relative">
                           <div class="w-6 border-b-2 border-gray-300 absolute top-3"></div>
                           <div class="w-6 border-b-2 border-gray-300 absolute top-5"></div>
                           <div class="w-4 border-b-2 border-gray-300 absolute top-7 left-2"></div>
                        </div>
                    }.into_view(),
                    _ => view! { <span class="text-4xl">"📄"</span> }.into_view(),
                }}
            </div>

            <span class="text-sm text-center text-gray-800 break-words w-full px-1">{name}</span>
        </div>
    }
}

pub fn main() {
    // Инициализируем вывод паник в консоль браузера (очень полезно для отладки Wasm)
    _ = console_log::init_with_level(log::Level::Debug);
    console_error_panic_hook::set_once();

    // Монтируем наше приложение
    leptos::mount_to_body(|| view! { <App/> })
}
