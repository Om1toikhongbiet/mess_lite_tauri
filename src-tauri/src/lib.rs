#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .on_page_load(|webview, payload| {
            if let tauri::webview::PageLoadEvent::Finished = payload.event() {
                let _ = webview.eval(r#"
                    const style = document.createElement('style');
                    style.innerHTML = `
                        /* 1. Ẩn triệt để thanh Menu */
                        div[role="banner"] { 
                            display: none !important; 
                        }
                        
                        /* 2. Ép các biến hệ thống quy định chiều cao header của Meta về 0 */
                        :root {
                            --header-height: 0px !important;
                            --desktop-header-height: 0px !important;
                        }
                        
                        /* 3. Nã pháo trực tiếp vào 5 tầng thẻ bọc ngoài cùng của body để triệt tiêu mọi khoảng trống */
                        body > div,
                        body > div > div,
                        body > div > div > div,
                        body > div > div > div > div,
                        body > div > div > div > div > div {
                            padding-top: 0 !important;
                            margin-top: 0 !important;
                        }
                    `;
                    document.head.appendChild(style);
                "#);
            }
        })
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}