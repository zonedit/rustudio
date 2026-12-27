use std::cell::RefCell;
use std::ffi::c_void;
use std::ptr::{null, null_mut};

use rustudio_native_chat_prototype::history::History;
use rustudio_native_chat_prototype::replay::{sample_chunks, seed_transcript, Event, Replay};

type Handle = *mut c_void;
type Wparam = usize;
type Lparam = isize;
type Proc = unsafe extern "system" fn(Handle, u32, Wparam, Lparam) -> isize;

#[repr(C)]
struct WindowClass {
    style: u32,
    proc: Option<Proc>,
    class_extra: i32,
    window_extra: i32,
    instance: Handle,
    icon: Handle,
    cursor: Handle,
    background: Handle,
    menu_name: *const u16,
    class_name: *const u16,
}
#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}
#[repr(C)]
struct Msg {
    hwnd: Handle,
    message: u32,
    wparam: Wparam,
    lparam: Lparam,
    time: u32,
    point: Point,
    private: u32,
}
#[repr(C)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassW(class: *const WindowClass) -> u16;
    fn CreateWindowExW(
        ex: u32,
        class: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: Handle,
        id: Handle,
        instance: Handle,
        param: Handle,
    ) -> Handle;
    fn DefWindowProcW(hwnd: Handle, msg: u32, wp: Wparam, lp: Lparam) -> isize;
    fn ShowWindow(hwnd: Handle, cmd: i32) -> i32;
    fn UpdateWindow(hwnd: Handle) -> i32;
    fn GetMessageW(msg: *mut Msg, hwnd: Handle, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const Msg) -> i32;
    fn DispatchMessageW(msg: *const Msg) -> isize;
    fn PostQuitMessage(code: i32);
    fn SetWindowTextW(hwnd: Handle, text: *const u16) -> i32;
    fn GetWindowTextLengthW(hwnd: Handle) -> i32;
    fn GetWindowTextW(hwnd: Handle, text: *mut u16, max: i32) -> i32;
    fn SendMessageW(hwnd: Handle, msg: u32, wp: Wparam, lp: Lparam) -> isize;
    fn SetTimer(hwnd: Handle, id: usize, ms: u32, callback: Handle) -> usize;
    fn KillTimer(hwnd: Handle, id: usize) -> i32;
    fn GetClientRect(hwnd: Handle, rect: *mut Rect) -> i32;
    fn MoveWindow(hwnd: Handle, x: i32, y: i32, w: i32, h: i32, repaint: i32) -> i32;
    fn EnableWindow(hwnd: Handle, enabled: i32) -> i32;
    fn LoadCursorW(instance: Handle, name: *const u16) -> Handle;
    fn MessageBoxW(hwnd: Handle, text: *const u16, caption: *const u16, flags: u32) -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> Handle;
    fn GetUserDefaultLocaleName(name: *mut u16, count: i32) -> i32;
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

// Labels are localized for the prototype's supported desktop locales.
fn locale_name() -> String {
    let mut buf = [0u16; 85];
    unsafe {
        GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32);
    }
    String::from_utf16_lossy(&buf[..buf.iter().position(|&c| c == 0).unwrap_or(0)])
}

fn labels() -> [&'static str; 5] {
    let locale = locale_name();
    if locale.eq_ignore_ascii_case("zh-TW") {
        return ["新增對話", "傳送", "取消", "模擬模型", "對話"];
    }
    match locale.split('-').next().unwrap_or("en") {
        "zh" => ["新建会话", "发送", "取消", "模拟模型", "会话"],
        "ja" => ["新しい会話", "送信", "キャンセル", "模擬モデル", "会話"],
        "ko" => ["새 대화", "보내기", "취소", "모의 모델", "대화"],
        "de" => ["Neuer Chat", "Senden", "Abbrechen", "Testmodell", "Chats"],
        "fr" => [
            "Nouvelle discussion",
            "Envoyer",
            "Annuler",
            "Modèle simulé",
            "Discussions",
        ],
        "es" => [
            "Nuevo chat",
            "Enviar",
            "Cancelar",
            "Modelo simulado",
            "Chats",
        ],
        "ru" => [
            "Новый чат",
            "Отправить",
            "Отмена",
            "Тестовая модель",
            "Чаты",
        ],
        "ar" => [
            "محادثة جديدة",
            "إرسال",
            "إلغاء",
            "نموذج محاكاة",
            "المحادثات",
        ],
        "hi" => ["नई बातचीत", "भेजें", "रद्द करें", "नमूना मॉडल", "बातचीत"],
        _ => ["New chat", "Send", "Cancel", "Mock model", "Chats"],
    }
}

#[derive(Default)]
struct Chat {
    transcript: String,
}
#[derive(Default)]
struct Ui {
    sidebar: Handle,
    transcript: Handle,
    input: Handle,
    send: Handle,
    cancel: Handle,
    chats: Vec<Chat>,
    selected: usize,
    replay: Option<Replay>,
    history: Option<History>,
}
thread_local! { static UI: RefCell<Ui> = RefCell::new(Ui::default()); }

