use tauri_plugin_shell::ShellExt; // REQUIRED: Import the shell extension trait

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // 1. Initialize Plugins
        .plugin(tauri_plugin_opener::init()) // Default opener plugin
        .plugin(tauri_plugin_shell::init())  // REQUIRED: Initialize Shell plugin for Sidecar
        
        // 2. Register Commands that React can call
        .invoke_handler(tauri::generate_handler![greet])

        // 3. Setup hook: Runs once when the app starts
        .setup(|app| {
            // Spawn the Go Sidecar
            // "equinox-core" matches the name in tauri.conf.json -> bundle -> externalBin
            let sidecar_command = app.shell().sidecar("equinox-core").unwrap();
            let (mut _rx, _child) = sidecar_command
                .spawn()
                .expect("Failed to spawn sidecar");

            println!("Sidecar spawned successfully!");
            
            // Note: In a real app, you might want to read the sidecar's stdout here
            // to get the dynamic port number (we will do this in the next step).
            
            Ok(())
        })

        // 4. Run the app
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
