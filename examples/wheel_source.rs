//! Prints what Windows says of each wheel message: from a touchpad or a mouse, how far, and
//! whether Ctrl is held or only claimed (a pinch comes as a wheel with Ctrl).
//!
//! Run it, keep the pointer on the window, then swipe, pinch and turn a mouse wheel. The totals
//! are printed when the window closes.

#[cfg(windows)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, GetKeyState, VK_CONTROL,
    };
    use windows_sys::Win32::UI::Input::{
        GetCurrentInputMessageSource, IMDT_KEYBOARD, IMDT_MOUSE, IMDT_PEN, IMDT_TOUCH,
        IMDT_TOUCHPAD, IMDT_UNAVAILABLE, INPUT_MESSAGE_SOURCE,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{MSG, WM_MOUSEHWHEEL, WM_MOUSEWHEEL};
    use winit::application::ApplicationHandler;
    use winit::event::WindowEvent;
    use winit::event_loop::{ActiveEventLoop, EventLoop};
    use winit::platform::windows::EventLoopBuilderExtWindows;
    use winit::window::{Window, WindowId};

    const MK_CONTROL: usize = 0x0008;
    static TOTALS: Mutex<BTreeMap<String, u32>> = Mutex::new(BTreeMap::new());

    #[derive(Default)]
    struct App(Option<Window>);

    impl ApplicationHandler for App {
        fn resumed(&mut self, event_loop: &ActiveEventLoop) {
            let attributes = Window::default_attributes()
                .with_title("Swipe, pinch and turn the wheel here, then close this window");
            self.0 = Some(event_loop.create_window(attributes).expect("a window"));
        }

        fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
            if let WindowEvent::CloseRequested = event {
                event_loop.exit();
            }
        }
    }

    let event_loop = EventLoop::builder()
        .with_msg_hook(|msg| {
            // SAFETY: winit passes the `MSG` it has just taken from the queue.
            let msg = unsafe { &*(msg as *const MSG) };
            if msg.message == WM_MOUSEWHEEL || msg.message == WM_MOUSEHWHEEL {
                let mut source = INPUT_MESSAGE_SOURCE { deviceType: 0, originId: 0 };
                let known = unsafe { GetCurrentInputMessageSource(&mut source) } != 0;
                #[allow(non_upper_case_globals)]
                let device = match source.deviceType {
                    _ if !known => "FAILED",
                    IMDT_UNAVAILABLE => "UNAVAILABLE",
                    IMDT_KEYBOARD => "KEYBOARD",
                    IMDT_MOUSE => "MOUSE",
                    IMDT_TOUCH => "TOUCH",
                    IMDT_PEN => "PEN",
                    IMDT_TOUCHPAD => "TOUCHPAD",
                    _ => "OTHER",
                };
                let axis = if msg.message == WM_MOUSEWHEEL { "vertical" } else { "horizontal" };
                let delta = (msg.wParam >> 16) as i16;
                let claimed = msg.wParam & MK_CONTROL != 0;
                let (key, now) = unsafe {
                    (GetKeyState(VK_CONTROL.into()) < 0, GetAsyncKeyState(VK_CONTROL.into()) < 0)
                };
                println!(
                    "{:>10} ms  {device:<11} {axis:<10} {delta:>5}  origin {}  ctrl: message \
                     {claimed}, key {key}, now {now}",
                    msg.time, source.originId
                );
                let whole = if delta % 120 == 0 { "whole notches" } else { "parts of a notch" };
                let total = format!("{device}, {axis}, {whole}, ctrl {claimed}/{key}/{now}");
                *TOTALS.lock().unwrap().entry(total).or_default() += 1;
            }
            false
        })
        .build()?;
    event_loop.run_app(&mut App::default())?;
    println!("\nTotals (ctrl: message/key/now):");
    for (what, count) in TOTALS.lock().unwrap().iter() {
        println!("{count:>6}  {what}");
    }
    Ok(())
}

#[cfg(not(windows))]
fn main() {
    println!("This example is for Windows.");
}
