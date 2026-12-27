#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::ffi::OsStr;
use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ptr;
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyW, RegDeleteTreeW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, REG_DWORD,
    REG_SZ,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    MessageBoxW, IDYES, MB_ICONERROR, MB_ICONINFORMATION, MB_ICONQUESTION, MB_OK, MB_YESNO,
};

const APP_BYTES: &[u8] = include_bytes!("../../ryandex-native/target/release/ryandex-native.exe");
const APP_NAME: &str = "RYandexMusic";
const APP_VERSION: &str = "0.5.0";
const EXE_NAME: &str = "RYandexMusic.exe";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const UNINSTALL_SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\RYandexMusic";

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn msg_box(title: &str, text: &str, flags: u32) -> i32 {
    let t = to_wide(title);
    let m = to_wide(text);
    unsafe { MessageBoxW(ptr::null_mut(), m.as_ptr(), t.as_ptr(), flags) }
}

fn install_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("Programs").join(APP_NAME)
}

fn desktop_shortcut_path() -> Option<PathBuf> {
    let profile = std::env::var_os("USERPROFILE")?;
    Some(PathBuf::from(profile).join("Desktop").join(format!("{APP_NAME}.lnk")))
}

fn start_menu_shortcut_path() -> Option<PathBuf> {
    let appdata = std::env::var_os("APPDATA")?;
    Some(
        PathBuf::from(appdata)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join(format!("{APP_NAME}.lnk")),
    )
}

fn create_shortcut(lnk_path: &Path, target_exe: &Path, working_dir: &Path) {
    if let Some(parent) = lnk_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let esc = |s: &str| s.replace('\'', "''");
    let script = format!(
        "$ws = New-Object -ComObject WScript.Shell; \
         $s = $ws.CreateShortcut('{}'); \
         $s.TargetPath = '{}'; \
         $s.WorkingDirectory = '{}'; \
         $s.Description = 'RYandexMusic'; \
         $s.Save()",
        esc(&lnk_path.to_string_lossy()),
        esc(&target_exe.to_string_lossy()),
        esc(&working_dir.to_string_lossy()),
    );
    let _ = Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
        .creation_flags(CREATE_NO_WINDOW)
        .status();
}

fn set_reg_sz(hkey: HKEY, name: &str, value: &str) {
    let n = to_wide(name);
    let v = to_wide(value);
    unsafe {
        let _ = RegSetValueExW(
            hkey,
            n.as_ptr(),
            0,
            REG_SZ,
            v.as_ptr() as *const u8,
            (v.len() * 2) as u32,
        );
    }
}

fn set_reg_dword(hkey: HKEY, name: &str, value: u32) {
    let n = to_wide(name);
    let bytes = value.to_le_bytes();
    unsafe {
        let _ = RegSetValueExW(
            hkey,
            n.as_ptr(),
            0,
            REG_DWORD,
            bytes.as_ptr(),
            bytes.len() as u32,
        );
    }
}

fn register_uninstall(dir: &Path, exe: &Path, uninstaller: &Path) {
    let subkey = to_wide(UNINSTALL_SUBKEY);
    let mut hkey: HKEY = ptr::null_mut();
    let ok = unsafe { RegCreateKeyW(HKEY_CURRENT_USER, subkey.as_ptr(), &mut hkey) };
    if ok != 0 || hkey.is_null() {
        return;
    }
    let uninstall_cmd = format!("\"{}\" --uninstall", uninstaller.display());
    set_reg_sz(hkey, "DisplayName", APP_NAME);
    set_reg_sz(hkey, "DisplayVersion", APP_VERSION);
    set_reg_sz(hkey, "Publisher", "RYandexMusic");
    set_reg_sz(hkey, "InstallLocation", &dir.to_string_lossy());
    set_reg_sz(hkey, "DisplayIcon", &exe.to_string_lossy());
    set_reg_sz(hkey, "UninstallString", &uninstall_cmd);
    set_reg_dword(hkey, "NoModify", 1);
    set_reg_dword(hkey, "NoRepair", 1);
    set_reg_dword(hkey, "EstimatedSize", (APP_BYTES.len() / 1024) as u32);
    unsafe {
        let _ = RegCloseKey(hkey);
    }
}

fn kill_running() {
    let _ = Command::new("taskkill")
        .args(["/F", "/IM", EXE_NAME])
        .creation_flags(CREATE_NO_WINDOW)
        .status();
}

fn do_uninstall() {
    let ans = msg_box(
        "Удаление RYandexMusic",
        "Удалить RYandexMusic с этого компьютера?\n(Ваши настройки и кэш в AppData не будут затронуты.)",
        MB_YESNO | MB_ICONQUESTION,
    );
    if ans != IDYES {
        return;
    }

    kill_running();

    if let Some(p) = desktop_shortcut_path() {
        let _ = fs::remove_file(p);
    }
    if let Some(p) = start_menu_shortcut_path() {
        let _ = fs::remove_file(p);
    }

    let subkey = to_wide(UNINSTALL_SUBKEY);
    unsafe {
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, subkey.as_ptr());
    }

    let dir = install_dir();
    let exe = dir.join(EXE_NAME);
    let _ = fs::remove_file(&exe);

    // Schedule removal of the install folder (including this uninstaller exe) after exit
    let cmd = format!(
        "ping 127.0.0.1 -n 2 > nul & rmdir /s /q \"{}\"",
        dir.display()
    );
    let _ = Command::new("cmd")
        .args(["/C", &cmd])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();

    msg_box("RYandexMusic", "RYandexMusic успешно удалён.", MB_OK | MB_ICONINFORMATION);
}

fn do_install() {
    let dir = install_dir();
    let ans = msg_box(
        "Установка RYandexMusic",
        &format!(
            "Установить RYandexMusic v{APP_VERSION}?\n\n\
             Папка установки:\n{}\n\n\
             Будут созданы ярлыки на рабочем столе и в меню «Пуск», \
             а также запись для удаления в параметрах Windows.",
            dir.display()
        ),
        MB_YESNO | MB_ICONQUESTION,
    );
    if ans != IDYES {
        return;
    }

    kill_running();

    if let Err(e) = fs::create_dir_all(&dir) {
        msg_box("Ошибка установки", &format!("Не удалось создать папку:\n{e}"), MB_OK | MB_ICONERROR);
        return;
    }

    let exe = dir.join(EXE_NAME);
    if let Err(e) = fs::write(&exe, APP_BYTES) {
        msg_box("Ошибка установки", &format!("Не удалось записать файл:\n{e}"), MB_OK | MB_ICONERROR);
        return;
    }

    // Copy self as uninstaller inside install dir
    let uninstaller = dir.join("Uninstall.exe");
    if let Ok(self_exe) = std::env::current_exe() {
        let _ = fs::copy(self_exe, &uninstaller);
    }

    if let Some(p) = desktop_shortcut_path() {
        create_shortcut(&p, &exe, &dir);
    }
    if let Some(p) = start_menu_shortcut_path() {
        create_shortcut(&p, &exe, &dir);
    }
    register_uninstall(&dir, &exe, &uninstaller);

    let launch = msg_box(
        "Установка завершена",
        "RYandexMusic успешно установлен.\n\nЗапустить приложение сейчас?",
        MB_YESNO | MB_ICONINFORMATION,
    );
    if launch == IDYES {
        let _ = Command::new(&exe).current_dir(&dir).spawn();
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--uninstall") {
        do_uninstall();
    } else {
        do_install();
    }
}
