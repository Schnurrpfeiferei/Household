//! Whether the system asks for less motion. GPUI does not ask by itself, and
//! reading the system calls directly would need `unsafe`, so this asks the
//! system's own tools, once at start.

use std::process::Command;

use gpui::App;

#[cfg(target_os = "windows")]
const QUERY: (&str, &[&str], &str) = (
    "powershell",
    &[
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        "Add-Type -AssemblyName PresentationFramework; \
         [System.Windows.SystemParameters]::ClientAreaAnimation",
    ],
    // The answer when animations are switched off.
    "False",
);

#[cfg(target_os = "macos")]
const QUERY: (&str, &[&str], &str) = (
    "defaults",
    &["read", "com.apple.universalaccess", "reduceMotion"],
    "1",
);

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
const QUERY: (&str, &[&str], &str) = (
    "gsettings",
    &["get", "org.gnome.desktop.interface", "enable-animations"],
    "false",
);

fn reduced() -> bool {
    let (program, arguments, still) = QUERY;
    let mut command = Command::new(program);
    command.args(arguments);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        // No console window.
        command.creation_flags(0x0800_0000);
    }
    command
        .output()
        .is_ok_and(|output| String::from_utf8_lossy(&output.stdout).trim() == still)
}

/// Sets GPUI's reduced motion from the system's setting. A system that cannot
/// say keeps motion.
pub fn follow_system(cx: &mut App) {
    let answer = cx.background_executor().spawn(async { reduced() });
    cx.spawn(async move |cx| {
        let reduce = answer.await;
        cx.update(|cx| cx.set_reduce_motion(reduce));
    })
    .detach();
}
