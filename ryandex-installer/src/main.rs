#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::ffi::OsStr;
use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ptr;
use std::thread;
use std::time::Duration;
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyW, RegDeleteTreeW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
    HKEY, HKEY_CURRENT_USER, KEY_READ, REG_DWORD, REG_SZ,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    MessageBoxW, IDCANCEL, IDNO, IDYES, MB_ICONERROR, MB_ICONINFORMATION, MB_ICONQUESTION, MB_OK,
    MB_YESNO, MB_YESNOCANCEL,
};

const APP_BYTES: &[u8] = include_bytes!("../../ryandex-native/target/release/ryandex-native.exe");
const APP_NAME: &str = "RYandexMusic";
const APP_VERSION: &str = env!("APP_VERSION");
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
    Some(
        PathBuf::from(profile)
            .join("Desktop")
            .join(format!("{APP_NAME}.lnk")),
    )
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

fn read_installed_version() -> Option<String> {
    let subkey = to_wide(UNINSTALL_SUBKEY);
    let value_name = to_wide("DisplayVersion");
    let mut hkey: HKEY = ptr::null_mut();
    let ok = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey) };
    if ok != 0 || hkey.is_null() {
        return None;
    }
    let mut buf = vec![0u16; 128];
    let mut buf_bytes = (buf.len() * 2) as u32;
    let mut reg_type = 0u32;
    let q_ok = unsafe {
        RegQueryValueExW(
            hkey,
            value_name.as_ptr(),
            ptr::null_mut(),
            &mut reg_type,
            buf.as_mut_ptr() as *mut u8,
            &mut buf_bytes,
        )
    };
    unsafe {
        let _ = RegCloseKey(hkey);
    }
    if q_ok != 0 || reg_type != REG_SZ {
        return None;
    }
    let len = (buf_bytes as usize / 2).min(buf.len());
    let s = String::from_utf16_lossy(&buf[..len])
        .trim_end_matches('\0')
        .trim()
        .to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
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

fn remove_shortcuts_and_registry() {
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
}

fn write_install_files(dir: &Path) -> Result<PathBuf, String> {
    fs::create_dir_all(dir).map_err(|e| format!("Не удалось создать папку:\n{e}"))?;
    let exe = dir.join(EXE_NAME);

    // Retry briefly in case the old process is still releasing the file lock
    let mut last_err = None;
    for _ in 0..8 {
        match fs::write(&exe, APP_BYTES) {
            Ok(()) => {
                last_err = None;
                break;
            }
            Err(e) => {
                last_err = Some(e);
                thread::sleep(Duration::from_millis(350));
            }
        }
    }
    if let Some(e) = last_err {
        return Err(format!("Не удалось записать файл:\n{e}"));
    }

    let uninstaller = dir.join("Uninstall.exe");
    if let Ok(self_exe) = std::env::current_exe() {
        if self_exe != uninstaller {
            let _ = fs::copy(self_exe, &uninstaller);
        }
    }

    if let Some(p) = desktop_shortcut_path() {
        create_shortcut(&p, &exe, dir);
    }
    if let Some(p) = start_menu_shortcut_path() {
        create_shortcut(&p, &exe, dir);
    }
    register_uninstall(dir, &exe, &uninstaller);
    Ok(exe)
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
    remove_shortcuts_and_registry();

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

    msg_box(
        "RYandexMusic",
        "RYandexMusic успешно удалён.",
        MB_OK | MB_ICONINFORMATION,
    );
}

/// Silent in-place upgrade launched automatically from inside RYandexMusic.
fn do_silent_update() {
    thread::sleep(Duration::from_millis(600));
    kill_running();
    let dir = install_dir();
    match write_install_files(&dir) {
        Ok(exe) => {
            let _ = Command::new(&exe).current_dir(&dir).spawn();
        }
        Err(e) => {
            msg_box("Ошибка обновления", &e, MB_OK | MB_ICONERROR);
        }
    }
}

fn do_install() {
    let dir = install_dir();
    let existing_exe = dir.join(EXE_NAME);
    let already_installed = existing_exe.exists();

    let clean_reinstall = if already_installed {
        let old_ver = read_installed_version()
            .map(|v| format!("v{v}"))
            .unwrap_or_else(|| "неизвестной версии".to_string());
        let ans = msg_box(
            "RYandexMusic уже установлен",
            &format!(
                "Найдена установленная версия RYandexMusic ({old_ver}).\n\
                 Версия в этом установщике: v{APP_VERSION}\n\n\
                 • Да — Обновить (настройки и кэш сохранятся)\n\
                 • Нет — Удалить старую и установить с нуля\n\
                 • Отмена — Выйти"
            ),
            MB_YESNOCANCEL | MB_ICONQUESTION,
        );
        match ans {
            IDYES => false,
            IDNO => true,
            IDCANCEL | _ => return,
        }
    } else {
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
        false
    };

    kill_running();

    if clean_reinstall {
        remove_shortcuts_and_registry();
        let _ = fs::remove_dir_all(&dir);
    }

    let exe = match write_install_files(&dir) {
        Ok(p) => p,
        Err(e) => {
            msg_box("Ошибка установки", &e, MB_OK | MB_ICONERROR);
            return;
        }
    };

    let launch = msg_box(
        "Установка завершена",
        &format!("RYandexMusic v{APP_VERSION} успешно установлен.\n\nЗапустить приложение сейчас?"),
        MB_YESNO | MB_ICONINFORMATION,
    );
    if launch == IDYES {
        let _ = Command::new(&exe).current_dir(&dir).spawn();
    }
}

fn is_invoked_as_uninstaller() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()))
        .map(|name| name.contains("uninstall"))
        .unwrap_or(false)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--uninstall") || is_invoked_as_uninstaller() {
        do_uninstall();
    } else if args.iter().any(|a| a == "--update") {
        do_silent_update();
    } else {
        do_install();
    }
}
