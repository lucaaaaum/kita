use std::cell::RefCell;
use std::rc::Rc;

use windows::Win32::Foundation::{
    GlobalFree, HANDLE, HWND, LPARAM, LRESULT, S_FALSE, S_OK, WPARAM,
};
use windows::Win32::Graphics::Dwm::{
    DWMSBT_MAINWINDOW, DWMWA_SYSTEMBACKDROP_TYPE, DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{COLOR_WINDOW, CreateFontIndirectW, HBRUSH, HFONT};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
use windows::Win32::System::Ole::CF_UNICODETEXT;
use windows::Win32::UI::Controls::{
    TASKDIALOG_BUTTON, TASKDIALOGCONFIG, TDCBF_CLOSE_BUTTON, TDN_BUTTON_CLICKED, TaskDialogIndirect,
};
use windows::Win32::UI::WindowsAndMessaging::{
    BS_PUSHBUTTON, CW_USEDEFAULT, CreateWindowExW, DefWindowProcW, DispatchMessageW, GWLP_USERDATA,
    GetMessageW, GetWindowLongPtrW, IDC_ARROW, LoadCursorW, MSG, NONCLIENTMETRICSW, PostMessageW,
    PostQuitMessage, RegisterClassW, SPI_GETNONCLIENTMETRICS, SW_SHOW,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SendMessageW, SetWindowLongPtrW, ShowWindow,
    SystemParametersInfoW, TranslateMessage, WINDOW_EX_STYLE, WINDOW_STYLE, WM_CLOSE, WM_COMMAND,
    WM_DESTROY, WM_NCDESTROY, WM_SETFONT, WNDCLASSW, WS_CHILD, WS_OVERLAPPEDWINDOW, WS_VISIBLE,
};
use windows::core::{HRESULT, HSTRING, Owned, PCWSTR, w};

use crate::error::Result;

pub struct Window {
    handle: HWND,
}

impl Window {
    pub fn new(title: &str) -> windows::core::Result<Window> {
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

            let window = Window { handle };

            let backdrop = DWMSBT_MAINWINDOW;
            let _ = DwmSetWindowAttribute(
                handle,
                DWMWA_SYSTEMBACKDROP_TYPE,
                &backdrop as *const _ as _,
                std::mem::size_of_val(&backdrop) as u32,
            );

            window.initiate_state()?;

            Ok(window)
        }
    }

    pub fn run(self) -> windows::core::Result<()> {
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

    fn initiate_state(&self) -> windows::core::Result<()> {
        unsafe {
            let state = Box::new(WindowState::new(self.handle)?);
            let pointer: *mut WindowState = Box::into_raw(state);
            SetWindowLongPtrW(self.handle, GWLP_USERDATA, pointer as isize);
        }
        Ok(())
    }

    pub fn add_button(
        &self,
        title: &str,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        on_clicked: impl Fn(&Window) -> Result<()> + 'static,
    ) -> windows::core::Result<()> {
        unsafe {
            let state_ptr = GetWindowLongPtrW(self.handle, GWLP_USERDATA) as *mut WindowState;
            assert!(!state_ptr.is_null(), "window has no state attached");

            let button_hwnd = CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                w!("BUTTON"),
                &HSTRING::from(title),
                WS_CHILD | WS_VISIBLE | WINDOW_STYLE(BS_PUSHBUTTON as u32),
                x,
                y,
                width,
                height,
                Some(self.handle),
                None,
                None,
                None,
            )?;

            let state = &*state_ptr;

            let font: HFONT = *state.font;
            SendMessageW(
                button_hwnd,
                WM_SETFONT,
                Some(WPARAM(font.0 as usize)),
                Some(LPARAM(1)),
            );

            let button = Button::new(button_hwnd, Rc::new(on_clicked));
            state.buttons.borrow_mut().push(button);

            Ok(())
        }
    }

    pub fn close(&self) -> windows::core::Result<()> {
        unsafe { PostMessageW(Some(self.handle), WM_CLOSE, WPARAM(0), LPARAM(0)) }
    }
}

struct WindowState {
    hwnd: HWND,
    buttons: RefCell<Vec<Button>>,
    font: Owned<HFONT>,
}

impl WindowState {
    fn new(hwnd: HWND) -> windows::core::Result<Self> {
        Ok(WindowState {
            hwnd,
            buttons: RefCell::new(Vec::new()),
            font: system_ui_font()?,
        })
    }

