use leptos::*;

// -------------------------------
// Demo app entry
// -------------------------------
fn main() {
    mount_to_body(App);
}

#[component]
fn App() -> impl IntoView {
    view! {
        <Style/>
        <div class="page">
            <button class="open-btn">"Open dialog"</button>

            // Для демо всегда показываем окно.
            <FilePickerMock
                title="Open File"
                initial_folder="Documents"
            />
        </div>
    }
}

// -------------------------------
// Data models
// -------------------------------
#[derive(Clone)]
struct SidebarItem {
    id: &'static str,
    label: &'static str,
    icon: SidebarIcon,
}

#[derive(Clone)]
enum SidebarIcon {
    Clock,
    Desktop,
    Folder,
    Download,
    Pictures,
}

#[derive(Clone)]
struct FileItem {
    name: &'static str,
    kind: FileKind,
}

#[derive(Clone, Copy, PartialEq, Eq)]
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

// -------------------------------
// Main component
// -------------------------------
#[component]
fn FilePickerMock(
    #[prop(default = "Open File")] title: &'static str,
    #[prop(default = "Documents")] initial_folder: &'static str,
) -> impl IntoView {
    let sidebar = vec![
        SidebarItem {
            id: "recent",
            label: "Recent",
            icon: SidebarIcon::Clock,
        },
        SidebarItem {
            id: "desktop",
            label: "Desktop",
            icon: SidebarIcon::Desktop,
        },
        SidebarItem {
            id: "documents",
            label: "Documents",
            icon: SidebarIcon::Folder,
        },
        SidebarItem {
            id: "downloads",
            label: "Downloads",
            icon: SidebarIcon::Download,
        },
        SidebarItem {
            id: "pictures",
            label: "Pictures",
            icon: SidebarIcon::Pictures,
        },
    ];

    let files = vec![
        FileItem {
            name: "Document1.docx",
            kind: FileKind::Docx,
        },
        FileItem {
            name: "Report.pdf",
            kind: FileKind::Pdf,
        },
        FileItem {
            name: "Image1.jpg",
            kind: FileKind::Jpg,
        },
        FileItem {
            name: "Presentation.pptx",
            kind: FileKind::Pptx,
        },
        FileItem {
            name: "Spreadsheet.xlsx",
            kind: FileKind::Xlsx,
        },
        FileItem {
            name: "Music.mp3",
            kind: FileKind::Mp3,
        },
        FileItem {
            name: "Video.mp4",
            kind: FileKind::Mp4,
        },
        FileItem {
            name: "Archive.zip",
            kind: FileKind::Zip,
        },
        FileItem {
            name: "Readme.txt",
            kind: FileKind::Txt,
        },
    ];

    let (active_sidebar, set_active_sidebar) =
        create_signal::<String>(initial_folder.to_lowercase());
    let (selected_file, set_selected_file) = create_signal::<Option<FileItem>>(None);
    let (file_name, set_file_name) = create_signal(String::new());

    // Когда выбираем файл — кладем его имя в input
    let on_select = move |f: FileItem| {
        set_selected_file.set(Some(f.clone()));
        set_file_name.set(f.name.to_string());
    };

    let ok_enabled = Signal::derive(move || !file_name.get().trim().is_empty());

    view! {
        <div class="backdrop" role="presentation">
            <div class="dialog" role="dialog" aria-modal="true" aria-label="Open file dialog">
                // Header
                <div class="dialog-header">
                    <div class="dialog-title">{title}</div>
                    <button class="close-btn" aria-label="Close">"×"</button>
                </div>

                // Body
                <div class="dialog-body">
                    // Sidebar
                    <aside class="sidebar" aria-label="Locations">
                        <For
                            each=move || sidebar.clone()
                            key=|it| it.id
                            children=move |it| {
                                let is_active = Signal::derive({
                                    let id = it.id.to_string();
                                    move || active_sidebar.get() == id
                                });

                                let id = it.id.to_string();
                                view! {
                                    <button
                                        class=move || {
                                            if is_active.get() { "side-item active" } else { "side-item" }
                                        }
                                        on:click=move |_| set_active_sidebar.set(id.clone())
                                    >
                                        <span class="side-ico" aria-hidden="true">{sidebar_icon_view(&it.icon)}</span>
                                        <span class="side-label">{it.label}</span>
                                    </button>
                                }
                            }
                        />
                    </aside>

                    // Files grid
                    <section class="files" aria-label="Files">
                        <div class="files-grid" role="list">
                            <For
                                each=move || files.clone()
                                key=|f| f.name
                                children=move |f| {
                                    let is_selected = Signal::derive({
                                        let name = f.name;
                                        move || selected_file.get().as_ref().map(|x| x.name) == Some(name)
                                    });

                                    let f_click = f.clone();
                                    let f_keydown = f.clone();
                                    let f_dbl = f.clone();

                                    view! {
                                        <div
                                            class=move || if is_selected.get() { "file-card selected" } else { "file-card" }
                                            role="listitem"
                                            tabindex="0"
                                            on:click=move |_| on_select(f_click.clone())
                                            on:dblclick=move |_| {
                                                on_select(f_dbl.clone());
                                                // Здесь обычно закрывают диалог и возвращают выбранный путь.
                                                logging::log!("OK: {}", file_name.get_untracked());
                                            }
                                            on:keydown=move |ev| {
                                                if ev.key() == "Enter" {
                                                    on_select(f_keydown.clone());
                                                }
                                            }
                                        >
                                            <div class="file-ico" aria-hidden="true">{file_icon_view(f.kind)}</div>
                                            <div class="file-name">{f.name}</div>
                                        </div>
                                    }
                                }
                            />
                        </div>
                    </section>
                </div>

                // Footer
                <div class="dialog-footer">
                    <div class="file-row">
                        <label class="file-label" for="fileName">"File name:"</label>
                        <input
                            id="fileName"
                            class="file-input"
                            type="text"
                            prop:value=file_name
                            on:input=move |ev| set_file_name.set(event_target_value(&ev))
                            placeholder="Choose a file…"
                        />
                    </div>

                    <div class="btn-row">
                        <button
                            class=move || if ok_enabled.get() { "btn btn-primary" } else { "btn btn-primary disabled" }
                            disabled=move || !ok_enabled.get()
                            on:click=move |_| {
                                logging::log!("OK: {}", file_name.get_untracked());
                            }
                        >
                            "OK"
                        </button>
                        <button class="btn" on:click=move |_| logging::log!("Cancel")>
                            "Cancel"
                        </button>
                    </div>
                </div>
            </div>
        </div>
    }
}

