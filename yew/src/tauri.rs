use std::cell::RefCell;
use std::rc::Rc;

use js_sys::Promise;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_wasm_bindgen::from_value;
use wasm_bindgen::prelude::{wasm_bindgen, Closure, JsValue};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::{spawn_local, JsFuture};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], js_name = "convertFileSrc")]
    pub fn convert_file_src(path: &str, protocol: Option<&str>) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "event"], js_name = "listen")]
    fn tauri_listen(event: &str, handler: &Closure<dyn FnMut(JsValue)>) -> Promise;

    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "event"], js_name = "emit")]
    fn tauri_emit(event: &str, payload: &JsValue) -> Promise;
}

#[derive(Deserialize)]
struct ListenEvent<T> {
    payload: T,
}

#[derive(Default)]
struct ListenerState {
    callback: Option<Closure<dyn FnMut(JsValue)>>,
    unlisten: Option<js_sys::Function>,
    disposed: bool,
}

/// Owns a Tauri event subscription and unregisters it when dropped.
pub struct ListenerHandle(Rc<RefCell<ListenerState>>);

impl Drop for ListenerHandle {
    fn drop(&mut self) {
        let mut state = self.0.borrow_mut();
        state.disposed = true;

        if let Some(unlisten) = state.unlisten.take() {
            if let Err(error) = unlisten.call0(&JsValue::UNDEFINED) {
                log::error!("[unlisten] {:?}", error);
            }
            drop(state.callback.take());
        }
    }
}

pub fn listen<F, T, R>(event: &str, mut handler: F, on_ready: R) -> ListenerHandle
where
    F: FnMut(T) + 'static,
    T: DeserializeOwned + 'static,
    R: FnOnce() + 'static,
{
    let event_name = event.to_owned();
    let closure = Closure::wrap(Box::new({
        let event = event_name.clone();
        move |val: JsValue| match from_value::<ListenEvent<T>>(val) {
            Ok(v) => handler(v.payload),
            Err(e) => log::error!("[listen] ({:?}) {:?}", event, e),
        }
    }) as Box<dyn FnMut(JsValue)>);
    let state = Rc::new(RefCell::new(ListenerState {
        callback: Some(closure),
        ..ListenerState::default()
    }));
    let promise = {
        let state = state.borrow();
        tauri_listen(event, state.callback.as_ref().expect("callback is initialized"))
    };

    let registration_state = state.clone();
    spawn_local(async move {
        let mut on_ready = Some(on_ready);
        match JsFuture::from(promise).await {
            Ok(value) => match value.dyn_into::<js_sys::Function>() {
                Ok(unlisten) => {
                    let is_disposed = {
                        let mut state = registration_state.borrow_mut();
                        if state.disposed {
                            true
                        } else {
                            state.unlisten = Some(unlisten.clone());
                            false
                        }
                    };

                    if is_disposed {
                        if let Err(error) = unlisten.call0(&JsValue::UNDEFINED) {
                            log::error!("[unlisten] {:?}", error);
                        }
                        drop(registration_state.borrow_mut().callback.take());
                    } else if let Some(on_ready) = on_ready.take() {
                        on_ready();
                    }
                }
                Err(error) => {
                    drop(registration_state.borrow_mut().callback.take());
                    log::error!(
                        "[listen] ({:?}) invalid unlisten function: {:?}",
                        event_name,
                        error
                    );
                }
            },
            Err(error) => {
                drop(registration_state.borrow_mut().callback.take());
                log::error!("[listen] ({:?}) registration failed: {:?}", event_name, error);
            }
        }
    });

    ListenerHandle(state)
}

pub fn emit_without_args(event: &str) {
    let event = event.to_string();
    spawn_local(async move {
        match JsFuture::from(tauri_emit(&event, &JsValue::NULL)).await {
            Err(e) => log::error!("[emit] ({:?}) {:?}", event, e),
            _ => (),
        }
    })
}