unsafe fn child(parent: Handle, class: &str, title: &str, style: u32, id: usize) -> Handle {
    CreateWindowExW(
        0,
        wide(class).as_ptr(),
        wide(title).as_ptr(),
        0x40000000 | 0x10000000 | style,
        0,
        0,
        10,
        10,
        parent,
        id as Handle,
        null_mut(),
        null_mut(),
    )
}
unsafe fn layout(hwnd: Handle, ui: &Ui) {
    let mut r = Rect {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    GetClientRect(hwnd, &mut r);
    let w = r.right.max(480);
    let h = r.bottom.max(320);
    for (handle, x, y, width, height) in [
        (ui.sidebar, 8, 48, 188, h - 56),
        (ui.transcript, 208, 48, w - 216, h - 184),
        (ui.input, 208, h - 128, w - 216, 80),
        (ui.send, w - 176, h - 40, 80, 32),
        (ui.cancel, w - 88, h - 40, 80, 32),
        (GetDlgItem(hwnd, 1), 8, 8, 188, 32),
        (GetDlgItem(hwnd, 2), 208, 8, 180, 180),
    ] {
        if !handle.is_null() {
            MoveWindow(handle, x, y, width, height, 1);
        }
    }
}
#[link(name = "user32")]
extern "system" {
    fn GetDlgItem(hwnd: Handle, id: i32) -> Handle;
}

unsafe fn show_chat(ui: &Ui) {
    if let Some(chat) = ui.chats.get(ui.selected) {
        let display = chat.transcript.replace("\r\n", "\n").replace('\n', "\r\n");
        SetWindowTextW(ui.transcript, wide(&display).as_ptr());
    }
}
unsafe fn add_chat(ui: &mut Ui) {
    append_chat(ui, String::new());
}

unsafe fn append_chat(ui: &mut Ui, transcript: String) {
    let title = format!("{} {}", labels()[4], ui.chats.len() + 1);
    ui.chats.push(Chat { transcript });
    ui.selected = ui.chats.len() - 1;
    SendMessageW(ui.sidebar, 0x0180, 0, wide(&title).as_ptr() as isize);
    SendMessageW(ui.sidebar, 0x0186, ui.selected, 0);
    show_chat(ui);
}

unsafe fn history_error(hwnd: Handle) {
    let locale = locale_name();
    let text = match locale.split('-').next().unwrap_or("en") {
        "zh" => "无法读取或保存原型历史记录。",
        "ja" => "履歴を読み込みまたは保存できません。",
        "ko" => "기록을 읽거나 저장할 수 없습니다.",
        "de" => "Der Verlauf konnte nicht gelesen oder gespeichert werden.",
        "fr" => "Impossible de lire ou d’enregistrer l’historique.",
        "es" => "No se pudo leer o guardar el historial.",
        "ru" => "Не удалось прочитать или сохранить историю.",
        "ar" => "تعذرت قراءة السجل أو حفظه.",
        "hi" => "इतिहास पढ़ा या सहेजा नहीं जा सका।",
        _ => "Unable to read or save prototype history.",
    };
    MessageBoxW(hwnd, wide(text).as_ptr(), wide("Rustudio").as_ptr(), 0x10);
}

unsafe fn save_history(hwnd: Handle, ui: &Ui) {
    if let Some(history) = &ui.history {
        let chats: Vec<_> = ui
            .chats
            .iter()
            .map(|chat| chat.transcript.clone())
            .collect();
        if history.save(&chats).is_err() {
            history_error(hwnd);
        }
    }
}
unsafe fn finish(hwnd: Handle, ui: &mut Ui) {
    KillTimer(hwnd, 1);
    ui.replay = None;
    EnableWindow(ui.send, 1);
    EnableWindow(ui.cancel, 0);
    EnableWindow(ui.sidebar, 1);
    EnableWindow(GetDlgItem(hwnd, 1), 1);
    save_history(hwnd, ui);
}
unsafe extern "system" fn window_proc(hwnd: Handle, msg: u32, wp: Wparam, lp: Lparam) -> isize {
    match msg {
        0x0005 => {
            UI.with(|cell| {
                if let Ok(ui) = cell.try_borrow() {
                    layout(hwnd, &ui);
                }
            });
            0
        }
        0x0111 => {
            let id = wp & 0xffff;
            let notification = (wp >> 16) & 0xffff;
            if matches!((id, notification), (1, 0) | (3, 0) | (4, 0) | (5, 1)) {
                UI.with(|cell| {
                    let Ok(mut ui) = cell.try_borrow_mut() else {
                        return;
                    };
                    match id {
                        1 if ui.replay.is_none() => {
                            add_chat(&mut ui);
                            save_history(hwnd, &ui);
                        }
                        3 if ui.replay.is_none() => {
                            let len = GetWindowTextLengthW(ui.input);
                            let mut buf = vec![0u16; len as usize + 1];
                            GetWindowTextW(ui.input, buf.as_mut_ptr(), len + 1);
                            let input = String::from_utf16_lossy(&buf[..len as usize]);
                            if input.trim().is_empty() {
                                return;
                            }
                            let selected = ui.selected;
                            ui.chats[selected]
                                .transcript
                                .push_str(&format!("\r\n\r\n> {input}\r\n\r\n"));
                            SetWindowTextW(ui.input, wide("").as_ptr());
                            show_chat(&ui);
                            ui.replay = Some(Replay::new(sample_chunks(), None));
                            EnableWindow(ui.send, 0);
                            EnableWindow(ui.cancel, 1);
                            EnableWindow(ui.sidebar, 0);
                            EnableWindow(GetDlgItem(hwnd, 1), 0);
                            save_history(hwnd, &ui);
                            SetTimer(hwnd, 1, 100, null_mut());
                        }
                        4 => {
                            if let Some(replay) = ui.replay.as_mut() {
                                replay.cancel();
                            }
                            finish(hwnd, &mut ui);
                        }
                        5 if ui.replay.is_none() => {
                            let index = SendMessageW(ui.sidebar, 0x0188, 0, 0);
                            if index >= 0 && (index as usize) < ui.chats.len() {
                                ui.selected = index as usize;
                                show_chat(&ui);
                            }
                        }
                        _ => {}
                    }
                });
            }
            0
        }
        0x0113 if wp == 1 => {
            UI.with(|cell| {
                let Ok(mut ui) = cell.try_borrow_mut() else {
                    return;
                };
                let event = ui.replay.as_mut().and_then(|r| r.next_event());
                match event {
                    Some(Event::Delta(delta)) => {
                        let selected = ui.selected;
                        ui.chats[selected].transcript.push_str(&delta);
                        // Append only the new chunk to the native edit control.
                        SendMessageW(ui.transcript, 0x00B1, usize::MAX, -1);
                        let display = delta.replace('\n', "\r\n");
                        SendMessageW(ui.transcript, 0x00C2, 0, wide(&display).as_ptr() as isize);
                    }
                    _ => finish(hwnd, &mut ui),
                }
            });
            0
        }
        0x0010 => {
            UI.with(|cell| {
                if let Ok(ui) = cell.try_borrow() {
                    save_history(hwnd, &ui);
                }
            });
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        0x0002 => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

pub fn run() {
    unsafe {
        let mut args = std::env::args_os().skip(1);
        let mut history = None;
        let mut seed_count = 0;
        while let Some(flag) = args.next() {
            if flag == "--history-dir" {
                history = args
                    .next()
                    .map(|dir| History::new(std::path::Path::new(&dir)));
            } else if flag == "--seed-messages" {
                seed_count = args
                    .next()
                    .and_then(|n| n.to_string_lossy().parse::<usize>().ok())
                    .unwrap_or(0);
            }
        }
        let restored = match &history {
            Some(history) => match history.load() {
                Ok(chats) => chats,
                Err(_) => {
                    history_error(null_mut());
                    return;
                }
            },
            None => Vec::new(),
        };
        let instance = GetModuleHandleW(null());
        let class = wide("RustudioNativePrototype");
        let wc = WindowClass {
            style: 0,
            proc: Some(window_proc),
            class_extra: 0,
            window_extra: 0,
            instance,
            icon: null_mut(),
            cursor: LoadCursorW(null_mut(), 32512usize as *const u16),
            background: 6usize as Handle,
            menu_name: null(),
            class_name: class.as_ptr(),
        };
        if RegisterClassW(&wc) == 0 {
            return;
        }
        let hwnd = CreateWindowExW(
            0,
            class.as_ptr(),
            wide("Rustudio").as_ptr(),
            0x00CF0000,
            i32::MIN,
            i32::MIN,
            1000,
            720,
            null_mut(),
            null_mut(),
            instance,
            null_mut(),
        );
        if hwnd.is_null() {
            return;
        }
        let text = labels();
        child(hwnd, "BUTTON", text[0], 0, 1);
        let model = child(hwnd, "COMBOBOX", "", 0x00200003, 2);
        SendMessageW(model, 0x0143, 0, wide(text[3]).as_ptr() as isize);
        SendMessageW(model, 0x014e, 0, 0);
        UI.with(|cell| {
            let mut ui = cell.borrow_mut();
            ui.sidebar = child(hwnd, "LISTBOX", "", 0x00A00001, 5);
            ui.transcript = child(hwnd, "EDIT", "", 0x00A00844, 6);
            SendMessageW(ui.transcript, 0x00C5, 0, 0);
            ui.input = child(hwnd, "EDIT", "", 0x00A01044, 7);
            ui.send = child(hwnd, "BUTTON", text[1], 0, 3);
            ui.cancel = child(hwnd, "BUTTON", text[2], 0, 4);
            ui.history = history;
            EnableWindow(ui.cancel, 0);
            if restored.is_empty() {
                append_chat(&mut ui, seed_transcript(seed_count));
            } else {
                for transcript in restored {
                    append_chat(&mut ui, transcript);
                }
            }
            layout(hwnd, &ui);
        });
        ShowWindow(hwnd, 5);
        UpdateWindow(hwnd);
        let mut msg: Msg = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
