use std::fs::OpenOptions;
use std::io::Write;
use std::panic;
use std::time::{SystemTime, UNIX_EPOCH};

fn log_path() -> std::path::PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|parent| parent.join("bounce-blade-diagnostics.log")))
        .unwrap_or_else(|| std::path::PathBuf::from("bounce-blade-diagnostics.log"))
}

pub fn log(message: &str) {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default();
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(log_path()) {
        let _ = writeln!(file, "[unix:{timestamp}] {message}");
        let _ = file.flush();
    }
}

pub fn install_panic_hook() {
    panic::set_hook(Box::new(|info| {
        let location = info.location()
            .map(|location| format!("{}:{}:{}", location.file(), location.line(), location.column()))
            .unwrap_or_else(|| "unknown location".to_owned());
        let message = info.payload().downcast_ref::<&str>().copied()
            .or_else(|| info.payload().downcast_ref::<String>().map(String::as_str))
            .unwrap_or("non-string panic payload");
        log(&format!("PANIC at {location}: {message}"));
        log(&format!("backtrace:\\n{}", std::backtrace::Backtrace::force_capture()));
    }));
    log("panic diagnostics hook installed");
}