// -------------------------------
// Icons
// -------------------------------
fn sidebar_icon_view(icon: &SidebarIcon) -> impl IntoView {
    let (path, viewbox) = match icon {
        SidebarIcon::Clock => (
            "M12 8v5l3 2M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20Z",
            "0 0 24 24",
        ),
        SidebarIcon::Desktop => ("M4 5h16v10H4zM8 19h8M10 15v4M14 15v4", "0 0 24 24"),
        SidebarIcon::Folder => (
            "M3 7a2 2 0 0 1 2-2h5l2 2h7a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z",
            "0 0 24 24",
        ),
        SidebarIcon::Download => ("M12 3v10m0 0 4-4m-4 4-4-4M5 21h14", "0 0 24 24"),
        SidebarIcon::Pictures => (
            "M4 6h16v12H4zM8 11a2 2 0 1 0 0-4 2 2 0 0 0 0 4Zm12 5-5-5-6 6",
            "0 0 24 24",
        ),
    };

    view! {
        <svg class="ico" xmlns="http://www.w3.org/2000/svg" viewBox=viewbox fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            <path d=path/>
        </svg>
    }
}

fn file_icon_view(kind: FileKind) -> impl IntoView {
    match kind {
        FileKind::Docx => file_badge("W", "badge badge-doc").into_view(),
        FileKind::Pdf => file_badge("PDF", "badge badge-pdf").into_view(),
        FileKind::Jpg => picture_badge().into_view(),
        FileKind::Pptx => file_badge("P", "badge badge-ppt").into_view(),
        FileKind::Xlsx => file_badge("X", "badge badge-xls").into_view(),
        FileKind::Mp3 => music_badge().into_view(),
        FileKind::Mp4 => video_badge().into_view(),
        FileKind::Zip => zip_badge().into_view(),
        FileKind::Txt => text_badge().into_view(),
    }
}

fn file_badge(text: &'static str, class: &'static str) -> impl IntoView {
    view! {
        <div class=class>
            <span class="badge-text">{text}</span>
        </div>
    }
}

fn picture_badge() -> impl IntoView {
    view! {
        <div class="badge badge-img">
            <div class="sun"/>
            <div class="mountain"/>
        </div>
    }
}

fn music_badge() -> impl IntoView {
    view! {
        <div class="badge badge-music">
            <svg class="badge-svg" xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <path d="M9 18a2 2 0 1 0 0 4 2 2 0 0 0 0-4Z"/>
                <path d="M19 16a2 2 0 1 0 0 4 2 2 0 0 0 0-4Z"/>
                <path d="M11 20V6l10-2v14"/>
            </svg>
        </div>
    }
}

fn video_badge() -> impl IntoView {
    view! {
        <div class="badge badge-video">
            <div class="play"/>
        </div>
    }
}

fn zip_badge() -> impl IntoView {
    view! {
        <div class="badge badge-zip">
            <div class="zip-tab"/>
            <div class="zip-teeth"/>
        </div>
    }
}

