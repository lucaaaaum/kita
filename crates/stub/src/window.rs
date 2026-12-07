use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{COLOR_WINDOW, HBRUSH};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    BS_PUSHBUTTON, CW_USEDEFAULT, CreateWindowExW, DefWindowProcW, DispatchMessageW, GWLP_USERDATA,
    GetMessageW, GetWindowLongPtrW, HMENU, IDC_ARROW, LoadCursorW, MSG, PostQuitMessage,
    RegisterClassW, SW_SHOW, SetWindowLongPtrW, ShowWindow, TranslateMessage, WINDOW_EX_STYLE,
    WINDOW_STYLE, WM_COMMAND, WM_DESTROY, WM_NCDESTROY, WNDCLASSW, WS_CHILD, WS_OVERLAPPEDWINDOW,
    WS_VISIBLE,
};
use windows::core::{HSTRING, Result, w};

pub struct Window {
    handle: HWND,
}

const HELLO_BUTTON_ID: u16 = 1;

impl Window {
    pub fn new(title: &str) -> Result<Window> {
        unsafe {
            let instance = GetModuleHandleW(None)?;
            let class_name = w!("KitaWindow");

            let class = WNDCLASSW {
                lpfnWndProc: Some(window_proc),
                hInstance: instance.into(),
                lpszClassName: class_name,
                hCursor: LoadCursorW(None, IDC_ARROW)?,
                hbrBackground: HBRUSH((COLOR_WINDOW.0 + 1) as _),
                ..Default::default()
            };
            RegisterClassW(&class);

            let handle = CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                class_name,
                &HSTRING::from(title),
                WS_OVERLAPPEDWINDOW,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                500,
                380,
                None,
                None,
                Some(instance.into()),
                None,
            )?;

            CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                w!("BUTTON"),
                w!("Say hello"),
                WS_CHILD | WS_VISIBLE | WINDOW_STYLE(BS_PUSHBUTTON as u32),
                20,
                20,
                120,
                32,
                Some(handle),
                Some(HMENU(HELLO_BUTTON_ID as _)),
                Some(instance.into()),
                None,
            )?;

            let window = Window { handle };

            window.initiate_state();

            Ok(window)
        }
    }

    pub fn run(self) -> Result<()> {
        unsafe {
            let _ = ShowWindow(self.handle, SW_SHOW);

            let mut message = MSG::default();
            while GetMessageW(&mut message, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
        Ok(())
    }

    fn initiate_state(&self) {
        unsafe {
            let state = Box::new(WindowState::new(self.handle));
            let pointer: *mut WindowState = Box::into_raw(state);
            SetWindowLongPtrW(self.handle, GWLP_USERDATA, pointer as isize);
        }
    }
}

struct WindowState {
    hwnd: HWND,
}

impl WindowState {
    fn new(hwnd: HWND) -> Self {
        WindowState { hwnd }
    }

    fn handle_message(&mut self, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        match message {
            WM_DESTROY => {
                unsafe {
                    PostQuitMessage(0);
                }
                LRESULT(0)
            }
            WM_COMMAND => {
                let id = (wparam.0 & 0xFFFF) as u16;
                if id == HELLO_BUTTON_ID {}
                LRESULT(0)
            }
            _ => unsafe { DefWindowProcW(self.hwnd, message, wparam, lparam) },
        }
    }
}

extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
        if state_ptr.is_null() {
            return DefWindowProcW(hwnd, message, wparam, lparam);
        }

        let state = &mut *state_ptr;

        if message == WM_NCDESTROY {
            let result = state.handle_message(message, wparam, lparam);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            drop(Box::from_raw(state_ptr));
            return result;
        }

        state.handle_message(message, wparam, lparam)
    }
}