    fn handle_message(&self, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        match message {
            WM_DESTROY => {
                unsafe {
                    PostQuitMessage(0);
                }
                LRESULT(0)
            }
            WM_COMMAND => {
                let clicked = HWND(lparam.0 as _);
                let on_clicked = {
                    let buttons = self.buttons.borrow();
                    let Some(button) = buttons.iter().find(|button| button.hwnd == clicked) else {
                        return LRESULT(0);
                    };
                    button.on_clicked.clone()
                };

                if let Err(error) = on_clicked(&Window { handle: self.hwnd }) {
                    let _ = show_error(Some(self.hwnd), &error.to_string());
                }
                LRESULT(0)
            }
            _ => unsafe { DefWindowProcW(self.hwnd, message, wparam, lparam) },
        }
    }
}

fn system_ui_font() -> windows::core::Result<Owned<HFONT>> {
    unsafe {
        let mut metrics = NONCLIENTMETRICSW {
            cbSize: std::mem::size_of::<NONCLIENTMETRICSW>() as u32,
            ..Default::default()
        };
        SystemParametersInfoW(
            SPI_GETNONCLIENTMETRICS,
            metrics.cbSize,
            Some(&mut metrics as *mut _ as _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )?;
        Ok(Owned::new(CreateFontIndirectW(&metrics.lfMessageFont)))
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

        let state = &*state_ptr;

        if message == WM_NCDESTROY {
            let result = state.handle_message(message, wparam, lparam);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            drop(Box::from_raw(state_ptr));
            return result;
        }

        state.handle_message(message, wparam, lparam)
    }
}

type ClickHandler = Rc<dyn Fn(&Window) -> Result<()>>;

struct Button {
    hwnd: HWND,
    on_clicked: ClickHandler,
}

impl Button {
    fn new(hwnd: HWND, on_clicked: ClickHandler) -> Self {
        Button { hwnd, on_clicked }
    }
}

pub fn show_error(parent: Option<HWND>, details: &str) -> windows::core::Result<()> {
    let details = HSTRING::from(details);

    let buttons = [TASKDIALOG_BUTTON {
        nButtonID: COPY_DETAILS,
        pszButtonText: w!("Copy details"),
    }];

    let config = TASKDIALOGCONFIG {
        hwndParent: parent.unwrap_or_default(),
        cbSize: size_of::<TASKDIALOGCONFIG>() as u32,
        pszWindowTitle: w!("Setup"),
        pszMainInstruction: w!("Setup ran into an unexpected problem."),
        pszExpandedInformation: PCWSTR(details.as_ptr()),
        dwCommonButtons: TDCBF_CLOSE_BUTTON,
        pButtons: buttons.as_ptr(),
        cButtons: buttons.len() as u32,
        pfCallback: Some(task_dialog_callback),
        lpCallbackData: details.as_ptr() as isize,
        ..Default::default()
    };

    unsafe { TaskDialogIndirect(&config, None, None, None) }
}

const COPY_DETAILS: i32 = 100;

unsafe extern "system" fn task_dialog_callback(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    _lparam: LPARAM,
    data: isize,
) -> HRESULT {
    if msg == TDN_BUTTON_CLICKED.0 as u32 && wparam.0 == COPY_DETAILS as usize {
        let details_ptr = PCWSTR(data as *const u16);
        let _ = copy_to_clipboard(hwnd, details_ptr);
        return S_FALSE;
    }
    S_OK
}

fn copy_to_clipboard(owner: HWND, text: PCWSTR) -> windows::core::Result<()> {
    unsafe {
        OpenClipboard(Some(owner))?;
        let result = put_text_on_clipboard(text);
        let _ = CloseClipboard();
        result
    }
}

unsafe fn put_text_on_clipboard(text: PCWSTR) -> windows::core::Result<()> {
    unsafe {
        EmptyClipboard()?;

        let wide = text.as_wide();
        let size = (wide.len() + 1) * size_of::<u16>();
        let memory = GlobalAlloc(GMEM_MOVEABLE, size)?;

        let destination = GlobalLock(memory) as *mut u16;
        if destination.is_null() {
            return Err(windows::core::Error::from_thread());
        }
        std::ptr::copy_nonoverlapping(wide.as_ptr(), destination, wide.len());
        *destination.add(wide.len()) = 0;
        let _ = GlobalUnlock(memory);

        if let Err(error) = SetClipboardData(CF_UNICODETEXT.0 as u32, Some(HANDLE(memory.0))) {
            let _ = GlobalFree(Some(memory));
            return Err(error);
        }
        Ok(())
    }
}