fn text_badge() -> impl IntoView {
    view! {
        <div class="badge badge-txt">
            <div class="lines">
                <span/><span/><span/>
            </div>
        </div>
    }
}

// -------------------------------
// Styles
// -------------------------------
#[component]
fn Style() -> impl IntoView {
    view! {
        <style>
            {r#"
            :root{
              --bg: #f3f4f6;
              --panel: #ffffff;
              --border: #d1d5db;
              --text: #111827;
              --muted: #6b7280;
              --shadow: 0 20px 60px rgba(0,0,0,.18);
              --blue: #2f6fed;
              --blue-weak: rgba(47,111,237,.12);
              --btn: #e5e7eb;
            }
            *{ box-sizing: border-box; }
            html,body{ height:100%; margin:0; font-family: ui-sans-serif, system-ui, -apple-system, Segoe UI, Roboto, Arial, sans-serif; color:var(--text); }
            .page{
              min-height:100vh;
              display:flex;
              align-items:center;
              justify-content:center;
              background: radial-gradient(1200px 700px at 30% 10%, #fff, var(--bg));
            }
            .open-btn{
              position: fixed;
              top: 24px;
              left: 24px;
              padding: 10px 14px;
              border: 1px solid var(--border);
              border-radius: 10px;
              background: #fff;
            }

            .backdrop{
              position: fixed;
              inset: 0;
              background: rgba(0,0,0,.10);
              display:flex;
              align-items:center;
              justify-content:center;
              padding: 24px;
            }
            .dialog{
              width: min(980px, 96vw);
              height: min(640px, 88vh);
              background: var(--panel);
              border: 1px solid rgba(0,0,0,.08);
              border-radius: 14px;
              box-shadow: var(--shadow);
              overflow: hidden;
              display:flex;
              flex-direction: column;
            }

            .dialog-header{
              height: 64px;
              display:flex;
              align-items:center;
              justify-content:center;
              position: relative;
              border-bottom: 1px solid var(--border);
              background: linear-gradient(#ffffff, #fbfbfb);
            }
            .dialog-title{
              font-size: 28px;
              font-weight: 600;
              letter-spacing: .2px;
            }
            .close-btn{
              position:absolute;
              right: 18px;
              top: 14px;
              width: 36px;
              height: 36px;
              border-radius: 10px;
              border: 1px solid var(--border);
              background: #fff;
              font-size: 22px;
              line-height: 1;
              color: #4b5563;
              cursor: pointer;
            }

            .dialog-body{
              flex: 1;
              display:flex;
              min-height: 0;
            }

            /* Sidebar */
            .sidebar{
              width: 240px;
              border-right: 1px solid var(--border);
              padding: 18px 12px;
              background: #fafafa;
            }
            .side-item{
              width: 100%;
              display:flex;
              align-items:center;
              gap: 12px;
              padding: 12px 12px;
              border-radius: 12px;
              border: 1px solid transparent;
              background: transparent;
              cursor: pointer;
              color: #111827;
              font-size: 18px;
            }
            .side-item:hover{
              background: rgba(0,0,0,.03);
              border-color: rgba(0,0,0,.04);
            }
            .side-item.active{
              background: var(--blue);
              color: #fff;
            }
            .side-ico{
              width: 26px;
              height: 26px;
              display:grid;
              place-items:center;
              opacity: .95;
            }
            .ico{ width: 22px; height: 22px; }

            /* Files grid */
            .files{
              flex: 1;
              padding: 22px;
              overflow: auto;
              background: #fff;
            }
            .files-grid{
              display:grid;
              grid-template-columns: repeat(3, minmax(180px, 1fr));
              gap: 26px 34px;
              padding: 10px 6px;
            }
            @media (max-width: 860px){
              .sidebar{ width: 210px; }
              .files-grid{ grid-template-columns: repeat(2, minmax(170px, 1fr)); }
            }
            @media (max-width: 620px){
              .sidebar{ display:none; }
              .files-grid{ grid-template-columns: repeat(2, minmax(150px, 1fr)); }
            }

            .file-card{
              display:flex;
              flex-direction: column;
              align-items: center;
              gap: 12px;
              padding: 10px;
              border-radius: 14px;
              border: 1px solid transparent;
              cursor: pointer;
              user-select: none;
            }
            .file-card:hover{
              background: rgba(0,0,0,.02);
              border-color: rgba(0,0,0,.06);
            }
            .file-card.selected{
              background: var(--blue-weak);
              border-color: rgba(47,111,237,.35);
            }
            .file-ico{
              width: 86px;
              height: 86px;
              display:grid;
              place-items:center;
            }
            .file-name{
              font-size: 18px;
              color: #1f2937;
            }

            /* Bottom bar */
            .dialog-footer{
              border-top: 1px solid var(--border);
              padding: 14px 16px;
              background: #fbfbfb;
              display:flex;
              align-items:center;
              justify-content: space-between;
              gap: 16px;
              flex-wrap: wrap;
            }
            .file-row{
              display:flex;
              align-items:center;
              gap: 12px;
              min-width: min(640px, 100%);
              flex: 1;
            }
            .file-label{
              font-size: 18px;
              color: #111827;
              white-space: nowrap;
            }
            .file-input{
              flex: 1;
              height: 42px;
              padding: 0 12px;
              border-radius: 10px;
              border: 1px solid var(--border);
              background: #fff;
              font-size: 18px;
              outline: none;
            }
            .file-input:focus{
              border-color: rgba(47,111,237,.55);
              box-shadow: 0 0 0 4px rgba(47,111,237,.12);
            }
            .btn-row{
              display:flex;
              gap: 12px;
            }
            .btn{
              height: 42px;
              min-width: 110px;
              padding: 0 16px;
              border-radius: 10px;
              border: 1px solid var(--border);
              background: #fff;
              font-size: 18px;
              cursor: pointer;
            }
            .btn:hover{ background: #f8fafc; }
            .btn-primary{
              background: var(--blue);
              color: #fff;
              border-color: rgba(0,0,0,.05);
            }
            .btn-primary:hover{ filter: brightness(.98); }
            .btn-primary.disabled{
              opacity: .55;
              cursor: not-allowed;
            }

            /* "Bright" file badges */
            .badge{
              width: 78px;
              height: 78px;
              border-radius: 14px;
              position: relative;
              display:grid;
              place-items:center;
              box-shadow: 0 10px 18px rgba(0,0,0,.08);
              border: 1px solid rgba(0,0,0,.08);
            }
            .badge-text{
              font-weight: 800;
              font-size: 28px;
              color: #fff;
              letter-spacing: .6px;
            }
            .badge-doc{ background: linear-gradient(135deg, #2f6fed, #1d4ed8); }
            .badge-pdf{ background: linear-gradient(135deg, #ef4444, #b91c1c); }
            .badge-ppt{ background: linear-gradient(135deg, #fb923c, #c2410c); }
            .badge-xls{ background: linear-gradient(135deg, #22c55e, #15803d); }

            .badge-img{
              background: linear-gradient(180deg, #93c5fd, #e0f2fe);
              overflow:hidden;
            }
            .badge-img .sun{
              position:absolute; top: 14px; left: 14px;
              width: 16px; height: 16px; border-radius: 50%;
              background: #facc15;
            }
            .badge-img .mountain{
              position:absolute; bottom: 10px; left: 10px; right: 10px;
              height: 34px;
              background: linear-gradient(135deg, #166534, #22c55e);
              clip-path: polygon(0% 100%, 26% 46%, 44% 68%, 62% 36%, 100% 100%);
              border-radius: 10px;
              opacity: .95;
            }

            .badge-music{ background: linear-gradient(135deg, #e5e7eb, #ffffff); }
            .badge-svg{ width: 40px; height: 40px; color: #2563eb; }

            .badge-video{
              background: linear-gradient(135deg, #a78bfa, #6d28d9);
            }
            .badge-video .play{
              width: 0; height: 0;
              border-left: 18px solid #fff;
              border-top: 12px solid transparent;
              border-bottom: 12px solid transparent;
              margin-left: 4px;
              filter: drop-shadow(0 4px 10px rgba(0,0,0,.25));
            }

            .badge-zip{
              background: linear-gradient(135deg, #fbbf24, #f59e0b);
              overflow:hidden;
            }
            .badge-zip .zip-tab{
              position:absolute; top: 10px; left: 12px;
              width: 22px; height: 10px;
              border-radius: 6px;
              background: rgba(255,255,255,.85);
            }
            .badge-zip .zip-teeth{
              position:absolute; top: 24px; left: 18px;
              width: 10px; height: 46px;
              background: repeating-linear-gradient(
                to bottom,
                rgba(255,255,255,.9) 0px,
                rgba(255,255,255,.9) 6px,
                rgba(255,255,255,.2) 6px,
                rgba(255,255,255,.2) 12px
              );
              border-radius: 6px;
              opacity: .95;
            }

            .badge-txt{
              background: linear-gradient(135deg, #ffffff, #f3f4f6);
            }
            .badge-txt .lines{
              width: 44px;
              display:flex;
              flex-direction: column;
              gap: 8px;
            }
            .badge-txt .lines span{
              height: 4px;
              border-radius: 999px;
              background: #9ca3af;
              opacity: .9;
            }
            .badge-txt .lines span:nth-child(2){ width: 70%; }
            .badge-txt .lines span:nth-child(3){ width: 85%; }

            "#}
        </style>
    }
}
